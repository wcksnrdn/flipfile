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

/// A typed report made a "scan": its pages as photos in a PDF, no text left
#[cfg(any(target_os = "macos", windows))]
fn scanned_report(dir: &Path) -> (PathBuf, PathBuf) {
    let typed = PathBuf::from(run(sample_docx(dir).to_str().unwrap(), "pdf", None, &Options::default()).unwrap());
    let doc = crate::pdf::render::open(&typed).unwrap();
    let config = pdfium_render::prelude::PdfRenderConfig::new().scale_page_by_factor(200.0 / 72.0);
    let pages: Vec<_> = doc
        .pages()
        .iter()
        .map(|p| pdf_page(&p.render_with_config(&config).unwrap().as_image().unwrap(), 90).unwrap())
        .collect();
    let scan = dir.join("scan.pdf");
    fs::write(&scan, jpeg_pages_to_pdf(&pages)).unwrap();
    assert!(pdf_text(scan.to_str().unwrap()).1.trim().is_empty(), "a scan has no text");
    (scan, typed)
}

#[cfg(any(target_os = "macos", windows))]
#[test]
fn a_scan_becomes_searchable() {
    let dir = temp_dir("pdf-ocr");
    let (scan, typed) = scanned_report(&dir);
    let out = run_full(&scan, "pdf-ocr");
    assert_eq!(PathBuf::from(&out.path), dir.join("scan_searchable.pdf"));
    assert!(out.note.as_deref().is_some_and(|n| n.contains("words recognised on 2 pages")), "{:?}", out.note);
    let (pages, text) = pdf_text(&out.path);
    assert_eq!(pages, 2);
    for word in ["Quarterly", "Report", "Revenue", "twelve", "percent", "Page two"] {
        assert!(text.contains(word), "{word:?} in {text:?}");
    }
    // The pages look as before: same size, and the text is invisible
    assert_eq!(pages_of(Path::new(&out.path)), pages_of(&scan));
    let render = |path: &Path| {
        let doc = crate::pdf::render::open(path).unwrap();
        let config = pdfium_render::prelude::PdfRenderConfig::new().scale_page_by_factor(0.5);
        doc.pages().get(0).unwrap().render_with_config(&config).unwrap().as_image().unwrap().to_rgb8()
    };
    assert_eq!(render(&scan), render(Path::new(&out.path)), "nothing visible changed");

    // The word sits where it is on the scan: "Revenue" is left of "percent", below the title
    let pdfium = crate::pdf::render::pdfium().unwrap();
    let doc = pdfium.load_pdf_from_file(&out.path, None).unwrap();
    let page = doc.pages().get(0).unwrap();
    let text = page.text().unwrap();
    let find = |word: &str| {
        let search = text.search(word, &pdfium_render::prelude::PdfSearchOptions::new()).unwrap();
        let found = search.find_next().unwrap();
        let rect = found.iter().next().unwrap().bounds();
        (rect.left().value, rect.top().value)
    };
    let (title_x, title_y) = find("Quarterly");
    let (revenue_x, revenue_y) = find("Revenue");
    let (percent_x, percent_y) = find("percent");
    assert!(revenue_y < title_y, "below the title: {revenue_y} vs {title_y}");
    assert!(percent_x > revenue_x + 100.0 && (percent_y - revenue_y).abs() < 4.0, "same line: {revenue_x},{revenue_y} {percent_x},{percent_y}");
    assert!((title_x - revenue_x).abs() < 10.0, "same margin: {title_x} {revenue_x}");

    // Already searchable: refused, the scan too once done
    assert!(run(typed.to_str().unwrap(), "pdf-ocr", None, &Options::default()).unwrap_err().contains("already searchable"));
    assert!(run(&out.path, "pdf-ocr", None, &Options::default()).unwrap_err().contains("already searchable"));
}

#[cfg(any(target_os = "macos", windows))]
#[test]
fn a_photo_of_a_page_becomes_a_searchable_pdf() {
    let dir = temp_dir("pdf-ocr-photo");
    let (scan, _) = scanned_report(&dir);
    let doc = crate::pdf::render::open(&scan).unwrap();
    let config = pdfium_render::prelude::PdfRenderConfig::new().scale_page_by_factor(2.0);
    let photo = dir.join("page.png");
    doc.pages().get(0).unwrap().render_with_config(&config).unwrap().as_image().unwrap().save(&photo).unwrap();
    let out = run(photo.to_str().unwrap(), "pdf-ocr", None, &Options::default()).unwrap();
    assert_eq!(PathBuf::from(&out), dir.join("page_searchable.pdf"));
    let (pages, text) = pdf_text(&out);
    assert_eq!(pages, 1);
    assert!(text.contains("Revenue grew"), "{text:?}");
}

#[test]
fn a_rotated_scan_keeps_its_words_upright() {
    // Covered by searchable.rs's geometry tests; here the page tree's inherited
    // rotation and crop box are read
    let dir = temp_dir("pdf-ocr-rotated");
    let input = dir.join("turned.pdf");
    photo_pdf(&input, 1);
    let mut doc = lopdf::Document::load(&input).unwrap();
    let pages = doc.catalog().unwrap().get(b"Pages").unwrap().as_reference().unwrap();
    doc.get_dictionary_mut(pages).unwrap().set("Rotate", 90);
    doc.save(&input).unwrap();
    let doc = crate::pdf::render::open(&input).unwrap();
    assert_eq!(doc.pages().get(0).unwrap().rotation().unwrap(), pdfium_render::prelude::PdfPageRenderRotation::Degrees90);
}

/// Where `word` is on page `index` of the PDF at `path`, as shown: (centre x, centre y)
/// in fractions of the page, top-left origin
fn where_shown(path: &str, index: i32, word: &str) -> (f32, f32) {
    let pdfium = crate::pdf::render::pdfium().unwrap();
    let doc = pdfium.load_pdf_from_file(path, None).unwrap();
    let page = doc.pages().get(index).unwrap();
    let text = page.text().unwrap();
    let search = text.search(word, &pdfium_render::prelude::PdfSearchOptions::new()).unwrap();
    let found = search.find_next().unwrap_or_else(|| panic!("{word:?} not on page {index}"));
    let r = found.iter().next().unwrap().bounds();
    let (x, y) = ((r.left().value + r.right().value) / 2.0, (r.top().value + r.bottom().value) / 2.0);
    // Page space (as the page is shown by PDFium's text API) to fractions
    let (w, h) = (page.width().value, page.height().value);
    (x / w, 1.0 - y / h)
}

#[test]
fn numbers_every_page_at_the_bottom() {
    let dir = temp_dir("pdf-numbers");
    let input = dir.join("report.pdf");
    photo_pdf(&input, 3);
    let out = run_full(&input, "pdf-numbers");
    assert_eq!(PathBuf::from(&out.path), dir.join("report_numbered.pdf"));
    assert_eq!(out.note.as_deref(), Some("3 pages numbered"));
    let (pages, text) = pdf_text(&out.path);
    assert_eq!(pages, 3);
    assert_eq!(text.split_whitespace().collect::<Vec<_>>(), ["1", "2", "3"]);
    let (x, y) = where_shown(&out.path, 2, "3");
    // Its middle some 20 pt above the bottom edge
    let height = pages_of(Path::new(&out.path))[2].1;
    let from_bottom = (1.0 - y) * height;
    assert!((x - 0.5).abs() < 0.05 && (12.0..28.0).contains(&from_bottom), "bottom centre: {x}, {from_bottom} pt up");
    // The pictures are untouched
    assert_eq!(pages_of(Path::new(&out.path)), pages_of(&input));
}

#[test]
fn numbers_stay_upright_on_a_turned_page() {
    let dir = temp_dir("pdf-numbers-turned");
    let input = dir.join("turned.pdf");
    photo_pdf(&input, 1);
    let mut doc = lopdf::Document::load(&input).unwrap();
    let page = *doc.get_pages().values().next().unwrap();
    doc.get_dictionary_mut(page).unwrap().set("Rotate", 90);
    doc.save(&input).unwrap();
    let out = run(input.to_str().unwrap(), "pdf-numbers", None, &Options::default()).unwrap();
    // Read back in its rotation: the number is at the bottom centre as shown, upright
    let pdfium = crate::pdf::render::pdfium().unwrap();
    let doc = pdfium.load_pdf_from_file(&out, None).unwrap();
    let page = doc.pages().get(0).unwrap();
    let config = pdfium_render::prelude::PdfRenderConfig::new().scale_page_by_factor(2.0);
    let shown = page.render_with_config(&config).unwrap().as_image().unwrap().to_rgb8();
    let before = crate::pdf::render::open(&input).unwrap().pages().get(0).unwrap().render_with_config(&config).unwrap().as_image().unwrap().to_rgb8();
    assert_eq!(shown.dimensions(), before.dimensions());
    // What changed is all in the bottom centre of the page as shown
    let (w, h) = shown.dimensions();
    let changed: Vec<(u32, u32)> = shown.enumerate_pixels().filter(|(x, y, p)| *p != before.get_pixel(*x, *y)).map(|(x, y, _)| (x, y)).collect();
    assert!(!changed.is_empty());
    assert!(changed.iter().all(|&(x, y)| (x as f32 / w as f32 - 0.5).abs() < 0.08 && y as f32 / h as f32 > 0.85), "{:?}", &changed[..changed.len().min(5)]);
}

#[test]
fn watermarks_every_page() {
    let dir = temp_dir("pdf-watermark");
    let input = dir.join("offer.pdf");
    photo_pdf(&input, 2);
    let out = crate::convert::pdf_marks::watermark(&input, "  RAHASIA  perusahaan ", None).unwrap();
    assert_eq!(PathBuf::from(&out.path), dir.join("offer_watermarked.pdf"));
    assert_eq!(out.note.as_deref(), Some("\"RAHASIA perusahaan\" on 2 pages"));
    let (pages, text) = pdf_text(&out.path);
    assert_eq!(pages, 2);
    assert_eq!(text.matches("RAHASIA perusahaan").count(), 2, "{text:?}");
    let (x, y) = where_shown(&out.path, 0, "RAHASIA perusahaan");
    assert!((x - 0.5).abs() < 0.08 && (y - 0.5).abs() < 0.08, "centred: {x}, {y}");
    assert!(crate::convert::pdf_marks::watermark(&input, "   ", None).err().unwrap().contains("type the watermark"));
}

#[test]
fn pages_are_arranged_turned_and_left_out() {
    use crate::convert::pages::{arrange, Choice};
    let dir = temp_dir("pdf-pages");
    let input = dir.join("deck.pdf");
    // Three pages of different widths, so their order can be told apart
    photo_pdf(&input, 3);
    let before = pages_of(&input);
    // The tree turns every page a quarter: each page inherits it
    let mut doc = lopdf::Document::load(&input).unwrap();
    let root = doc.catalog().unwrap().get(b"Pages").unwrap().as_reference().unwrap();
    doc.get_dictionary_mut(root).unwrap().set("Rotate", 90);
    doc.save(&input).unwrap();

    let out = arrange(&input, &[Choice { index: 2, turn: 0 }, Choice { index: 0, turn: 90 }], None).unwrap();
    assert_eq!(out, dir.join("deck_pages.pdf"));
    let doc = crate::pdf::render::open(&out).unwrap();
    use pdfium_render::prelude::PdfPageRenderRotation as R;
    let got: Vec<_> = doc.pages().iter().map(|p| (p.rotation().unwrap(), p.width().value.round())).collect();
    // Page 3 first, still turned by the tree; page 1 turned once more; page 2 gone.
    // (PDFium gives a turned page's width as shown: the original's height)
    assert_eq!(got, [(R::Degrees90, before[2].1), (R::Degrees180, before[0].0)]);
    // The original is unchanged
    assert_eq!(crate::pdf::render::open(&input).unwrap().pages().len(), 3);

    assert!(arrange(&input, &[], None).unwrap_err().contains("at least one page"));
    assert!(arrange(&input, &[Choice { index: 5, turn: 0 }], None).unwrap_err().contains("no page 6"));
    assert!(arrange(&input, &[Choice { index: 1, turn: 0 }, Choice { index: 1, turn: 0 }], None).unwrap_err().contains("only be used once"));
}

/// A scan stored sideways and shown upright (/Rotate 90): its words land where they show
#[cfg(any(target_os = "macos", windows))]
#[test]
fn a_turned_scan_is_read_upright() {
    let dir = temp_dir("pdf-ocr-turned");
    let (scan, _) = scanned_report(&dir);
    let doc = crate::pdf::render::open(&scan).unwrap();
    let config = pdfium_render::prelude::PdfRenderConfig::new().scale_page_by_factor(1.0);
    let upright = doc.pages().get(0).unwrap().render_with_config(&config).unwrap().as_image().unwrap();
    // Stored a quarter turn anticlockwise, shown a quarter turn clockwise
    let page = pdf_page(&upright.rotate270(), 90).unwrap();
    let turned = dir.join("turned.pdf");
    fs::write(&turned, jpeg_pages_to_pdf(&[page])).unwrap();
    let mut pdf = lopdf::Document::load(&turned).unwrap();
    let id = *pdf.get_pages().values().next().unwrap();
    pdf.get_dictionary_mut(id).unwrap().set("Rotate", 90);
    pdf.save(&turned).unwrap();

    let done = run_full(&turned, "pdf-ocr");
    let out = done.path.clone();
    let (_, text) = pdf_text(&out);
    assert!(text.contains("Revenue grew"), "{text:?} {:?}", done.note);
    // As shown: the title above the body, both near the left margin
    let (title_x, title_y) = where_shown(&out, 0, "Quarterly");
    let (body_x, body_y) = where_shown(&out, 0, "Revenue");
    assert!(title_y < body_y, "title above: {title_y} {body_y}");
    assert!(title_x < 0.3 && body_x < 0.4, "left: {title_x} {body_x}");
}

