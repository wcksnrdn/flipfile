// Fonts between the desktop and the web: TTF/OTF <-> WOFF <-> WOFF2 <-> EOT (Files > Fonts).
// A collection (.ttc/.otc) gives each of its fonts, in a folder.
//
// A font is a set of tables (sfnt); the formats differ only in how the tables are
// packed: plain (TTF, OTF), each compressed with zlib (WOFF), or all together with
// Brotli (WOFF2), where TrueType outlines are first rewritten into streams that compress
// far better (the "glyf transform", see glyf.rs). Nothing about the font itself changes:
// every table comes back byte for byte, so hinting, kerning, variations and colour
// glyphs survive. WOFF and WOFF2 are read by the `wuff` crate (pure Rust). EOT, the
// old Internet Explorer web font, is the plain tables behind a header of names.
//
// The desktop format follows the outlines: TrueType outlines give a .ttf, PostScript
// (CFF) outlines an .otf. Turning one kind of outline into the other is a different job
// (it changes the curves) and is not done here.

mod glyf;

use std::fs;
use std::path::Path;

use super::input::file_name;
use super::output::{named_output_path, save_err, sibling_output_path, unique_output_dir};
use super::Converted;

/// The Fonts targets
pub(super) fn is_font_target(format: &str) -> bool {
    matches!(format, "font-desktop" | "woff" | "woff2" | "eot")
}

/// One font: its outline flavour and its tables, sorted by tag
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Font {
    pub(crate) flavor: u32,
    pub(crate) tables: Vec<(u32, Vec<u8>)>,
}

const TRUETYPE: u32 = 0x0001_0000;
const OTTO: u32 = u32::from_be_bytes(*b"OTTO");

fn tag(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// What kind of font file `bytes` is
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Kind {
    Sfnt,
    Woff,
    Woff2,
    Collection,
    Eot,
}

pub(crate) fn kind(bytes: &[u8]) -> Option<Kind> {
    // EOT: its size, then its magic number 34 bytes in (both little-endian)
    if bytes.get(34..36) == Some(&[0x4C, 0x50]) && le32(bytes, 0).is_some_and(|size| size as usize == bytes.len()) {
        return Some(Kind::Eot);
    }
    match be32(bytes, 0)? {
        TRUETYPE | OTTO => Some(Kind::Sfnt),
        x if x == tag(b"true") => Some(Kind::Sfnt),
        x if x == tag(b"wOFF") => Some(Kind::Woff),
        x if x == tag(b"wOF2") => Some(Kind::Woff2),
        x if x == tag(b"ttcf") => Some(Kind::Collection),
        _ => None,
    }
}

/// Converts the font file `input` to `format`, next to it under the same name
pub(super) fn convert_font(input: &Path, format: &str, out_dir: Option<&Path>) -> Result<Converted, String> {
    let name = file_name(input);
    let bytes = fs::read(input).map_err(|e| format!("\"{name}\" could not be read: {e}"))?;
    let from = kind(&bytes);
    if from == Some(Kind::Collection) {
        return convert_collection(input, &bytes, format, out_dir);
    }
    let font = read(&bytes).map_err(|e| format!("\"{name}\" {e}"))?;
    let (ext, data) = encode(&font, format).map_err(|e| format!("\"{name}\" {e}"))?;
    let already = match format {
        "woff" => from == Some(Kind::Woff),
        "woff2" => from == Some(Kind::Woff2),
        "eot" => from == Some(Kind::Eot),
        _ => from == Some(Kind::Sfnt),
    };
    if already {
        return Err(format!("\"{name}\" is already {}", ext.to_uppercase()));
    }
    let output = sibling_output_path(input, out_dir, ext);
    fs::write(&output, &data).map_err(save_err)?;
    let mut converted = Converted::file(input, &output);
    converted.note = Some(format!("{} → {}", from.map_or("font", |k| match k {
        Kind::Woff => "WOFF",
        Kind::Woff2 => "WOFF2",
        Kind::Eot => "EOT",
        _ if font.flavor == OTTO => "OTF",
        _ => "TTF",
    }), ext.to_uppercase()));
    Ok(converted)
}

/// `font` written as `format`, and its extension
fn encode(font: &Font, format: &str) -> Result<(&'static str, Vec<u8>), String> {
    Ok(match format {
        "woff" => ("woff", write_woff(font)),
        "woff2" => ("woff2", write_woff2(font)),
        "eot" => ("eot", write_eot(font)?),
        _ => (if font.flavor == OTTO { "otf" } else { "ttf" }, write_sfnt(font)),
    })
}

/// A font collection (.ttc, .otc): each font in it, as `format`, in a folder named after
/// the file, each under its own name (`Helvetica Neue Bold.woff2`)
fn convert_collection(input: &Path, bytes: &[u8], format: &str, out_dir: Option<&Path>) -> Result<Converted, String> {
    let name = file_name(input);
    let damaged = || format!("\"{name}\" is a damaged font collection");
    let count = be32(bytes, 8).ok_or_else(damaged)? as usize;
    if count == 0 || count > 1000 {
        return Err(damaged());
    }
    let mut fonts = Vec::with_capacity(count);
    for i in 0..count {
        let at = be32(bytes, 12 + 4 * i).ok_or_else(damaged)? as usize;
        fonts.push(parse_sfnt_at(bytes, at).map_err(|e| format!("\"{name}\" {e}"))?);
    }
    let dir = unique_output_dir(input, out_dir, "fonts");
    fs::create_dir_all(&dir).map_err(save_err)?;
    let written = (|| {
        let mut total = 0u64;
        let mut ext = "";
        for (i, font) in fonts.iter().enumerate() {
            let (e, data) = encode(font, format).map_err(|e| format!("\"{name}\" {e}"))?;
            ext = e;
            let face = face_name(font).unwrap_or_else(|| format!("{} {}", input.file_stem().and_then(|s| s.to_str()).unwrap_or("Font"), i + 1));
            fs::write(named_output_path(&dir, &face, Some(e)), &data).map_err(save_err)?;
            total += data.len() as u64;
        }
        Ok::<_, String>((total, ext))
    })();
    let (total, ext) = written.inspect_err(|_| {
        let _ = fs::remove_dir_all(&dir);
    })?;
    Ok(Converted {
        path: dir.to_string_lossy().into_owned(),
        pages: 0,
        sizes: Some((bytes.len() as u64, total)),
        note: Some(format!("{count} fonts → {}", ext.to_uppercase())),
    })
}

/// A font's full name ("Helvetica Neue Bold"), safe as a file name
fn face_name(font: &Font) -> Option<String> {
    let names = names(font);
    let full = names.full.or_else(|| Some(format!("{} {}", names.family?, names.style.unwrap_or_default())))?;
    let safe: String = full.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect();
    let safe = safe.trim().trim_matches('.').to_string();
    (!safe.is_empty()).then_some(safe)
}

#[derive(Default)]
struct Names {
    family: Option<String>,
    style: Option<String>,
    version: Option<String>,
    full: Option<String>,
}

/// The names a font gives itself (from its `name` table)
fn names(font: &Font) -> Names {
    let sfnt = write_sfnt(font);
    let Ok(face) = ttf_parser::Face::parse(&sfnt, 0) else { return Names::default() };
    let get = |id: u16| face.names().into_iter().filter(|n| n.name_id == id).find_map(|n| n.to_string()).filter(|s| !s.trim().is_empty());
    use ttf_parser::name_id;
    Names { family: get(name_id::FAMILY), style: get(name_id::SUBFAMILY), version: get(name_id::VERSION), full: get(name_id::FULL_NAME) }
}

/// The tables of a TTF, OTF, WOFF or WOFF2 file
pub(crate) fn read(bytes: &[u8]) -> Result<Font, String> {
    match kind(bytes) {
        Some(Kind::Sfnt) => parse_sfnt(bytes),
        Some(Kind::Woff) => parse_sfnt(&wuff::decompress_woff1(bytes).map_err(|e| format!("is a damaged WOFF font ({e:?})"))?),
        Some(Kind::Woff2) => parse_sfnt(&wuff::decompress_woff2(bytes).map_err(|e| format!("is a damaged WOFF2 font ({e:?})"))?),
        Some(Kind::Collection) => Err("is a font collection (.ttc); flipfile converts single fonts".into()),
        Some(Kind::Eot) => parse_sfnt(&eot_font_data(bytes)?),
        None => Err("is not a font".into()),
    }
}

/// The font inside an EOT file: its last `FontDataSize` bytes, unscrambled
fn eot_font_data(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || "is a damaged EOT font".to_string();
    let data_size = le32(bytes, 4).ok_or_else(bad)? as usize;
    let flags = le32(bytes, 12).ok_or_else(bad)?;
    if flags & 0x4 != 0 {
        return Err("is a compressed EOT font (MicroType Express); flipfile reads uncompressed ones".into());
    }
    let data = bytes.get(bytes.len().checked_sub(data_size).ok_or_else(bad)?..).ok_or_else(bad)?;
    // TTEMBED_XORENCRYPTDATA: every byte XORed with 0x50
    Ok(if flags & 0x1000_0000 != 0 { data.iter().map(|b| b ^ 0x50).collect() } else { data.to_vec() })
}

pub(crate) fn parse_sfnt(bytes: &[u8]) -> Result<Font, String> {
    parse_sfnt_at(bytes, 0)
}

/// The font whose table directory starts at `start` (0, or one of a collection's)
fn parse_sfnt_at(bytes: &[u8], start: usize) -> Result<Font, String> {
    let bad = || "is a damaged font".to_string();
    let flavor = be32(bytes, start).ok_or_else(bad)?;
    let count = be16(bytes, start + 4).ok_or_else(bad)? as usize;
    let mut tables = Vec::with_capacity(count);
    for i in 0..count {
        let at = start + 12 + i * 16;
        let (t, offset, length) = (be32(bytes, at).ok_or_else(bad)?, be32(bytes, at + 8).ok_or_else(bad)?, be32(bytes, at + 12).ok_or_else(bad)?);
        let data = bytes.get(offset as usize..offset as usize + length as usize).ok_or_else(bad)?;
        tables.push((t, data.to_vec()));
    }
    tables.sort_by_key(|(t, _)| *t);
    tables.dedup_by_key(|(t, _)| *t);
    if tables.is_empty() {
        return Err(bad());
    }
    Ok(Font { flavor: if flavor == tag(b"true") { TRUETYPE } else { flavor }, tables })
}

fn checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    for chunk in data.chunks(4) {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum = sum.wrapping_add(u32::from_be_bytes(word));
    }
    sum
}

/// The sfnt header's binary-search fields for `count` tables
fn search_fields(count: u16) -> (u16, u16, u16) {
    let mut selector = 0u16;
    while (2u32 << selector) <= count as u32 {
        selector += 1;
    }
    let range = (1u16 << selector) * 16;
    (range, selector, count * 16 - range)
}

fn pad4(n: usize) -> usize {
    (n + 3) & !3
}

/// A TTF or OTF file: the tables sorted by tag, each on a 4-byte boundary, with their
/// checksums and `head`'s whole-font checksum adjustment
pub(crate) fn write_sfnt(font: &Font) -> Vec<u8> {
    let count = font.tables.len() as u16;
    let (range, selector, shift) = search_fields(count);
    let mut out = Vec::new();
    out.extend_from_slice(&font.flavor.to_be_bytes());
    for v in [count, range, selector, shift] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    let mut offset = 12 + 16 * font.tables.len();
    let mut head_at = None;
    for (t, data) in &font.tables {
        let mut data = data.clone();
        if *t == tag(b"head") && data.len() >= 12 {
            data[8..12].fill(0); // checksums are taken with the adjustment zeroed
            head_at = Some(offset);
        }
        out.extend_from_slice(&t.to_be_bytes());
        out.extend_from_slice(&checksum(&data).to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        offset += pad4(data.len());
    }
    for (t, data) in &font.tables {
        let start = out.len();
        out.extend_from_slice(data);
        if *t == tag(b"head") && data.len() >= 12 {
            out[start + 8..start + 12].fill(0);
        }
        out.resize(pad4(out.len()), 0);
    }
    if let Some(at) = head_at {
        let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[at + 8..at + 12].copy_from_slice(&adjustment.to_be_bytes());
    }
    out
}

/// An EOT file (version 2.1, uncompressed): the font's names, the metrics Internet
/// Explorer checks from `OS/2` and `head`, then the TTF itself. EOT holds TrueType
/// outlines only.
pub(crate) fn write_eot(font: &Font) -> Result<Vec<u8>, String> {
    if font.flavor == OTTO {
        return Err("has PostScript outlines; EOT holds TrueType fonts only".into());
    }
    let sfnt = write_sfnt(font);
    let table = |t: &[u8; 4]| font.tables.iter().find(|(x, _)| *x == tag(t)).map(|(_, d)| d.as_slice());
    let os2 = table(b"OS/2").unwrap_or(&[]);
    let head_adjustment = parse_sfnt(&sfnt).ok().and_then(|f| f.tables.iter().find(|(t, _)| *t == tag(b"head")).and_then(|(_, d)| be32(d, 8))).unwrap_or(0);
    let os2_32 = |at: usize| be32(os2, at).unwrap_or(0);
    let names = names(font);

    let mut out = Vec::new();
    let push32 = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    let push16 = |out: &mut Vec<u8>, v: u16| out.extend_from_slice(&v.to_le_bytes());
    push32(&mut out, 0); // EOTSize, filled in below
    push32(&mut out, sfnt.len() as u32);
    push32(&mut out, 0x0002_0001);
    push32(&mut out, 0); // flags: neither compressed nor scrambled
    let mut panose = [0u8; 10];
    if let Some(p) = os2.get(32..42) {
        panose.copy_from_slice(p);
    }
    out.extend_from_slice(&panose);
    out.push(1); // DEFAULT_CHARSET
    out.push((be16(os2, 62).unwrap_or(0) & 1) as u8); // fsSelection's italic bit
    push32(&mut out, u32::from(be16(os2, 4).unwrap_or(400)));
    push16(&mut out, be16(os2, 8).unwrap_or(0)); // fsType: the embedding permissions
    push16(&mut out, 0x504C);
    for at in [42, 46, 50, 54] {
        push32(&mut out, os2_32(at)); // Unicode ranges
    }
    let code_pages = be16(os2, 0).unwrap_or(0) >= 1;
    for at in [78, 82] {
        push32(&mut out, if code_pages { os2_32(at) } else { 0 });
    }
    push32(&mut out, head_adjustment);
    for _ in 0..4 {
        push32(&mut out, 0); // reserved
    }
    push16(&mut out, 0); // padding
    for name in [&names.family, &names.style, &names.version, &names.full] {
        let utf16: Vec<u8> = name.as_deref().unwrap_or("").encode_utf16().flat_map(u16::to_le_bytes).collect();
        push16(&mut out, utf16.len() as u16);
        out.extend_from_slice(&utf16);
        push16(&mut out, 0); // padding before the next
    }
    push16(&mut out, 0); // no root string: any site may use the font
    out.extend_from_slice(&sfnt);
    let size = out.len() as u32;
    out[..4].copy_from_slice(&size.to_le_bytes());
    Ok(out)
}

/// A WOFF 1.0 file: each table compressed with zlib where that makes it smaller
pub(crate) fn write_woff(font: &Font) -> Vec<u8> {
    use std::io::Write;
    let sfnt = write_sfnt(font);
    // The tables as the sfnt holds them (checksums and head's adjustment included)
    let tables = parse_sfnt(&sfnt).map(|f| f.tables).unwrap_or_else(|_| font.tables.clone());
    let count = tables.len();
    let mut directory = Vec::new();
    let mut data = Vec::new();
    let data_start = 44 + 20 * count;
    for (t, table) in &tables {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        let _ = z.write_all(table);
        let compressed = z.finish().unwrap_or_default();
        let stored: &[u8] = if !compressed.is_empty() && compressed.len() < table.len() { &compressed } else { table };
        directory.extend_from_slice(&t.to_be_bytes());
        directory.extend_from_slice(&((data_start + data.len()) as u32).to_be_bytes());
        directory.extend_from_slice(&(stored.len() as u32).to_be_bytes());
        directory.extend_from_slice(&(table.len() as u32).to_be_bytes());
        directory.extend_from_slice(&checksum(table).to_be_bytes());
        data.extend_from_slice(stored);
        data.resize(pad4(data.len()), 0);
    }
    let mut out = Vec::with_capacity(data_start + data.len());
    out.extend_from_slice(b"wOFF");
    out.extend_from_slice(&font.flavor.to_be_bytes());
    out.extend_from_slice(&((data_start + data.len()) as u32).to_be_bytes());
    out.extend_from_slice(&(count as u16).to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // reserved
    out.extend_from_slice(&(sfnt.len() as u32).to_be_bytes());
    out.extend_from_slice(&font_version(font).to_be_bytes());
    out.extend_from_slice(&[0; 12]); // no metadata
    out.extend_from_slice(&[0; 8]); // no private data
    out.extend_from_slice(&directory);
    out.extend_from_slice(&data);
    out
}

/// The font's major and minor version (from `head`), as WOFF headers repeat it
fn font_version(font: &Font) -> u32 {
    font.tables.iter().find(|(t, _)| *t == tag(b"head")).and_then(|(_, d)| be32(d, 4)).unwrap_or(0x0001_0000)
}

/// The 63 tags WOFF2 names with one byte
const KNOWN_TAGS: [&[u8; 4]; 63] = [
    b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post", b"cvt ", b"fpgm", b"glyf", b"loca", b"prep",
    b"CFF ", b"VORG", b"EBDT", b"EBLC", b"gasp", b"hdmx", b"kern", b"LTSH", b"PCLT", b"VDMX", b"vhea", b"vmtx", b"BASE",
    b"GDEF", b"GPOS", b"GSUB", b"EBSC", b"JSTF", b"MATH", b"CBDT", b"CBLC", b"COLR", b"CPAL", b"SVG ", b"sbix", b"acnt",
    b"avar", b"bdat", b"bloc", b"bsln", b"cvar", b"fdsc", b"feat", b"fmtx", b"fvar", b"gvar", b"hsty", b"just", b"lcar",
    b"mort", b"morx", b"opbd", b"prop", b"trak", b"Zapf", b"Silf", b"Glat", b"Gloc", b"Feat", b"Sill",
];

fn base128(mut n: u32, out: &mut Vec<u8>) {
    let mut bytes = vec![(n & 0x7F) as u8];
    n >>= 7;
    while n > 0 {
        bytes.push((n & 0x7F) as u8 | 0x80);
        n >>= 7;
    }
    bytes.reverse();
    out.extend_from_slice(&bytes);
}

/// A WOFF2 file: all tables in one Brotli stream, TrueType outlines transformed
pub(crate) fn write_woff2(font: &Font) -> Vec<u8> {
    let sfnt = write_sfnt(font);
    let tables = parse_sfnt(&sfnt).map(|f| f.tables).unwrap_or_else(|_| font.tables.clone());
    // glyf and loca rewritten as streams when they can be (loca then holds nothing)
    let transformed = glyf::transform(&tables);

    let mut directory = Vec::new();
    let mut stream = Vec::new();
    // Tag order, except that a transformed loca must come right after glyf
    let mut order: Vec<&(u32, Vec<u8>)> = tables.iter().filter(|(t, _)| transformed.is_none() || *t != tag(b"loca")).collect();
    if transformed.is_some()
        && let (Some(g), Some(l)) = (order.iter().position(|(t, _)| *t == tag(b"glyf")), tables.iter().find(|(t, _)| *t == tag(b"loca")))
    {
        order.insert(g + 1, l);
    }
    for (t, table) in order {
        let bytes = t.to_be_bytes();
        let known = KNOWN_TAGS.iter().position(|k| **k == bytes);
        let is_glyf_loca = *t == tag(b"glyf") || *t == tag(b"loca");
        // Transform versions: 0 is the transform for glyf/loca and "none" for everything
        // else; 3 is "none" for glyf/loca
        let version: u8 = if is_glyf_loca && transformed.is_none() { 3 } else { 0 };
        directory.push((known.unwrap_or(63) as u8) | (version << 6));
        if known.is_none() {
            directory.extend_from_slice(&bytes);
        }
        base128(table.len() as u32, &mut directory);
        match (&transformed, *t) {
            (Some(g), t) if t == tag(b"glyf") => {
                base128(g.len() as u32, &mut directory);
                stream.extend_from_slice(g);
            }
            (Some(_), t) if t == tag(b"loca") => base128(0, &mut directory),
            _ => stream.extend_from_slice(table),
        }
    }
    let compressed = brotli_compress(&stream);

    let header_len = 48 + directory.len();
    let total = pad4(header_len + compressed.len());
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"wOF2");
    out.extend_from_slice(&font.flavor.to_be_bytes());
    out.extend_from_slice(&(total as u32).to_be_bytes());
    out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(sfnt.len() as u32).to_be_bytes());
    out.extend_from_slice(&(compressed.len() as u32).to_be_bytes());
    out.extend_from_slice(&font_version(font).to_be_bytes());
    out.extend_from_slice(&[0; 12]); // no metadata
    out.extend_from_slice(&[0; 8]); // no private data
    out.extend_from_slice(&directory);
    out.extend_from_slice(&compressed);
    out.resize(total, 0);
    out
}

/// Brotli at its strongest, with the font mode (as Google's woff2 encoder uses)
fn brotli_compress(data: &[u8]) -> Vec<u8> {
    let params = brotli::enc::BrotliEncoderParams {
        quality: 11,
        lgwin: 24,
        mode: brotli::enc::backward_references::BrotliEncoderMode::BROTLI_MODE_FONT,
        size_hint: data.len(),
        ..Default::default()
    };
    let mut out = Vec::new();
    let _ = brotli::BrotliCompress(&mut std::io::Cursor::new(data), &mut out, &params);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A real TrueType font: the ones Upscale Text uses (fetched with the models), or
    /// none, and the test is skipped
    fn sample_ttf() -> Option<Vec<u8>> {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("models/fonts");
        ["DejaVuSans-Regular.ttf", "Inter-Regular.ttf", "Carlito-Regular.ttf"].iter().find_map(|f| fs::read(dir.join(f)).ok())
    }

    fn sample_otf() -> Option<Vec<u8>> {
        ["/System/Library/Fonts/Supplemental/NotoSansJavanese-Regular.otf", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"]
            .iter()
            .find_map(|f| fs::read(f).ok())
            .filter(|b| kind(b) == Some(Kind::Sfnt))
    }

    fn same_tables(a: &Font, b: &Font) {
        assert_eq!(a.flavor, b.flavor);
        assert_eq!(a.tables.len(), b.tables.len());
        for ((ta, da), (tb, db)) in a.tables.iter().zip(&b.tables) {
            assert_eq!(ta, tb);
            if *ta == tag(b"head") {
                assert_eq!(da[..8], db[..8]);
                assert_eq!(da[12..], db[12..]);
            } else {
                assert_eq!(da, db, "{}", String::from_utf8_lossy(&ta.to_be_bytes()));
            }
        }
    }

    #[test]
    fn every_format_round_trips() {
        for bytes in [sample_ttf(), sample_otf()].into_iter().flatten() {
            let font = read(&bytes).unwrap();
            let sfnt = write_sfnt(&font);
            assert_eq!(checksum(&sfnt), 0xB1B0_AFBA, "whole-font checksum");
            same_tables(&read(&sfnt).unwrap(), &font);

            let woff = write_woff(&font);
            assert_eq!(kind(&woff), Some(Kind::Woff));
            same_tables(&read(&woff).unwrap(), &font);

            let woff2 = write_woff2(&font);
            assert_eq!(kind(&woff2), Some(Kind::Woff2));
            let back = read(&woff2).unwrap();
            // glyf and loca come back rebuilt (same outlines, possibly other padding)
            for (t, data) in &font.tables {
                if *t == tag(b"glyf") || *t == tag(b"loca") || *t == tag(b"head") {
                    continue;
                }
                assert_eq!(&back.tables.iter().find(|(b, _)| b == t).unwrap().1, data);
            }
            assert!(woff2.len() < woff.len() && woff.len() < sfnt.len(), "{} < {} < {}", woff2.len(), woff.len(), sfnt.len());
            println!("sfnt {} woff {} woff2 {}", sfnt.len(), woff.len(), woff2.len());
        }
    }

    /// Every glyph's outline, as drawing commands
    fn outlines(bytes: &[u8]) -> Vec<String> {
        struct Pen(String);
        impl ttf_parser::OutlineBuilder for Pen {
            fn move_to(&mut self, x: f32, y: f32) {
                self.0 += &format!("M{x} {y}");
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.0 += &format!("L{x} {y}");
            }
            fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
                self.0 += &format!("Q{a} {b} {x} {y}");
            }
            fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
                self.0 += &format!("C{a} {b} {c} {d} {x} {y}");
            }
            fn close(&mut self) {
                self.0 += "Z";
            }
        }
        let face = ttf_parser::Face::parse(bytes, 0).unwrap();
        (0..face.number_of_glyphs())
            .map(|g| {
                let mut pen = Pen(String::new());
                let bbox = face.outline_glyph(ttf_parser::GlyphId(g), &mut pen);
                format!("{bbox:?}{}", pen.0)
            })
            .collect()
    }

    #[test]
    fn woff2_keeps_every_outline() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("models/fonts");
        // Hinted (DejaVu, Liberation), overlapping contours (Noto), composites (Inter)
        for name in ["DejaVuSans-Regular.ttf", "NotoSans-Regular.ttf", "Inter-Regular.ttf", "LiberationMono-Regular.ttf"] {
            let path = dir.join(name);
            let Ok(ttf) = fs::read(&path) else { continue };
            let font = read(&ttf).unwrap();
            assert!(glyf::transform(&font.tables).is_some(), "{path:?}: TrueType outlines are transformed");
            let woff2 = write_woff2(&font);
            let back = write_sfnt(&read(&woff2).unwrap());
            assert_eq!(outlines(&back), outlines(&ttf), "{path:?}");
            println!("{:?}: {} -> woff2 {}", path.file_name().unwrap(), ttf.len(), woff2.len());
        }
    }

    #[test]
    fn eot_round_trips() {
        let Some(ttf) = sample_ttf() else { return };
        let font = read(&ttf).unwrap();
        let eot = write_eot(&font).unwrap();
        assert_eq!(kind(&eot), Some(Kind::Eot));
        assert_eq!(u32::from_le_bytes(eot[..4].try_into().unwrap()) as usize, eot.len());
        same_tables(&read(&eot).unwrap(), &font);
        // Scrambled EOT (what some tools write) reads the same
        let mut scrambled = eot.clone();
        let data_size = u32::from_le_bytes(eot[4..8].try_into().unwrap()) as usize;
        scrambled[12..16].copy_from_slice(&0x1000_0000u32.to_le_bytes());
        let start = scrambled.len() - data_size;
        scrambled[start..].iter_mut().for_each(|b| *b ^= 0x50);
        same_tables(&read(&scrambled).unwrap(), &font);
        let mut compressed = eot.clone();
        compressed[12..16].copy_from_slice(&4u32.to_le_bytes());
        assert!(read(&compressed).unwrap_err().contains("compressed"));
        if let Some(otf) = sample_otf() {
            assert!(write_eot(&read(&otf).unwrap()).unwrap_err().contains("TrueType"));
        }
    }

    /// A collection of `fonts`, as .ttc files hold them
    fn collection(fonts: &[Vec<u8>]) -> Vec<u8> {
        let mut out = b"ttcf".to_vec();
        out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        out.extend_from_slice(&(fonts.len() as u32).to_be_bytes());
        let mut base = 12 + 4 * fonts.len();
        let mut body = Vec::new();
        for sfnt in fonts {
            out.extend_from_slice(&(base as u32).to_be_bytes());
            let mut sfnt = sfnt.clone();
            for i in 0..be16(&sfnt, 4).unwrap() as usize {
                let at = 12 + 16 * i + 8;
                let offset = be32(&sfnt, at).unwrap() + base as u32;
                sfnt[at..at + 4].copy_from_slice(&offset.to_be_bytes());
            }
            base += sfnt.len();
            body.extend_from_slice(&sfnt);
        }
        out.extend_from_slice(&body);
        out
    }

    #[test]
    fn collections_give_each_font() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("models/fonts");
        let fonts: Vec<Vec<u8>> = ["DejaVuSans-Regular.ttf", "Inter-Regular.ttf"].iter().filter_map(|f| fs::read(dir.join(f)).ok()).collect();
        if fonts.len() < 2 {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("flipfile-ttc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let input = tmp.join("Pair.ttc");
        fs::write(&input, collection(&fonts)).unwrap();
        let out = convert_collection(&input, &fs::read(&input).unwrap(), "woff2", None).unwrap();
        assert_eq!(PathBuf::from(&out.path), tmp.join("Pair_fonts"));
        assert_eq!(out.note.as_deref(), Some("2 fonts → WOFF2"));
        let mut names: Vec<String> = fs::read_dir(&out.path).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        assert_eq!(names, ["DejaVu Sans.woff2", "Inter Regular.woff2"]);
        let back = read(&fs::read(tmp.join("Pair_fonts/Inter Regular.woff2")).unwrap()).unwrap();
        assert_eq!(write_sfnt(&back).len(), write_sfnt(&read(&fonts[1]).unwrap()).len());
        // A real one, where the system has it
        let helvetica = Path::new("/System/Library/Fonts/Helvetica.ttc");
        if helvetica.exists() {
            let out = convert_font(helvetica, "font-desktop", Some(&tmp)).unwrap();
            assert!(fs::read_dir(&out.path).unwrap().count() >= 4, "{:?}", out.note);
        }
    }

    #[test]
    fn converts_files() {
        let Some(ttf) = sample_ttf() else { return };
        let dir = std::env::temp_dir().join(format!("flipfile-fonts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("Brand Sans.ttf");
        fs::write(&input, &ttf).unwrap();
        let woff2 = convert_font(&input, "woff2", None).unwrap();
        assert_eq!(PathBuf::from(&woff2.path), dir.join("Brand Sans.woff2"));
        assert_eq!(woff2.note.as_deref(), Some("TTF → WOFF2"));
        let back = convert_font(Path::new(&woff2.path), "font-desktop", None).unwrap();
        assert_eq!(PathBuf::from(&back.path), dir.join("Brand Sans_2.ttf"));
        assert!(convert_font(&input, "font-desktop", None).err().unwrap().contains("already TTF"));
        fs::write(dir.join("fake.ttf"), b"not a font at all").unwrap();
        assert!(convert_font(&dir.join("fake.ttf"), "woff", None).err().unwrap().contains("not a font"));
    }
}
