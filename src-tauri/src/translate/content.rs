// Taking text off a page without touching anything else on it. A page is a list of
// drawing instructions; only those that show the text in question are cut, every other
// byte stays. (PDFium can write a page anew as well, but loses what it doesn't fully
// know, such as colours given by a profile, which came out black.)

/// An instruction that draws something PDFium counts as an object
#[derive(Clone, Copy, Debug, PartialEq)]
enum Draws {
    Text,
    Path,
}

struct Instruction {
    /// Where its operands begin and it ends
    from: usize,
    to: usize,
    name: (usize, usize),
    draws: Option<Draws>,
    /// It says where the next text goes, whatever was shown before
    places: bool,
}

/// How many texts and paths the instructions draw: the same as PDFium's objects, or
/// they can't be matched up
pub fn count(content: &[u8]) -> (usize, usize) {
    let all = instructions(content);
    let of = |kind| all.iter().filter(|i| i.draws == Some(kind)).count();
    (of(Draws::Text), of(Draws::Path))
}

/// The instructions without the texts and paths named by their number. `advance` tells how
/// far a text moved what follows it on its line, in thousandths of its size.
pub fn without(content: &[u8], text: impl Fn(usize) -> bool, path: impl Fn(usize) -> bool, advance: impl Fn(usize) -> f32) -> Vec<u8> {
    let all = instructions(content);
    let mut out = Vec::with_capacity(content.len());
    let (mut at, mut texts, mut paths) = (0, 0, 0);
    for (n, i) in all.iter().enumerate() {
        let gone = match i.draws {
            Some(Draws::Text) => {
                texts += 1;
                text(texts - 1)
            }
            Some(Draws::Path) => {
                paths += 1;
                path(paths - 1)
            }
            None => false,
        };
        if !gone {
            continue;
        }
        let name = &content[i.name.0..i.name.1];
        if i.draws == Some(Draws::Path) {
            // The path is still built, then dropped
            out.extend_from_slice(&content[at..i.from]);
            out.extend_from_slice(b" n ");
            at = i.to;
            continue;
        }
        out.extend_from_slice(&content[at..i.from]);
        out.push(b' ');
        if name == b"\"" {
            let numbers: Vec<&[u8]> = content[i.from..i.to].split(u8::is_ascii_whitespace).filter(|w| !w.is_empty()).take(2).collect();
            if let [word, letter] = numbers[..] {
                out.extend_from_slice(&[word, b" Tw ", letter.split(|b| *b == b'(' || *b == b'<').next().unwrap_or(b"0"), b" Tc "].concat());
            }
        }
        if matches!(name, b"'" | b"\"") {
            out.extend_from_slice(b"T* ");
        }
        // Text right behind it on its line keeps its place
        let next = all[n + 1..].iter().find(|i| i.draws == Some(Draws::Text) || i.places);
        if next.is_some_and(|i| !i.places) {
            out.extend_from_slice(format!("[{:.2}] TJ ", -advance(texts - 1)).as_bytes());
        }
        at = i.to;
    }
    out.extend_from_slice(&content[at..]);
    out
}

fn instructions(content: &[u8]) -> Vec<Instruction> {
    let space = |b: u8| matches!(b, 0 | 9 | 10 | 12 | 13 | 32);
    let ends = |b: u8| space(b) || matches!(b, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%');
    let mut out = vec![];
    let (mut at, mut from) = (0, None);
    // Whether the operands hold a text, and how many points the path being built has
    let (mut shows, mut points) = (false, 0);
    while at < content.len() {
        let b = content[at];
        if space(b) {
            at += 1;
            continue;
        }
        if b == b'%' {
            at += content[at..].iter().position(|b| matches!(b, 10 | 13)).unwrap_or(content.len() - at);
            continue;
        }
        let start = *from.get_or_insert(at);
        match b {
            b'(' => {
                let (mut depth, begin) = (0, at);
                while at < content.len() {
                    match content[at] {
                        b'\\' => at += 1,
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                    at += 1;
                    if depth == 0 {
                        break;
                    }
                }
                shows |= at > begin + 2;
            }
            b'<' if content.get(at + 1) != Some(&b'<') => {
                let len = content[at..].iter().position(|b| *b == b'>').unwrap_or(content.len() - at - 1);
                shows |= len > 1;
                at += len + 1;
            }
            b'<' | b'>' if content.get(at + 1) == Some(&b) => at += 2,
            b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b')' => at += 1,
            b'/' => {
                at += 1;
                while at < content.len() && !ends(content[at]) {
                    at += 1;
                }
            }
            _ => {
                let begin = at;
                while at < content.len() && !ends(content[at]) {
                    at += 1;
                }
                let word = &content[begin..at];
                if matches!(b, b'0'..=b'9' | b'+' | b'-' | b'.') || matches!(word, b"true" | b"false" | b"null") {
                    continue;
                }
                let mut draws = None;
                match word {
                    b"Tj" | b"TJ" | b"'" | b"\"" if shows => draws = Some(Draws::Text),
                    b"m" | b"l" => points += 1,
                    b"c" | b"v" | b"y" => points += 3,
                    b"re" => points += 5,
                    b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*" | b"S" | b"s" => {
                        draws = (points > 1).then_some(Draws::Path);
                        points = 0;
                    }
                    b"n" => points = 0,
                    // A picture's bytes in the middle of the page: up to its "EI"
                    b"ID" => {
                        at += 1;
                        while at < content.len() {
                            let end = content[at..].starts_with(b"EI") && space(content[at - 1]) && content.get(at + 2).is_none_or(|b| space(*b));
                            if end {
                                break;
                            }
                            at += 1;
                        }
                        at = (at + 2).min(content.len());
                    }
                    _ => {}
                }
                let places = matches!(word, b"BT" | b"Td" | b"TD" | b"Tm" | b"T*" | b"'" | b"\"");
                out.push(Instruction { from: start, to: at, name: (begin, begin + word.len()), draws, places });
                (from, shows) = (None, false);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &[u8] = b"/c0 cs 0.1 scn 0 0 10 10 re f % (no text) Tj\nBT /F 9 Tf 1 0 0 1 5 5 Tm (a\\)(b)) Tj [(c) -20 <64>] TJ 0 -9 Td () Tj <00> Tj ET 1 1 m S 0 0 m 5 5 l S BI /W 1 ID x(Tj EI Q";

    #[test]
    fn only_what_is_drawn_counts() {
        assert_eq!(count(PAGE), (3, 2));
    }

    #[test]
    fn everything_else_stays_as_it_was() {
        assert_eq!(without(PAGE, |_| false, |_| false, |_| 0.0), PAGE);
        let out = String::from_utf8(without(PAGE, |n| n != 1, |n| n == 1, |_| 500.0)).unwrap();
        // The first text's room is kept for the second; the third had its own place
        assert!(out.contains("5 5 Tm  [-500.00] TJ  [(c) -20 <64>] TJ 0 -9 Td () Tj   ET"), "{out}");
        assert!(out.starts_with("/c0 cs 0.1 scn 0 0 10 10 re f"), "{out}");
        assert!(out.contains("5 5 l  n  BI /W 1 ID x(Tj EI Q"), "{out}");
    }

    #[test]
    fn text_on_the_next_line_still_goes_there() {
        let out = without(b"BT 1 2(a)\" (b)' ET", |_| true, |_| false, |_| 9.0);
        assert_eq!(String::from_utf8(out).unwrap(), "BT  1 Tw 2 Tc T*   T*  ET");
    }
}
