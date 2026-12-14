// Office > PDF Tools > Pages: a PDF's pages arranged by hand in a card beside the circle
// (src/pages): put in another order, turned, or left out. Saved as a new PDF next to the
// original (`report_pages.pdf`); the original is never changed. Each page is kept as it
// is, only its place in the page tree and its /Rotate change, so its text, links and
// form fields stay.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use lopdf::{Document, Object, ObjectId};
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use super::input::file_name;
use super::output::{save_err, unique_output_path};
use super::searchable::inherited;
use crate::pdf::render as pdf_render;
use crate::state::grants::Grants;
use crate::state::history::History;

/// The longest side of a page's picture in the card, in pixels
const THUMB: u16 = 240;
/// The most pages the card arranges
const MOST_PAGES: usize = 500;

/// One page of the result: which page of the original, turned how far clockwise
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Choice {
    pub index: usize,
    /// 0, 90, 180 or 270
    pub turn: i64,
}

fn granted(app: &AppHandle, path: &str) -> Result<(), String> {
    // Only files the user dropped or pasted (see grants.rs)
    app.state::<Grants>()
        .check(std::slice::from_ref(&path.to_string()))
        .map_err(|denied| format!("\"{}\" was not given to flipfile", file_name(Path::new(denied))))
}

/// A PDF's pages as small pictures for the card, as raw bytes (the webview may only show
/// the app's own images): the page count (u32 little-endian), each page's width and
/// height (u32 each), then every page's RGBA pixels in order
#[tauri::command]
pub async fn pages_open(app: AppHandle, path: String) -> Result<tauri::ipc::Response, String> {
    granted(&app, &path)?;
    let bytes = tauri::async_runtime::spawn_blocking(move || thumbnails(Path::new(&path))).await.map_err(|e| e.to_string())??;
    Ok(tauri::ipc::Response::new(bytes))
}

fn thumbnails(path: &Path) -> Result<Vec<u8>, String> {
    let name = file_name(path);
    let document = pdf_render::open(path)?;
    let count = document.pages().len() as usize;
    if count > MOST_PAGES {
        return Err(format!("\"{name}\" has {count} pages; Pages arranges up to {MOST_PAGES}"));
    }
    let config = pdfium_render::prelude::PdfRenderConfig::new().set_target_width(i32::from(THUMB)).set_maximum_height(i32::from(THUMB));
    let mut sizes = Vec::with_capacity(count);
    let mut pixels = vec![];
    for (i, page) in document.pages().iter().enumerate() {
        let image = page
            .render_with_config(&config)
            .and_then(|bitmap| bitmap.as_image())
            .map_err(|e| format!("\"{name}\": page {} could not be shown ({e})", i + 1))?
            .to_rgba8();
        sizes.push(image.dimensions());
        pixels.extend_from_slice(image.as_raw());
    }
    let mut out = Vec::with_capacity(4 + 8 * count + pixels.len());
    out.extend((count as u32).to_le_bytes());
    for (w, h) in sizes {
        out.extend(w.to_le_bytes());
        out.extend(h.to_le_bytes());
    }
    out.extend(pixels);
    Ok(out)
}

/// Saves the pages as `pages` lists them; returns the new file
#[tauri::command]
pub async fn pages_save(app: AppHandle, path: String, pages: Vec<Choice>) -> Result<String, String> {
    granted(&app, &path)?;
    let output = tauri::async_runtime::spawn_blocking(move || arrange(Path::new(&path), &pages, None))
        .await
        .map_err(|e| e.to_string())??;
    let output = output.to_string_lossy().into_owned();
    app.state::<Mutex<History>>().lock().unwrap().record(std::slice::from_ref(&output));
    crate::platform::tray::refresh(&app);
    Ok(output)
}

/// The PDF at `input` with its pages as `pages` lists them, saved as `name_pages.pdf`
pub(super) fn arrange(input: &Path, pages: &[Choice], out_dir: Option<&Path>) -> Result<PathBuf, String> {
    let name = file_name(input);
    if pages.is_empty() {
        return Err("keep at least one page".into());
    }
    let mut doc = Document::load(input).map_err(|_| format!("\"{name}\" could not be read as a PDF"))?;
    if doc.trailer.has(b"Encrypt") {
        return Err(format!("\"{name}\" is protected: unlock it first (PDF Tools › Unlock)"));
    }
    let original: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    if let Some(bad) = pages.iter().find(|c| c.index >= original.len()) {
        return Err(format!("\"{name}\" has no page {}", bad.index + 1));
    }
    let mut seen = std::collections::HashSet::new();
    if !pages.iter().all(|c| seen.insert(c.index)) {
        return Err("a page can only be used once".into());
    }

    // Each page takes along what it inherits from the tree it leaves
    for &page in &original {
        for key in [b"Resources".as_slice(), b"MediaBox", b"CropBox", b"Rotate"] {
            let own = doc.get_dictionary(page).is_ok_and(|d| d.has(key));
            if !own && let Some(value) = inherited(&doc, page, key).cloned() {
                doc.get_dictionary_mut(page).map_err(|e| e.to_string())?.set(key, value);
            }
        }
    }
    let root = doc.catalog().and_then(|c| c.get(b"Pages")).and_then(Object::as_reference).map_err(|e| e.to_string())?;
    let kept: Vec<ObjectId> = pages.iter().map(|c| original[c.index]).collect();
    for (choice, &page) in pages.iter().zip(&kept) {
        let dict = doc.get_dictionary_mut(page).map_err(|e| e.to_string())?;
        let turned = dict.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0) + choice.turn;
        let turned = turned.rem_euclid(360) / 90 * 90;
        if turned == 0 {
            dict.remove(b"Rotate");
        } else {
            dict.set("Rotate", turned);
        }
        dict.set("Parent", root);
    }
    let tree = doc.get_dictionary_mut(root).map_err(|e| e.to_string())?;
    tree.set("Kids", kept.iter().map(|&id| Object::Reference(id)).collect::<Vec<_>>());
    tree.set("Count", kept.len() as i64);
    // Pages left out, and the tree's inner nodes, go with whatever only they used
    doc.prune_objects();

    let output = unique_output_path(input, out_dir, "pages", "pdf");
    doc.save(&output).map_err(|e| save_err(e.to_string()))?;
    if pdf_render::open(&output).map(|d| d.pages().len() as usize).ok() != Some(kept.len()) {
        let _ = std::fs::remove_file(&output);
        return Err(format!("\"{name}\" could not be saved with its pages arranged"));
    }
    Ok(output)
}
