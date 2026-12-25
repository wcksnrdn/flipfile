// The translation models, downloaded in the Ring Workshop: Translate is the one feature
// whose model is far too large to come with the app. Both are Tencent's Hy-MT3 (Apache
// 2.0), from its official repositories on Hugging Face, each pinned to one revision and
// its SHA-256, so what is downloaded is exactly what flipfile was tested with.
//
// They are kept in <app data>/translate. A file gets its own name there only once it has
// been checked (download.rs), so one with that name and the right size is ready to use.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::download::{fetch, part_of, Failure, Wanted};
use super::languages::{self, Language, LANGUAGES};
use crate::convert::{free_space, physical_memory};
use crate::state::settings::Settings;

pub struct Model {
    pub id: &'static str,
    name: &'static str,
    file: &'static str,
    url: &'static str,
    size: u64,
    sha256: &'static str,
    /// The computer's memory it needs to run well beside other apps, in GB
    memory: u64,
}

pub const MODELS: [Model; 2] = [
    Model {
        id: "fast",
        name: "Fast",
        file: "Hy-MT3-1.8B-Q4_K_M.gguf",
        url: "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/02969629feae5b30a9c084179517a5de188f8862/Hy-MT3-1.8B-Q4_K_M.gguf",
        size: 1_348_432_160,
        sha256: "bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942",
        memory: 8,
    },
    Model {
        id: "accurate",
        name: "Accurate",
        file: "Hy-MT3-7B-Q4_K_M.gguf",
        url: "https://huggingface.co/tencent/Hy-MT3-7B-GGUF/resolve/4447cb3fa166b0a9b7219fe942a7fa979ac46423/Hy-MT3-7B-Q4_K_M.gguf",
        size: 5_145_531_232,
        sha256: "e08a5098918c6615e1a84fbe714637237bfdc832e17761bdde4bb65878eb17c9",
        memory: 16,
    },
];

/// Left free on the disk after a download
const SPARE: u64 = 1 << 30;

/// The event the page follows: every model's status, whenever one changes
const EVENT: &str = "translate-models";

struct Job {
    cancel: Arc<AtomicBool>,
    done: u64,
}

#[derive(Default)]
pub struct Models {
    jobs: Mutex<HashMap<&'static str, Job>>,
    errors: Mutex<HashMap<&'static str, String>>,
    /// The model a document is being translated with
    using: Mutex<Option<&'static str>>,
}

#[derive(Clone, Serialize)]
pub struct Status {
    id: &'static str,
    name: &'static str,
    size: u64,
    /// "missing", "downloading" or "ready"
    state: &'static str,
    /// Bytes downloaded so far; more than none while missing when it was stopped
    done: u64,
    error: Option<String>,
    /// Whether this computer has the memory for it
    fits: bool,
    memory: u64,
}

fn find(id: &str) -> Result<&'static Model, String> {
    MODELS.iter().find(|m| m.id == id).ok_or_else(|| "unknown translation model".to_string())
}

fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    // Trying downloads in a debug build doesn't touch the real ones
    Ok(dir.join(if test_server().is_some() { "translate-test" } else { "translate" }))
}

/// A debug build's own server, to try downloads without the internet
/// (scripts/serve-models.mjs)
fn test_server() -> Option<String> {
    if cfg!(debug_assertions) { std::env::var("FLIPFILE_MODELS_URL").ok() } else { None }
}

fn url_of(model: &Model) -> String {
    test_server().map_or_else(|| model.url.to_string(), |base| format!("{base}/{}", model.file))
}

impl Model {
    fn ready(&self, dir: &std::path::Path) -> bool {
        std::fs::metadata(dir.join(self.file)).is_ok_and(|m| m.is_file() && m.len() == self.size)
    }

    fn fits(&self) -> bool {
        // (a "16 GB" computer reports a little less)
        physical_memory().is_none_or(|bytes| bytes >= self.memory * 1_000_000_000 * 9 / 10)
    }
}

/// Every model, as the Workshop shows it
fn statuses(app: &AppHandle) -> Vec<Status> {
    // (none where the engine can't run: nothing is offered then)
    if !super::server::available() {
        return vec![];
    }
    let models = app.state::<Models>();
    let jobs = models.jobs.lock().unwrap();
    let errors = models.errors.lock().unwrap();
    let dir = folder(app).unwrap_or_default();
    MODELS
        .iter()
        .map(|m| {
            let part = || std::fs::metadata(part_of(&dir.join(m.file))).map_or(0, |p| p.len());
            let (state, done) = match jobs.get(m.id) {
                Some(job) => ("downloading", job.done),
                None if m.ready(&dir) => ("ready", m.size),
                None => ("missing", part()),
            };
            Status { id: m.id, name: m.name, size: m.size, state, done, error: errors.get(m.id).cloned(), fits: m.fits(), memory: m.memory }
        })
        .collect()
}

fn announce(app: &AppHandle) {
    let _ = app.emit_to("main", EVENT, statuses(app));
}

/// (async: the first call asks the engine whether it runs here)
#[tauri::command(async)]
pub fn translate_models(app: AppHandle) -> Vec<Status> {
    statuses(&app)
}

/// Starts (or goes on with) a model's download; what happens is told by the event
#[tauri::command]
pub fn translate_download(app: AppHandle, id: String) -> Result<(), String> {
    let model = find(&id)?;
    let dir = folder(&app)?;
    let dest = dir.join(model.file);
    let models = app.state::<Models>();
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut jobs = models.jobs.lock().unwrap();
        if jobs.contains_key(model.id) || model.ready(&dir) {
            return Ok(());
        }
        let done = std::fs::metadata(part_of(&dest)).map_or(0, |m| m.len());
        // What this one and the downloads already running still have to write
        let running: u64 = MODELS.iter().filter_map(|m| jobs.get(m.id).map(|j| m.size.saturating_sub(j.done))).sum();
        let needed = running + model.size.saturating_sub(done) + SPARE;
        std::fs::create_dir_all(&dir).map_err(|e| format!("could not save the download ({e})"))?;
        if let Some(free) = free_space(&dir).filter(|free| *free < needed) {
            let gb = |bytes: u64| bytes as f64 / 1e9;
            return Err(format!("not enough free disk space: {:.1} GB needed, {:.1} GB free", gb(needed), gb(free)));
        }
        jobs.insert(model.id, Job { cancel: cancel.clone(), done });
        models.errors.lock().unwrap().remove(model.id);
    }
    announce(&app);

    let handle = app.clone();
    let started = std::thread::Builder::new().name("model-download".into()).spawn(move || {
        let url = url_of(model);
        let mut last = Instant::now();
        let result = fetch(&Wanted { url: &url, size: model.size, sha256: model.sha256 }, &dest, &cancel, &mut |done| {
            if let Some(job) = handle.state::<Models>().jobs.lock().unwrap().get_mut(model.id) {
                job.done = done;
            }
            if last.elapsed() >= Duration::from_millis(250) {
                last = Instant::now();
                announce(&handle);
            }
        });
        let models = handle.state::<Models>();
        if let Err(Failure::Failed(message) | Failure::Dropped(message)) = result {
            models.errors.lock().unwrap().insert(model.id, message);
        }
        models.jobs.lock().unwrap().remove(model.id);
        announce(&handle);
    });
    if let Err(e) = started {
        models.jobs.lock().unwrap().remove(model.id);
        return Err(e.to_string());
    }
    Ok(())
}

/// Stops a download; what is there is kept for the next time
#[tauri::command]
pub fn translate_stop(app: AppHandle, id: String) {
    if let Some(job) = app.state::<Models>().jobs.lock().unwrap().get(id.as_str()) {
        job.cancel.store(true, Ordering::Relaxed);
    }
}

/// Deletes a model (or what a stopped download left) to free its space
#[tauri::command(async)]
pub fn translate_remove(app: AppHandle, id: String) -> Result<(), String> {
    let model = find(&id)?;
    let file = folder(&app)?.join(model.file);
    {
        // Held while deleting, so a download can't start meanwhile
        let models = app.state::<Models>();
        let jobs = models.jobs.lock().unwrap();
        if jobs.contains_key(model.id) {
            return Err("stop the download first".into());
        }
        if *models.using.lock().unwrap() == Some(model.id) {
            return Err("it is translating a document right now".into());
        }
        for path in [part_of(&file), file] {
            match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{} could not be removed ({e})", model.name)),
                _ => {}
            }
        }
        models.errors.lock().unwrap().remove(model.id);
    }
    announce(&app);
    Ok(())
}

/// What the Workshop offers besides the models
#[derive(Serialize)]
pub struct Choices {
    languages: &'static [Language],
    language: &'static str,
    /// The model used when both are downloaded
    model: &'static str,
}

/// The model documents are translated with: the chosen one, or the one that is here
fn chosen(app: &AppHandle) -> Option<&'static Model> {
    let dir = folder(app).ok()?;
    let wanted = app.state::<Mutex<Settings>>().lock().unwrap().translate_with().to_string();
    let ready = || MODELS.iter().filter(|m| m.ready(&dir));
    ready().find(|m| m.id == wanted).or_else(|| ready().next_back())
}

/// Changes what is given, and tells how things stand. `system` is the language the
/// computer is set to, for when none was chosen yet.
#[tauri::command]
pub fn translate_choose(app: AppHandle, system: Option<String>, language: Option<String>, model: Option<String>) -> Result<Choices, String> {
    let settings = app.state::<Mutex<Settings>>();
    {
        let mut settings = settings.lock().unwrap();
        if let Some(language) = language {
            settings.set_translate_to(languages::find(&language).ok_or("unknown language")?);
        }
        if let Some(model) = model {
            settings.set_translate_with(find(&model)?.id);
        }
        if settings.translate_to().is_none() {
            let system = system.as_deref().and_then(languages::find);
            settings.set_translate_to(system.or(languages::find("en")).ok_or("unknown language")?);
        }
    }
    let language = settings.lock().unwrap().translate_to().map_or("en", |l| l.code);
    Ok(Choices { languages: &LANGUAGES, language, model: chosen(&app).map_or("", |m| m.id) })
}

/// The model and language for a drop on Translate; the model can't be removed meanwhile
pub struct Use {
    app: AppHandle,
    pub path: PathBuf,
    pub language: &'static Language,
}

pub fn use_chosen(app: &AppHandle) -> Result<Use, String> {
    let model = chosen(app).ok_or("Download a translation model in the Workshop first")?;
    let language = app.state::<Mutex<Settings>>().lock().unwrap().translate_to().or(languages::find("en")).ok_or("unknown language")?;
    *app.state::<Models>().using.lock().unwrap() = Some(model.id);
    Ok(Use { app: app.clone(), path: folder(app)?.join(model.file), language })
}

impl Drop for Use {
    fn drop(&mut self) {
        *self.app.state::<Models>().using.lock().unwrap() = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_pinned() {
        for m in &MODELS {
            assert!(m.sha256.len() == 64 && m.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(m.url.starts_with("https://huggingface.co/tencent/") && m.url.ends_with(m.file));
            // One revision, never a branch that can change
            let revision = m.url.split("/resolve/").nth(1).unwrap().split('/').next().unwrap();
            assert!(revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn only_a_whole_file_is_ready() {
        let dir = std::env::temp_dir().join(format!("flipfile-models-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = Model { size: 4, file: "m.gguf", ..find("fast").map(|m| Model { ..*m }).unwrap() };
        assert!(!model.ready(&dir));
        std::fs::write(part_of(&dir.join(model.file)), b"abcd").unwrap();
        assert!(!model.ready(&dir), "a part is not a model");
        std::fs::write(dir.join(model.file), b"abc").unwrap();
        assert!(!model.ready(&dir));
        std::fs::write(dir.join(model.file), b"abcd").unwrap();
        assert!(model.ready(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
