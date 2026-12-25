// Turning a document's paragraphs into another language, all of them together: short texts
// are translated knowing the document and what stands around them ("What's New" is a heading,
// not a greeting), every answer is checked before it is used (tags.rs), and names the
// document keeps using ("Multi-Head Attention") are called the same throughout.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

use super::languages::{unspaced, Language};
use super::server::{Server, PARALLEL};
use super::tags::{atoms, codes, faithful, marks, mend, plain, restyle, without_styles};

/// What answers a prompt: the engine, or a stand-in in tests
pub trait Model: Sync {
    fn ask(&self, prompt: &str, most: usize, temperature: f32) -> Result<String, String>;
}

impl Model for Server {
    fn ask(&self, prompt: &str, most: usize, temperature: f32) -> Result<String, String> {
        Server::ask(self, prompt, most, temperature)
    }
}

/// Shorter texts are translated with what stands around them
const SHORT: usize = 160;
/// ... and at most this many of them at once
const TOGETHER: usize = 10;

pub struct Translator<'a> {
    model: &'a dyn Model,
    source: Option<&'static Language>,
    target: &'static Language,
    /// What the document is: "A document titled …"
    about: String,
    answers: Mutex<HashMap<String, String>>,
}

impl<'a> Translator<'a> {
    pub fn new(model: &'a dyn Model, source: Option<&'static Language>, target: &'static Language, title: &str) -> Self {
        let title: String = title.chars().take(200).collect();
        let about = if title.is_empty() { "A document.".into() } else { format!("A document titled \"{title}\".") };
        Translator { model, source, target, about, answers: Mutex::default() }
    }

    /// Every paragraph's translation, or None where none could be trusted (it stays as it
    /// is). `done` hears how many are finished.
    pub fn all(&self, paragraphs: &[String], done: &(dyn Fn(usize, usize) + Sync)) -> Result<Vec<Option<String>>, String> {
        let plains: Vec<String> = paragraphs.iter().map(|p| plain(p)).collect();
        // The same text is translated once, where it stands first
        let mut seen = HashSet::new();
        let first: Vec<usize> = (0..paragraphs.len()).filter(|&i| seen.insert(&paragraphs[i])).collect();
        let finished = AtomicUsize::new(0);
        // Neighbours that are short (a table's cells, headings) are asked for in one go:
        // much faster than one by one, and each is the other's context
        let mut groups: Vec<Vec<usize>> = vec![];
        let mut letters = 0;
        for &i in first.iter().filter(|&&i| plains[i].chars().count() < SHORT) {
            let more = plains[i].chars().count();
            match groups.last_mut() {
                Some(group) if group.len() < TOGETHER && letters + more < 500 => group.push(i),
                _ => {
                    groups.push(vec![i]);
                    letters = 0;
                }
            }
            letters += more;
        }
        groups.retain(|g| g.len() > 1);
        let known: HashMap<usize, String> = together(&groups, |group| {
            let texts: Vec<&str> = group.iter().map(|&i| paragraphs[i].as_str()).collect();
            let answers = self.lines(&texts)?;
            let known: Vec<(usize, String)> = group.iter().zip(answers).filter_map(|(&i, a)| Some((i, a?))).collect();
            done(finished.fetch_add(known.len(), Ordering::Relaxed) + known.len(), first.len());
            Ok(known)
        })?
        .into_iter()
        .flatten()
        .collect();
        let results = together(&first, |&i| {
            if let Some(answer) = known.get(&i) {
                return Ok(Some(answer.clone()));
            }
            let before = if i > 0 { plains[i - 1].as_str() } else { "" };
            let after = plains.get(i + 1).map_or("", String::as_str);
            let out = self.paragraph(&paragraphs[i], before, after)?;
            done(finished.fetch_add(1, Ordering::Relaxed) + 1, first.len());
            Ok(out.map(|o| mend(&paragraphs[i], &o)))
        })?;
        let sources: Vec<&str> = first.iter().map(|&i| paragraphs[i].as_str()).collect();
        let results = self.agree(&sources, results)?;
        let by_text: HashMap<&str, &Option<String>> = sources.iter().copied().zip(&results).collect();
        Ok(paragraphs.iter().map(|p| by_text[p.as_str()].clone()).collect())
    }

    /// As few words as say it, for a small box that the usual translation doesn't fit
    pub fn shorter(&self, text: &str) -> Result<Option<String>, String> {
        let prompt = format!(
            "Please translate the following text into {}. Note that the translation style must strictly conform to [as short and concise as possible, for a small form field]:\n\n{text}",
            self.target.name
        );
        let out = mend(text, &self.ask(&prompt, room(text), 0.0)?);
        Ok(faithful(text, &out).then_some(out))
    }

    fn ask(&self, prompt: &str, most: usize, temperature: f32) -> Result<String, String> {
        let key = format!("{temperature}{prompt}");
        if let Some(known) = self.answers.lock().unwrap().get(&key) {
            return Ok(known.clone());
        }
        let answer = self.model.ask(prompt, most, temperature)?;
        self.answers.lock().unwrap().insert(key, answer.clone());
        Ok(answer)
    }

    fn simple(&self, text: &str) -> String {
        into(self.target, text)
    }

    fn with_background(&self, background: &str, text: &str) -> String {
        format!(
            "[Background Information]\n{background}\n\nPlease translate the following text into {}, taking the provided background information into consideration.\n\n[Source Text]\n{text}",
            self.target.name
        )
    }

    fn paragraph(&self, text: &str, before: &str, after: &str) -> Result<Option<String>, String> {
        if plain(text).chars().count() < SHORT
            && let Some(out) = self.around(text, before, after)?
        {
            return Ok(Some(out));
        }
        self.whole(text)
    }

    /// Several short texts at once, a line each; None for those whose line can't be trusted
    fn lines(&self, texts: &[&str]) -> Result<Vec<Option<String>>, String> {
        let text = texts.join("\n");
        let answer = self.ask(&self.simple(&text), room(&text), 0.0)?;
        let lines: Vec<&str> = answer.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.len() != texts.len() {
            return Ok(vec![None; texts.len()]);
        }
        let fits = |text: &str, line: &str| {
            let (a, b) = (plain(text).chars().count(), plain(line).chars().count());
            faithful(text, line) && b < a * 12 / 5 + 18 && a < b * 5 + 12
        };
        Ok(texts.iter().zip(lines).map(|(text, line)| Some(mend(text, line)).filter(|l| fits(text, l))).collect())
    }

    /// A short text, knowing the document and its neighbours; then only the document
    fn around(&self, text: &str, before: &str, after: &str) -> Result<Option<String>, String> {
        let near = format!("{}\nText before: {}\nText after: {}", self.about, tail(before, 160), head(after, 160));
        let bracket = |s: &str| s.contains('[');
        let good = |o: &str| !o.contains('\n') && o.chars().count() < text.chars().count() * 12 / 5 + 18 && faithful(text, o) && (bracket(text) || !bracket(o));
        for background in [near.as_str(), self.about.as_str()] {
            let out = self.ask(&self.with_background(background, text), room(text), 0.0)?;
            if good(&out) {
                return Ok(Some(out));
            }
            // The background came along: the text itself is the last line. Only believed
            // when it says the same taken back.
            let last = out.lines().next_back().unwrap_or("").trim();
            if good(last) && (text.contains(':') || !last.contains(':')) && self.same_taken_back(text, last)? {
                return Ok(Some(last.to_string()));
            }
        }
        Ok(None)
    }

    /// A longer text by itself, with more and more help to keep its marks
    fn whole(&self, text: &str) -> Result<Option<String>, String> {
        let most = room(text);
        let out = self.ask(&self.simple(text), most, 0.0)?;
        if faithful(text, &mend(text, &out)) {
            return Ok(Some(out));
        }
        if marks(text).is_empty() && codes(text).is_empty() {
            return Ok(None);
        }
        let strict = format!(
            "Please accurately translate the following text into {}.\nYou must retain the exact same number of delimiters (<1>, </1>, <m1/> and the like) in the translation. Strictly do not omit, escape, or translate these symbols, and pay close attention to their placement.\n\n{text}",
            self.target.name
        );
        let out = self.ask(&strict, most, 0.0)?;
        if faithful(text, &mend(text, &out)) {
            return Ok(Some(out));
        }
        // Without its styles, which then return where the same words stand
        let bare = without_styles(text);
        let out = mend(text, &without_styles(&self.ask(&self.simple(&bare), most, 0.0)?));
        if faithful(&bare, &out) {
            return Ok(Some(restyle(text, &out)));
        }
        // Formulas as the model knows them from papers
        let mut math = bare.clone();
        for atom in atoms(&bare) {
            math = math.replace(&atom, &format!("$m_{{{}}}$", &atom[2..atom.len() - 2]));
        }
        let mut out = self.ask(&self.simple(&math), most, 0.0)?;
        for atom in atoms(&bare) {
            let n = &atom[2..atom.len() - 2];
            out = out.replace(&format!("$m_{{{n}}}$"), &atom).replace(&format!("$m_{n}$"), &atom);
        }
        let out = mend(text, &out);
        Ok(faithful(&bare, &out).then(|| restyle(text, &out)))
    }

    /// Whether a translation, taken back into the document's language, still says the same
    fn same_taken_back(&self, text: &str, out: &str) -> Result<bool, String> {
        let Some(source) = self.source else { return Ok(false) };
        let back = self.ask(&into(source, &plain(out)), room(text), 0.0)?;
        if unspaced(source.code) {
            return Ok(likeness(&plain(text), &back) > 0.35);
        }
        let stems = |s: &str| -> HashSet<String> {
            s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 3).map(|w| w.chars().take(5).collect()).collect()
        };
        let (a, b) = (stems(&plain(text)), stems(&back));
        Ok(a.intersection(&b).count() as f32 >= 0.34 * a.len().max(1) as f32)
    }

    /// A term's translation, asked in several ways: the one they agree on, that also comes
    /// back the same
    fn vote(&self, term: &str, near: &str) -> Result<Option<String>, String> {
        let mut answers: Vec<String> = vec![];
        for (prompt, temperature) in [
            (self.with_background(&format!("{}\nText before: {}\nText after: ", self.about, tail(near, 160)), term), 0.0),
            (self.with_background(&self.about, term), 0.0),
            (self.simple(term), 0.0),
        ] {
            let out = self.ask(&prompt, room(term), temperature)?;
            let last = out.lines().next_back().unwrap_or("").trim().to_string();
            if last.chars().count() < term.chars().count() * 12 / 5 + 18 && faithful(term, &last) && !last.contains('[') {
                answers.push(last);
            }
        }
        let mut best: Option<(f32, String)> = None;
        for answer in answers.iter().collect::<BTreeSet<_>>() {
            let back = match self.source {
                Some(source) => likeness(&self.ask(&into(source, answer), room(term), 0.0)?, term),
                None => 0.5,
            };
            let score = answers.iter().map(|o| likeness(answer, o)).sum::<f32>() / answers.len() as f32 + 0.8 * back;
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, answer.clone()));
            }
        }
        Ok(best.filter(|(score, _)| *score > 0.75).map(|(_, answer)| answer))
    }

    /// Names used in several paragraphs are called what most of them call it; a paragraph
    /// that says it differently is translated again with that name, and only changed when
    /// little else changes
    fn agree(&self, sources: &[&str], results: Vec<Option<String>>) -> Result<Vec<Option<String>>, String> {
        let plains: Vec<String> = sources.iter().map(|s| plain(s)).collect();
        let translated: Vec<Option<String>> = results.iter().map(|r| r.as_deref().map(|r| plain(r).to_lowercase())).collect();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for text in &plains {
            for name in names(text) {
                *counts.entry(name).or_default() += 1;
            }
        }
        let mut repeated: Vec<(String, usize)> = counts.into_iter().filter(|(name, n)| *n >= 2 && !name.bytes().any(|b| b.is_ascii_digit())).collect();
        repeated.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        repeated.truncate(20);

        let agreed = together(&repeated, |(name, _)| {
            let uses: Vec<usize> = (0..plains.len()).filter(|&i| plains[i].contains(name.as_str()) && translated[i].is_some()).collect();
            // What it is called alone as a heading, asked for, or left as it is
            let mut choices: Vec<String> = uses.iter().filter(|&&i| plains[i] == *name).filter_map(|&i| results[i].as_deref().map(plain)).collect();
            choices.extend(self.vote(name, uses.first().map_or("", |&i| plains[i].as_str()))?);
            choices.push(name.clone());
            let count = |c: &str| uses.iter().filter(|&&i| translated[i].as_deref().is_some_and(|t| t.contains(&c.to_lowercase()))).count();
            let mut best = (0, String::new());
            for choice in choices {
                let n = count(&choice);
                if n > best.0 {
                    best = (n, choice);
                }
            }
            Ok((best.0 >= 2).then_some((name.clone(), best.1)))
        })?;
        let agreed: Vec<(String, String)> = agreed.into_iter().flatten().collect();

        let every: Vec<usize> = (0..sources.len()).collect();
        together(&every, |&i| {
            let Some(before) = &results[i] else { return Ok(None) };
            let said = translated[i].as_deref().unwrap_or("");
            let wrong: Vec<&(String, String)> =
                agreed.iter().filter(|(name, called)| plains[i].contains(name.as_str()) && !said.contains(&called.to_lowercase())).take(2).collect();
            if wrong.is_empty() {
                return Ok(Some(before.clone()));
            }
            let list: String = wrong.iter().map(|(name, called)| format!("{name} translates to {called}\n")).collect();
            let prompt = format!(
                "Reference the following translations:\n{list}\nTranslate the following text into {}. Note that you must ONLY output the translated result without any additional explanation:\n\n{}",
                self.target.name, sources[i]
            );
            let again = mend(sources[i], &self.ask(&prompt, room(sources[i]), 0.0)?);
            let lower = again.to_lowercase();
            let better = faithful(sources[i], &again) && wrong.iter().any(|(_, called)| lower.contains(&called.to_lowercase())) && likeness(&again, before) >= 0.62;
            Ok(Some(if better { again } else { before.clone() }))
        })
    }
}

fn into(language: &Language, text: &str) -> String {
    format!("Translate the following text into {}. Note that you should only output the translated result without any additional explanation:\n\n{text}", language.name)
}

/// Tokens enough for a translation of `text`
fn room(text: &str) -> usize {
    (text.len() + 150).min(3000)
}

fn head(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

fn tail(text: &str, most: usize) -> String {
    let skip = text.chars().count().saturating_sub(most);
    text.chars().skip(skip).collect()
}

/// How alike two texts are, 0 to 1, by the runs of 1 to 4 letters they share (chrF)
fn likeness(a: &str, b: &str) -> f32 {
    let clean = |s: &str| -> Vec<char> { s.to_lowercase().trim_matches([' ', '.']).chars().collect() };
    let (a, b) = (clean(a), clean(b));
    let (mut sum, mut sizes) = (0.0, 0);
    for n in 1..=4 {
        if a.len() < n || b.len() < n {
            break;
        }
        let (x, y) = (tally(a.windows(n)), tally(b.windows(n)));
        let shared: usize = x.iter().map(|(gram, count)| y.get(gram).map_or(0, |c| (*c).min(*count))).sum();
        sum += 2.0 * shared as f32 / (a.len() + b.len() + 2 - 2 * n) as f32;
        sizes += 1;
    }
    if sizes == 0 { 0.0 } else { sum / sizes as f32 }
}

fn tally<T: Eq + Hash>(items: impl Iterator<Item = T>) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_default() += 1;
    }
    counts
}

/// Names in a text: two to five capitalised words in a row ("Internal Revenue Service",
/// "Certificate of Foreign Status"), without the sentence's own first word
fn names(text: &str) -> BTreeSet<String> {
    const OPENERS: [&str; 10] = ["The", "This", "Our", "In", "Each", "For", "If", "See", "A", "An"];
    const LINKS: [&str; 4] = ["of", "and", "the", "for"];
    let words: Vec<&str> = text.split(' ').collect();
    let mut found = BTreeSet::new();
    let mut i = 0;
    while i < words.len() {
        // A word, and whether punctuation after it ends the name
        let clean = |w: &str| -> Option<(String, bool)> {
            let start = w.trim_start_matches(['(', '"', '“', '\'', '‘']);
            let core = start.trim_end_matches(|c: char| !c.is_alphanumeric());
            let ok = core.chars().next().is_some_and(char::is_uppercase) && core.chars().count() > 1 && core.chars().all(|c| c.is_alphanumeric() || c == '-');
            ok.then(|| (core.to_string(), core.len() != start.len()))
        };
        let Some((word, mut ended)) = clean(words[i]).filter(|(w, _)| !OPENERS.contains(&w.as_str())) else {
            i += 1;
            continue;
        };
        let mut name = vec![word];
        let mut count = 1;
        let mut next = i + 1;
        while !ended && count < 5 && next < words.len() {
            let link = LINKS.contains(&words[next]) && next + 1 < words.len();
            let at = if link { next + 1 } else { next };
            // (an opening bracket starts something else)
            let Some((word, end)) = clean(words[at]).filter(|_| words[at].starts_with(char::is_alphanumeric)) else { break };
            if link {
                name.push(words[next].to_string());
            }
            name.push(word);
            (ended, count, next) = (end, count + 1, at + 1);
        }
        if count >= 2 {
            found.insert(name.join(" "));
        }
        i = next;
    }
    found
}

/// Runs `f` over all items, as many at once as the engine takes, in order. The first error
/// stops the rest.
fn together<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> Result<R, String> + Sync) -> Result<Vec<R>, String> {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let results: Mutex<Vec<Option<Result<R, String>>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    let batch = crate::convert::process::current();
    std::thread::scope(|s| {
        for _ in 0..PARALLEL.min(items.len()) {
            s.spawn(|| {
                let _batch = crate::convert::process::enter(batch);
                while !failed.load(Ordering::Relaxed) {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    let result = f(item);
                    failed.fetch_or(result.is_err(), Ordering::Relaxed);
                    results.lock().unwrap()[i] = Some(result);
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    if let Some(i) = results.iter().position(|r| matches!(r, Some(Err(_)))) {
        return Err(results.swap_remove(i).and_then(Result::err).unwrap_or_default());
    }
    Ok(results.into_iter().flatten().filter_map(Result::ok).collect())
}

#[cfg(test)]
mod tests {
    use super::super::languages::find;
    use super::*;

    /// Answers by what the prompt ends with
    struct Script(Vec<(&'static str, &'static str, &'static str)>);
    impl Model for Script {
        fn ask(&self, prompt: &str, _: usize, _: f32) -> Result<String, String> {
            let hit = self.0.iter().find(|(kind, text, _)| prompt.contains(kind) && prompt.ends_with(text));
            Ok(hit.map_or_else(String::new, |(_, _, answer)| (*answer).to_string()))
        }
    }

    fn run(script: Vec<(&'static str, &'static str, &'static str)>, texts: &[&str]) -> Vec<Option<String>> {
        let model = Script(script);
        let texts: Vec<String> = texts.iter().map(|t| (*t).to_string()).collect();
        Translator::new(&model, find("en"), find("id").unwrap(), "Test").all(&texts, &|_, _| {}).unwrap()
    }

    #[test]
    fn short_texts_know_their_document() {
        let script = vec![("[Background", "What's New", "Yang Baru"), ("Translate the", "What's New", "Apa Kabar?")];
        assert_eq!(run(script, &["What's New"]), [Some("Yang Baru".into())]);
    }

    #[test]
    fn lost_marks_are_asked_for_and_then_restored() {
        let long = "See <1>Adam</1> with <m1/> and the many other words that make this paragraph long enough to be translated by itself, without any of the text that stands around it on the page.";
        let bare = "See Adam with <m1/> and the many other words that make this paragraph long enough to be translated by itself, without any of the text that stands around it on the page.";
        let script = vec![("only output", long, "Lihat Adam"), ("delimiters", long, "Lihat Adam"), ("only output", bare, "Lihat Adam dengan <m1/> dan lainnya")];
        assert_eq!(run(script, &[long]), [Some("Lihat <1>Adam</1> dengan <m1/> dan lainnya".into())]);
        // Nothing to trust: the paragraph stays as it is
        assert_eq!(run(vec![], &[long]), [None]);
    }

    #[test]
    fn repeated_texts_are_translated_once_and_all_are_filled() {
        let script = vec![("[Background", "Name", "Nama"), ("[Background", "Date", "Tanggal")];
        assert_eq!(run(script, &["Name", "Date", "Name"]), ["Nama", "Tanggal", "Nama"].map(|t| Some(t.to_string())));
    }

    #[test]
    fn an_engine_that_stops_is_an_error() {
        struct Gone;
        impl Model for Gone {
            fn ask(&self, _: &str, _: usize, _: f32) -> Result<String, String> {
                Err("the translation engine stopped".into())
            }
        }
        let texts: Vec<String> = (0..9).map(|i| format!("Text {i}")).collect();
        let result = Translator::new(&Gone, None, find("id").unwrap(), "").all(&texts, &|_, _| {});
        assert_eq!(result, Err("the translation engine stopped".into()));
    }

    #[test]
    fn names_are_found() {
        let of = |text: &str| names(text).into_iter().collect::<Vec<_>>();
        assert_eq!(of("The Internal Revenue Service (IRS) sends a Certificate of Foreign Status."), ["Certificate of Foreign Status", "Internal Revenue Service"]);
        assert_eq!(of("We use Multi-Head Attention, Layer Normalization."), ["Layer Normalization", "Multi-Head Attention"]);
        assert!(of("This is a plain sentence. Another one.").is_empty());
    }

    #[test]
    fn likeness_runs_from_nothing_to_the_same() {
        assert!((likeness("Status Pajak.", "status pajak") - 1.0).abs() < 1e-6);
        assert!(likeness("abcd", "wxyz") < 0.01);
        assert!(likeness("Kerangka Kerja", "Rangka Kerja") > 0.7);
    }
}
