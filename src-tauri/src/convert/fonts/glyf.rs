// WOFF2's transform of TrueType outlines (W3C WOFF2 §5.1): the glyphs of `glyf` split
// into streams of like values (contour counts, point counts, flags, coordinates,
// components, boxes, instructions), coordinates packed as "triplets". Brotli then
// compresses each kind of value with its own kind, which is where most of WOFF2's gain
// over WOFF comes from. `loca` is left out: the reader rebuilds it.
//
// Encoded as Google's reference encoder does. Anything unusual about a font (a glyph
// that doesn't parse) makes `transform` return `None`, and the tables
// are then stored as they are, which every reader also accepts.

use super::tag;

fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn table<'a>(tables: &'a [(u32, Vec<u8>)], name: &[u8; 4]) -> Option<&'a [u8]> {
    tables.iter().find(|(t, _)| *t == tag(name)).map(|(_, d)| d.as_slice())
}

/// WOFF2's variable-length 16-bit number
fn u255(value: u16, out: &mut Vec<u8>) {
    match value {
        0..253 => out.push(value as u8),
        253..506 => out.extend_from_slice(&[255, (value - 253) as u8]),
        506..762 => out.extend_from_slice(&[254, (value - 506) as u8]),
        _ => {
            out.push(253);
            out.extend_from_slice(&value.to_be_bytes());
        }
    }
}

#[derive(Default)]
struct Streams {
    n_contour: Vec<u8>,
    n_points: Vec<u8>,
    flags: Vec<u8>,
    glyphs: Vec<u8>,
    composites: Vec<u8>,
    bbox_bitmap: Vec<u8>,
    bboxes: Vec<u8>,
    instructions: Vec<u8>,
    /// Simple glyphs drawn with overlapping contours (OVERLAP_SIMPLE), one bit each
    overlap: Vec<u8>,
    overlaps: bool,
}

/// The transformed `glyf` table, or `None` to store `glyf` and `loca` as they are
pub(super) fn transform(tables: &[(u32, Vec<u8>)]) -> Option<Vec<u8>> {
    let glyf = table(tables, b"glyf")?;
    let loca = table(tables, b"loca")?;
    let head = table(tables, b"head")?;
    let maxp = table(tables, b"maxp")?;
    let index_format = be16(head, 50)?;
    let num_glyphs = be16(maxp, 4)? as usize;
    if index_format > 1 || num_glyphs == 0 {
        return None;
    }
    let offset = |i: usize| -> Option<usize> {
        if index_format == 0 { be16(loca, i * 2).map(|o| o as usize * 2) } else { be32(loca, i * 4).map(|o| o as usize) }
    };

    let mut s = Streams { bbox_bitmap: vec![0; num_glyphs.div_ceil(32) * 4], overlap: vec![0; num_glyphs.div_ceil(8)], ..Default::default() };
    for i in 0..num_glyphs {
        let (start, end) = (offset(i)?, offset(i + 1)?);
        if end < start || end > glyf.len() {
            return None;
        }
        let glyph = &glyf[start..end];
        if glyph.is_empty() {
            s.n_contour.extend_from_slice(&0i16.to_be_bytes());
            continue;
        }
        let contours = be16(glyph, 0)? as i16;
        s.n_contour.extend_from_slice(&contours.to_be_bytes());
        if contours > 0 {
            simple(glyph, contours as usize, i, &mut s)?;
        } else if contours == -1 {
            composite(glyph, i, &mut s)?;
        } else {
            // A glyph with a header and no contours can't be written as one
            return None;
        }
    }

    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_be_bytes()); // reserved
    out.extend_from_slice(&u16::from(s.overlaps).to_be_bytes()); // option flags: the overlap bitmap follows
    out.extend_from_slice(&(num_glyphs as u16).to_be_bytes());
    out.extend_from_slice(&index_format.to_be_bytes());
    let bbox_len = s.bbox_bitmap.len() + s.bboxes.len();
    for len in [s.n_contour.len(), s.n_points.len(), s.flags.len(), s.glyphs.len(), s.composites.len(), bbox_len, s.instructions.len()] {
        out.extend_from_slice(&(len as u32).to_be_bytes());
    }
    for stream in [&s.n_contour, &s.n_points, &s.flags, &s.glyphs, &s.composites, &s.bbox_bitmap, &s.bboxes, &s.instructions] {
        out.extend_from_slice(stream);
    }
    if s.overlaps {
        out.extend_from_slice(&s.overlap);
    }
    Some(out)
}

fn explicit_bbox(glyph: &[u8], index: usize, s: &mut Streams) -> Option<()> {
    s.bbox_bitmap[index >> 3] |= 0x80 >> (index & 7);
    s.bboxes.extend_from_slice(glyph.get(2..10)?);
    Some(())
}

fn simple(glyph: &[u8], contours: usize, index: usize, s: &mut Streams) -> Option<()> {
    // End points, then the instructions
    let mut at = 10;
    let mut previous: i32 = -1;
    for _ in 0..contours {
        let end = be16(glyph, at)? as i32;
        if end < previous {
            return None;
        }
        u255((end - previous) as u16, &mut s.n_points);
        previous = end;
        at += 2;
    }
    let points = (previous + 1) as usize;
    let instruction_len = be16(glyph, at)? as usize;
    at += 2;
    let instructions = glyph.get(at..at + instruction_len)?;
    at += instruction_len;

    // Flags, expanded
    let mut flags = Vec::with_capacity(points);
    while flags.len() < points {
        let flag = *glyph.get(at)?;
        at += 1;
        if flag & 0x40 != 0 && flags.is_empty() {
            s.overlap[index >> 3] |= 0x80 >> (index & 7);
            s.overlaps = true;
        }
        flags.push(flag);
        if flag & 0x08 != 0 {
            let repeat = *glyph.get(at)?;
            at += 1;
            for _ in 0..repeat {
                flags.push(flag);
            }
        }
    }
    flags.truncate(points);

    // Coordinates are already deltas from the point before
    let mut read_axis = |short: u8, same: u8| -> Option<Vec<i32>> {
        let mut values = Vec::with_capacity(points);
        for &flag in &flags {
            let value = if flag & short != 0 {
                let v = *glyph.get(at)? as i32;
                at += 1;
                if flag & same != 0 { v } else { -v }
            } else if flag & same != 0 {
                0
            } else {
                let v = be16(glyph, at)? as i16 as i32;
                at += 2;
                v
            };
            values.push(value);
        }
        Some(values)
    };
    let dx = read_axis(0x02, 0x10)?;
    let dy = read_axis(0x04, 0x20)?;

    let (mut x, mut y) = (0i32, 0i32);
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for i in 0..points {
        triplet(flags[i] & 0x01 != 0, dx[i], dy[i], s)?;
        x += dx[i];
        y += dy[i];
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    u255(instruction_len as u16, &mut s.glyphs);
    s.instructions.extend_from_slice(instructions);

    // The box is written only when it isn't the one the points give
    let stored: Vec<i32> = (0..4).map(|k| be16(glyph, 2 + k * 2).map(|v| v as i16 as i32)).collect::<Option<_>>()?;
    if points == 0 || stored != [min_x, min_y, max_x, max_y] {
        explicit_bbox(glyph, index, s)?;
    }
    Some(())
}

/// One point's move, packed as the reference encoder packs it
fn triplet(on_curve: bool, x: i32, y: i32, s: &mut Streams) -> Option<()> {
    let on = if on_curve { 0u8 } else { 128 };
    let (ax, ay) = (x.unsigned_abs(), y.unsigned_abs());
    let x_sign = if x < 0 { 0 } else { 1 };
    let y_sign = if y < 0 { 0 } else { 1 };
    let xy_signs = x_sign + 2 * y_sign;
    if ax > 0xFFFF || ay > 0xFFFF {
        return None;
    }
    if x == 0 && ay < 1280 {
        s.flags.push(on + ((ay & 0xF00) >> 7) as u8 + y_sign);
        s.glyphs.push((ay & 0xFF) as u8);
    } else if y == 0 && ax < 1280 {
        s.flags.push(on + 10 + ((ax & 0xF00) >> 7) as u8 + x_sign);
        s.glyphs.push((ax & 0xFF) as u8);
    } else if ax < 65 && ay < 65 {
        s.flags.push(on + 20 + ((ax - 1) & 0x30) as u8 + (((ay - 1) & 0x30) >> 2) as u8 + xy_signs);
        s.glyphs.push(((((ax - 1) & 0xF) << 4) | ((ay - 1) & 0xF)) as u8);
    } else if ax < 769 && ay < 769 {
        s.flags.push(on + 84 + 12 * (((ax - 1) & 0x300) >> 8) as u8 + (((ay - 1) & 0x300) >> 6) as u8 + xy_signs);
        s.glyphs.push(((ax - 1) & 0xFF) as u8);
        s.glyphs.push(((ay - 1) & 0xFF) as u8);
    } else if ax < 4096 && ay < 4096 {
        s.flags.push(on + 120 + xy_signs);
        s.glyphs.push((ax >> 4) as u8);
        s.glyphs.push((((ax & 0xF) << 4) | (ay >> 8)) as u8);
        s.glyphs.push((ay & 0xFF) as u8);
    } else {
        s.flags.push(on + 124 + xy_signs);
        s.glyphs.extend_from_slice(&[(ax >> 8) as u8, (ax & 0xFF) as u8, (ay >> 8) as u8, (ay & 0xFF) as u8]);
    }
    Some(())
}

fn composite(glyph: &[u8], index: usize, s: &mut Streams) -> Option<()> {
    const ARGS_ARE_WORDS: u16 = 0x0001;
    const HAVE_SCALE: u16 = 0x0008;
    const MORE: u16 = 0x0020;
    const XY_SCALE: u16 = 0x0040;
    const TWO_BY_TWO: u16 = 0x0080;
    const HAVE_INSTRUCTIONS: u16 = 0x0100;
    let mut at = 10;
    let mut instructions = false;
    loop {
        let flags = be16(glyph, at)?;
        let mut len = 4 + if flags & ARGS_ARE_WORDS != 0 { 4 } else { 2 };
        len += if flags & HAVE_SCALE != 0 {
            2
        } else if flags & XY_SCALE != 0 {
            4
        } else if flags & TWO_BY_TWO != 0 {
            8
        } else {
            0
        };
        glyph.get(at..at + len)?;
        at += len;
        instructions |= flags & HAVE_INSTRUCTIONS != 0;
        if flags & MORE == 0 {
            break;
        }
    }
    s.composites.extend_from_slice(&glyph[10..at]);
    if instructions {
        let len = be16(glyph, at)? as usize;
        let code = glyph.get(at + 2..at + 2 + len)?;
        u255(len as u16, &mut s.glyphs);
        s.instructions.extend_from_slice(code);
    }
    // Composite glyphs always carry their box
    explicit_bbox(glyph, index, s)
}
