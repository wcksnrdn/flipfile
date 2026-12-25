// The marks a paragraph is translated with, and what must come back unchanged.
//
// A paragraph goes to the model as text with its styles as <1>…</1> and what is not text
// (formulas, superscripts) as <m1/>. A translation is only taken when it holds exactly the
// same marks, and every code ("AB-123", "W-9", "(RC)") spelt as it was.

/// One piece of marked text
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece<'a> {
    Text(&'a str),
    Open(usize),
    Close(usize),
    Atom(usize),
}

/// The marks and the text between them, in order. What only looks like a mark is text.
pub fn pieces(marked: &str) -> Vec<Piece<'_>> {
    let mut out = vec![];
    let (mut text, mut at) = (0, 0);
    while let Some(found) = marked[at..].find('<') {
        let start = at + found;
        let Some((piece, len)) = mark(&marked[start..]) else {
            at = start + 1;
            continue;
        };
        if start > text {
            out.push(Piece::Text(&marked[text..start]));
        }
        out.push(piece);
        at = start + len;
        text = at;
    }
    if text < marked.len() {
        out.push(Piece::Text(&marked[text..]));
    }
    out
}

/// The mark `s` begins with, and its length: <1>, </1> or <m1/>
fn mark(s: &str) -> Option<(Piece<'static>, usize)> {
    let end = s.find('>')?;
    let inner = &s[1..end];
    let number = |digits: &str| (!digits.is_empty() && digits.len() < 5 && digits.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok()).flatten();
    let piece = if let Some(n) = inner.strip_prefix('m').and_then(|r| r.strip_suffix('/')).and_then(number) {
        Piece::Atom(n)
    } else if let Some(n) = inner.strip_prefix('/').and_then(number) {
        Piece::Close(n)
    } else {
        Piece::Open(number(inner)?)
    };
    Some((piece, end + 1))
}

/// The text without its marks
pub fn plain(marked: &str) -> String {
    pieces(marked).iter().filter_map(|p| if let Piece::Text(t) = p { Some(*t) } else { None }).collect()
}

/// The text without its styles; what stands for a formula stays
pub fn without_styles(marked: &str) -> String {
    rebuild(marked, |p| matches!(p, Piece::Text(_) | Piece::Atom(_)))
}

fn rebuild(marked: &str, keep: impl Fn(&Piece) -> bool) -> String {
    pieces(marked).iter().filter(|p| keep(p)).map(write).collect()
}

pub fn write(piece: &Piece) -> String {
    match piece {
        Piece::Text(t) => (*t).to_string(),
        Piece::Open(n) => format!("<{n}>"),
        Piece::Close(n) => format!("</{n}>"),
        Piece::Atom(n) => format!("<m{n}/>"),
    }
}

/// The marks alone, sorted: two texts with the same ones say the same about style
pub fn marks(marked: &str) -> Vec<String> {
    let mut all: Vec<String> = pieces(marked).iter().filter(|p| !matches!(p, Piece::Text(_))).map(write).collect();
    all.sort();
    all
}

pub fn atoms(marked: &str) -> Vec<String> {
    marks(marked).into_iter().filter(|m| m.starts_with("<m")).collect()
}

/// Codes: words that must not be translated or respelt (form numbers, part numbers,
/// abbreviations in brackets)
pub fn codes(marked: &str) -> Vec<String> {
    let text = plain(marked);
    let mut found: Vec<String> = vec![];
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_');
    for word in text.split(|c| !is_word(c)) {
        let word = word.trim_matches(|c| matches!(c, '.' | '-' | '_'));
        if is_code(word) {
            found.push(word.to_string());
        }
    }
    // (RC), (IRS): an abbreviation the text introduces
    for part in text.split('(').skip(1) {
        if let Some((inner, _)) = part.split_once(')')
            && (2..=6).contains(&inner.len())
            && inner.bytes().all(|b| b.is_ascii_uppercase())
        {
            found.push(inner.to_string());
        }
    }
    found.sort();
    found.dedup();
    found
}

fn is_code(word: &str) -> bool {
    if !word.is_ascii() || word.contains('_') {
        return false;
    }
    let letters = word.bytes().take_while(u8::is_ascii_alphabetic).count();
    let (head, rest) = word.split_at(letters);
    if letters == 0 || rest.is_empty() {
        return false;
    }
    let capitals = head.bytes().all(|b| b.is_ascii_uppercase());
    // EN-DE, SP.800-53: capitals, then parts of capitals and digits
    if capitals && letters >= 2 && matches!(rest.as_bytes()[0], b'-' | b'.') {
        return rest[1..].split(['-', '.']).all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()));
    }
    let digits = rest.strip_prefix('-').unwrap_or(rest);
    let count = digits.bytes().take_while(u8::is_ascii_digit).count();
    let tail = &digits[count..];
    // W-9, B12, A4a; and any word ending in two or more digits (newstest2014)
    (capitals && letters <= 4 && count > 0 && (tail.is_empty() || tail.len() == 1 && tail.as_bytes()[0].is_ascii_uppercase()))
        || (!rest.starts_with('-') && count >= 2 && tail.is_empty())
}

/// Whether `out` can stand for `source`: the same marks, every code, and no rambling
pub fn faithful(source: &str, out: &str) -> bool {
    !out.trim().is_empty()
        && marks(source) == marks(out)
        && codes(source).iter().all(|c| out.contains(c.as_str()))
        && numbers_kept(source, out)
        && out.chars().count() < source.chars().count() * 5 / 2 + 40
}

/// Every number of two digits or more is still there, as often as before. (They may be
/// written another way, 12,500.00 as 12.500,00; a single digit may become a word.)
fn numbers_kept(source: &str, out: &str) -> bool {
    let numbers = |s: &str| -> Vec<String> {
        plain(s).split(|c: char| !c.is_ascii_digit()).filter(|n| n.len() >= 2).map(|n| n.trim_start_matches('0').to_string()).collect()
    };
    let mut there = numbers(out);
    numbers(source).iter().all(|n| there.iter().position(|t| t == n).map(|i| there.swap_remove(i)).is_some())
}

/// A long code the model misspelt by a letter or two is put back as it was
pub fn mend(source: &str, out: &str) -> String {
    let mut out = out.to_string();
    for code in codes(source).into_iter().filter(|c| c.len() >= 6) {
        if out.contains(&code) {
            continue;
        }
        let close = out
            .split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
            .map(|w| w.trim_matches(['.', '-', '_']))
            .filter(|w| w.bytes().any(|b| b.is_ascii_digit()) && w.len().abs_diff(code.len()) <= 2)
            .find(|w| distance(w, &code) <= 1.max(code.len() / 8))
            .map(str::to_string);
        if let Some(word) = close {
            out = out.replace(&word, &code);
        }
    }
    out
}

/// Letters to change, add or drop to turn `a` into `b`
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(corner + 1);
        }
    }
    row[b.len()]
}

/// Styles lost with their marks come back around the same words, where those stand once
pub fn restyle(source: &str, out: &str) -> String {
    let mut out = out.to_string();
    let parts = pieces(source);
    for window in parts.windows(3) {
        let [Piece::Open(n), Piece::Text(words), Piece::Close(m)] = window else { continue };
        if n != m || words.trim().is_empty() || out.contains(&format!("<{n}>")) {
            continue;
        }
        let whole = |at: usize| {
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '<' && c != '>');
            edge(out[..at].chars().next_back()) && edge(out[at + words.len()..].chars().next())
        };
        let places: Vec<usize> = out.match_indices(words).map(|(at, _)| at).filter(|&at| whole(at)).collect();
        if let [at] = places[..] {
            out = format!("{}<{n}>{words}</{n}>{}", &out[..at], &out[at + words.len()..]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_told_from_text() {
        let text = "a < b <1>bold</1> x<m2/> <br> <m/>";
        assert_eq!(
            pieces(text),
            [Piece::Text("a < b "), Piece::Open(1), Piece::Text("bold"), Piece::Close(1), Piece::Text(" x"), Piece::Atom(2), Piece::Text(" <br> <m/>")]
        );
        assert_eq!(plain(text), "a < b bold x <br> <m/>");
        assert_eq!(without_styles(text), "a < b bold x<m2/> <br> <m/>");
        assert_eq!(pieces(text).iter().map(write).collect::<String>(), text);
    }

    #[test]
    fn codes_are_found() {
        assert_eq!(codes("Form W-9 (Rev. March 2024), EN-DE on newstest2014, SP.800-53 and A4"), ["A4", "EN-DE", "SP.800-53", "W-9", "newstest2014"]);
        assert_eq!(codes("a request for comments (RFC) and <1>B12</1>."), ["B12", "RFC"]);
        assert!(codes("The well-known state-of-the-art U.S. law of 1998, 3.5 GB, Multi-Head Attention").is_empty());
    }

    #[test]
    fn only_a_faithful_translation_is_taken() {
        assert!(faithful("See <1>Form W-9</1>.", "Lihat <1>Formulir W-9</1>."));
        assert!(!faithful("See <1>Form W-9</1>.", "Lihat Formulir W-9."));
        assert!(!faithful("See Form W-9.", "Lihat Formulir W-8."));
        assert!(!faithful("On 21 May, 420 of 1,500", "Pada 21 Mei, 402 dari 1.500"));
        assert!(faithful("On 21 May, 420 of 1,500", "Pada 21 Mei, 420 dari 1.500"));
        assert!(!faithful("Yes", ""));
        assert!(!faithful("Yes", &"ya ".repeat(40)));
    }

    #[test]
    fn misspelt_codes_are_mended() {
        assert_eq!(mend("on newstest2014.", "pada newsitest2014."), "pada newstest2014.");
        // Another number is not a spelling mistake to hide: it stays, and is not faithful
        assert_eq!(mend("Form W-9", "Formulir W-8"), "Formulir W-8");
    }

    #[test]
    fn lost_styles_return_to_the_same_words() {
        assert_eq!(restyle("Use <1>Adam</1> here", "Gunakan Adam di sini"), "Gunakan <1>Adam</1> di sini");
        assert_eq!(restyle("Use <1>Adam</1> here", "Adam dan Adam"), "Adam dan Adam");
        assert_eq!(restyle("<1>in</1> it", "dalam inti"), "dalam inti");
    }
}
