// What a merged PDF keeps of its documents besides their pages (src/convert/pdf.rs).
// PDFium's page import copies each page with its form fields' widgets, but not the
// document-level parts: the form itself (/AcroForm, without which viewers don't let the
// fields be filled) and the bookmarks. Both are put back here, after the merge:
// - the form lists every field found on the merged pages; fields of the same name from
//   different documents (one form merged twice) are renamed, so filling one doesn't fill
//   the other;
// - the bookmarks: one for each document, titled with its file name, holding the
//   document's own bookmarks pointed at its pages in the merged PDF.
// Anything that can't be read is left out; the pages are never touched.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use lopdf::{dictionary, Document, Object, ObjectId, StringFormat};

/// The pages one document gave the merged PDF: its file, and where its pages start
pub(super) struct Part<'a> {
    pub path: &'a Path,
    pub first: usize,
    pub pages: usize,
}

/// How deep bookmarks are read, and how many at most
const MOST_DEPTH: usize = 16;
const MOST_BOOKMARKS: usize = 10_000;

/// Puts the form and the bookmarks back into the merged PDF at `merged`; Ok(false) when
/// there was nothing to put back
pub(super) fn restore(merged: &Path, parts: &[Part]) -> Result<bool, String> {
    let mut doc = Document::load(merged).map_err(|e| e.to_string())?;
    let pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    let form = restore_form(&mut doc);
    let bookmarks = restore_bookmarks(&mut doc, &pages, parts);
    if !form && !bookmarks {
        return Ok(false);
    }
    let partial = merged.with_extension("pdf.partial");
    doc.save(&partial).map_err(|e| e.to_string())?;
    // Kept only if it opens with all its pages; otherwise the merge stays as it was
    let opens = crate::pdf::render::open(&partial).map(|d| d.pages().len() as usize).ok() == Some(pages.len());
    if !opens {
        let _ = std::fs::remove_file(&partial);
        return Err("the merged PDF's form and bookmarks could not be kept".into());
    }
    std::fs::rename(&partial, merged).map_err(|e| {
        let _ = std::fs::remove_file(&partial);
        e.to_string()
    })?;
    Ok(true)
}

fn root(doc: &Document) -> Option<ObjectId> {
    doc.trailer.get(b"Root").and_then(Object::as_reference).ok()
}

fn references(doc: &Document, object: Option<&Object>) -> Vec<ObjectId> {
    let Some(object) = object else { return vec![] };
    let Ok((_, resolved)) = doc.dereference(object) else { return vec![] };
    resolved.as_array().map(|items| items.iter().filter_map(|o| o.as_reference().ok()).collect()).unwrap_or_default()
}

/// Text as PDF strings hold it: UTF-16 with a byte order mark, or PDFDocEncoding (taken
/// as Latin-1, which it matches for letters)
fn text_of(object: &Object) -> Option<String> {
    let bytes = object.as_str().ok()?;
    if let Some(utf16) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = utf16.as_chunks::<2>().0.iter().map(|&p| u16::from_be_bytes(p)).collect();
        return Some(String::from_utf16_lossy(&units));
    }
    Some(bytes.iter().map(|&b| char::from(b)).collect())
}

fn text_string(text: &str) -> Object {
    if text.is_ascii() {
        return Object::String(text.as_bytes().to_vec(), StringFormat::Literal);
    }
    let bytes = [0xFE, 0xFF].into_iter().chain(text.encode_utf16().flat_map(u16::to_be_bytes)).collect();
    Object::String(bytes, StringFormat::Hexadecimal)
}

/// The form: every field whose widgets are on the merged pages. Returns whether there was one.
fn restore_form(doc: &mut Document) -> bool {
    let Some(root) = root(doc) else { return false };
    let mut fields: Vec<ObjectId> = vec![];
    let mut seen = HashSet::new();
    for page in doc.get_pages().values() {
        let annots = doc.get_dictionary(*page).ok().map(|d| references(doc, d.get(b"Annots").ok())).unwrap_or_default();
        for annot in annots {
            let Ok(dict) = doc.get_dictionary(annot) else { continue };
            if dict.get(b"Subtype").and_then(Object::as_name).ok() != Some(b"Widget".as_slice()) {
                continue;
            }
            // Up to the field at the top of its tree
            let mut field = annot;
            for _ in 0..32 {
                match doc.get_dictionary(field).ok().and_then(|d| d.get(b"Parent").and_then(Object::as_reference).ok()) {
                    Some(parent) => field = parent,
                    None => break,
                }
            }
            if seen.insert(field) {
                fields.push(field);
            }
        }
    }
    if fields.is_empty() {
        return false;
    }

    // Names taken by an earlier document's field get a number
    let mut names: HashMap<String, usize> = HashMap::new();
    for &field in &fields {
        let Some(name) = doc.get_dictionary(field).ok().and_then(|d| d.get(b"T").ok().and_then(text_of)) else { continue };
        let count = names.entry(name.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            let renamed = format!("{name}_{count}");
            if let Ok(dict) = doc.get_dictionary_mut(field) {
                dict.set("T", text_string(&renamed));
            }
        }
    }

    let helvetica = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding",
    });
    let dingbats = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "ZapfDingbats" });
    let form = doc.add_object(dictionary! {
        "Fields" => fields.into_iter().map(Object::Reference).collect::<Vec<_>>(),
        "DA" => Object::string_literal("/Helv 0 Tf 0 g"),
        "DR" => dictionary! { "Font" => dictionary! { "Helv" => helvetica, "ZaDb" => dingbats } },
    });
    doc.get_dictionary_mut(root).map(|catalog| catalog.set("AcroForm", form)).is_ok()
}

/// A bookmark: its title, the page it opens (index in its document) and how far down
struct Bookmark {
    title: String,
    page: Option<usize>,
    top: Option<f32>,
    children: Vec<Bookmark>,
}

/// The bookmarks: one for each document, its own inside. Returns whether there were any.
fn restore_bookmarks(doc: &mut Document, pages: &[ObjectId], parts: &[Part]) -> bool {
    let Some(root) = root(doc) else { return false };
    let documents: Vec<Bookmark> = parts
        .iter()
        .filter(|part| part.pages > 0 && part.first + part.pages <= pages.len())
        .map(|part| {
            let mut children = read_bookmarks(part.path).unwrap_or_default();
            shift(&mut children, part.first, part.pages);
            let title = part.path.file_stem().and_then(|s| s.to_str()).unwrap_or("Document").to_string();
            Bookmark { title, page: Some(part.first), top: None, children }
        })
        .collect();
    if documents.is_empty() {
        return false;
    }
    let outlines = doc.new_object_id();
    let (first, last, count) = write_level(doc, &documents, outlines, pages);
    doc.objects.insert(
        outlines,
        Object::Dictionary(dictionary! { "Type" => "Outlines", "First" => first, "Last" => last, "Count" => count }),
    );
    doc.get_dictionary_mut(root)
        .map(|catalog| {
            catalog.set("Outlines", outlines);
            catalog.set("PageMode", "UseOutlines");
        })
        .is_ok()
}

/// Moves bookmarks from their document's pages to where those pages are in the merged
/// PDF; ones pointing past the document lose their page
fn shift(bookmarks: &mut [Bookmark], first: usize, pages: usize) {
    for bookmark in bookmarks {
        bookmark.page = bookmark.page.filter(|&p| p < pages).map(|p| p + first);
        shift(&mut bookmark.children, first, pages);
    }
}

/// Writes one level of bookmarks under `parent`: their first and last object and how
/// many are shown open
fn write_level(doc: &mut Document, items: &[Bookmark], parent: ObjectId, pages: &[ObjectId]) -> (ObjectId, ObjectId, i64) {
    let ids: Vec<ObjectId> = items.iter().map(|_| doc.new_object_id()).collect();
    let mut shown = 0;
    for (i, item) in items.iter().enumerate() {
        let mut dict = dictionary! { "Title" => text_string(&item.title), "Parent" => parent };
        if i > 0 {
            dict.set("Prev", ids[i - 1]);
        }
        if i + 1 < ids.len() {
            dict.set("Next", ids[i + 1]);
        }
        if let Some(&page) = item.page.and_then(|p| pages.get(p)) {
            let dest = match item.top {
                Some(top) => vec![page.into(), "XYZ".into(), Object::Null, top.into(), Object::Null],
                None => vec![page.into(), "Fit".into()],
            };
            dict.set("Dest", dest);
        }
        if !item.children.is_empty() {
            let (first, last, count) = write_level(doc, &item.children, ids[i], pages);
            dict.set("First", first);
            dict.set("Last", last);
            // Documents start closed: their own bookmarks show when opened
            dict.set("Count", -(count.max(1)));
        }
        doc.objects.insert(ids[i], Object::Dictionary(dict));
        shown += 1;
    }
    (ids[0], ids[ids.len() - 1], shown)
}

/// A document's own bookmarks, pages as indices
fn read_bookmarks(path: &Path) -> Option<Vec<Bookmark>> {
    let doc = Document::load(path).ok()?;
    let index: HashMap<ObjectId, usize> = doc.get_pages().values().enumerate().map(|(i, &id)| (id, i)).collect();
    let catalog = doc.catalog().ok()?;
    let outlines = doc.dereference(catalog.get(b"Outlines").ok()?).ok()?.1.as_dict().ok()?;
    let first = outlines.get(b"First").and_then(Object::as_reference).ok()?;
    let mut budget = MOST_BOOKMARKS;
    let mut visited = HashSet::new();
    Some(read_level(&doc, first, &index, 0, &mut budget, &mut visited))
}

fn read_level(
    doc: &Document,
    first: ObjectId,
    index: &HashMap<ObjectId, usize>,
    depth: usize,
    budget: &mut usize,
    visited: &mut HashSet<ObjectId>,
) -> Vec<Bookmark> {
    let mut items = vec![];
    let mut next = Some(first);
    while let Some(id) = next {
        if *budget == 0 || !visited.insert(id) {
            break;
        }
        *budget -= 1;
        let Ok(dict) = doc.get_dictionary(id) else { break };
        let title = dict.get(b"Title").ok().and_then(text_of).unwrap_or_default();
        let (page, top) = destination(doc, dict, index);
        let children = match dict.get(b"First").and_then(Object::as_reference) {
            Ok(child) if depth + 1 < MOST_DEPTH => read_level(doc, child, index, depth + 1, budget, visited),
            _ => vec![],
        };
        items.push(Bookmark { title, page, top, children });
        next = dict.get(b"Next").and_then(Object::as_reference).ok();
    }
    items
}

/// The page (index) and height a bookmark opens: its /Dest or GoTo action, explicit or named
fn destination(doc: &Document, item: &lopdf::Dictionary, index: &HashMap<ObjectId, usize>) -> (Option<usize>, Option<f32>) {
    let target = item.get(b"Dest").ok().cloned().or_else(|| {
        let action = doc.dereference(item.get(b"A").ok()?).ok()?.1.as_dict().ok()?;
        (action.get(b"S").and_then(Object::as_name).ok() == Some(b"GoTo".as_slice())).then(|| action.get(b"D").ok().cloned())?
    });
    let Some(target) = target else { return (None, None) };
    let array = match doc.dereference(&target).map(|(_, o)| o.clone()) {
        Ok(Object::Array(array)) => Some(array),
        Ok(Object::Name(name)) | Ok(Object::String(name, _)) => named(doc, &name),
        Ok(Object::Dictionary(dict)) => dict.get(b"D").ok().and_then(|d| d.as_array().ok().cloned()),
        _ => None,
    };
    let Some(array) = array else { return (None, None) };
    let page = array.first().and_then(|p| p.as_reference().ok()).and_then(|p| index.get(&p).copied());
    let top = match (array.get(1).and_then(|k| k.as_name().ok()), array.get(3)) {
        (Some(b"XYZ"), Some(Object::Integer(v))) => Some(*v as f32),
        (Some(b"XYZ"), Some(Object::Real(v))) => Some(*v),
        _ => None,
    };
    (page, top)
}

/// A named destination's array, from the catalog's /Dests or its /Names tree
fn named(doc: &Document, name: &[u8]) -> Option<Vec<Object>> {
    let catalog = doc.catalog().ok()?;
    let resolve = |object: &Object| -> Option<Vec<Object>> {
        match doc.dereference(object).ok()?.1 {
            Object::Array(array) => Some(array.clone()),
            Object::Dictionary(dict) => dict.get(b"D").ok()?.as_array().ok().cloned(),
            _ => None,
        }
    };
    if let Ok(dests) = catalog.get(b"Dests").and_then(|d| doc.dereference(d)).and_then(|(_, d)| d.as_dict())
        && let Ok(found) = dests.get(name)
    {
        return resolve(found);
    }
    let names = doc.dereference(catalog.get(b"Names").ok()?).ok()?.1.as_dict().ok()?;
    let tree = doc.dereference(names.get(b"Dests").ok()?).ok()?.1.as_dict().ok()?;
    find_in_tree(doc, tree, name, 0).and_then(|found| resolve(&found))
}

fn find_in_tree(doc: &Document, node: &lopdf::Dictionary, name: &[u8], depth: usize) -> Option<Object> {
    if depth > 32 {
        return None;
    }
    if let Ok(pairs) = node.get(b"Names").and_then(Object::as_array) {
        for pair in pairs.as_chunks::<2>().0 {
            if pair[0].as_str().ok() == Some(name) {
                return Some(pair[1].clone());
            }
        }
    }
    for kid in references(doc, node.get(b"Kids").ok()) {
        if let Some(found) = doc.get_dictionary(kid).ok().and_then(|kid| find_in_tree(doc, kid, name, depth + 1)) {
            return Some(found);
        }
    }
    None
}
