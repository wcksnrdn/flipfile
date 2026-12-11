// Office > PDF Tools: what people otherwise upload PDFs to websites for, done here.
//
// - Split:  every page its own PDF, in a folder (`report_pages/report-page-01.pdf`)
// - Rotate: every page turned a quarter clockwise; the document is otherwise untouched
//           (text, links, bookmarks, forms), as only each page's /Rotate changes
// - Images: the pictures inside, as they are stored: photos come out as the very JPEG
//           bytes in the PDF (no quality lost), others as PNG; a logo repeated on every
//           page comes out once
// - Unlock: a PDF that opens without a password but forbids printing, copying or
//           editing, saved without those restrictions (a PDF that needs a password to
//           open stays locked: flipfile never guesses passwords)

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use pdfium_render::prelude::*;

use super::input::{file_name, header};
use super::output::{save_err, unique_output_dir, unique_output_path};
use super::{Converted, OnPage};
use crate::pdf::render as pdf_render;

pub(super) fn is_pdf_tool(format: &str) -> bool {
    matches!(format, "pdf-split" | "pdf-rotate" | "pdf-images" | "pdf-unlock")
}

pub(super) fn run_pdf_tool(input: &Path, format: &str, out_dir: Option<&Path>, on_page: OnPage) -> Result<Converted, String> {
    let name = file_name(input);
    if !pdf_render::is_pdf(&header(input)) {
        return Err(format!("\"{name}\": PDF Tools work on PDFs"));
    }
    match format {
        "pdf-split" => split(input, out_dir, on_page),
        "pdf-rotate" => rotate(input, out_dir),
        "pdf-images" => images(input, out_dir, on_page),
        _ => unlock(input, out_dir),
    }
}

fn stem(input: &Path) -> &str {
    input.file_stem().and_then(|s| s.to_str()).unwrap_or("document")
}

fn split(input: &Path, out_dir: Option<&Path>, on_page: OnPage) -> Result<Converted, String> {
    let name = file_name(input);
    let pdfium = pdf_render::pdfium()?;
    let document = pdf_render::open(input)?;
    let count = document.pages().len() as usize;
    if count < 2 {
        return Err(format!("\"{name}\" has only one page"));
    }
    let dir = unique_output_dir(input, out_dir, "pages");
    fs::create_dir_all(&dir).map_err(save_err)?;
    let digits = count.to_string().len().max(2);
    let result = (|| {
        for i in 0..count {
            let mut page = pdfium.create_new_pdf().map_err(|e| format!("\"{name}\": page {} could not be copied ({e:?})", i + 1))?;
            page.pages_mut()
                .copy_page_from_document(&document, i as PdfPageIndex, 0)
                .map_err(|e| format!("\"{name}\": page {} could not be copied ({e:?})", i + 1))?;
            let path = dir.join(format!("{}-page-{:0digits$}.pdf", stem(input), i + 1));
            page.save_to_file(&path).map_err(|e| save_err(format!("{e:?}")))?;
            on_page(i + 1, count);
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&dir);
        return Err(e);
    }
    Ok(Converted { path: dir.to_string_lossy().into_owned(), pages: count, sizes: None, note: None })
}

fn rotate(input: &Path, out_dir: Option<&Path>) -> Result<Converted, String> {
    let document = pdf_render::open(input)?;
    for page in document.pages().iter() {
        let mut page = page;
        let next = match page.rotation().unwrap_or(PdfPageRenderRotation::None) {
            PdfPageRenderRotation::None => PdfPageRenderRotation::Degrees90,
            PdfPageRenderRotation::Degrees90 => PdfPageRenderRotation::Degrees180,
            PdfPageRenderRotation::Degrees180 => PdfPageRenderRotation::Degrees270,
            PdfPageRenderRotation::Degrees270 => PdfPageRenderRotation::None,
        };
        page.set_rotation(next);
    }
    let output = unique_output_path(input, out_dir, "rotated", "pdf");
    document.save_to_file(&output).map_err(|e| save_err(format!("{e:?}")))?;
    Ok(Converted::file(input, &output))
}

fn images(input: &Path, out_dir: Option<&Path>, on_page: OnPage) -> Result<Converted, String> {
    let name = file_name(input);
    let document = pdf_render::open(input)?;
    let dir = unique_output_dir(input, out_dir, "images");
    fs::create_dir_all(&dir).map_err(save_err)?;
    let mut seen = HashSet::new();
    let mut saved = 0usize;
    let count = document.pages().len() as usize;
    let mut failure = None;
    for (index, page) in document.pages().iter().enumerate() {
        for object in page.objects().iter() {
            each_image(&object, &mut |image| {
                let raw = image.get_raw_image_data().unwrap_or_default();
                // Masks, dots and spacers aren't pictures anyone wants
                let (w, h) = (image.width().unwrap_or(0), image.height().unwrap_or(0));
                if w < 16 || h < 16 || !seen.insert(fingerprint(&raw, w, h)) || failure.is_some() {
                    return;
                }
                let base = dir.join(format!("{}-p{}-{}", stem(input), index + 1, saved + 1));
                let filters: Vec<String> = image.filters().iter().map(|f| f.name().to_string()).collect();
                let written = if filters.len() == 1 && filters[0] == "DCTDecode" && raw.starts_with(&[0xFF, 0xD8]) {
                    fs::write(base.with_extension("jpg"), &raw).map_err(save_err)
                } else {
                    match image.get_raw_image() {
                        Ok(picture) => picture.save(base.with_extension("png")).map_err(save_err),
                        Err(_) => return,
                    }
                };
                match written {
                    Ok(()) => saved += 1,
                    Err(e) => failure = Some(e),
                }
            });
        }
        on_page(index + 1, count);
    }
    if let Some(e) = failure {
        let _ = fs::remove_dir_all(&dir);
        return Err(e);
    }
    if saved == 0 {
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("\"{name}\" has no pictures in it"));
    }
    Ok(Converted { path: dir.to_string_lossy().into_owned(), pages: 0, sizes: None, note: Some(format!("{saved} pictures")) })
}

/// Every image object, also inside form XObjects (how many PDF makers place pictures)
pub(super) fn each_image(object: &PdfPageObject, f: &mut dyn FnMut(&PdfPageImageObject)) {
    if let Some(image) = object.as_image_object() {
        f(image);
    } else if let Some(form) = object.as_x_object_form_object() {
        for child in form.iter() {
            each_image(&child, f);
        }
    }
}

fn fingerprint(data: &[u8], w: Pixels, h: Pixels) -> (u64, usize, Pixels, Pixels) {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut hasher);
    (hasher.finish(), data.len(), w, h)
}

fn unlock(input: &Path, out_dir: Option<&Path>) -> Result<Converted, String> {
    let name = file_name(input);
    // Opens only if no password is needed to read it
    let check = pdf_render::open(input)?;
    let restricted = !matches!(check.permissions().security_handler_revision(), Ok(PdfSecurityHandlerRevision::Unprotected) | Err(_));
    drop(check);
    if !restricted {
        return Err(format!("\"{name}\" has no restrictions to remove"));
    }
    // Decrypted with the empty password and saved without encryption: every object
    // (text, links, bookmarks, forms, attachments) stays as it was
    let mut document = lopdf::Document::load(input).map_err(|e| format!("\"{name}\" could not be unlocked ({e})"))?;
    document.trailer.remove(b"Encrypt");
    document.encryption_state = None;
    let output = unique_output_path(input, out_dir, "unlocked", "pdf");
    document.save(&output).map_err(|e| save_err(e.to_string()))?;
    // Kept only if it opens, with all its pages and no restrictions left
    let ok = pdf_render::open(&output).is_ok_and(|d| {
        matches!(d.permissions().security_handler_revision(), Ok(PdfSecurityHandlerRevision::Unprotected) | Err(_))
    });
    if !ok {
        let _ = fs::remove_file(&output);
        return Err(format!("\"{name}\" could not be unlocked"));
    }
    Ok(Converted::file(input, &output))
}
