// Office > PDF Tools > Searchable: a scanned PDF (or a photo of a document) whose text can
// be searched, selected and copied, looking exactly as before. Each scanned page is read
// by the system's text recognition (src/office/ocr.rs) and every word is written over
// its picture in invisible text (PDF text rendering mode 3), the way scanners' "OCR"
// PDFs work. Nothing already on a page changes: its content is kept byte for byte, with
// the text after it. Pages that already have text, or no picture to read, are left as
// they are.
//
// The text is in a font made here (`glyphless_font`) and never drawn: every character
// is one glyph, its codes are Unicode (UTF-16), and a ToUnicode map
// tells viewers so, which makes the text searchable in any script the recognition reads.
// Each word is stretched (Tz) to the width of its box, so a selection covers the word
// on the scan; a space after it fills the gap to the next word.

use std::fs;
use std::path::Path;

use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};

use super::encode::pdf_page;
use super::fonts::{write_sfnt, Font};
use super::input::{file_name, header, open_oriented};
use super::output::{save_err, unique_output_path};
use super::{Converted, OnPage};
use crate::office::ocr::{self, TextLine};
use crate::pdf::render as pdf_render;
use crate::pdf::writer::write_jpeg_pdf_sized;

/// The name the font goes by in each page's resources
const FONT: &[u8] = b"FlipfileOCR";
/// Every glyph's advance, in thousandths of the font size
const ADVANCE: f32 = 500.0;
/// A page with at least this many characters of text already has its text
const HAS_TEXT: usize = 16;
/// ... and a page is a scan when one picture covers this much of it
const SCAN_AREA: f32 = 0.4;
/// Scans are read at 300 dpi, their long side at most this many pixels
const OCR_SIDE: f32 = 3500.0;

pub(super) fn searchable(input: &Path, out_dir: Option<&Path>, on_page: OnPage) -> Result<Converted, String> {
    let name = file_name(input);
    let is_pdf = pdf_render::is_pdf(&header(input));
    let data = if is_pdf { fs::read(input).map_err(|e| format!("\"{name}\" could not be read: {e}"))? } else { photo_pdf(input)? };

    let mut doc = Document::load_mem(&data).map_err(|_| format!("\"{name}\" could not be read as a PDF"))?;
    if doc.trailer.has(b"Encrypt") {
        return Err(format!("\"{name}\" is protected: unlock it first (PDF Tools › Unlock)"));
    }
    let read = recognise(&data, name, on_page)?;
    if read.iter().all(Option::is_none) {
        return Err(format!("\"{name}\" is already searchable: its text can be selected"));
    }

    let font = add_font(&mut doc);
    let pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    let mut words = 0;
    for (page, lines) in pages.iter().zip(&read) {
        if let Some(lines) = lines {
            words += add_text(&mut doc, *page, font, lines).map_err(|e| format!("\"{name}\": {e}"))?;
        }
    }
    let output = unique_output_path(input, out_dir, "searchable", "pdf");
    doc.save(&output).map_err(|e| save_err(e.to_string()))?;
    // Kept only if it opens with all its pages
    if pdf_render::open(Path::new(&output)).map(|d| d.pages().len() as usize).ok() != Some(pages.len()) {
        let _ = fs::remove_file(&output);
        return Err(format!("\"{name}\" could not be made searchable"));
    }
    let scanned = read.iter().flatten().count();
    let mut converted = Converted::file(input, &output);
    converted.note = Some(match (scanned, words) {
        (_, 0) => "no text found on the scan".into(),
        (1, n) => format!("{n} words recognised"),
        (pages, n) => format!("{n} words recognised on {pages} pages"),
    });
    Ok(converted)
}

/// A photo of a document as a one-page PDF, as wide as A4 in the photo's proportions
fn photo_pdf(input: &Path) -> Result<Vec<u8>, String> {
    let (img, _) = open_oriented(input)?;
    let page = pdf_page(&img, 92)?;
    let mut bytes = vec![];
    let width = 595.3;
    write_jpeg_pdf_sized(std::slice::from_ref(&page), |p| (width, width * p.height as f32 / p.width.max(1) as f32), &mut bytes)
        .map_err(save_err)?;
    Ok(bytes)
}

/// The text of each scanned page, as recognised; None for the other pages
fn recognise(data: &[u8], name: &str, on_page: OnPage) -> Result<Vec<Option<Vec<TextLine>>>, String> {
    let pdfium = pdf_render::pdfium()?;
    let document = pdfium.load_pdf_from_byte_slice(data, None).map_err(|_| format!("\"{name}\" could not be opened as a PDF"))?;
    let total = document.pages().len() as usize;
    let mut read = Vec::with_capacity(total);
    for (index, page) in document.pages().iter().enumerate() {
        on_page(index, total);
        if !scanned(&page) {
            read.push(None);
            continue;
        }
        let (w, h) = (page.width().value, page.height().value);
        let scale = (300.0 / 72.0f32).min(OCR_SIDE / w.max(h).max(1.0));
        let config = pdfium_render::prelude::PdfRenderConfig::new().scale_page_by_factor(scale);
        let scan = page
            .render_with_config(&config)
            .and_then(|bitmap| bitmap.as_image())
            .map_err(|e| format!("\"{name}\": page {} could not be read ({e})", index + 1))?
            .to_rgba8();
        read.push(Some(ocr::recognize(&scan).map_err(|e| format!("\"{name}\": {e}"))?));
    }
    on_page(total, total);
    Ok(read)
}

/// Whether a page is a scan to read: hardly any text, and a picture over much of it
fn scanned(page: &pdfium_render::prelude::PdfPage) -> bool {
    use pdfium_render::prelude::{PdfPageObjectCommon, PdfPageObjectsCommon};
    let Ok(text) = page.text() else { return false };
    let all = text.chars();
    let chars: Vec<_> = all.iter().filter(|c| c.unicode_char().is_some_and(|c| !c.is_whitespace())).collect();
    // Plenty of text, or a text layer already recognised (by flipfile, OCRmyPDF or
    // Tesseract, which all write in a "GlyphLessFont"); a few letters of a watermark
    // don't count
    if chars.len() >= HAS_TEXT || chars.iter().any(|c| c.font_name().contains("GlyphLess")) {
        return false;
    }
    let area = page.width().value * page.height().value;
    let mut largest = 0f32;
    for object in page.objects().iter() {
        super::pdf_tools::each_image(&object, &mut |image| {
            if let Ok(bounds) = image.bounds() {
                largest = largest.max(bounds.width().value * bounds.height().value);
            }
        });
    }
    largest >= area * SCAN_AREA
}

/// A TrueType font of two glyphs (an empty .notdef and the box every character uses),
/// each ADVANCE wide on a 1000-unit em, from the baseline up to 1000
fn glyphless_font() -> Vec<u8> {
    let be16 = |v: u16| v.to_be_bytes();
    let be32 = |v: u32| v.to_be_bytes();
    let mut head = vec![];
    head.extend(be32(0x0001_0000)); // version
    head.extend(be32(0x0001_0000)); // font revision
    head.extend(be32(0)); // checksum adjustment (written by write_sfnt)
    head.extend(be32(0x5F0F_3CF5)); // magic
    head.extend(be16(0x000B)); // flags: baseline at 0, integer scaling
    head.extend(be16(1000)); // units per em
    head.extend([0u8; 16]); // created, modified
    for v in [0u16, 0, ADVANCE as u16, 1000] {
        head.extend(be16(v)); // bounding box
    }
    head.extend(be16(0)); // mac style
    head.extend(be16(3)); // lowest readable size
    head.extend(be16(2)); // direction hint
    head.extend(be16(0)); // short loca offsets
    head.extend(be16(0)); // glyph data format

    let mut hhea = vec![];
    hhea.extend(be32(0x0001_0000));
    for v in [1000u16, 0, 0, ADVANCE as u16, 0, 0, ADVANCE as u16, 1, 0, 0, 0, 0, 0, 0, 0, 2] {
        // ascender, descender, line gap, advance max, min lsb, min rsb, x max extent,
        // caret rise, caret run, caret offset, 4 reserved, metric format, 2 metrics
        hhea.extend(be16(v));
    }

    let mut maxp = vec![];
    maxp.extend(be32(0x0001_0000));
    maxp.extend(be16(2)); // glyphs
    // 4 points and 1 contour at most, 2 zones, the rest none
    for v in [4u16, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0] {
        maxp.extend(be16(v));
    }

    let hmtx: Vec<u8> = [ADVANCE as u16, 0, ADVANCE as u16, 0].iter().flat_map(|&v| be16(v)).collect();
    // .notdef empty; glyph 1 a box filling its advance and the em. It is never drawn
    // (the text is invisible), but PDFium measures a glyph by its outline and leaves out
    // text it measures as nothing across, which is all of an empty glyph turned sideways.
    let mut glyf = vec![];
    for v in [1i16, 0, 0, ADVANCE as i16, 1000] {
        glyf.extend(v.to_be_bytes()); // one contour, bounding box
    }
    glyf.extend(be16(3)); // the contour ends at point 3
    glyf.extend(be16(0)); // no instructions
    glyf.extend([1u8; 4]); // four points on the curve, coordinates as 16-bit steps
    for v in [0i16, ADVANCE as i16, 0, -(ADVANCE as i16), 0, 0, 1000, 0] {
        glyf.extend(v.to_be_bytes()); // x steps, then y steps: (0,0) (500,0) (500,1000) (0,1000)
    }
    glyf.extend([0u8; 2]); // to an even length
    // Short offsets (halved): .notdef 0..0, the box 0..36
    let loca: Vec<u8> = [0u16, 0, (glyf.len() / 2) as u16].iter().flat_map(|&v| be16(v)).collect();

    // A format 4 map with only the closing segment: no character maps to a glyph by
    // itself (the PDF maps its codes to glyph 1)
    let mut cmap = vec![];
    for v in [0u16, 1, 3, 1] {
        cmap.extend(be16(v)); // version, 1 table, Windows Unicode BMP
    }
    cmap.extend(be32(12));
    for v in [4u16, 24, 0, 2, 2, 0, 0, 0xFFFF, 0, 0xFFFF, 1, 0] {
        // format, length, language, segments x 2, search range, entry selector, range
        // shift, end, pad, start, delta, range offset
        cmap.extend(be16(v));
    }

    let mut post = vec![];
    post.extend(be32(0x0003_0000));
    post.extend([0u8; 28]);

    // Metrics as Apple's and Windows' font engines read them (CoreGraphics refuses a font
    // without them)
    let mut os2 = vec![];
    for v in [4u16, ADVANCE as u16, 400, 5, 0, 650, 600, 0, 75, 650, 600, 0, 350, 50, 300, 0] {
        // version, average width, weight, width class, embedding, sub- and superscript
        // sizes and offsets, strikeout size and position, family class
        os2.extend(be16(v));
    }
    os2.extend([0u8; 10]); // panose
    os2.extend([0u8; 16]); // Unicode ranges
    os2.extend(*b"NONE");
    for v in [0x0040u16, 0x0020, 0xFFFF, 1000, 0, 0, 1000, 0] {
        // regular, first and last character, typographic ascender, descender and line
        // gap, Windows ascent and descent
        os2.extend(be16(v));
    }
    os2.extend(be32(1)); // Latin 1 code page
    os2.extend(be32(0));
    for v in [500u16, 1000, 0, 0x0020, 1] {
        // x height, cap height, default and break character, context
        os2.extend(be16(v));
    }

    let names: [(u16, &str); 6] =
        [(1, "GlyphLessFont"), (2, "Regular"), (3, "GlyphLessFont"), (4, "GlyphLessFont"), (5, "Version 1.0"), (6, "GlyphLessFont")];
    let mut records = vec![];
    let mut strings = vec![];
    // Mac Roman, then Windows Unicode: sorted by platform as the table requires
    for (platform, encoding, language) in [(1u16, 0u16, 0u16), (3, 1, 0x0409)] {
        for (id, text) in names {
            let bytes: Vec<u8> = if platform == 1 { text.as_bytes().to_vec() } else { text.encode_utf16().flat_map(u16::to_be_bytes).collect() };
            for v in [platform, encoding, language, id, bytes.len() as u16, strings.len() as u16] {
                records.extend(be16(v));
            }
            strings.extend(bytes);
        }
    }
    let count = (records.len() / 12) as u16;
    let mut name = vec![];
    for v in [0u16, count, 6 + 12 * count] {
        name.extend(be16(v));
    }
    name.extend(records);
    name.extend(strings);

    let tag = |t: &[u8; 4]| u32::from_be_bytes(*t);
    // Sorted by tag, as the table directory must be (capitals first)
    let tables = vec![
        (tag(b"OS/2"), os2),
        (tag(b"cmap"), cmap),
        (tag(b"glyf"), glyf),
        (tag(b"head"), head),
        (tag(b"hhea"), hhea),
        (tag(b"hmtx"), hmtx),
        (tag(b"loca"), loca),
        (tag(b"maxp"), maxp),
        (tag(b"name"), name),
        (tag(b"post"), post),
    ];
    write_sfnt(&Font { flavor: 0x0001_0000, tables })
}

/// The font every page's text is written in: a Type 0 font over the glyphless TrueType,
/// codes UTF-16 (Identity-H), every code glyph 1, Unicode for every code
fn add_font(doc: &mut Document) -> ObjectId {
    let program = glyphless_font();
    let mut file = Stream::new(dictionary! { "Length1" => program.len() as i64 }, program);
    let _ = file.compress();
    let file = doc.add_object(file);
    let descriptor = doc.add_object(dictionary! {
        "Type" => "FontDescriptor",
        "FontName" => "GlyphLessFont",
        "Flags" => 5,
        "FontBBox" => vec![0.into(), 0.into(), (ADVANCE as i64).into(), 1000.into()],
        "ItalicAngle" => 0,
        "Ascent" => 1000,
        // As Tesseract writes it: CoreGraphics takes a descent of 0 for none at all and
        // then leaves the page's text out
        "Descent" => -1,
        "CapHeight" => 1000,
        "StemV" => 80,
        "FontFile2" => file,
    });
    // Two bytes per code, all glyph 1
    let gids: Vec<u8> = (0..65536).flat_map(|_| [0u8, 1]).collect();
    let mut gids = Stream::new(dictionary! {}, gids);
    let _ = gids.compress();
    let gids = doc.add_object(gids);
    let cid_font = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "CIDFontType2",
        "BaseFont" => "GlyphLessFont",
        "CIDSystemInfo" => dictionary! {
            "Registry" => Object::string_literal("Adobe"),
            "Ordering" => Object::string_literal("Identity"),
            "Supplement" => 0,
        },
        "FontDescriptor" => descriptor,
        "DW" => ADVANCE as i64,
        "CIDToGIDMap" => gids,
    });
    let to_unicode = b"/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n\
1 beginbfrange\n<0000> <FFFF> <0000>\nendbfrange\n\
endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n"
        .to_vec();
    let mut to_unicode = Stream::new(dictionary! {}, to_unicode);
    let _ = to_unicode.compress();
    let to_unicode = doc.add_object(to_unicode);
    doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type0",
        "BaseFont" => "GlyphLessFont",
        "Encoding" => "Identity-H",
        "DescendantFonts" => vec![cid_font.into()],
        "ToUnicode" => to_unicode,
    })
}

fn number(doc: &Document, object: &Object) -> Option<f32> {
    match doc.dereference(object).ok()?.1 {
        Object::Integer(i) => Some(*i as f32),
        Object::Real(r) => Some(*r),
        _ => None,
    }
}

/// A page's own value for `key`, or the one it inherits from the page tree
pub(crate) fn inherited<'a>(doc: &'a Document, page: ObjectId, key: &[u8]) -> Option<&'a Object> {
    let mut id = page;
    for _ in 0..64 {
        let dict = doc.get_dictionary(id).ok()?;
        if let Ok(value) = dict.get(key) {
            return Some(value);
        }
        id = dict.get(b"Parent").and_then(Object::as_reference).ok()?;
    }
    None
}

fn rectangle(doc: &Document, object: &Object) -> Option<[f32; 4]> {
    let array = doc.dereference(object).ok()?.1.as_array().ok()?;
    let v: Vec<f32> = array.iter().filter_map(|o| number(doc, o)).collect();
    (v.len() == 4).then(|| [v[0].min(v[2]), v[1].min(v[3]), v[0].max(v[2]), v[1].max(v[3])])
}

/// Where the page shows: its crop box in user space and its rotation (0, 90, 180, 270)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct View {
    pub(crate) bbox: [f32; 4],
    pub(super) rotate: i64,
}

impl View {
    pub(crate) fn of(doc: &Document, page: ObjectId) -> View {
        let media = inherited(doc, page, b"MediaBox").and_then(|o| rectangle(doc, o)).unwrap_or([0.0, 0.0, 612.0, 792.0]);
        let crop = inherited(doc, page, b"CropBox").and_then(|o| rectangle(doc, o)).unwrap_or(media);
        // The visible part: the crop box within the media box
        let bbox = [crop[0].max(media[0]), crop[1].max(media[1]), crop[2].min(media[2]), crop[3].min(media[3])];
        let rotate = inherited(doc, page, b"Rotate").and_then(|o| number(doc, o)).map_or(0, |r| (r as i64).rem_euclid(360) / 90 * 90);
        View { bbox, rotate }
    }

    /// The page's width and height as shown
    pub(super) fn shown(&self) -> (f32, f32) {
        let (w, h) = (self.bbox[2] - self.bbox[0], self.bbox[3] - self.bbox[1]);
        if self.rotate % 180 == 0 { (w, h) } else { (h, w) }
    }

    /// A point of the page as shown (fractions, top-left origin) in user space
    pub(super) fn point(&self, u: f32, v: f32) -> (f32, f32) {
        let [x0, y0, x1, y1] = self.bbox;
        let (w, h) = (x1 - x0, y1 - y0);
        match self.rotate {
            90 => (x0 + v * w, y0 + u * h),
            180 => (x1 - u * w, y0 + v * h),
            270 => (x1 - v * w, y1 - u * h),
            _ => (x0 + u * w, y1 - v * h),
        }
    }
}

/// The words of a line with their boxes: as recognised, or the line's text spread over
/// its box by length when the engine gave no words
fn words_of(line: &TextLine) -> Vec<(String, [f32; 4])> {
    if !line.words.is_empty() {
        return line.words.iter().filter(|(w, _)| !w.trim().is_empty()).cloned().collect();
    }
    let total = line.text.chars().count().max(1) as f32;
    let [l, t, r, b] = line.rect;
    let mut at = 0usize;
    let mut words = vec![];
    for piece in line.text.split(' ') {
        let n = piece.chars().count();
        if n > 0 {
            let (from, to) = (at as f32 / total, (at + n) as f32 / total);
            words.push((piece.to_string(), [l + (r - l) * from, t, l + (r - l) * to, b]));
        }
        at += n + 1;
    }
    words
}

fn utf16_hex(text: &str) -> String {
    text.encode_utf16().map(|u| format!("{u:04X}")).collect()
}

/// The content that writes `lines` invisibly over a page shown as `view`; the number of
/// words written
fn text_content(view: View, lines: &[TextLine]) -> (Vec<u8>, usize) {
    let mut ops = String::from("BT\n3 Tr\n");
    let mut count = 0;
    for line in lines {
        let words = words_of(line);
        for (i, (word, [l, t, r, b])) in words.iter().enumerate() {
            // A space after every word but the last of its line, filling the gap to the
            // next, so text taken out of the PDF keeps its words apart
            let (word, r) = match words.get(i + 1) {
                Some((_, next)) if next[0] > *l => (format!("{word} "), next[0].max(*r)),
                _ => (word.clone(), *r),
            };
            // One baseline for the whole line: words' own boxes differ with their letters
            // (descenders, capitals), which splits a line in two for some viewers
            let (l, t, b) = (*l, t.min(line.rect[1]), b.max(line.rect[3]));
            let n = word.chars().count();
            let origin = view.point(l, b);
            let along = view.point(r, b);
            let up = view.point(l, t);
            let (dx, dy) = (along.0 - origin.0, along.1 - origin.1);
            let (ux, uy) = (up.0 - origin.0, up.1 - origin.1);
            let (width, height) = ((dx * dx + dy * dy).sqrt(), (ux * ux + uy * uy).sqrt());
            if n == 0 || width < 0.5 || height < 0.5 {
                continue;
            }
            // Font size = the box's height; stretched to its width
            let stretch = 100.0 * width / (n as f32 * ADVANCE / 1000.0 * height);
            ops.push_str(&format!(
                "/{} {:.2} Tf {:.2} Tz {:.5} {:.5} {:.5} {:.5} {:.2} {:.2} Tm <{}> Tj\n",
                String::from_utf8_lossy(FONT),
                height,
                stretch,
                dx / width,
                dy / width,
                ux / height,
                uy / height,
                origin.0,
                origin.1,
                utf16_hex(&word)
            ));
            count += 1;
        }
    }
    ops.push_str("ET\n");
    (ops.into_bytes(), count)
}

/// Writes `lines` invisibly on `page`, after its own content (which is kept as it is,
/// wrapped in q/Q so whatever it leaves in effect doesn't move the text)
fn add_text(doc: &mut Document, page: ObjectId, font: ObjectId, lines: &[TextLine]) -> Result<usize, String> {
    let view = View::of(doc, page);
    let (text, words) = text_content(view, lines);
    if words == 0 {
        return Ok(0);
    }

    append(doc, page, &[(FONT, font)], &[], &text)?;
    Ok(words)
}

/// Draws `content` on `page` with `fonts` and graphics `states` (see `draw_over`)
pub(super) fn append(doc: &mut Document, page: ObjectId, fonts: Named, states: Named, content: &[u8]) -> Result<(), String> {
    draw_over(doc, page, &[(b"Font", fonts), (b"ExtGState", states)], content)
}

/// Objects by the names a page's content calls them
type Named<'a> = &'a [(&'a [u8], ObjectId)];

/// Draws `content` on `page` after what it already shows (kept as it is, wrapped in q/Q
/// so whatever it leaves in effect doesn't move what is added), with what it `uses` added
/// to its resources: each kind ("Font", "XObject"), and its objects under their names
pub(crate) fn draw_over(doc: &mut Document, page: ObjectId, uses: &[(&[u8], Named)], content: &[u8]) -> Result<(), String> {
    // The page's resources, as its own dictionary, with what is added
    let resources = inherited(doc, page, b"Resources").cloned();
    let mut resources: Dictionary = match resources {
        Some(Object::Reference(id)) => doc.get_dictionary(id).cloned().unwrap_or_default(),
        Some(Object::Dictionary(d)) => d,
        _ => Dictionary::new(),
    };
    for &(kind, added) in uses {
        if added.is_empty() {
            continue;
        }
        let mut dict = match resources.get(kind).ok().cloned() {
            Some(Object::Reference(id)) => doc.get_dictionary(id).cloned().unwrap_or_default(),
            Some(Object::Dictionary(d)) => d,
            _ => Dictionary::new(),
        };
        for &(name, id) in added {
            dict.set(name, id);
        }
        resources.set(kind, dict);
    }

    let mut before = Stream::new(dictionary! {}, b"q\n".to_vec());
    before.allows_compression = false;
    let before = doc.add_object(before);
    let mut after = Stream::new(dictionary! {}, [b"Q\n".as_slice(), content].concat());
    let _ = after.compress();
    let after = doc.add_object(after);

    let existing = match doc.get_dictionary(page).map_err(|e| e.to_string())?.get(b"Contents").ok().cloned() {
        Some(Object::Array(parts)) => parts,
        Some(Object::Reference(id)) => match doc.get_object(id) {
            // An array of streams kept as its own object
            Ok(Object::Array(parts)) => parts.clone(),
            _ => vec![Object::Reference(id)],
        },
        _ => vec![],
    };
    let mut contents = vec![Object::Reference(before)];
    contents.extend(existing);
    contents.push(Object::Reference(after));

    let dict = doc.get_dictionary_mut(page).map_err(|e| e.to_string())?;
    dict.set("Contents", contents);
    dict.set("Resources", resources);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_font_is_a_valid_truetype() {
        let font = glyphless_font();
        let parsed = super::super::fonts::parse_sfnt(&font).unwrap();
        assert_eq!(parsed.tables.len(), 10);
        assert_eq!(font.len() % 4, 0);
        // The whole-font checksum comes out as TrueType requires
        let sum = font.chunks(4).fold(0u32, |s, c| s.wrapping_add(u32::from_be_bytes([c[0], c[1], c[2], c[3]])));
        assert_eq!(sum, 0xB1B0_AFBA);
    }

    #[test]
    fn points_follow_the_page_rotation() {
        let page = |rotate| View { bbox: [0.0, 0.0, 600.0, 800.0], rotate };
        let close = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01;
        // Top-left as shown
        assert!(close(page(0).point(0.0, 0.0), (0.0, 800.0)));
        assert!(close(page(90).point(0.0, 0.0), (0.0, 0.0)));
        assert!(close(page(180).point(0.0, 0.0), (600.0, 0.0)));
        assert!(close(page(270).point(0.0, 0.0), (600.0, 800.0)));
        // Right as shown runs up the page turned 90
        assert!(close(page(90).point(1.0, 0.0), (0.0, 800.0)));
        let cropped = View { bbox: [50.0, 100.0, 550.0, 700.0], rotate: 0 };
        assert!(close(cropped.point(0.5, 0.5), (300.0, 400.0)));
    }

    #[test]
    fn words_without_boxes_share_the_line() {
        let line = TextLine { text: "ab cdef".into(), rect: [0.0, 0.1, 0.7, 0.2], words: vec![] };
        let words = words_of(&line);
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].0, "ab");
        assert!((words[0].1[2] - 0.2).abs() < 1e-5 && (words[1].1[0] - 0.3).abs() < 1e-5, "{words:?}");
    }

    #[test]
    fn a_word_is_stretched_over_its_box() {
        let view = View { bbox: [0.0, 0.0, 1000.0, 1000.0], rotate: 0 };
        let words = vec![("Halo".into(), [0.1, 0.1, 0.3, 0.12]), ("dunia".into(), [0.35, 0.1, 0.5, 0.12])];
        let line = TextLine { text: "Halo dunia".into(), rect: [0.1, 0.1, 0.5, 0.12], words };
        let (content, words) = text_content(view, &[line]);
        let content = String::from_utf8(content).unwrap();
        assert_eq!(words, 2);
        // 20 pt high, 250 pt to the next word: "Halo " is 5 glyphs of 10 pt stretched 500%
        assert!(content.contains("/FlipfileOCR 20.00 Tf 500.00 Tz 1.00000 0.00000 0.00000 1.00000 100.00 880.00 Tm <00480061006C006F0020> Tj"), "{content}");
        // The last word of the line has no space: 150 pt for 5 glyphs, 300%
        assert!(content.contains("20.00 Tf 300.00 Tz 1.00000 0.00000 0.00000 1.00000 350.00 880.00 Tm <00640075006E00690061> Tj"), "{content}");
        assert!(content.starts_with("BT\n3 Tr\n"));
    }
}
