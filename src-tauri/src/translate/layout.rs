// Paragraphs: the pieces of lines that read as one text, that text with its marks for the
// translator (tags.rs), the room it has on the page, and its translation fitted there.

use std::collections::{HashMap, HashSet};

use super::read::{installed, median, Area, Back, Kind, Page, Segment, SOFT_HYPHEN};
use super::tags::{codes, pieces, plain, Piece};
use crate::office::typeset::text_width_among;

/// How a run of text is written
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub kind: Kind,
    pub font: String,
    /// For letters `font` doesn't have
    pub beside: String,
    pub bold: bool,
    pub italic: bool,
    pub color: [u8; 3],
    /// Its page and which of that page's links
    pub link: Option<(usize, usize)>,
    pub underline: bool,
    pub back: Option<Back>,
    /// Its size next to the paragraph's
    pub scale: f32,
}

/// A formula or superscript, drawn again exactly as it is
#[derive(Clone, Debug)]
pub struct Atom {
    pub page: usize,
    pub chars: Vec<usize>,
    /// Left and right on the page, and the baseline of its line
    pub l: f32,
    pub r: f32,
    pub base: f32,
    pub back: Option<Back>,
}

/// A word is written in one or more pieces, without a break between them
#[derive(Clone, Debug)]
pub enum Part {
    Text(String, Style),
    Atom(usize),
}
pub type Word = Vec<Part>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    Left,
    Right,
    Center,
    Justify,
}

#[derive(Clone, Debug)]
pub struct Paragraph {
    pub page: usize,
    pub segments: Vec<Segment>,
    pub marker: bool,
    /// Not to be translated: codes, numbers, addresses, formulas
    pub skip: bool,
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
    pub bottom: f32,
    pub y: f32,
    pub size: f32,
    pub lead: f32,
    pub indent: f32,
    pub hang: f32,
    pub align: Align,
    /// The text with its marks, and without
    pub source: String,
    pub plain: String,
    pub base: Style,
    pub styles: HashMap<usize, Style>,
    pub atoms: HashMap<usize, Atom>,
    /// The room it has: from here, this wide and high
    pub left: f32,
    pub width: f32,
    pub height: f32,
    /// The dots from it to its page number, written again to begin where it now ends
    pub leader: Option<Segment>,
    /// Its sentence goes on in, or comes from, another paragraph
    pub next: Option<usize>,
    pub previous: Option<usize>,
    /// Its translation, and the size it is written at (1 = the original's)
    pub words: Vec<Word>,
    pub scale: f32,
}

const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn paragraphs(page: &Page, number: usize, segments: Vec<Segment>, underlining: &HashSet<usize>) -> Vec<Paragraph> {
    let rules: Vec<Area> = page.rules.iter().enumerate().filter(|(i, _)| !underlining.contains(i)).map(|(_, r)| r.area).collect();
    // (marker, its segments)
    let mut groups: Vec<(bool, Vec<usize>)> = vec![];
    let mut leaders: HashMap<usize, usize> = HashMap::new();
    for i in 0..segments.len() {
        if segments[i].leader {
            // An entry of a list of contents is complete with its dots
            let s = &segments[i];
            let entry = (0..groups.len()).rev().take(3).find(|&g| {
                let q = &segments[groups[g].1[groups[g].1.len() - 1]];
                !groups[g].0 && (q.y - s.y).abs() < s.size * 0.3 && q.x1 <= s.x0 + s.size && s.x0 - q.x1 < s.size * 3.0
            });
            if let Some(g) = entry {
                leaders.insert(g, i);
            }
            continue;
        }
        if segments[i].marker {
            groups.push((true, vec![i]));
            continue;
        }
        let from = groups.len().saturating_sub(6);
        let home = (from..groups.len()).rev().find(|&g| !groups[g].0 && !leaders.contains_key(&g) && continues(page, &segments, &groups, g, i, &rules));
        match home {
            Some(g) => groups[g].1.push(i),
            None => groups.push((false, vec![i])),
        }
    }
    let mut out: Vec<Paragraph> = groups
        .into_iter()
        .enumerate()
        .map(|(g, (marker, members))| {
            let mut p = Paragraph::new(page, number, members.into_iter().map(|i| segments[i].clone()).collect(), marker);
            p.leader = leaders.get(&g).map(|&i| segments[i].clone());
            p
        })
        .collect();
    give_room(page, &mut out, &rules);
    // Two lines alone don't show it, but beside justified paragraphs they are too
    let full: Vec<(f32, f32)> = out.iter().filter(|p| p.align == Align::Justify).map(|p| (p.x0, p.x1)).collect();
    for p in out.iter_mut().filter(|p| p.segments.len() == 2 && p.align == Align::Left) {
        if full.iter().any(|f| (f.1 - p.x1).abs() < 1.5 && (f.0 - p.x0).abs() < 1.5) {
            p.align = Align::Justify;
        }
    }
    out
}

/// Whether piece `i` is the next line of group `g`
fn continues(page: &Page, segments: &[Segment], groups: &[(bool, Vec<usize>)], g: usize, i: usize, rules: &[Area]) -> bool {
    let members: Vec<&Segment> = groups[g].1.iter().map(|&m| &segments[m]).collect();
    let (s, q) = (&segments[i], members[members.len() - 1]);
    let size = s.size;
    let down = q.y - s.y;
    let alone = members.len() == 1;
    if (q.size - size).abs() > 0.6 || down <= size * 0.7 || down >= size * 2.3 {
        return false;
    }
    // Lines far apart are one text only when the upper one was full
    if down >= size * 1.55 {
        let full = segments.iter().filter(|t| (t.x0 - s.x0).abs() < size * 3.0 && (t.size - size).abs() < 0.6 && !t.leader).map(|t| t.x1).fold(0.0, f32::max);
        let word = (s.text.split(' ').next().map_or(0, |w| w.chars().count()) + 1) as f32 * size * 0.48;
        if q.x1 + word < full - size * 0.3 || (s.x0 - q.x0).abs() > size * 3.0 {
            return false;
        }
    }
    if q.bold != s.bold && alone && q.bold {
        return false; // a heading above its text
    }
    let overlap = q.x1.min(s.x1) - q.x0.max(s.x0);
    if overlap < (q.x1 - q.x0).min(s.x1 - s.x0) * 0.5 {
        return false;
    }
    let stacked = || members.iter().copied().chain([s]).any(|t| t.chars.iter().flatten().any(|&c| page.chars[c].stack.is_some()));
    if !alone && (members[members.len() - 2].y - q.y - down).abs() > size * if stacked() { 0.35 } else { 0.18 } {
        return false; // another line pitch
    }
    // A rule between the two lines
    if rules.iter().any(|r| {
        let middle = (r.b + r.t) / 2.0;
        r.t - r.b < 3.0
            && s.y + size * 0.8 < middle
            && middle < q.y - size * 0.12
            && r.r.min(s.x1) - r.l.max(s.x0) > (s.x1 - s.x0) * 0.5
            && r.r - r.l >= (q.x1 - q.x0) * 0.98
    }) {
        return false;
    }
    // Rows of a table: the next cell is near, and the next word would have fitted
    let first_word = (s.text.split(' ').next().map_or(0, |w| w.chars().count()) + 1) as f32 * size * 0.48;
    let beside = |t: &Segment| {
        segments.iter().filter(|o| !std::ptr::eq(*o, t) && (o.y - t.y).abs() < t.size * 0.4 && o.x0 > t.x1).min_by(|a, b| a.x0.total_cmp(&b.x0))
    };
    if beside(q).is_some_and(|n| q.x1 + first_word + size * 2.5 < n.x0) {
        return false;
    }
    let figure = |t: &Segment| beside(t).is_some_and(|n| n.text.chars().count() < 14 && n.text.chars().any(|c| c.is_ascii_digit()));
    if figure(q) && figure(s) {
        return false;
    }
    let chars = |t: &Segment| -> Vec<usize> { t.chars.iter().flatten().copied().collect() };
    let (qc, sc) = (chars(q), chars(s));
    let (q_first, q_last, s_first) = (&page.chars[qc[0]], &page.chars[qc[qc.len() - 1]], &page.chars[sc[0]]);
    // The next footnote, by its raised number
    if s_first.atom && s_first.size < size * 0.8 && s.x0 > q.x0 - 1.0 && !s.text.starts_with(char::is_alphabetic) {
        return false;
    }
    let right = members.iter().map(|t| t.x1).fold(s.x1, f32::max);
    // The next paragraph of a list whose entries begin in bold
    if s_first.bold && !q.bold && !q_first.bold && !s.bold && !q_last.bold && q.x1 < right - size * 2.0 {
        return false;
    }
    let kinds = |t: &[usize]| -> HashSet<Kind> { t.iter().map(|&c| &page.chars[c]).filter(|c| !c.atom).map(|c| c.kind).collect() };
    let (a, b) = (kinds(&qc), kinds(&sc));
    if !a.is_empty() && !b.is_empty() && a.is_disjoint(&b) {
        return false;
    }
    // A date under a short line stands by itself
    let dated = MONTHS.iter().any(|m| s.text.strip_prefix(m).is_some_and(|r| r.strip_prefix(' ').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))));
    if dated && q.text.chars().count() < 40 {
        return false;
    }
    if ((q.x0 + q.x1) - (s.x0 + s.x1)).abs() < 3.0 {
        return true; // centred, or both full
    }
    let left = members.iter().map(|t| t.x0).fold(f32::MAX, f32::min);
    if (alone && (s.x0 - q.x0).abs() > size * 3.0) || (!alone && (s.x0 - left).abs() > size * 0.35) {
        return false;
    }
    // The line above ended early, with a full stop
    if q.x1 + first_word < right - size * 0.6 && q.text.ends_with(['.', ':', ';', '!', '?']) {
        return false;
    }
    // A list's next entry: its number is right before this piece
    let from = groups.len().saturating_sub(2);
    !groups[from..].iter().any(|(marker, m)| {
        let k = &segments[m[0]];
        *marker && (k.y - s.y).abs() < 2.0 && k.x1 <= s.x0 + 1.0 && s.x0 - k.x1 < size * 3.0
    })
}

impl Paragraph {
    fn new(page: &Page, number: usize, segments: Vec<Segment>, marker: bool) -> Self {
        let s = &segments;
        let first = &s[0];
        let size = first.size;
        let x0 = s.iter().map(|t| t.x0).fold(f32::MAX, f32::min);
        let x1 = s.iter().map(|t| t.x1).fold(f32::MIN, f32::max);
        let last = &s[s.len() - 1];
        let lead = if s.len() > 1 { median(s.windows(2).map(|w| w[0].y - w[1].y).collect()) } else { size * 1.2 };
        let hang = if s.len() > 1 { s[1..].iter().map(|t| t.x0).fold(f32::MAX, f32::min) - x0 } else { 0.0 };
        let centred = s.len() > 1 && s.iter().all(|t| (t.x0 + t.x1 - x0 - x1).abs() < 3.0) && s.iter().any(|t| t.x0 - x0 > 2.0);
        let full = s[..s.len() - 1].iter().filter(|t| (t.x1 - x1).abs() < 1.5).count();
        let align = if centred {
            Align::Center
        } else if s.len() > 2 && full as f32 >= 0.75 * (s.len() - 1) as f32 {
            Align::Justify
        } else {
            Align::Left
        };
        let mut p = Paragraph {
            page: number,
            marker,
            skip: marker,
            x0,
            x1,
            top: first.y + size * 0.78,
            bottom: last.y - size * 0.22,
            y: first.y,
            size,
            lead,
            indent: first.x0 - x0,
            hang,
            align,
            source: String::new(),
            plain: String::new(),
            base: Style { kind: Kind::Sans, font: String::new(), beside: String::new(), bold: false, italic: false, color: [0; 3], link: None, underline: false, back: None, scale: 1.0 },
            styles: HashMap::new(),
            atoms: HashMap::new(),
            left: x0,
            width: x1 - x0,
            height: 0.0,
            leader: None,
            next: None,
            previous: None,
            words: vec![],
            scale: 1.0,
            segments,
        };
        p.mark(page);
        p
    }

    fn style_of(&self, page: &Page, c: usize) -> Style {
        let c = &page.chars[c];
        let ratio = c.size / self.size;
        let near = (ratio - 1.0).abs() < 0.12;
        // (small capitals are smaller capitals: the size is left out for them)
        let small_capital = ratio > 0.6 && ratio < 1.0 && c.text.chars().all(char::is_uppercase);
        Style {
            kind: c.kind,
            font: c.font.clone(),
            beside: installed("", c.kind),
            bold: c.bold,
            italic: c.italic,
            color: c.color,
            link: c.link.map(|l| (self.page, l)),
            underline: c.underline,
            back: c.back.map(|b| b.0),
            scale: if near || small_capital { 1.0 } else { (ratio * 100.0).round() / 100.0 },
        }
    }

    /// Writes the paragraph as marked text: styles as <1>…</1>, formulas and superscripts
    /// as <m1/>
    fn mark(&mut self, page: &Page) {
        // Its lines after each other: (character, baseline of its line)
        let mut chars: Vec<Option<(usize, f32)>> = vec![];
        let (mut before, mut hyphens) = ("", HashSet::new());
        for segment in &self.segments {
            if let Some(Some((last, _))) = chars.last() {
                let text = &page.chars[*last].text;
                let word = |t: Option<&str>| t.is_some_and(|w| w.trim_end_matches(SOFT_HYPHEN).contains('-'));
                if text == SOFT_HYPHEN && (word(segment.text.split(' ').next()) || word(before.rsplit(' ').next())) {
                    hyphens.insert(*last); // "English-to-German": it has hyphens of its own
                } else if text == SOFT_HYPHEN {
                    chars.pop(); // the word goes on
                } else if text != "-" && !glued(text, &segment.text) {
                    chars.push(None);
                }
            }
            chars.extend(segment.chars.iter().map(|c| c.map(|c| (c, segment.y))));
            before = &segment.text;
        }
        let real: Vec<usize> = chars.iter().flatten().map(|c| c.0).collect();
        // Code within a sentence ("the field `name`") is kept as it is, like a formula
        let mixed = real.iter().any(|&c| page.chars[c].kind != Kind::Mono && !page.chars[c].atom && page.chars[c].text.chars().all(char::is_alphabetic));
        let kept = |c: usize| page.chars[c].atom || mixed && page.chars[c].kind == Kind::Mono;
        // Its own style is the one most of it has
        let mut counts: Vec<(Style, usize)> = vec![];
        for &c in real.iter().filter(|&&c| !kept(c)) {
            let style = self.style_of(page, c);
            match counts.iter_mut().find(|(s, _)| *s == style) {
                Some((_, n)) => *n += 1,
                None => counts.push((style, 1)),
            }
        }
        let most = counts.iter().map(|(_, n)| *n).max().unwrap_or(0);
        self.base = counts.into_iter().find(|(_, n)| *n == most).map_or_else(|| self.style_of(page, real[0]), |(s, _)| s);
        self.base.scale = 1.0;

        let mut out = String::new();
        let mut open: Option<usize> = None;
        let close = |out: &mut String, open: &mut Option<usize>| {
            if let Some(n) = open.take() {
                let kept = out.trim_end_matches(' ').len();
                let space = kept < out.len();
                out.truncate(kept);
                // Punctuation goes outside: inside, the model likes to write it twice
                let words = out.trim_end_matches(['.', ',', ';', ':']).len();
                let marks = out.split_off(words);
                out.push_str(&format!("</{n}>{marks}{}", if space { " " } else { "" }));
            }
        };
        let mut i = 0;
        while i < chars.len() {
            let Some((c, base)) = chars[i] else {
                out.push(' ');
                i += 1;
                continue;
            };
            let char = &page.chars[c];
            if kept(c) {
                close(&mut out, &mut open);
                let mut group: Vec<usize> = vec![];
                let mut end = i;
                for (j, next) in chars.iter().enumerate().skip(i) {
                    let Some((n, _)) = next else { continue };
                    let n = *n;
                    if !kept(n) {
                        break;
                    }
                    if let Some(&last) = group.last() {
                        let together = page.chars[n].stack.is_some() && page.chars[n].stack == page.chars[last].stack;
                        let away = (page.chars[n].y - page.chars[group[0]].y).abs() > self.size * 0.8 || page.chars[n].x0 - page.chars[last].x1 > self.size;
                        if (away || page.chars[n].back != page.chars[last].back) && !together {
                            break;
                        }
                    }
                    group.push(n);
                    end = j + 1;
                }
                let text: String = group.iter().map(|&c| page.chars[c].text.as_str()).collect();
                if page.chars[group[0]].stack.is_none() && page.chars[group[0]].atom && text.chars().all(|c| ".,;:()[]%".contains(c)) {
                    out.push_str(&text);
                } else {
                    let n = self.atoms.len() + 1;
                    let l = group.iter().map(|&c| page.edges(c).0).fold(f32::MAX, f32::min);
                    let r = group.iter().map(|&c| page.edges(c).1).fold(f32::MIN, f32::max);
                    self.atoms.insert(n, Atom { page: self.page, back: page.chars[group[0]].back.map(|b| b.0), chars: group, l, r, base });
                    out.push_str(&format!("<m{n}/>"));
                }
                i = end;
                continue;
            }
            let style = self.style_of(page, c);
            let loose = open.is_none() && ".,;:()".contains(char.text.as_str());
            if open.map_or(style != self.base && !loose, |n| self.styles[&n] != style) {
                close(&mut out, &mut open);
                if style != self.base {
                    let n = self.styles.len() + 1;
                    self.styles.insert(n, style);
                    out.push_str(&format!("<{n}>"));
                    open = Some(n);
                }
            }
            if char.text != SOFT_HYPHEN {
                out.push_str(&char.text);
            } else if hyphens.contains(&c) {
                out.push('-');
            }
            i += 1;
        }
        close(&mut out, &mut open);
        self.source = out.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
        // A gap a formula leaves before the punctuation after it is no space
        for mark in ['.', ',', ';', ':', ')'] {
            self.source = self.source.replace(&format!("/> {mark}"), &format!("/>{mark}"));
        }
        self.plain = plain(&self.source);

        let atoms = real.iter().filter(|&&c| page.chars[c].atom).count();
        let grouped = real.iter().any(|&c| page.chars[c].object.is_none());
        self.skip |= grouped || self.base.kind == Kind::Mono || atoms * 100 > real.len() * 55 || !worth_translating(&self.plain);
    }

    /// The translation, taken apart into words
    pub fn set_words(&mut self, translated: &str, spaceless: bool) {
        // Punctuation the model wrote on both sides of a style's end
        let mut translated = translated.to_string();
        for n in self.styles.keys() {
            for mark in [':', ',', ';'] {
                translated = translated.replace(&format!("{mark}</{n}>{mark}"), &format!("</{n}>{mark}"));
            }
        }
        let mut words: Vec<Word> = vec![vec![]];
        let mut style = self.base.clone();
        for piece in pieces(&translated) {
            match piece {
                Piece::Atom(n) if self.atoms.contains_key(&n) => words[..].last_mut().into_iter().for_each(|w| w.push(Part::Atom(n))),
                Piece::Atom(_) => {}
                Piece::Open(n) => style = self.styles.get(&n).unwrap_or(&self.base).clone(),
                Piece::Close(_) => style = self.base.clone(),
                Piece::Text(text) if spaceless => {
                    for (i, bit) in breakable(&text.replace('\n', " ")).into_iter().enumerate() {
                        let goes_on = i == 0 && starts_closing(&bit);
                        if !goes_on && words.last().is_some_and(|w| !w.is_empty()) {
                            words.push(vec![]);
                        }
                        words[..].last_mut().into_iter().for_each(|w| w.push(Part::Text(bit.clone(), style.clone())));
                    }
                }
                Piece::Text(text) => {
                    for (i, chunk) in text.split([' ', '\n']).enumerate() {
                        if i > 0 && words.last().is_some_and(|w| !w.is_empty()) {
                            words.push(vec![]);
                        }
                        if !chunk.is_empty() {
                            words[..].last_mut().into_iter().for_each(|w| w.push(Part::Text(chunk.to_string(), style.clone())));
                        }
                    }
                }
            }
        }
        words.retain(|w| !w.is_empty());
        self.words = words;
    }

    pub fn word_width(&self, word: &Word, size: f32) -> f32 {
        word.iter()
            .map(|part| match part {
                Part::Atom(n) => self.atoms.get(n).map_or(0.0, |a| (a.r - a.l) * size / self.size),
                Part::Text(text, style) => width_of(text, style, size),
            })
            .sum()
    }

    /// How wide a space is
    pub fn space(&self, size: f32) -> f32 {
        width_of(" ", &Style { scale: 1.0, ..self.base.clone() }, size)
    }

    fn wrap(&self, words: &[Word], size: f32, scale: f32, spaceless: bool) -> Vec<std::ops::Range<usize>> {
        let space = if spaceless { 0.0 } else { self.space(size) };
        let (indent, hang) = if self.align == Align::Center { (0.0, 0.0) } else { (self.indent * scale, self.hang) };
        let mut lines = vec![];
        let (mut from, mut at) = (0, indent);
        for (i, word) in words.iter().enumerate() {
            let w = self.word_width(word, size);
            if i > from && at + space + w > self.width + 0.2 {
                lines.push(from..i);
                (from, at) = (i, hang);
            }
            at += if i > from { space } else { 0.0 } + w;
        }
        if from < words.len() {
            lines.push(from..words.len());
        }
        lines
    }

    /// The largest size, up to `cap`, at which `words` fit the room, then the loosest
    /// lines: (scale, line pitch in sizes, lines)
    pub fn fit(&self, words: &[Word], cap: f32, spaceless: bool) -> Fit {
        let widest = words.iter().map(|w| self.word_width(w, 1.0)).fold(0.0, f32::max);
        let own = self.lead / self.size;
        let mut scale = cap;
        loop {
            let size = self.size * scale;
            let lines = self.wrap(words, size, scale, spaceless);
            // (closer together before smaller, a little at a time)
            for lead in std::iter::once(own).chain((1..8).map(|n| own - n as f32 * 0.1).filter(|l| *l > 1.2)).chain([1.15, 1.08]) {
                if lead > own + 0.001 && self.segments.len() > 1 {
                    continue;
                }
                if (lines.len().max(1) - 1) as f32 * lead * size + self.size <= self.height + 0.5 && widest * size <= self.width + 0.5 {
                    return Fit { scale, lead, lines };
                }
            }
            if scale <= SMALLEST {
                return Fit { scale, lead: 1.05, lines };
            }
            scale = (scale - 0.02).max(SMALLEST);
        }
    }
}

/// Text is never written smaller than this next to the original
const SMALLEST: f32 = 0.5;

pub struct Fit {
    pub scale: f32,
    pub lead: f32,
    pub lines: Vec<std::ops::Range<usize>>,
}

pub fn width_of(text: &str, style: &Style, size: f32) -> f32 {
    text_width_among(&[&style.font, &style.beside], size * style.scale, style.bold, style.italic, text)
}

fn full_width(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFF60)
}

/// Lines of Chinese and Japanese follow each other without a space
fn glued(before: &str, after: &str) -> bool {
    before.chars().next_back().is_some_and(full_width) && after.chars().next().is_some_and(full_width)
}

/// Where a line may break in a text written without spaces; a space stays with what is
/// before it
fn breakable(text: &str) -> Vec<String> {
    let segmenter = icu_segmenter::LineSegmenter::new_lstm(Default::default());
    let ends: Vec<usize> = segmenter.segment_str(text).collect();
    ends.windows(2).map(|w| text[w[0]..w[1]].to_string()).collect()
}

/// Punctuation that never begins a line
fn starts_closing(text: &str) -> bool {
    text.starts_with(['、', '。', '，', '．', '」', '』', '）', '：', '；', '！', '？', '】', '》', '”', '’', '.', ',', ')', ':', ';', '!', '?', 'ー', '々'])
}

fn worth_translating(text: &str) -> bool {
    let letters: usize = text.split(|c: char| !c.is_alphabetic()).map(|w| w.chars().count()).filter(|n| *n >= 2).sum();
    if matches!(text, "or" | "to" | "by" | "and/or") {
        return true;
    }
    if letters < 3 && !text.chars().any(full_width) {
        return false;
    }
    let one_word = !text.contains(' ');
    let address = one_word && (text.contains('@') || text.contains("//") || text.contains('/') && text.contains('.') || text.starts_with("www."));
    let reference = text.strip_prefix('[').and_then(|r| r.split_once(']')).is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    let code = codes(text) == [text];
    // Nothing but codes, sizes and figures: "ATS-01-HIT-S, ATS-01-HIT-M", "S, M, XL"
    let word = |w: &str| {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        let coded = w.contains('_') || w.chars().any(|c| c.is_ascii_digit());
        !coded && w.chars().any(char::is_alphabetic) && (w.chars().count() > 3 || w.chars().any(char::is_lowercase) || w.chars().any(full_width))
    };
    if !text.split_whitespace().any(word) {
        return false;
    }
    let initials = text.len() < 8 && text.split(' ').all(|w| w.len() > 1 && w.starts_with(|c: char| c.is_ascii_uppercase()) && !w.chars().any(char::is_lowercase));
    !(address || reference || code || initials)
}

/// How far each paragraph may reach: to the text, rules and pictures around it, and the
/// margins the page's text keeps
fn give_room(page: &Page, all: &mut [Paragraph], rules: &[Area]) {
    #[derive(Clone, Copy)]
    struct Box {
        x0: f32,
        x1: f32,
        top: f32,
        bottom: f32,
        y: f32,
        lines: usize,
        marker: bool,
    }
    let boxes: Vec<Box> = all
        .iter()
        .map(|p| Box { x0: p.x0, x1: p.x1, top: p.top, bottom: p.bottom, y: p.y, lines: p.segments.len(), marker: p.marker })
        .collect();
    let right = boxes.iter().map(|b| b.x1).reduce(f32::max).unwrap_or(page.width - 40.0);
    let edge = boxes.iter().map(|b| b.x0).reduce(f32::min).unwrap_or(40.0);
    let floor = boxes.iter().map(|b| b.bottom).reduce(f32::min).unwrap_or(40.0);
    for (i, p) in all.iter_mut().enumerate() {
        let others = || boxes.iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, b)| b);
        let level = |bottom: f32, top: f32| bottom < p.top - 1.0 && top > p.bottom + 1.0;

        // To the right
        let mut limit = right.max(p.x1);
        for q in others().filter(|q| q.x0 >= p.x1 - 1.0 && level(q.bottom, q.top)) {
            limit = limit.min(q.x0 - p.size * 0.6);
        }
        let edges = rules.iter().filter(|r| r.t - r.b > 4.0).map(|r| (r, r.l)).chain(page.boxes.iter().flat_map(|r| [(r, r.l), (r, r.r)]));
        for (r, edge) in edges {
            if r.t - r.b > 4.0 && level(r.b, r.t) && edge >= p.x1 - 1.0 {
                limit = limit.min(edge - 2.0);
            }
        }
        let column = boxes.iter().filter(|q| (q.x0 - p.x0).abs() < 12.0 && q.lines > 1).map(|q| q.x1).reduce(f32::max);
        match column {
            _ if p.align == Align::Justify => limit = p.x1,
            Some(column) if p.segments.len() > 1 || p.x1 <= column => limit = limit.min(column.max(p.x1)),
            _ => {}
        }

        p.left = p.x0;
        let middle = (p.x0 + p.x1) / 2.0;
        let single = p.segments.len() == 1;
        let lined_up = || others().any(|q| (q.x0 - p.x0).abs() < 1.0 && ((q.x0 + q.x1) / 2.0 - page.width / 2.0).abs() > 4.0 || q.marker && (q.y - p.y).abs() < 2.0);
        if p.align == Align::Center || single && (middle - page.width / 2.0).abs() < 4.0 && p.x0 > page.width * 0.15 && !lined_up() {
            p.align = Align::Center;
            let mut half = (limit - middle).min(middle - (page.width - right));
            for q in others().filter(|q| q.x1 <= p.x0 + 1.0 && level(q.bottom, q.top)) {
                half = half.min(middle - q.x1 - 4.0);
            }
            half = half.max((p.x1 - p.x0) / 2.0);
            (p.left, p.width) = (middle - half, 2.0 * half);
        } else {
            p.width = (limit - p.left).max(p.x1 - p.x0) + 0.3;
        }
        // (a running header at the right margin, with nothing below it in line)
        let far = p.x0 > page.width * 0.5 || p.x0 > edge + p.size * 6.0 && !others().any(|q| (q.x0 - p.x0).abs() < 1.0 && (q.y - p.y).abs() < p.size * 4.0);
        // (a table's cell begins at its line on the left)
        let cell = rules.iter().chain(&page.boxes).flat_map(|r| [(r, r.l), (r, r.r)]).any(|(r, x)| r.t - r.b > 4.0 && level(r.b, r.t) && x <= p.x0 + 1.0 && p.x0 - x < p.size * 1.5);
        if single && !cell && p.align != Align::Center && p.leader.is_none() && p.x1 > right - p.size * 0.6 && far {
            p.align = Align::Right;
            p.left = others().filter(|q| q.x1 <= p.x0 && level(q.bottom, q.top)).map(|q| q.x1 + p.size).reduce(f32::max).unwrap_or(page.width - right);
            p.width = p.x1 - p.left;
        }

        if let Some(dots) = &p.leader {
            // Room up to a few of its dots
            (p.left, p.align) = (p.x0, Align::Left);
            p.width = (dots.x1 - p.size * 2.0 - p.left).max(p.x1 - p.x0);
        }

        // Down
        let across = |l: f32, r: f32| r.min(p.left + p.width) - l.max(p.left) > 1.0;
        let mut low = floor.min(p.bottom);
        for q in others().filter(|q| q.top <= p.bottom + 1.5 && across(q.x0, q.x1)) {
            low = low.max(q.top + (p.size * 0.42).min(p.bottom - q.top).max(0.0));
        }
        for r in rules.iter().chain(&page.boxes).filter(|r| across(r.l, r.r)) {
            for edge in [r.t, r.b] {
                if edge <= p.bottom + 1.0 {
                    low = low.max(edge + 1.5);
                }
            }
        }
        p.height = p.top - low.min(p.bottom);
    }
}

/// Finds sentences that break off at the end of a column or page and go on in the next:
/// they are translated whole, then flow over both again
pub fn join(all: &mut [Paragraph]) {
    let long = |p: &Paragraph| p.plain.chars().count();
    let body: Vec<usize> = (0..all.len()).filter(|&i| !all[i].skip && (long(&all[i]) > 45 && all[i].segments.len() > 1 || long(&all[i]) > 60)).collect();
    let mut pairs: Vec<(usize, usize)> = body.windows(2).map(|w| (w[0], w[1])).collect();
    // Over a page break, past the figures, captions and footnotes between them
    let tenth = |size: f32| (size * 10.0).round() as i32;
    let mut sizes: HashMap<i32, usize> = HashMap::new();
    for &i in &body {
        *sizes.entry(tenth(all[i].size)).or_default() += long(&all[i]);
    }
    if let Some((&main, _)) = sizes.iter().max_by_key(|(size, n)| (**n, **size)) {
        let all = &*all;
        let on = |page: usize| -> Vec<usize> { body.iter().copied().filter(|&i| all[i].page == page && tenth(all[i].size) == main).collect() };
        let mut pages: Vec<usize> = body.iter().map(|&i| all[i].page).collect();
        pages.dedup();
        for page in pages {
            if let Some(&a) = on(page).last()
                && let Some(b) = on(page + 1).into_iter().take(5).find(|&i| all[i].plain.starts_with(char::is_lowercase))
            {
                pairs.push((a, b));
            }
        }
    }
    for (i, j) in pairs {
        let (a, b) = (&all[i], &all[j]);
        // Two boxes at most
        if a.next.is_some() || a.previous.is_some() || b.previous.is_some() || b.next.is_some() || i == j {
            continue;
        }
        let last = &a.segments[a.segments.len() - 1];
        let column = a.x1 - a.x0 >= a.size * 18.0 && last.x1 >= a.x1 - a.size * 6.0;
        let open = !a.plain.ends_with(['.', ':', '!', '?', ';', '”', '"', ')']);
        let goes_on = b.plain.starts_with(char::is_lowercase) || b.source.starts_with('<') && !b.source.starts_with("<m") && !b.plain.starts_with(char::is_uppercase);
        let alike = a.base.kind == b.base.kind && a.base.bold == b.base.bold && a.base.italic == b.base.italic && a.base.color == b.base.color && (a.size - b.size).abs() <= 0.3;
        if !(column && open && goes_on && alike && b.page - a.page <= 1) {
            continue;
        }
        let (styles, atoms) = (a.styles.len(), a.atoms.len());
        let more: String = pieces(&b.source)
            .into_iter()
            .map(|piece| {
                super::tags::write(&match piece {
                    Piece::Open(n) => Piece::Open(n + styles),
                    Piece::Close(n) => Piece::Close(n + styles),
                    Piece::Atom(n) => Piece::Atom(n + atoms),
                    text => text,
                })
            })
            .collect();
        let mut all_styles = a.styles.clone();
        all_styles.extend(b.styles.iter().map(|(n, s)| (n + styles, s.clone())));
        let mut all_atoms = a.atoms.clone();
        all_atoms.extend(b.atoms.iter().map(|(n, s)| (n + atoms, s.clone())));
        let plain = format!("{} {}", a.plain, b.plain);
        let a = &mut all[i];
        a.source = format!("{} {more}", a.source);
        (a.plain, a.next, a.styles, a.atoms) = (plain, Some(j), all_styles.clone(), all_atoms.clone());
        let b = &mut all[j];
        (b.previous, b.styles, b.atoms) = (Some(i), all_styles, all_atoms);
    }
}

/// `a`'s words over `a` and `b`, so both are filled alike and `a` ends with a full line
pub fn share(a: &mut Paragraph, b: &mut Paragraph, spaceless: bool) {
    let words = std::mem::take(&mut a.words);
    if words.len() < 2 {
        a.words = words;
        return;
    }
    let count = |p: &Paragraph| p.segments.iter().map(|s| s.chars.len()).sum::<usize>() as f32;
    let (ca, cb) = (count(a), count(b));
    let middle = (words.len() as f32 * ca / (ca + cb)).round() as usize;
    let mut best: Option<(f32, usize)> = None;
    let mut tries: Vec<usize> = (middle.saturating_sub(14)..=middle + 14).map(|k| k.clamp(1, words.len() - 1)).collect();
    tries.dedup();
    tries.sort_by_key(|k| k.abs_diff(middle));
    for k in tries {
        let fit = a.fit(&words[..k], 1.0, spaceless);
        let mut value = fit.scale.min(b.fit(&words[k..], 1.0, spaceless).scale);
        if let Some(line) = fit.lines.last() {
            let full: f32 = words[line.clone()].iter().map(|w| a.word_width(w, a.size)).sum();
            value += 0.04 * (full / a.width).min(1.0);
        }
        if best.is_none_or(|(v, _)| value > v + 1e-6) {
            best = Some((value, k));
        }
    }
    let k = best.map_or(middle, |b| b.1);
    b.words = words[k..].to_vec();
    a.words = words;
    a.words.truncate(k);
    a.scale = a.fit(&a.words, 1.0, spaceless).scale;
    b.scale = b.fit(&b.words, 1.0, spaceless).scale;
}

/// Paragraphs of one kind keep one size: most of what the tightest ones need
pub fn even_out(all: &mut [Paragraph]) {
    let mut groups: HashMap<(Kind, bool, i32), Vec<usize>> = HashMap::new();
    for (i, p) in all.iter().enumerate().filter(|(_, p)| !p.words.is_empty()) {
        groups.entry((p.base.kind, p.base.bold, (p.size * 10.0).round() as i32)).or_default().push(i);
    }
    for members in groups.values() {
        let mut scales: Vec<f32> = members.iter().map(|&i| all[i].scale).collect();
        scales.sort_by(f32::total_cmp);
        let common = scales[(scales.len() as f32 * 0.12) as usize].max(0.84);
        for &i in members {
            all[i].scale = all[i].scale.min(common);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_codes_and_addresses_stay() {
        for text in ["12,500.00", "W-9", "SP.800-53", "https://www.irs.gov/w9", "name@example.com", "[12] Smith, J.", "ATS-01-HIT-S, ATS-01-HIT-M", "S, M, L, XL, XXL", "24 × 18", "IRS", "www.irs.gov", "§ 4"] {
            assert!(!worth_translating(text), "{text}");
        }
        for text in ["TIDAK ADA", "id produk", "Name", "Sign Here", "Form W-9", "Go to www.irs.gov for more", "Trust/estate", "or", "本表格"] {
            assert!(worth_translating(text), "{text}");
        }
    }

    #[test]
    fn unspaced_text_breaks_between_letters_but_not_before_a_full_stop() {
        assert_eq!(breakable("日本Form W。"), ["日", "本", "Form ", "W。"]);
        assert!(breakable("กรุณากรอกแบบฟอร์มนี้").len() > 2);
        assert!(starts_closing("。"));
    }
}
