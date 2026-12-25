// A PDF in another language, looking as it did: its paragraphs are read (read.rs,
// layout.rs), translated (translator.rs) and written where they stood. Only the text that
// is translated is taken off a page; everything else on it stays as it is, and formulas
// are drawn again from a copy of the page that holds nothing but them.

use std::collections::{HashMap, HashSet};

use lopdf::{dictionary, Document, Object, ObjectId, Stream};

use super::languages::{detect, script, unspaced, Language};
use super::content::{count, without};
use super::layout::{even_out, join, paragraphs, share, width_of, Align, Paragraph, Part, Style};
use super::read::{median, read, Area, Back, Page};
use super::translator::{Model, Translator};
use crate::convert::searchable::{draw_over, inherited, View};
use crate::office::typeset;
use crate::pdf::render::pdfium;

pub struct Translated {
    pub pdf: Vec<u8>,
    /// Paragraphs whose translation could not be trusted: they stay in their language
    pub kept: usize,
}

/// A page as read, and what is drawn on it anew
struct Sheet {
    page: Page,
    /// Rules that underline words, with the characters above them
    underlines: Vec<(usize, Vec<usize>)>,
    text: Vec<Text>,
    lines: Vec<Line>,
    /// Boxes behind words (see read.rs `Back`)
    fills: Vec<(Area, [u8; 3])>,
    copies: Vec<Copy>,
    /// Where each link's words went
    links: HashMap<usize, Area>,
}

struct Text {
    x: f32,
    y: f32,
    size: f32,
    style: Style,
    text: String,
    /// Between its words
    space: f32,
}

struct Line {
    x0: f32,
    x1: f32,
    y: f32,
    thick: f32,
    color: [u8; 3],
}

/// Part of an original page, drawn again somewhere, in some size
struct Copy {
    page: usize,
    area: Area,
    base: f32,
    x: f32,
    y: f32,
    scale: f32,
}

pub fn translate(data: &[u8], model: &dyn Model, target: &'static Language, progress: &(dyn Fn(usize, usize) + Sync)) -> Result<Translated, String> {
    let original = Document::load_mem(data).map_err(|_| "could not be read as a PDF".to_string())?;
    let link_areas: Vec<Vec<(usize, Area)>> = original.get_pages().values().map(|&page| links_of(&original, page)).collect();
    let contents: Vec<Vec<u8>> = original.get_pages().values().map(|&page| original.get_page_content(page)).collect();
    let engine = pdfium()?;
    let document = engine.load_pdf_from_byte_slice(data, None).map_err(|_| "could not be opened as a PDF".to_string())?;

    let (mut sheets, mut all) = (vec![], vec![]);
    for (number, page) in document.pages().iter().enumerate() {
        let areas: Vec<Area> = link_areas.get(number).into_iter().flatten().map(|(_, a)| *a).collect();
        let mut page = read(&page, &areas)?;
        // What PDFium saw must be what the page's instructions draw, or nothing can be cut
        let (texts, paths) = contents.get(number).map_or((0, 0), |c| count(c));
        if texts != page.shown.len() {
            page.chars.clear();
            page.order.clear();
        }
        if paths != page.paths {
            page.chars.iter_mut().for_each(|c| c.back = None);
        }
        let underlines = if paths == page.paths { page.underlines() } else { vec![] };
        let segments = page.segments();
        all.extend(paragraphs(&page, number, segments, &underlines.iter().map(|u| u.0).collect()));
        sheets.push(Sheet { page, underlines, text: vec![], lines: vec![], fills: vec![], copies: vec![], links: HashMap::new() });
    }
    let sample: String = all.iter().filter(|p| !p.skip).flat_map(|p| [p.plain.as_str(), "\n"]).collect();
    if sample.trim().is_empty() {
        let any = sheets.iter().any(|s| !s.page.shown.is_empty());
        return Err(if any { "there is no text to translate" } else { "there is no text in it: for a scan, make it Searchable first" }.into());
    }
    if sample.chars().filter(|c| matches!(*c as u32, 0x590..=0x8FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC)).count() * 3 > sample.chars().count() {
        return Err("text written from right to left can't be translated yet".into());
    }
    // Letters the document's own fonts don't have
    if let Some((letter, families)) = script(target.code) {
        let family = families.iter().find(|f| typeset::has_font(f));
        if family.is_none() && !typeset::covers(letter) {
            return Err(format!("no font on this computer can write {}", target.name));
        }
        for p in &mut all {
            for style in p.styles.values_mut().chain([&mut p.base]) {
                style.beside = family.map_or(String::new(), |f| f.to_string());
            }
        }
    }
    let source = detect(&sample);
    if source.is_some_and(|s| s.code == target.code) {
        return Err(format!("it is already in {}", target.name));
    }

    // Its title tells the model what it is reading: the largest text on the first page
    let title = all
        .iter()
        .filter(|p| p.page == 0 && !p.skip)
        .max_by(|a, b| a.size.total_cmp(&b.size).then(a.plain.len().cmp(&b.plain.len())))
        .map_or(String::new(), |p| p.plain.clone());
    join(&mut all);
    let translator = Translator::new(model, source, target, &title);
    let texts: Vec<usize> = (0..all.len()).filter(|&i| !all[i].skip && all[i].previous.is_none()).collect();
    let sources: Vec<String> = texts.iter().map(|&i| all[i].source.clone()).collect();
    let results = translator.all(&sources, progress)?;

    let spaceless = unspaced(target.code);
    let mut kept = 0;
    for (&i, result) in texts.iter().zip(&results) {
        let next = all[i].next;
        let Some(result) = result.as_ref().filter(|r| **r != all[i].source) else {
            kept += usize::from(result.is_none());
            for i in [Some(i), next].into_iter().flatten() {
                all[i].skip = true;
            }
            continue;
        };
        all[i].set_words(result, spaceless);
        if let Some(j) = next {
            // (a paragraph comes before the one it goes on in)
            let (head, tail) = all.split_at_mut(j);
            share(&mut head[i], &mut tail[0], spaceless);
            continue;
        }
        let p = &mut all[i];
        p.scale = p.fit(&p.words, 1.0, spaceless).scale;
        if p.scale < 0.8 && !p.source.contains('<') {
            // Too tight: said in fewer words, when that helps
            if let Some(short) = translator.shorter(&p.source)? {
                let (words, scale) = (std::mem::take(&mut p.words), p.scale);
                p.set_words(&short, spaceless);
                p.scale = p.fit(&p.words, 1.0, spaceless).scale;
                if p.scale <= scale + 0.03 {
                    (p.words, p.scale) = (words, scale);
                }
            }
        }
    }
    even_out(&mut all);

    for p in all.iter().filter(|p| !p.words.is_empty()) {
        write_paragraph(p, &mut sheets, spaceless);
    }
    drop(document);
    let gone = taken_away(&all, &mut sheets);
    let pdf = assemble(original, &contents, &gone, &sheets, &link_areas, target)?;
    Ok(Translated { pdf, kept })
}

fn write_paragraph(p: &Paragraph, sheets: &mut [Sheet], spaceless: bool) {
    let fit = p.fit(&p.words, p.scale, spaceless);
    let size = p.size * fit.scale;
    let mut y = p.y;
    let count = fit.lines.len();
    for (n, line) in fit.lines.into_iter().enumerate() {
        let words = &p.words[line];
        let mut space = if spaceless { 0.0 } else { p.space(size) };
        let start = match (p.align, n) {
            (Align::Center, _) => 0.0,
            (_, 0) => p.indent * fit.scale,
            _ => p.hang,
        };
        let taken = words.iter().map(|w| p.word_width(w, size)).sum::<f32>() + space * (words.len() - 1) as f32;
        let free = p.width - start - taken;
        let mut x = p.left + start;
        match p.align {
            Align::Center => x += free / 2.0,
            Align::Right => x += free,
            Align::Justify if !spaceless && words.len() > 1 && (n + 1 < count || p.next.is_some() && free < p.width * 0.12) && free / (words.len() - 1) as f32 <= space * 2.0 => space += free / (words.len() - 1) as f32,
            _ => {}
        }
        // Words of one style are written together, with real spaces, so the text can be
        // searched and copied
        let mut run: Option<Text> = None;
        for (i, word) in words.iter().enumerate() {
            let mut gap = i > 0;
            if gap {
                x += space;
            }
            for part in word {
                match part {
                    Part::Atom(n) => {
                        finish(run.take(), p, sheets);
                        let Some(atom) = p.atoms.get(n) else { continue };
                        let scale = size / p.size;
                        let from = &sheets[atom.page].page;
                        let area = Area {
                            l: atom.l,
                            r: atom.r,
                            b: atom.chars.iter().map(|&c| from.chars[c].stack.map_or(from.chars[c].low - 0.4, |s| from.stacks[s].area.b)).fold(f32::MAX, f32::min),
                            t: atom.chars.iter().map(|&c| from.chars[c].stack.map_or(from.chars[c].high + 0.4, |s| from.stacks[s].area.t)).fold(f32::MIN, f32::max),
                        };
                        if let Some(back) = atom.back {
                            sheets[p.page].fills.push(behind(back, x, x + (atom.r - atom.l) * scale, y, size));
                        }
                        sheets[p.page].copies.push(Copy { page: atom.page, area, base: atom.base, x, y, scale });
                        x += (atom.r - atom.l) * scale;
                    }
                    Part::Text(text, style) => {
                        let width = width_of(text, style, size);
                        match &mut run {
                            Some(run) if run.style == *style => {
                                if gap && !spaceless {
                                    run.text.push(' ');
                                }
                                run.text.push_str(text);
                            }
                            _ => {
                                finish(run.take(), p, sheets);
                                run = Some(Text { x, y, size: size * style.scale, style: style.clone(), text: text.clone(), space: if spaceless { p.space(size) } else { space } });
                            }
                        }
                        x += width;
                    }
                }
                gap = false;
            }
        }
        finish(run, p, sheets);
        if n + 1 == count {
            lead_on(p, x, y, sheets);
        }
        y -= fit.lead * size;
    }
}

/// The dots from an entry of a list of contents, now ending at `x`, to its page number
fn lead_on(p: &Paragraph, x: f32, y: f32, sheets: &mut [Sheet]) {
    let Some(leader) = &p.leader else { return };
    let sheet = &mut sheets[p.page];
    let dots: Vec<f32> = leader.chars.iter().flatten().map(|&c| sheet.page.chars[c].x0).collect();
    let pitch = median(dots.windows(2).map(|w| w[1] - w[0]).collect()).max(0.5);
    let count = ((leader.x1 - x - p.size * 0.15) / pitch).floor();
    if count < 1.0 {
        return;
    }
    let style = Style { scale: 1.0, underline: false, link: None, back: None, ..p.base.clone() };
    let own = width_of(".", &style, leader.size);
    let apart = pitch - own > leader.size * 0.08;
    // (as wide as they were, in case the font's dots are not)
    let size = if apart { leader.size } else { leader.size * pitch / own.max(0.01) };
    let text = vec!["."; count as usize].join(if apart { " " } else { "" });
    sheet.text.push(Text { x: leader.x1 - count * pitch, y, size, style, text, space: pitch - own });
}

fn behind(back: Back, x0: f32, x1: f32, y: f32, size: f32) -> (Area, [u8; 3]) {
    let part = |n: i32| n as f32 / 20.0 * size;
    (Area { l: x0, b: y - part(back.below), r: x1, t: y + part(back.above) }, back.color)
}

/// Puts a run on its page, with its underline and link
fn finish(run: Option<Text>, p: &Paragraph, sheets: &mut [Sheet]) {
    let Some(run) = run else { return };
    let sheet = &mut sheets[p.page];
    let gaps = run.text.matches(' ').count() as f32;
    let words: f32 = run.text.split(' ').map(|w| width_of(w, &run.style, run.size / run.style.scale)).sum();
    let (x0, x1) = (run.x, run.x + words + gaps * run.space);
    if let Some(back) = run.style.back {
        sheet.fills.push(behind(back, x0, x1, run.y, run.size));
    }
    if run.style.underline {
        sheet.lines.push(Line { x0, x1, y: run.y - run.size * 0.12, thick: run.size * 0.055, color: run.style.color });
    }
    if let Some((_, link)) = run.style.link.filter(|(page, _)| *page == p.page) {
        let here = Area { l: x0, b: run.y - run.size * 0.22, r: x1, t: run.y + run.size * 0.8 };
        sheet
            .links
            .entry(link)
            .and_modify(|a| *a = Area { l: a.l.min(here.l), b: a.b.min(here.b), r: a.r.max(here.r), t: a.t.max(here.t) })
            .or_insert(here);
    }
    sheet.text.push(run);
}

/// What to take off a page: texts and paths, by their number
#[derive(Clone, Default)]
struct Gone {
    texts: HashSet<usize>,
    paths: HashSet<usize>,
}

/// What to take off each page: the translated text, and the lines and boxes that belong
/// to it. Text that stays but is drawn together with it is copied back where it was.
fn taken_away(all: &[Paragraph], sheets: &mut [Sheet]) -> Vec<Gone> {
    let characters = |p: &Paragraph| -> Vec<usize> { p.segments.iter().chain(&p.leader).flat_map(|s| s.chars.iter().flatten().copied()).collect() };
    let mut gone = vec![Gone::default(); sheets.len()];
    let mut translated: Vec<HashSet<usize>> = vec![HashSet::new(); sheets.len()];
    for p in all.iter().filter(|p| !p.words.is_empty()) {
        for c in characters(p) {
            gone[p.page].texts.extend(sheets[p.page].page.chars[c].object);
            translated[p.page].insert(c);
        }
    }
    let mut staying: Vec<&Paragraph> = all.iter().filter(|p| p.words.is_empty()).collect();
    loop {
        let texts = |p: &Paragraph, sheets: &[Sheet]| -> Vec<usize> { characters(p).iter().filter_map(|&c| sheets[p.page].page.chars[c].object).collect() };
        let (shared, rest): (Vec<_>, Vec<_>) = staying.into_iter().partition(|p| texts(p, sheets).iter().any(|t| gone[p.page].texts.contains(t)));
        staying = rest;
        if shared.is_empty() {
            break;
        }
        for p in shared {
            gone[p.page].texts.extend(texts(p, sheets));
            let sheet = &mut sheets[p.page];
            for s in p.segments.iter().chain(&p.leader) {
                let chars = || s.chars.iter().flatten().map(|&c| &sheet.page.chars[c]);
                let low = chars().map(|c| c.low).fold(f32::MAX, f32::min) - 0.4;
                let high = chars().map(|c| c.high).fold(f32::MIN, f32::max) + 0.4;
                sheet.copies.push(Copy { page: p.page, area: Area { l: s.x0 - 0.2, b: low, r: s.x1 + 0.2, t: high }, base: s.y, x: s.x0 - 0.2, y: s.y, scale: 1.0 });
            }
        }
    }
    for ((sheet, gone), translated) in sheets.iter().zip(&mut gone).zip(&translated) {
        for (rule, over) in &sheet.underlines {
            if over.iter().all(|c| translated.contains(c)) {
                gone.paths.insert(sheet.page.rules[*rule].object);
            }
        }
        gone.paths.extend(translated.iter().filter_map(|&c| sheet.page.chars[c].back.map(|b| b.1)));
        for (n, stack) in sheet.page.stacks.iter().enumerate() {
            if translated.iter().any(|&c| sheet.page.chars[c].stack == Some(n)) {
                gone.paths.extend(stack.rules.iter().map(|&r| sheet.page.rules[r].object));
            }
        }
    }
    gone
}

/// What a page holds besides what is copied from this part of it. (Every copy brings only
/// itself: what a page draws but hides would still be found by searching.)
fn around(a: Area, page: &Page) -> Gone {
    let inside = |x: f32, y: f32| a.l - 0.5 <= x && x <= a.r + 0.5 && a.b - 0.5 <= y && y <= a.t + 0.5;
    let texts: HashSet<usize> = page.chars.iter().filter(|c| inside((c.x0 + c.x1) / 2.0, (c.low + c.high) / 2.0)).filter_map(|c| c.object).collect();
    let paths: HashSet<usize> = page.rules.iter().filter(|r| inside((r.area.l + r.area.r) / 2.0, (r.area.b + r.area.t) / 2.0)).map(|r| r.object).collect();
    Gone { texts: (0..page.shown.len()).filter(|t| !texts.contains(t)).collect(), paths: (0..page.paths).filter(|p| !paths.contains(p)).collect() }
}

fn cut(content: &[u8], gone: &Gone, page: &Page) -> Vec<u8> {
    without(content, |t| gone.texts.contains(&t), |p| gone.paths.contains(&p), |t| page.advance(t))
}

/// A page's links: which of its annotations, and where
fn links_of(doc: &Document, page: ObjectId) -> Vec<(usize, Area)> {
    let Some(annotations) = annotations(doc, page) else { return vec![] };
    let link = |object: &Object| -> Option<Area> {
        let dict = doc.dereference(object).ok()?.1.as_dict().ok()?;
        if dict.get(b"Subtype").and_then(Object::as_name).ok()? != b"Link" {
            return None;
        }
        let rect = doc.dereference(dict.get(b"Rect").ok()?).ok()?.1.as_array().ok()?;
        let v: Vec<f32> = rect.iter().filter_map(|o| doc.dereference(o).ok()?.1.as_float().ok()).collect();
        (v.len() == 4).then(|| Area { l: v[0].min(v[2]), b: v[1].min(v[3]), r: v[0].max(v[2]), t: v[1].max(v[3]) })
    };
    annotations.iter().enumerate().filter_map(|(i, a)| link(a).map(|area| (i, area))).collect()
}

fn annotations(doc: &Document, page: ObjectId) -> Option<Vec<Object>> {
    doc.dereference(doc.get_dictionary(page).ok()?.get(b"Annots").ok()?).ok()?.1.as_array().ok().cloned()
}

/// Writes the new text and the copied formulas on the pages
fn assemble(mut doc: Document, contents: &[Vec<u8>], gone: &[Gone], sheets: &[Sheet], links: &[Vec<(usize, Area)>], target: &Language) -> Result<Vec<u8>, String> {
    let read = |data: &[u8]| Document::load_mem(data).map_err(|_| "could not be put together".to_string());
    let ids: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    let views: Vec<View> = ids.iter().map(|&id| View::of(&doc, id)).collect();
    if ids.len() != sheets.len() {
        return Err("could not be put together".into());
    }

    // The new text, set on pages of its own that are then laid over the old ones
    let written: Vec<usize> = (0..sheets.len()).filter(|&i| !sheets[i].text.is_empty() || !sheets[i].fills.is_empty()).collect();
    let mut over: HashMap<usize, ObjectId> = HashMap::new();
    if !written.is_empty() {
        let markup = written.iter().map(|&i| typst_page(&sheets[i], views[i], target)).collect::<Vec<_>>().join("#pagebreak()\n");
        let set = read(&typeset::to_pdf(markup, vec![])?)?;
        let forms = adopt(&mut doc, set)?;
        if forms.len() != written.len() {
            return Err("the translation could not be set on its pages".into());
        }
        over = written.iter().copied().zip(forms).collect();
    }
    let mut copied: Vec<Vec<ObjectId>> = vec![];
    for sheet in sheets {
        let mut forms = vec![];
        for c in &sheet.copies {
            let page = &sheets[c.page].page;
            let form = form(&doc, ids[c.page], cut(&contents[c.page], &around(c.area, page), page));
            forms.push(doc.add_object(form));
        }
        copied.push(forms);
    }
    for (i, gone) in gone.iter().enumerate().filter(|(_, g)| !g.texts.is_empty() || !g.paths.is_empty()) {
        let mut content = Stream::new(dictionary! {}, cut(&contents[i], gone, &sheets[i].page));
        let _ = content.compress();
        let content = doc.add_object(content);
        doc.get_dictionary_mut(ids[i]).map_err(|e| e.to_string())?.set("Contents", content);
    }

    for (i, sheet) in sheets.iter().enumerate() {
        let mut names: Vec<(Vec<u8>, ObjectId)> = vec![];
        let mut content = String::new();
        if let Some(&form) = over.get(&i) {
            let [x, y, ..] = views[i].bbox;
            names.push((b"FlipfileText".to_vec(), form));
            content.push_str(&format!("q 1 0 0 1 {x:.3} {y:.3} cm /FlipfileText Do Q\n"));
        }
        for (n, (c, &form)) in sheet.copies.iter().zip(&copied[i]).enumerate() {
            let name = format!("FlipfileCopy{}", n + 1);
            names.push((name.clone().into_bytes(), form));
            let (k, a) = (c.scale, c.area);
            content.push_str(&format!(
                "q {k:.4} 0 0 {k:.4} {:.3} {:.3} cm {:.2} {:.2} {:.2} {:.2} re W n /{name} Do Q\n",
                c.x - a.l * k,
                c.y - c.base * k,
                a.l - 0.1,
                a.b,
                a.r - a.l + 0.2,
                a.t - a.b
            ));
        }
        if !content.is_empty() {
            let names: Vec<(&[u8], ObjectId)> = names.iter().map(|(n, id)| (n.as_slice(), *id)).collect();
            draw_over(&mut doc, ids[i], &[(b"XObject", &names)], content.as_bytes())?;
        }
        for (link, area) in &sheet.links {
            if let Some((annotation, _)) = links.get(i).and_then(|l| l.get(*link)) {
                move_link(&mut doc, ids[i], *annotation, *area);
            }
        }
    }
    if let Ok(catalog) = doc.catalog_mut() {
        catalog.set("Lang", Object::string_literal(target.code));
    }
    doc.prune_objects();
    doc.compress();
    let mut out = vec![];
    doc.save_to(&mut out).map_err(|e| format!("could not be written ({e})"))?;
    Ok(out)
}

/// Every page of `other` as something `doc` can draw, in order
fn adopt(doc: &mut Document, mut other: Document) -> Result<Vec<ObjectId>, String> {
    other.renumber_objects_with(doc.max_id + 1);
    doc.max_id = other.max_id;
    let pages: Vec<ObjectId> = other.get_pages().values().copied().collect();
    let forms: Vec<Stream> = pages.iter().map(|&page| form(&other, page, other.get_page_content(page))).collect();
    doc.objects.extend(other.objects);
    Ok(forms.into_iter().map(|form| doc.add_object(form)).collect())
}

/// `content` as something other pages can draw, with what `page` has for it
fn form(doc: &Document, page: ObjectId, content: Vec<u8>) -> Stream {
    let [l, b, r, t] = View::of(doc, page).bbox;
    let resources = inherited(doc, page, b"Resources").cloned().unwrap_or_else(|| Object::Dictionary(dictionary! {}));
    let mut form = Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "BBox" => vec![l.into(), b.into(), r.into(), t.into()],
            "Resources" => resources,
        },
        content,
    );
    let _ = form.compress();
    form
}

fn move_link(doc: &mut Document, page: ObjectId, index: usize, a: Area) {
    let change = |dict: &mut lopdf::Dictionary| {
        dict.set("Rect", vec![Object::from(a.l), a.b.into(), a.r.into(), a.t.into()]);
        dict.remove(b"QuadPoints");
    };
    let Some(mut list) = annotations(doc, page) else { return };
    match list.get_mut(index) {
        Some(Object::Reference(id)) => {
            let id = *id;
            if let Ok(dict) = doc.get_dictionary_mut(id) {
                change(dict);
            }
        }
        Some(Object::Dictionary(dict)) => {
            change(dict);
            if let Ok(page) = doc.get_dictionary_mut(page) {
                page.set("Annots", list);
            }
        }
        _ => {}
    }
}

fn typst_page(sheet: &Sheet, view: View, target: &Language) -> String {
    let [left, bottom, right, top] = view.bbox;
    let mut out = format!(
        "#set page(width: {:.3}pt, height: {:.3}pt, margin: 0pt)\n#set text(lang: \"{}\", top-edge: \"baseline\", bottom-edge: \"baseline\", kerning: false, ligatures: false, hyphenate: false, cjk-latin-spacing: none)\n",
        right - left,
        top - bottom,
        target.code
    );
    let color = |c: [u8; 3]| format!("rgb({}, {}, {})", c[0], c[1], c[2]);
    for (a, c) in &sheet.fills {
        out.push_str(&format!(
            "#place(top + left, dx: {:.3}pt, dy: {:.3}pt, rect(width: {:.3}pt, height: {:.3}pt, fill: {}))\n",
            a.l - left,
            top - a.t,
            a.r - a.l,
            a.t - a.b,
            color(*c)
        ));
    }
    for t in &sheet.text {
        // (in a box wider than any page, so nothing is ever wrapped)
        out.push_str(&format!(
            "#place(top + left, dx: {:.3}pt, dy: {:.3}pt, box(width: 20000pt, text(font: (\"{}\", \"{}\"), size: {:.3}pt, weight: {}, style: \"{}\", fill: {}, spacing: {:.3}pt, \"{}\")))\n",
            t.x - left,
            top - t.y,
            escape(&t.style.font),
            escape(if t.style.beside.is_empty() { &t.style.font } else { &t.style.beside }),
            t.size,
            if t.style.bold { 700 } else { 400 },
            if t.style.italic { "italic" } else { "normal" },
            color(t.style.color),
            t.space.max(0.0),
            escape(&t.text)
        ));
    }
    for l in &sheet.lines {
        out.push_str(&format!(
            "#place(top + left, dx: {:.3}pt, dy: {:.3}pt, line(length: {:.3}pt, stroke: {:.3}pt + {}))\n",
            l.x0 - left,
            top - l.y,
            l.x1 - l.x0,
            l.thick,
            color(l.color)
        ));
    }
    out
}

fn escape(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).flat_map(|c| if matches!(c, '"' | '\\') { vec!['\\', c] } else { vec![c] }).collect()
}

#[cfg(test)]
mod tests {
    use super::super::languages::find;
    use super::super::read::{installed, Kind};
    use pdfium_render::prelude::*;
    use super::*;
    use std::path::PathBuf;

    /// Stands in for a model: the same words with other vowels, some said twice, so a page
    /// can be compared with its original at a glance
    pub struct Echo;
    impl Model for Echo {
        fn ask(&self, prompt: &str, _: usize, _: f32) -> Result<String, String> {
            let text = prompt.rsplit_once("[Source Text]\n").or_else(|| prompt.rsplit_once("\n\n")).map_or(prompt, |(_, t)| t);
            let word = |w: &str| -> String {
                if w.contains(['<', '>']) || w.chars().any(char::is_uppercase) || w.chars().any(|c| c.is_ascii_digit()) {
                    return w.into();
                }
                w.chars().map(|c| match c { 'a' => 'e', 'e' => 'a', 'i' => 'o', 'o' => 'u', 'u' => 'i', c => c }).collect()
            };
            let line = |l: &str| l.split(' ').enumerate().map(|(i, w)| if i % 8 == 7 { format!("{} dan", word(w)) } else { word(w) }).collect::<Vec<_>>().join(" ");
            Ok(text.lines().map(line).collect::<Vec<_>>().join("\n"))
        }
    }

    fn sample() -> Vec<u8> {
        let words = "The committee will review every application within thirty days and send its answer by post. ".repeat(3);
        let markup = format!(
            r#"#set page(width: 400pt, height: 500pt, margin: 40pt)
#set text(size: 10pt, font: "{}")
#text(size: 18pt, weight: "bold")[Terms of the agreement]

{words}

See the #link("https://example.com/")[full conditions here] for more.

12,500.00

#place(bottom + right)[Signature of the owner]"#,
            installed("", Kind::Serif)
        );
        typeset::to_pdf(markup, vec![]).unwrap()
    }

    fn text_of(pdf: &[u8]) -> String {
        let document = pdfium().unwrap().load_pdf_from_byte_slice(pdf, None).unwrap();
        document.pages().iter().map(|p| p.text().unwrap().all()).collect::<Vec<_>>().join("\n").split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_page_is_translated_where_it_stands() {
        let original = sample();
        let done = translate(&original, &Echo, find("id").unwrap(), &|_, _| {}).unwrap();
        let text = text_of(&done.pdf);
        assert_eq!(done.kept, 0);
        assert!(text.contains("cummottaa woll"), "{text}"); // "committee will"
        assert!(!text.contains("committee"), "{text}"); // the old text is gone, not covered
        assert!(text.contains("12,500.00"), "{text}");
        // The link went with its words, and still leads where it did
        let doc = Document::load_mem(&done.pdf).unwrap();
        let page = *doc.get_pages().values().next().unwrap();
        let [(_, new)] = links_of(&doc, page)[..] else { panic!("one link") };
        let before = Document::load_mem(&original).unwrap();
        let [(_, old)] = links_of(&before, *before.get_pages().values().next().unwrap())[..] else { panic!("one link") };
        assert!((new.b - old.b).abs() < 12.0 && new.r - new.l > 40.0, "{old:?} {new:?}");
    }

    /// A report with a list of contents, a shaded table, code in a sentence and codes
    #[test]
    fn what_a_report_holds_stays_whole() {
        let markup = format!(
            r##"#set page(width: 400pt, height: 500pt, margin: 40pt)
#set text(size: 10pt, font: "{}")
#show raw: set text(font: "{}", size: 9pt)
#show raw: it => box(fill: rgb("#eeeeee"), it)
#grid(columns: 1fr, row-gutter: 9pt,
  [First things to know #box(width: 1fr, repeat[.]) 14],
  [What comes after that #box(width: 1fr, repeat[.]) 27])

#table(columns: (90pt, 1fr), stroke: 0.5pt, inset: 1pt, fill: (_, y) => if y == 0 {{ rgb("#aaccee") }},
  [Code], [Name of the thing],
  [AB-01], [A small house],
  [AB#sym.hyph.nobreak;02#sym.hyph.nobreak;XL], [A large garden])

The value is stored in the field `item:name` and can be read again from there."##,
            installed("", Kind::Serif),
            installed("", Kind::Mono)
        );
        let original = typeset::to_pdf(markup, vec![]).unwrap();
        let done = translate(&original, &Echo, find("id").unwrap(), &|_, _| {}).unwrap();
        let text = text_of(&done.pdf);
        for kept in ["AB-01", "02", "item:name"] {
            assert!(text.contains(kept), "{kept}: {text}");
        }
        assert_eq!(text.matches("item:name").count(), 1, "{text}");
        assert!(!text.contains("garden") && !text.contains("stored"), "{text}");

        let engine = pdfium().unwrap();
        let read_again = |pdf: &[u8]| {
            let document = engine.load_pdf_from_byte_slice(pdf, None).unwrap();
            let page = document.pages().get(0).unwrap();
            let picture = page.render_with_config(&PdfRenderConfig::new().set_target_width(800)).unwrap().as_image().unwrap().to_rgb8();
            (read(&page, &[]).unwrap(), picture)
        };
        let ((before, old), (after, new)) = (read_again(&original), read_again(&done.pdf));
        // Page numbers stand where they did
        let number = |page: &Page, n: &str| page.chars.windows(2).find(|w| w[0].text == n[..1] && w[1].text == n[1..]).map(|w| (w[0].x0, w[0].y));
        for n in ["14", "27"] {
            let (a, b) = (number(&before, n).unwrap(), number(&after, n).unwrap());
            assert!((a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() < 0.5, "{n}: {a:?} {b:?}");
        }
        // The shading is as large and as blue as it was, and nothing turned black
        let count = |picture: &image::RgbImage, near: [i32; 3]| picture.pixels().filter(|p| (0..3).all(|i| (i32::from(p.0[i]) - near[i]).abs() < 12)).count() as f32;
        let (blue, black) = ([0xaa, 0xcc, 0xee], [0, 0, 0]);
        assert!(count(&old, blue) > 5000.0 && (count(&new, blue) / count(&old, blue) - 1.0).abs() < 0.1, "{} {}", count(&old, blue), count(&new, blue));
        assert!(count(&new, black) < count(&old, black) * 1.5, "{} {}", count(&old, black), count(&new, black));
    }

    /// Lines set closer than usual are no reason to write smaller
    #[test]
    fn a_tightly_set_title_keeps_its_size() {
        let markup = format!(
            r#"#set page(width: 400pt, height: 300pt, margin: 40pt)
#set text(size: 20pt, font: "{}", top-edge: 0.8em, bottom-edge: -0.2em)
#set par(leading: 0.05em)
#align(center)[Request for the number \ and the certification of it]"#,
            installed("", Kind::Serif)
        );
        let original = typeset::to_pdf(markup, vec![]).unwrap();
        let done = translate(&original, &Echo, find("id").unwrap(), &|_, _| {}).unwrap();
        let document = pdfium().unwrap().load_pdf_from_byte_slice(&done.pdf, None).unwrap();
        let page = read(&document.pages().get(0).unwrap(), &[]).unwrap();
        assert!(!page.chars.is_empty());
        assert!(page.chars.iter().all(|c| c.size > 16.0), "{:?}", page.chars.iter().map(|c| c.size).collect::<Vec<_>>());
    }

    #[test]
    fn what_can_not_be_translated_says_why() {
        let page = |text: &str| typeset::to_pdf(format!("#set page(width: 400pt, height: 300pt)\n{text}"), vec![]).unwrap();
        let fails = |pdf: Vec<u8>, to: &str| translate(&pdf, &Echo, find(to).unwrap(), &|_, _| {}).err().unwrap_or_default();
        assert!(fails(sample(), "en").contains("already in English"));
        assert!(fails(page("#rect()"), "id").contains("no text in it"));
        assert!(fails(page("12 #h(20pt) 14.5"), "id").contains("no text to translate"));
    }

    /// Counts what a model is asked, and how long it takes
    struct Counted<'a>(&'a dyn Model, std::sync::Mutex<(usize, f32, usize)>);
    impl Model for Counted<'_> {
        fn ask(&self, prompt: &str, most: usize, temperature: f32) -> Result<String, String> {
            let started = std::time::Instant::now();
            let answer = self.0.ask(prompt, most, temperature);
            let mut all = self.1.lock().unwrap();
            *all = (all.0 + 1, all.1 + started.elapsed().as_secs_f32(), all.2 + answer.as_ref().map_or(0, String::len));
            answer
        }
    }

    /// FLIPFILE_TRANSLATE_FILES=a.pdf:b.pdf FLIPFILE_TRANSLATE_OUT=<folder>
    /// [FLIPFILE_TRANSLATE_MODEL=<.gguf>] [FLIPFILE_TRANSLATE_TO=id] cargo test --lib try_documents -- --ignored --nocapture
    #[test]
    #[ignore = "a tool: translates the files it is given"]
    fn try_documents() {
        let files = std::env::var("FLIPFILE_TRANSLATE_FILES").expect("FLIPFILE_TRANSLATE_FILES");
        let out = PathBuf::from(std::env::var("FLIPFILE_TRANSLATE_OUT").expect("FLIPFILE_TRANSLATE_OUT"));
        let target = find(&std::env::var("FLIPFILE_TRANSLATE_TO").unwrap_or("id".into())).unwrap();
        let server = std::env::var("FLIPFILE_TRANSLATE_MODEL").ok().map(|m| super::super::server::Server::start(std::path::Path::new(&m)).unwrap());
        let model: &dyn Model = server.as_ref().map_or(&Echo, |s| s);
        for file in files.split(':') {
            let started = std::time::Instant::now();
            let model = Counted(model, Default::default());
            let halfway = std::sync::Mutex::new(0.0);
            let result = translate(&std::fs::read(file).unwrap(), &model, target, &|done, of| {
                if done == of {
                    *halfway.lock().unwrap() = started.elapsed().as_secs_f32();
                }
            });
            let (asked, seconds, letters) = *model.1.lock().unwrap();
            println!("asked {asked} times, {seconds:.1} s of answering in all, {letters} letters; first round done after {:.1} s", halfway.lock().unwrap());
            match result {
                Ok(done) => {
                    let name = PathBuf::from(file).file_stem().unwrap().to_string_lossy().into_owned();
                    std::fs::write(out.join(format!("{name}.pdf")), &done.pdf).unwrap();
                    println!("{name}: {} kept, {:.1} s, {} KB", done.kept, started.elapsed().as_secs_f32(), done.pdf.len() / 1024);
                }
                Err(e) => println!("{file}: {e}"),
            }
        }
    }
}
