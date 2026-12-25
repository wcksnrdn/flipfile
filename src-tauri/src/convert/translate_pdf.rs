// Office > PDF Tools > Translate: PDFs into another language, their layout kept. The work
// is in src/translate; here it becomes a batch like the others.

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use lopdf::Document;
use tauri::ipc::Channel;

use super::{cancelled_or, file_name, header, isolate, process, save_err, unique_output_path, Converted, Progress, Reservations};
use crate::pdf::render as pdf_render;
use crate::translate::document::translate;
use crate::translate::languages::Language;
use crate::translate::server::Server;
use crate::translate::translator::Model;

/// Each file counts for this many steps of the progress
const STEPS: usize = 1000;

/// One after the other: the model answers several paragraphs at once as it is
pub(super) fn run(paths: &[String], model: &Path, language: &'static Language, out_dir: Option<&Path>, progress: &Channel<Progress>) -> Result<Vec<Result<Converted, String>>, String> {
    let total = paths.len() * STEPS;
    // (paragraphs finish side by side: the progress never goes back)
    let furthest = Mutex::new(0);
    let step = |done: usize| {
        let mut furthest = furthest.lock().unwrap();
        if done < *furthest {
            return;
        }
        *furthest = done;
        let _ = progress.send(Progress { done, total, unit: "step" });
    };
    // Files that can't be translated say so without waiting for the model
    let checked: Vec<Result<Vec<u8>, String>> = paths.iter().map(|p| isolate(p, || open(Path::new(p)))).collect();
    if checked.iter().all(Result::is_err) {
        return Ok(checked.into_iter().map(|c| c.map(|_| unreachable!())).collect());
    }
    step(0);
    let server = match Server::start(model) {
        Ok(server) => server,
        Err(_) if process::cancelled() => return Ok(paths.iter().map(|p| Err(process::cancelled_err(file_name(Path::new(p))))).collect()),
        Err(e) => return Err(e),
    };
    Ok(paths
        .iter()
        .zip(checked)
        .enumerate()
        .map(|(i, (path, data))| {
            let part = |done: usize, of: usize| step(i * STEPS + done * STEPS / of.max(1));
            let result = data.and_then(|data| isolate(path, || one(Path::new(path), &data, &server, language, out_dir, &part)));
            step((i + 1) * STEPS);
            result
        })
        .collect())
}

fn open(input: &Path) -> Result<Vec<u8>, String> {
    let name = file_name(input);
    if !pdf_render::is_pdf(&header(input)) {
        return Err(format!("\"{name}\" is not a PDF"));
    }
    let data = fs::read(input).map_err(|e| format!("\"{name}\" could not be read: {e}"))?;
    let doc = Document::load_mem(&data).map_err(|_| format!("\"{name}\" could not be read as a PDF"))?;
    if doc.trailer.has(b"Encrypt") || doc.was_encrypted() {
        return Err(format!("\"{name}\" is protected: unlock it first (PDF Tools › Unlock)"));
    }
    Ok(data)
}

fn one(input: &Path, data: &[u8], model: &dyn Model, language: &'static Language, out_dir: Option<&Path>, step: &(dyn Fn(usize, usize) + Sync)) -> Result<Converted, String> {
    let name = file_name(input);
    if process::cancelled() {
        return Err(process::cancelled_err(name));
    }
    let done = translate(data, model, language, step).map_err(|e| cancelled_or(name, e))?;
    if process::cancelled() {
        return Err(process::cancelled_err(name));
    }
    let _names = Reservations::start();
    let output = unique_output_path(input, out_dir, &language.name.to_lowercase(), "pdf");
    fs::write(&output, &done.pdf).map_err(|e| save_err(e.to_string()))?;
    // Kept only if it opens with all its pages
    let pages = Document::load_mem(data).map(|d| d.get_pages().len()).ok();
    if pdf_render::open(&output).map(|d| d.pages().len() as usize).ok() != pages {
        let _ = fs::remove_file(&output);
        return Err(format!("\"{name}\" could not be translated"));
    }
    let mut converted = Converted::file(input, &output);
    converted.note = Some(match done.kept {
        0 => format!("in {}", language.name),
        1 => format!("in {}; 1 paragraph was left as it is", language.name),
        n => format!("in {}; {n} paragraphs were left as they are", language.name),
    });
    Ok(converted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::languages::find;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// FLIPFILE_TRANSLATE_MODEL=<.gguf> FLIPFILE_TRANSLATE_FILES=<a.pdf> cargo test --lib a_batch_with_the_real_model -- --ignored
    #[test]
    #[ignore = "needs a downloaded model"]
    fn a_batch_with_the_real_model_and_a_cancelled_one() {
        let model = std::env::var("FLIPFILE_TRANSLATE_MODEL").unwrap();
        let file = std::env::var("FLIPFILE_TRANSLATE_FILES").unwrap();
        let dir = std::env::temp_dir().join(format!("flipfile-translate-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("form.pdf");
        fs::copy(file, &input).unwrap();
        fs::write(dir.join("notes.txt"), "no PDF").unwrap();
        let paths = [input.clone(), dir.join("notes.txt")].map(|p| p.to_string_lossy().into_owned());

        let last = Arc::new(AtomicUsize::new(0));
        let channel = |cancel: bool| {
            let last = last.clone();
            Channel::new(move |body| {
                let tauri::ipc::InvokeResponseBody::Json(json) = body else { return Ok(()) };
                let done = serde_json::from_str::<serde_json::Value>(&json).unwrap()["done"].as_u64().unwrap() as usize;
                assert!(done >= last.swap(done, Ordering::SeqCst) || done == 0, "progress went back");
                if cancel && done > 0 {
                    process::cancel_conversion();
                }
                Ok(())
            })
        };
        let language = find("id").unwrap();
        {
            let _batch = process::begin();
            let results = run(&paths, Path::new(&model), language, None, &channel(false)).unwrap();
            let made = results[0].as_ref().map_err(String::clone).unwrap();
            assert!(made.path.ends_with("form_indonesian.pdf"), "{}", made.path);
            assert!(results[1].as_ref().err().unwrap().contains("not a PDF"));
            assert_eq!(last.load(Ordering::SeqCst), 2 * STEPS);
        }
        {
            let _batch = process::begin();
            let started = std::time::Instant::now();
            let results = run(&paths[..1], Path::new(&model), language, None, &channel(true)).unwrap();
            assert!(results[0].as_ref().err().unwrap().ends_with(": cancelled"));
            assert!(started.elapsed().as_secs() < 15);
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3, "nothing is left of the cancelled one");
        let _ = fs::remove_dir_all(&dir);
    }
}
