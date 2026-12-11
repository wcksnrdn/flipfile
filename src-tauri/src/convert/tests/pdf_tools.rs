use super::*;
use crate::pdf::writer::jpeg_pages_to_pdf;

fn photo_pdf(path: &Path, pages: usize) {
    let all: Vec<_> = (0..pages).map(|i| pdf_page(&sample(300 + i as u32 * 10, 200), 90).unwrap()).collect();
    fs::write(path, jpeg_pages_to_pdf(&all)).unwrap();
}

fn pages_of(path: &Path) -> Vec<(f32, f32)> {
    let doc = crate::pdf::render::open(path).unwrap();
    doc.pages().iter().map(|p| (p.width().value.round(), p.height().value.round())).collect()
}

#[test]
fn splits_every_page() {
    let dir = temp_dir("pdf-split");
    let input = dir.join("report.pdf");
    photo_pdf(&input, 3);
    let out = PathBuf::from(run(input.to_str().unwrap(), "pdf-split", None, &Options::default()).unwrap());
    assert_eq!(out, dir.join("report_pages"));
    let mut files: Vec<_> = fs::read_dir(&out).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    assert_eq!(files, ["report-page-01.pdf", "report-page-02.pdf", "report-page-03.pdf"]);
    // Each holds its own page
    assert_eq!(pages_of(&out.join("report-page-02.pdf")).len(), 1);
    assert_eq!(pages_of(&out.join("report-page-02.pdf"))[0], pages_of(&input)[1]);

    let single = dir.join("one.pdf");
    photo_pdf(&single, 1);
    assert!(run(single.to_str().unwrap(), "pdf-split", None, &Options::default()).unwrap_err().contains("only one page"));
    fs::write(dir.join("notes.txt"), "hi").unwrap();
    assert!(run(dir.join("notes.txt").to_str().unwrap(), "pdf-split", None, &Options::default()).unwrap_err().contains("work on PDFs"));
}

#[test]
fn rotates_every_page() {
    let dir = temp_dir("pdf-rotate");
    let input = dir.join("scan.pdf");
    photo_pdf(&input, 2);
    let out = PathBuf::from(run(input.to_str().unwrap(), "pdf-rotate", None, &Options::default()).unwrap());
    assert_eq!(out, dir.join("scan_rotated.pdf"));
    let doc = crate::pdf::render::open(&out).unwrap();
    for page in doc.pages().iter() {
        assert_eq!(page.rotation().unwrap(), pdfium_render::prelude::PdfPageRenderRotation::Degrees90);
    }
}

#[test]
fn extracts_pictures_as_stored() {
    let dir = temp_dir("pdf-images");
    let input = dir.join("photos.pdf");
    photo_pdf(&input, 2);
    let out = run_full(&input, "pdf-images");
    assert_eq!(out.note.as_deref(), Some("2 pictures"));
    let folder = PathBuf::from(&out.path);
    let mut files: Vec<_> = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    assert_eq!(files.len(), 2);
    // The JPEG inside, byte for byte
    let jpeg = fs::read(&files[0]).unwrap();
    assert!(jpeg.starts_with(&[0xFF, 0xD8]) && files[0].extension().unwrap() == "jpg");
    assert_eq!(image::load_from_memory(&jpeg).unwrap().dimensions(), (300, 200));
}

fn run_full(input: &Path, format: &str) -> Converted {
    convert(input.to_str().unwrap(), format, None, &Options::default(), "converted", &|_, _| {}).unwrap()
}

#[test]
fn unlocks_restricted_pdfs_only() {
    use lopdf::{EncryptionState, EncryptionVersion, Object, Permissions};
    let dir = temp_dir("pdf-unlock");
    let input = dir.join("locked.pdf");
    photo_pdf(&input, 2);
    let mut doc = lopdf::Document::load(&input).unwrap();
    doc.trailer.set("ID", Object::Array(vec![Object::string_literal(b"0123456789abcdef".to_vec()), Object::string_literal(b"0123456789abcdef".to_vec())]));
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &doc,
        owner_password: "owner-secret",
        user_password: "",
        key_length: 128,
        permissions: Permissions::empty(),
    })
    .unwrap();
    doc.encrypt(&state).unwrap();
    doc.save(&input).unwrap();
    // Restricted: it opens, but says so
    assert!(!matches!(
        crate::pdf::render::open(&input).unwrap().permissions().security_handler_revision(),
        Ok(pdfium_render::prelude::PdfSecurityHandlerRevision::Unprotected)
    ));

    let out = PathBuf::from(run(input.to_str().unwrap(), "pdf-unlock", None, &Options::default()).unwrap());
    assert_eq!(out, dir.join("locked_unlocked.pdf"));
    assert!(matches!(
        crate::pdf::render::open(&out).unwrap().permissions().security_handler_revision(),
        Ok(pdfium_render::prelude::PdfSecurityHandlerRevision::Unprotected) | Err(_)
    ));
    assert_eq!(pages_of(&out), pages_of(&input));
    // Nothing to unlock
    assert!(run(out.to_str().unwrap(), "pdf-unlock", None, &Options::default()).unwrap_err().contains("no restrictions"));
}
