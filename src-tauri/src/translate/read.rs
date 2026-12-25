// Reading a page: its characters with where, how and by which object each is drawn, the
// lines and boxes around them, and the pieces of lines ("segments") they make.
//
// Everything is in the page's own points, y going up, as PDFium gives it.

use std::collections::HashMap;

use pdfium_render::prelude::*;

/// A character as drawn
#[derive(Clone, Debug)]
pub struct Char {
    pub text: String,
    pub x0: f32,
    pub x1: f32,
    /// The baseline it belongs to; a superscript's is its line's, `drawn` its own
    pub y: f32,
    pub drawn: f32,
    /// The ink, bottom and top
    pub low: f32,
    pub high: f32,
    pub size: f32,
    pub kind: Kind,
    /// The installed font closest to the one it is drawn in
    pub font: String,
    pub bold: bool,
    pub italic: bool,
    pub color: [u8; 3],
    /// Which of the page's texts draws it (none inside a group, which is left alone)
    pub object: Option<usize>,
    pub link: Option<usize>,
    pub underline: bool,
    /// The colour behind it, and which box draws that
    pub back: Option<(Back, usize)>,
    /// Part of a formula, or raised or lowered: kept as drawn
    pub atom: bool,
    /// The stacked formula (a fraction, a root) it is part of
    pub stack: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Serif,
    Sans,
    Mono,
}

/// A coloured box around some words of a line, as inline code has it: how far it reaches
/// below and above the baseline, in twentieths of the text's size
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Back {
    pub color: [u8; 3],
    pub below: i32,
    pub above: i32,
}

/// A text the page draws: where it begins, how it is scaled, its size
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    x: f32,
    y: f32,
    scale: f32,
    size: f32,
}

/// A thin line: an underline, a table's rule, a fraction's bar
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub area: Area,
    /// Which of the page's paths draws it
    pub object: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub l: f32,
    pub b: f32,
    pub r: f32,
    pub t: f32,
}

/// A fraction or a root, kept in one piece
#[derive(Clone, Debug)]
pub struct Stack {
    pub area: Area,
    pub size: f32,
    pub rules: Vec<usize>,
}

pub struct Page {
    pub width: f32,
    pub chars: Vec<Char>,
    /// The characters in reading order; None is a space
    pub order: Vec<Option<usize>>,
    pub rules: Vec<Rule>,
    pub boxes: Vec<Area>,
    pub stacks: Vec<Stack>,
    /// What the page draws, to match with its instructions (content.rs)
    pub shown: Vec<Shown>,
    pub paths: usize,
}

/// Fonts mathematics is set in
fn is_math(font: &str) -> bool {
    let f = font.to_lowercase();
    ["cmmi", "cmsy", "cmex", "msbm", "msam", "eufm", "mathi", "cambriamath", "cambria math"].iter().any(|m| f.contains(m))
        // (Symbol itself; "Apple Symbols" may set plain text)
        || matches!(f.rsplit('+').next(), Some("symbol" | "symbolmt" | "symbol,italic" | "symbolneu"))
        || f.find("cmr").is_some_and(|i| f[i + 3..].starts_with(|c: char| c.is_ascii_digit()))
        || f.find("stix").is_some_and(|i| f[i..].contains("math"))
}

fn kind_of(font: &str, fixed: bool, serif: bool) -> Kind {
    let f = font.to_lowercase();
    let has = |names: &[&str]| names.iter().any(|n| f.contains(n));
    if fixed || has(&["cour", "mono", "cmtt", "consol"]) {
        Kind::Mono
    } else if has(&["arial", "helv", "sans", "verdana", "inter", "roboto", "segoe", "franklin", "univers", "calibri", "carlito"]) {
        Kind::Sans
    } else if serif || has(&["times", "serif", "roman", "nimbusrom", "georgia", "garamond", "cmr", "cambria"]) {
        Kind::Serif
    } else {
        Kind::Sans
    }
}

/// The font to write in: the document's own where it is installed, or one like it
pub fn installed(font: &str, kind: Kind) -> String {
    use crate::office::{from_pdf::clean_font_name, typeset::has_font};
    let own = clean_font_name(font);
    if !own.is_empty() && has_font(&own) {
        return own;
    }
    let alike: &[&str] = match kind {
        Kind::Serif => &["Times New Roman", "Liberation Serif", "Tinos", "Nimbus Roman", "Noto Serif", "DejaVu Serif"],
        Kind::Sans => &["Arial", "Liberation Sans", "Arimo", "Helvetica", "Noto Sans", "DejaVu Sans"],
        Kind::Mono => &["Courier New", "Liberation Mono", "Cousine", "Menlo", "Noto Sans Mono", "DejaVu Sans Mono"],
    };
    // (a condensed look-alike for Calibri, which is narrower than Arial)
    let narrow = own == "Calibri" && has_font("Carlito");
    if narrow { "Carlito".into() } else { (*alike.iter().find(|f| has_font(f)).unwrap_or(&alike[0])).into() }
}

pub fn read(page: &PdfPage, links: &[Area]) -> Result<Page, String> {
    let (width, height) = (page.width().value, page.height().value);
    let text = page.text().map_err(|e| format!("a page's text could not be read ({e})"))?;

    // Which text draws each character, and the page's lines and boxes
    let mut drawn_by: HashMap<usize, usize> = HashMap::new();
    let (mut rules, mut boxes) = (vec![], vec![]);
    let (mut shown, mut paths) = (vec![], 0);
    let mut filled: Vec<(Area, [u8; 3], usize)> = vec![];
    for object in page.objects().iter() {
        if let Some(object) = object.as_text_object() {
            if let Ok(chars) = text.chars_for_object(object) {
                drawn_by.extend(chars.iter().map(|c| (c.index(), shown.len())));
            }
            let m = object.matrix().map_err(|e| e.to_string())?;
            shown.push(Shown { x: m.e(), y: m.f(), scale: m.a().hypot(m.b()), size: object.unscaled_font_size().value });
            continue;
        }
        let path = object.as_path_object();
        let number = paths;
        paths += usize::from(path.is_some());
        let Ok(bounds) = object.bounds() else { continue };
        let area = Area { l: bounds.left().value, b: bounds.bottom().value, r: bounds.right().value, t: bounds.top().value };
        let (w, h) = (area.r - area.l, area.t - area.b);
        if w > width * 0.9 && h > height * 0.9 {
            continue; // the page's background
        }
        if h <= 2.5 || w <= 2.5 {
            if path.is_some() {
                rules.push(Rule { area, object: number });
            }
            continue;
        }
        let plain = path.is_some_and(|p| !p.is_stroked().unwrap_or(true));
        match object.fill_color() {
            Ok(c) if plain && h < 40.0 => filled.push((area, [c.red(), c.green(), c.blue()], number)),
            _ => boxes.push(area),
        }
    }

    let mut fonts: HashMap<String, (Kind, String, bool)> = HashMap::new();
    let mut chars: Vec<Char> = vec![];
    let mut order: Vec<Option<usize>> = vec![];
    for c in text.chars().iter() {
        let value = c.unicode_value();
        let turned = c.angle_radians().is_ok_and(|a| a > 0.02 && a < 6.26);
        let hidden = matches!(c.render_mode(), Ok(PdfPageTextRenderMode::Invisible));
        if matches!(value, 10 | 13) || turned || hidden {
            order.push(None);
            continue;
        }
        if c.is_generated().unwrap_or(false) {
            if value == 32 {
                order.push(None);
            }
            continue;
        }
        let text = match value {
            // A hyphen PDFium takes for one that only breaks the word
            2 | 0xFFFE => SOFT_HYPHEN.to_string(),
            // Hyphens that only differ in where a line may break
            0x2010 | 0x2011 => "-".into(),
            0xFB00 => "ff".into(),
            0xFB01 => "fi".into(),
            0xFB02 => "fl".into(),
            0xFB03 => "ffi".into(),
            0xFB04 => "ffl".into(),
            _ => char::from_u32(value).filter(|c| *c != '\0').map(String::from).unwrap_or_default(),
        };
        let (Ok((x, y)), Ok(loose)) = (c.origin(), c.loose_bounds()) else { continue };
        let size = c.scaled_font_size().value.abs();
        if text.is_empty() || !size.is_finite() || size < 0.5 {
            continue;
        }
        if text.chars().all(char::is_whitespace) {
            order.push(None);
            continue;
        }
        let name = c.font_name();
        let (kind, font, math) = fonts
            .entry(name.clone())
            .or_insert_with(|| {
                let kind = kind_of(&name, c.font_is_fixed_pitch(), c.font_is_serif());
                (kind, installed(&name, kind), is_math(&name))
            })
            .clone();
        let lower = name.to_lowercase();
        let heavy = ["bold", "black", "heavy", "demi"].iter().any(|w| lower.contains(w)) || lower.contains("medi") && !lower.contains("medium");
        let weight = matches!(
            c.font_weight(),
            Some(PdfFontWeight::Weight700Bold | PdfFontWeight::Weight800 | PdfFontWeight::Weight900)
        ) || matches!(c.font_weight(), Some(PdfFontWeight::Custom(w)) if w >= 650);
        let (low, high) = c.tight_bounds().map_or((y.value, y.value + size * 0.7), |b| (b.bottom().value, b.top().value));
        let (x0, x1) = (x.value, loose.right().value.max(x.value));
        let middle = (x0 + x1) / 2.0;
        let link = links.iter().position(|a| a.l - 1.0 <= middle && middle <= a.r + 1.0 && a.b - 1.0 <= y.value + size * 0.25 && y.value + size * 0.25 <= a.t + 1.0);
        order.push(Some(chars.len()));
        chars.push(Char {
            text,
            x0,
            x1,
            y: y.value,
            drawn: y.value,
            low,
            high,
            size,
            kind,
            font,
            bold: heavy || weight,
            italic: c.font_is_italic() || lower.contains("ital") || lower.contains("obliq"),
            color: c.fill_color().map_or([0; 3], |c| [c.red(), c.green(), c.blue()]),
            object: drawn_by.get(&c.index()).copied(),
            link,
            underline: false,
            back: None,
            atom: math,
            stack: None,
        });
    }
    // A box just around some words belongs to them; any other is part of the page
    for (area, color, number) in filled {
        let inside: Vec<usize> = (0..chars.len())
            .filter(|&i| {
                let c = &chars[i];
                let (x, y) = ((c.x0 + c.x1) / 2.0, c.y + c.size * 0.25);
                area.l < x && x < area.r && area.b < y && y < area.t
            })
            .collect();
        let tight = inside.first().zip(inside.last()).is_some_and(|(&a, &b)| {
            let (a, b) = (&chars[a], &chars[b]);
            (a.y - b.y).abs() < 1.0 && (a.x0 - area.l).abs() < a.size * 0.5 && (b.x1 - area.r).abs() < a.size * 0.5 && area.t - area.b < a.size * 2.0
        });
        if !tight {
            boxes.push(area);
            continue;
        }
        for i in inside {
            let c = &mut chars[i];
            let part = |d: f32| (d / c.size * 20.0).round() as i32;
            c.back = Some((Back { color, below: part(c.y - area.b), above: part(area.t - c.y) }, number));
        }
    }
    let mut page = Page { width, chars, order, rules, boxes, stacks: vec![], shown, paths };
    page.stack();
    Ok(page)
}

pub const SOFT_HYPHEN: &str = "\u{AD}";

/// A piece of a line: words with no wide gap between them
#[derive(Clone, Debug)]
pub struct Segment {
    /// The characters in order; None is a space
    pub chars: Vec<Option<usize>>,
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub size: f32,
    pub bold: bool,
    pub text: String,
    /// A list's number or bullet: stays where it is
    pub marker: bool,
    /// Dots leading from an entry to its page number
    pub leader: bool,
}

impl Page {
    /// Finds fractions and roots by their bars: the small characters above and below one,
    /// beside text of the line it is in, are kept together
    fn stack(&mut self) {
        let mut found: Vec<(usize, usize, usize)> = vec![]; // from, to (in `order`), rule
        for (n, rule) in self.rules.iter().enumerate() {
            let a = rule.area;
            if a.t - a.b > 1.5 || !(2.0..90.0).contains(&(a.r - a.l)) {
                continue;
            }
            let middle = (a.b + a.t) / 2.0;
            let near: Vec<usize> = (0..self.order.len())
                .filter(|&i| {
                    self.order[i].is_some_and(|c| {
                        let c = &self.chars[c];
                        c.atom && c.x1 > a.l - 1.0 && c.x0 < a.r + 1.0 && (-c.size * 1.25..c.size * 1.1).contains(&(c.drawn - middle))
                    })
                })
                .collect();
            // The longest run of them, small gaps allowed
            let mut runs: Vec<Vec<usize>> = vec![];
            for i in near {
                match runs.last_mut() {
                    Some(run) if i - run[run.len() - 1] <= 5 => run.push(i),
                    _ => runs.push(vec![i]),
                }
            }
            let wide = |run: &Vec<usize>| run.iter().filter_map(|&i| self.order[i]).map(|c| self.chars[c].x1 - self.chars[c].x0).sum::<f32>();
            let Some(run) = runs.iter().max_by(|a, b| wide(a).total_cmp(&wide(b))) else { continue };
            let (mut from, to) = (run[0], run[run.len() - 1]);
            // The root sign itself, just before
            if let Some(i) = (from.saturating_sub(5)..from).rev().find(|&i| self.order[i].is_some()) {
                let c = &self.chars[self.order[i].unwrap_or_default()];
                if c.atom && a.l - 10.0 < c.x0 && c.x0 < a.l + 2.0 {
                    from = i;
                }
            }
            if to - from <= 40 {
                found.push((from, to, n));
            }
        }
        found.sort();
        let mut merged: Vec<(usize, usize, Vec<usize>)> = vec![];
        for (from, to, rule) in found {
            match merged.last_mut() {
                Some(last) if from <= last.1 + 3 => {
                    last.1 = last.1.max(to);
                    last.2.push(rule);
                }
                _ => merged.push((from, to, vec![rule])),
            }
        }
        for (from, to, rules) in merged {
            let inside: Vec<usize> = self.order[from..=to].iter().flatten().copied().collect();
            let x0 = inside.iter().map(|&c| self.chars[c].x0).fold(f32::MAX, f32::min);
            let x1 = inside.iter().map(|&c| self.chars[c].x1).fold(f32::MIN, f32::max);
            let bar = self.rules[rules[0]].area;
            let around = self.order[from.saturating_sub(12)..from].iter().chain(&self.order[to + 1..(to + 13).min(self.order.len())]);
            let Some(beside) = around.flatten().map(|&c| &self.chars[c]).find(|c| {
                !c.atom && (c.x1 - x0).abs().min((c.x0 - x1).abs()) < 14.0 && (c.drawn - (bar.b + bar.t) / 2.0).abs() < c.size
            }) else {
                continue; // a displayed formula: no text to follow
            };
            let (y, size) = (beside.y, beside.size);
            let low = inside.iter().map(|&c| self.chars[c].low - 0.4).fold(f32::MAX, f32::min);
            let high = inside.iter().map(|&c| self.chars[c].high + 0.4).chain(rules.iter().map(|&r| self.rules[r].area.t + 0.5)).fold(f32::MIN, f32::max);
            for c in inside {
                let c = &mut self.chars[c];
                (c.y, c.atom, c.stack) = (y, true, Some(self.stacks.len()));
            }
            self.stacks.push(Stack { area: Area { l: x0, b: low, r: x1, t: high }, size, rules });
        }
    }

    /// Left and right edges of a character, or of the stack it is in
    pub fn edges(&self, c: usize) -> (f32, f32) {
        let c = &self.chars[c];
        c.stack.map_or((c.x0, c.x1), |s| (self.stacks[s].area.l, self.stacks[s].area.r))
    }

    pub fn segments(&mut self) -> Vec<Segment> {
        let mut raw: Vec<Vec<Option<usize>>> = vec![];
        let mut now: Vec<Option<usize>> = vec![];
        let (mut last, mut base): (Option<usize>, Option<usize>) = (None, None);
        for i in 0..self.order.len() {
            let Some(c) = self.order[i] else {
                if now.last().is_some_and(Option::is_some) {
                    now.push(None);
                }
                continue;
            };
            if let Some(l) = last {
                if self.chars[c].stack.is_some() && self.chars[c].stack == self.chars[l].stack {
                    now.push(Some(c));
                    last = Some(c);
                    continue;
                }
                let size = self.chars[c].size.max(self.chars[l].size);
                let mut gap = self.edges(c).0 - self.edges(l).1;
                // Raised, lowered or in a formula, right behind the text: on its line
                if let Some(b) = base
                    && self.chars[c].atom
                    && self.chars[c].stack.is_none()
                    && (self.chars[c].drawn - self.chars[b].y).abs() < self.chars[b].size * 1.3
                    && (-self.chars[b].size * 1.6..size * 0.95).contains(&gap)
                {
                    self.chars[c].y = self.chars[b].y;
                }
                let (x, z) = (&self.chars[c], &self.chars[l]);
                // A heading that runs into its paragraph often has a wider gap
                if z.bold && !x.bold && z.size == x.size && (x.y - z.y).abs() < 1.0 && gap > size * 0.9 && gap < size * 1.7 && now.iter().flatten().count() > 4 {
                    gap = size * 0.5;
                }
                if self.wall(z.x1, x.x0, x.y + size * 0.25) || (x.y - z.y).abs() > size * 0.45 || gap > size * 0.95 || gap < -size * 1.5 {
                    raw.push(std::mem::take(&mut now));
                    base = None;
                }
            }
            now.push(Some(c));
            last = Some(c);
            if !self.chars[c].atom || base.is_none() {
                base = Some(c);
            }
        }
        raw.push(now);
        let mut out = vec![];
        for mut chars in raw {
            while chars.last() == Some(&None) {
                chars.pop();
            }
            // "Introduction ........ 6": the entry, its dots and its number
            if let Some((from, to)) = self.dots(&chars) {
                let number = chars.split_off(to);
                let dots = chars.split_off(from);
                let trim = |mut c: Vec<Option<usize>>| {
                    while c.last() == Some(&None) {
                        c.pop();
                    }
                    c
                };
                let (entry, dots) = (trim(chars), trim(dots));
                if !entry.is_empty() {
                    out.push(self.segment(entry));
                }
                out.push(Segment { leader: true, ..self.segment(dots) });
                if !number.is_empty() {
                    out.push(self.segment(number));
                }
                continue;
            }
            if chars.is_empty() {
                continue;
            }
            match self.marker_end(&chars) {
                Some(end) => {
                    let rest = chars.split_off(end + 1);
                    chars.pop();
                    out.push(Segment { marker: true, ..self.segment(chars) });
                    out.push(self.segment(rest));
                }
                None => out.push(self.segment(chars)),
            }
        }
        out
    }

    /// Whether a table's line stands between two characters
    fn wall(&self, from: f32, to: f32, y: f32) -> bool {
        to > from - 0.5
            && self.rules.iter().any(|r| {
                let (a, x) = (r.area, (r.area.l + r.area.r) / 2.0);
                a.t - a.b > 4.0 && a.b < y && y < a.t && from - 1.0 < x && x < to + 1.0
            })
    }

    /// The first run of at least four dots
    fn dots(&self, chars: &[Option<usize>]) -> Option<(usize, usize)> {
        let dot = |i: usize| chars[i].is_some_and(|c| matches!(self.chars[c].text.as_str(), "." | "·" | "…"));
        let mut at = 0;
        while at < chars.len() {
            if !dot(at) {
                at += 1;
                continue;
            }
            let (mut end, mut count) = (at, 0);
            while end < chars.len() && (dot(end) || chars[end].is_none()) {
                count += usize::from(dot(end));
                end += 1;
            }
            if count >= 4 {
                return Some((at, end));
            }
            at = end;
        }
        None
    }

    /// How far a text moves what follows it on its line, in thousandths of its size
    pub fn advance(&self, text: usize) -> f32 {
        let (Some(a), Some(b)) = (self.shown.get(text), self.shown.get(text + 1)) else { return 0.0 };
        let far = (b.x - a.x).hypot(b.y - a.y) * if b.x < a.x { -1.0 } else { 1.0 };
        if a.scale * a.size == 0.0 { 0.0 } else { far / a.scale / a.size * 1000.0 }
    }

    /// Where the space after a list's number or bullet is, when the piece begins with one
    fn marker_end(&self, chars: &[Option<usize>]) -> Option<usize> {
        let end = chars.iter().position(Option::is_none)?;
        let (before, after) = (chars[end - 1]?, (*chars.get(end + 1)?)?);
        let word: String = chars[..end].iter().flatten().map(|&c| self.chars[c].text.as_str()).collect();
        let gap = self.chars[after].x0 - self.chars[before].x1 > self.chars[before].size * 0.45;
        let numbered = word.strip_suffix(['.', ')']).is_some_and(|n| {
            let digits = n.chars().take_while(char::is_ascii_digit).count();
            let rest = &n[digits..];
            let letter = rest.len() == 1 && rest.as_bytes()[0].is_ascii_lowercase();
            (1..=2).contains(&digits) && (rest.is_empty() || letter)
                || digits == 0 && (letter || (1..=4).contains(&n.len()) && n.bytes().all(|b| matches!(b, b'i' | b'v' | b'x')))
        });
        let bullet = matches!(word.as_str(), "•" | "▪" | "◦" | "–" | "-" | "*" | "●" | "■" | "○");
        // "4b" is a line's number on a form when there is a gap; else it is text
        let bare = word.as_bytes()[0].is_ascii_digit() && (word.len() == 1 || word.len() == 2 && word.as_bytes()[1].is_ascii_lowercase());
        (numbered || bullet || bare && gap).then_some(end)
    }

    fn segment(&mut self, chars: Vec<Option<usize>>) -> Segment {
        let real: Vec<usize> = chars.iter().flatten().copied().collect();
        // The size most of it has; of two as common, the larger
        let mut sizes: HashMap<i32, usize> = HashMap::new();
        for &c in &real {
            *sizes.entry((self.chars[c].size * 10.0).round() as i32).or_default() += 1;
        }
        let mut size = sizes.iter().max_by_key(|(size, n)| (**n, **size)).map_or(10.0, |(size, _)| *size as f32 / 10.0);
        let big: Vec<usize> = real.iter().copied().filter(|&c| (self.chars[c].size - size).abs() < 0.6).collect();
        if big.len() < 4
            && let Some(stack) = real.iter().find_map(|&c| self.chars[c].stack)
        {
            size = self.stacks[stack].size;
        }
        let y = median(big.iter().map(|&c| self.chars[c].y).collect());
        for &c in &real {
            let c = &mut self.chars[c];
            if c.size < size * 0.8 && (c.y - y).abs() > size * 0.08 {
                c.atom = true; // a superscript or subscript
            }
        }
        Segment {
            x0: real.iter().map(|&c| self.chars[c].x0).fold(f32::MAX, f32::min),
            x1: real.iter().map(|&c| self.chars[c].x1).fold(f32::MIN, f32::max),
            y,
            size,
            bold: real.iter().filter(|&&c| self.chars[c].bold).count() * 10 > real.len() * 8,
            text: chars.iter().map(|c| c.map_or(" ", |c| self.chars[c].text.as_str())).collect(),
            marker: false,
            leader: false,
            chars,
        }
    }

    /// Marks underlined characters; the rules that underline them, with those characters
    pub fn underlines(&mut self) -> Vec<(usize, Vec<usize>)> {
        let mut out = vec![];
        for (n, rule) in self.rules.iter().enumerate() {
            let a = rule.area;
            if a.t - a.b > 2.5 || a.r - a.l <= 3.0 {
                continue;
            }
            let middle = (a.b + a.t) / 2.0;
            let over: Vec<usize> = (0..self.chars.len())
                .filter(|&i| {
                    let c = &self.chars[i];
                    let x = (c.x0 + c.x1) / 2.0;
                    middle - c.y > -c.size * 0.22 && middle - c.y < c.size * 0.02 && a.l - 1.0 <= x && x <= a.r + 1.0
                })
                .collect();
            if over.iter().map(|&i| self.chars[i].x1 - self.chars[i].x0).sum::<f32>() > (a.r - a.l) * 0.7 {
                out.push((n, over));
            }
        }
        for (_, over) in &out {
            for &c in over {
                self.chars[c].underline = true;
            }
        }
        out
    }
}

pub fn median(mut values: Vec<f32>) -> f32 {
    values.sort_by(f32::total_cmp);
    match values.len() {
        0 => 0.0,
        n if n % 2 == 1 => values[n / 2],
        n => (values[n / 2 - 1] + values[n / 2]) / 2.0,
    }
}
