// Office > PDF Tools > Numbers and Watermark: what is stamped on every page of a PDF.
// - Numbers: each page's number at the bottom centre, small and grey
// - Watermark: words typed for the drop ("CONFIDENTIAL", "DRAFT", a name) across the
//   middle of every page, large, light and see-through
// Both are drawn on top of each page as it is shown: upright and centred on a page that
// is turned (/Rotate) or cropped. The page's own content is kept byte for byte
// (src/convert/searchable.rs `append`). Helvetica, one of the fonts every PDF viewer has,
// so nothing is embedded: letters beyond Latin-1 become "?".

use std::fs;
use std::path::Path;

use lopdf::{dictionary, Document, ObjectId};

use super::input::{file_name, header};
use super::output::{save_err, unique_output_path};
use super::searchable::{append, View};
use super::Converted;
use crate::pdf::render as pdf_render;

/// The longest watermark taken
pub(super) const MOST_WATERMARK: usize = 40;

const NUMBER_FONT: &[u8] = b"FlipfileNumbers";
const MARK_FONT: &[u8] = b"FlipfileMark";
const MARK_STATE: &[u8] = b"FlipfileMarkAlpha";
/// The page numbers' size and distance from the bottom edge, in points
const NUMBER_SIZE: f32 = 10.0;
const NUMBER_MARGIN: f32 = 22.0;
/// How opaque the watermark is
const MARK_OPACITY: f32 = 0.16;

fn open(input: &Path) -> Result<Document, String> {
    let name = file_name(input);
    if !pdf_render::is_pdf(&header(input)) {
        return Err(format!("\"{name}\": PDF Tools work on PDFs"));
    }
    let doc = Document::load(input).map_err(|_| format!("\"{name}\" could not be read as a PDF"))?;
    if doc.trailer.has(b"Encrypt") {
        return Err(format!("\"{name}\" is protected: unlock it first (PDF Tools › Unlock)"));
    }
    Ok(doc)
}

/// Saves `doc` next to `input` as `name_suffix.pdf`, kept only if it opens with all its pages
fn save(input: &Path, out_dir: Option<&Path>, mut doc: Document, suffix: &str) -> Result<Converted, String> {
    let pages = doc.get_pages().len();
    let output = unique_output_path(input, out_dir, suffix, "pdf");
    doc.save(&output).map_err(|e| save_err(e.to_string()))?;
    if pdf_render::open(Path::new(&output)).map(|d| d.pages().len() as usize).ok() != Some(pages) {
        let _ = fs::remove_file(&output);
        return Err(format!("\"{}\" could not be saved with them", file_name(input)));
    }
    Ok(Converted::file(input, &output))
}

fn helvetica(doc: &mut Document, bold: bool) -> ObjectId {
    doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => if bold { "Helvetica-Bold" } else { "Helvetica" },
        "Encoding" => "WinAnsiEncoding",
    })
}

/// Text as a PDF literal string in WinAnsi: Latin-1 letters as they are, others "?"
fn literal(text: &str) -> String {
    let mut out = String::from("(");
    for c in text.chars() {
        let byte = if (c as u32) < 0x100 && !(0x80..0xA0).contains(&(c as u32)) { c as u32 as u8 } else { b'?' };
        match byte {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(byte as char);
            }
            0x20..=0x7E => out.push(byte as char),
            _ => out.push_str(&format!("\\{byte:03o}")),
        }
    }
    out.push(')');
    out
}

/// How wide `text` is in Helvetica (Bold), in ems
fn width_of(text: &str, bold: bool) -> f32 {
    // Capitals of Helvetica-Bold and Helvetica (their own widths), the rest as average
    const BOLD: [u16; 26] = [722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611];
    const REGULAR: [u16; 26] = [667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611];
    text.chars()
        .map(|c| match c {
            'A'..='Z' => f32::from(if bold { BOLD } else { REGULAR }[(c as u8 - b'A') as usize]),
            ' ' => 278.0,
            '0'..='9' => 556.0,
            'i' | 'j' | 'l' => 250.0,
            'm' | 'w' => 860.0,
            _ => 556.0,
        })
        .sum::<f32>()
        / 1000.0
}

/// The text matrix that writes along `angle` (radians, counterclockwise as shown) from
/// the point (u, v) of the page as shown
fn matrix(view: View, u: f32, v: f32, angle: f32) -> [f32; 6] {
    let (w, h) = view.shown();
    let origin = view.point(u, v);
    // A unit step along the text and one up from it, as shown, taken into user space
    let along = view.point(u + angle.cos() / w, v - angle.sin() / h);
    let up = view.point(u - angle.sin() / w, v - angle.cos() / h);
    let (dx, dy) = (along.0 - origin.0, along.1 - origin.1);
    let (ux, uy) = (up.0 - origin.0, up.1 - origin.1);
    [dx, dy, ux, uy, origin.0, origin.1]
}

fn tm([a, b, c, d, e, f]: [f32; 6]) -> String {
    format!("{a:.5} {b:.5} {c:.5} {d:.5} {e:.2} {f:.2} Tm")
}

/// Every page's number at its bottom centre: `report_numbered.pdf`
pub(super) fn numbers(input: &Path, out_dir: Option<&Path>) -> Result<Converted, String> {
    let mut doc = open(input)?;
    let font = helvetica(&mut doc, false);
    let pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    for (i, &page) in pages.iter().enumerate() {
        let view = View::of(&doc, page);
        let (w, h) = view.shown();
        let label = (i + 1).to_string();
        let width = width_of(&label, false) * NUMBER_SIZE;
        let (u, v) = (0.5 - width / 2.0 / w, 1.0 - NUMBER_MARGIN / h);
        let content = format!(
            "BT /{} {NUMBER_SIZE} Tf 0.35 g {} {} Tj ET\n",
            String::from_utf8_lossy(NUMBER_FONT),
            tm(matrix(view, u, v, 0.0)),
            literal(&label)
        );
        append(&mut doc, page, &[(NUMBER_FONT, font)], &[], content.as_bytes()).map_err(|e| format!("\"{}\": {e}", file_name(input)))?;
    }
    let mut converted = save(input, out_dir, doc, "numbered")?;
    converted.note = Some(match pages.len() {
        1 => "1 page numbered".into(),
        n => format!("{n} pages numbered"),
    });
    Ok(converted)
}

/// `text` across the middle of every page, large, light and see-through: `report_watermarked.pdf`
pub(super) fn watermark(input: &Path, text: &str, out_dir: Option<&Path>) -> Result<Converted, String> {
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return Err("type the watermark's words".into());
    }
    let text: String = text.chars().take(MOST_WATERMARK).collect();
    let mut doc = open(input)?;
    let font = helvetica(&mut doc, true);
    let state = doc.add_object(dictionary! { "Type" => "ExtGState", "ca" => MARK_OPACITY, "CA" => MARK_OPACITY });
    let pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    let em = width_of(&text, true).max(0.5);
    for &page in &pages {
        let view = View::of(&doc, page);
        let (w, h) = view.shown();
        // Along the diagonal, as large as fills three quarters of it (at most 1/4 of the
        // page's short side high)
        let angle = h.atan2(w);
        let diagonal = (w * w + h * h).sqrt();
        let size = (0.75 * diagonal / em).min(w.min(h) / 4.0);
        let half = em * size / 2.0;
        // Centred: back half its length along the diagonal, down a third of its height
        let (cos, sin) = (angle.cos(), angle.sin());
        let drop = size * 0.35;
        let u = 0.5 - (half * cos - drop * sin) / w;
        let v = 0.5 + (half * sin + drop * cos) / h;
        let content = format!(
            "/{} gs BT /{} {size:.2} Tf 0.5 g {} {} Tj ET\n",
            String::from_utf8_lossy(MARK_STATE),
            String::from_utf8_lossy(MARK_FONT),
            tm(matrix(view, u, v, angle)),
            literal(&text)
        );
        append(&mut doc, page, &[(MARK_FONT, font)], &[(MARK_STATE, state)], content.as_bytes())
            .map_err(|e| format!("\"{}\": {e}", file_name(input)))?;
    }
    let mut converted = save(input, out_dir, doc, "watermarked")?;
    converted.note = Some(format!("\"{text}\" on {}", if pages.len() == 1 { "1 page".into() } else { format!("{} pages", pages.len()) }));
    Ok(converted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_written_as_winansi() {
        assert_eq!(literal("RAHASIA (1)"), "(RAHASIA \\(1\\))");
        assert_eq!(literal("Café"), "(Caf\\351)");
        assert_eq!(literal("日本"), "(??)");
    }

    #[test]
    fn upright_on_a_turned_page() {
        let close = |a: [f32; 6], b: [f32; 6]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01);
        let page = |rotate| View { bbox: [0.0, 0.0, 600.0, 800.0], rotate };
        // Straight on a plain page: along x, up y, from the point as shown
        assert!(close(matrix(page(0), 0.5, 1.0, 0.0), [1.0, 0.0, 0.0, 1.0, 300.0, 0.0]));
        // A page turned 90: shown 800 wide, its text runs up the page
        assert!(close(matrix(page(90), 0.0, 1.0, 0.0), [0.0, 1.0, -1.0, 0.0, 600.0, 0.0]), "{:?}", matrix(page(90), 0.0, 1.0, 0.0));
        assert!(close(matrix(page(180), 0.0, 0.0, 0.0), [-1.0, 0.0, 0.0, -1.0, 600.0, 0.0]));
    }
}
