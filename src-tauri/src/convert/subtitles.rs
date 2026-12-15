// Subtitles and synced lyrics from one format to another: SRT, WebVTT, ASS/SSA, LRC,
// YouTube's SBV, TTML/DFXP (broadcast and streaming), SAMI, MicroDVD and SubViewer,
// and plain text or a transcript. Video > Tools > Subtitles and
// Music > Transcribe convert a subtitle file dropped on them instead of listening to it,
// and Transcribe writes its cues through the same writers (ASS, LRC).
//
// Subtitle files come from everywhere: in UTF-8 with or without a BOM, in UTF-16 (from
// Windows tools), or in an old single-byte code page (Windows-1252 and its relatives),
// with Windows or Unix line ends, numbered or not. The reader takes all of them, keeps
// line breaks and italics/bold/underline, and drops styling other formats can't show.

use std::fs;
use std::path::Path;

use super::input::file_name;
use super::output::{save_err, sibling_output_path, unique_output_path};
use super::Converted;

/// One subtitle: when it shows, and its lines (`\n`-separated) with `<i>`, `<b>` and
/// `<u>` tags for styling
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// Whether `path` is a subtitle or lyrics file, by its name
pub(super) fn is_subtitle(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    matches!(ext.as_str(), "srt" | "vtt" | "webvtt" | "ass" | "ssa" | "lrc" | "sbv" | "ttml" | "dfxp" | "smi" | "sami" | "sub")
}

/// Converts the subtitle file `input` for a Transcribe target (`tr-srt`, `tr-lrc`...)
pub(super) fn convert_subtitles(input: &Path, format: &str, out_dir: Option<&Path>) -> Result<Converted, String> {
    let name = file_name(input);
    let bytes = fs::read(input).map_err(|e| format!("\"{name}\" could not be read: {e}"))?;
    let text = decode(&bytes);
    let cues = parse(&text, input).ok_or_else(|| format!("\"{name}\" has no subtitles flipfile can read"))?;
    let ext = match format {
        "tr-srt" => "srt",
        "tr-vtt" => "vtt",
        "tr-ass" => "ass",
        "tr-lrc" => "lrc",
        "tr-sbv" => "sbv",
        "tr-ttml" => "ttml",
        "tr-txt" => "txt",
        "tr-md" => "md",
        "tr-docx" => "docx",
        _ => return Err(format!("\"{name}\": subtitles can't become {format}")),
    };
    let same = input.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(ext));
    if same {
        return Err(format!("\"{name}\" is already {}", ext.to_uppercase()));
    }
    let title = input.file_stem().and_then(|s| s.to_str()).unwrap_or("Subtitles");
    let data = match ext {
        "srt" => write_srt(&cues).into_bytes(),
        "vtt" => write_vtt(&cues).into_bytes(),
        "ass" => write_ass(&cues, title).into_bytes(),
        "lrc" => write_lrc(&cues).into_bytes(),
        "sbv" => write_sbv(&cues).into_bytes(),
        "ttml" => write_ttml(&cues).into_bytes(),
        "txt" => write_text(&cues).into_bytes(),
        "md" => format!("# {title}\n\n{}", write_text(&cues).replace('\n', "\n\n")).into_bytes(),
        _ => {
            use super::office_extra::{blocks_to_docx, DocBlock};
            let mut blocks = vec![DocBlock::Heading(1, title.to_string())];
            blocks.extend(transcript_paragraphs(&cues).into_iter().map(DocBlock::Paragraph));
            blocks_to_docx(&blocks).map_err(|e| format!("\"{name}\": {e}"))?
        }
    };
    // Subtitles keep the video's name so players find them; documents say what they are
    let output = match ext {
        "txt" | "md" | "docx" => unique_output_path(input, out_dir, "transcript", ext),
        _ => sibling_output_path(input, out_dir, ext),
    };
    fs::write(&output, data).map_err(save_err)?;
    let note = Some(format!("{} subtitles", cues.len()));
    Ok(Converted { path: output.to_string_lossy().into_owned(), pages: 0, sizes: None, note })
}

// ─── Reading ───────────────────────────────────────────────────────────────

/// Text in whatever encoding a subtitle file uses
pub(crate) fn decode(bytes: &[u8]) -> String {
    if let Some((encoding, bom)) = encoding_rs::Encoding::for_bom(bytes) {
        return encoding.decode_without_bom_handling(&bytes[bom..]).0.into_owned();
    }
    // UTF-16 without a BOM: every other byte of plain text is zero
    if bytes.len() >= 4 && bytes.len().is_multiple_of(2) {
        let zeros_odd = bytes.iter().skip(1).step_by(2).take(200).filter(|&&b| b == 0).count();
        let zeros_even = bytes.iter().step_by(2).take(200).filter(|&&b| b == 0).count();
        let half = bytes.len().min(400) / 4;
        if zeros_odd > half && zeros_even == 0 {
            return encoding_rs::UTF_16LE.decode_without_bom_handling(bytes).0.into_owned();
        }
        if zeros_even > half && zeros_odd == 0 {
            return encoding_rs::UTF_16BE.decode_without_bom_handling(bytes).0.into_owned();
        }
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        // Older subtitle sites and tools wrote the Windows code page
        Err(_) => encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes).0.into_owned(),
    }
}

/// The cues of a subtitle file, recognised by its contents (then by its name), sorted
/// by start time; `None` when there are none
pub(crate) fn parse(text: &str, path: &Path) -> Option<Vec<Cue>> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    let head = text.trim_start();
    let lower_head: String = head.chars().take(2048).collect::<String>().to_ascii_lowercase();
    // XML formats first: their comments hold "-->" too
    let mut cues = if matches!(ext.as_str(), "ttml" | "dfxp") || (lower_head.starts_with('<') && (lower_head.contains("<tt ") || lower_head.contains("<tt>") || lower_head.contains("<tt:tt"))) {
        parse_ttml(&text)
    } else if matches!(ext.as_str(), "smi" | "sami") || lower_head.contains("<sami") {
        parse_sami(&text)
    } else if is_microdvd(&text) {
        parse_microdvd(&text)
    } else if head.starts_with("WEBVTT") {
        parse_timed_blocks(&text, true)
    } else if head.starts_with("[Script Info]") || text.contains("\nDialogue:") || ext == "ass" || ext == "ssa" {
        parse_ass(&text)
    } else if ext == "lrc" || is_lrc(&text) {
        parse_lrc(&text)
    } else if ext == "sbv" || is_sbv(&text) {
        // SubViewer (.sub) is SBV with a header and [br] for line breaks
        parse_sbv(&text.replace("[br]", "\n").replace("[BR]", "\n"))
    } else {
        parse_timed_blocks(&text, false)
    };
    cues.retain(|c| !c.text.trim().is_empty() && c.end >= c.start);
    cues.sort_by(|a, b| a.start.total_cmp(&b.start));
    (!cues.is_empty()).then_some(cues)
}

/// `01:02:03,456`, `01:02:03.456`, `02:03.456` or `1:02:03.4`: seconds
fn timestamp(s: &str) -> Option<f64> {
    let s = s.trim();
    let (clock, fraction) = match s.rfind([',', '.']) {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    };
    let parts: Vec<&str> = clock.split(':').collect();
    if parts.is_empty() || parts.len() > 3 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let mut seconds = 0.0;
    for part in &parts {
        seconds = seconds * 60.0 + part.parse::<f64>().ok()?;
    }
    if !fraction.is_empty() {
        if !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        seconds += format!("0.{fraction}").parse::<f64>().ok()?;
    }
    Some(seconds)
}

/// SRT and WebVTT: blocks separated by blank lines, each `start --> end` and its text
/// (SRT numbers its cues, WebVTT may name them, and adds NOTE, STYLE and REGION blocks)
fn parse_timed_blocks(text: &str, vtt: bool) -> Vec<Cue> {
    let mut cues = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let Some(arrow) = lines[i].find("-->") else {
            i += 1;
            continue;
        };
        let start = timestamp(lines[i][..arrow].trim());
        // WebVTT cue settings follow the end time ("00:01.000 align:start")
        let end = lines[i][arrow + 3..].split_whitespace().next().and_then(timestamp);
        i += 1;
        let mut body = Vec::new();
        while i < lines.len() && !lines[i].trim().is_empty() {
            // A cue without a blank line before the next one's number and times
            if lines.get(i + 1).is_some_and(|next| next.contains("-->")) && lines[i].trim().bytes().all(|b| b.is_ascii_digit()) {
                break;
            }
            if lines[i].contains("-->") {
                break;
            }
            body.push(lines[i]);
            i += 1;
        }
        if let (Some(start), Some(end)) = (start, end) {
            let text = body.join("\n");
            cues.push(Cue { start, end, text: if vtt { clean_vtt(&text) } else { clean_html(&text) } });
        }
    }
    cues
}

/// SRT text: keeps `<i>`, `<b>`, `<u>`, drops `<font>` and other tags, and ASS-style
/// `{\an8}` overrides some SRT files carry
fn clean_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(['<', '{']) {
        out.push_str(&rest[..open]);
        let close = if rest[open..].starts_with('<') { '>' } else { '}' };
        let Some(len) = rest[open..].find(close) else {
            out.push_str(&rest[open..]);
            rest = "";
            break;
        };
        let tag = &rest[open..open + len + 1];
        let inner = tag[1..tag.len() - 1].trim().to_ascii_lowercase();
        if close == '>' && matches!(inner.as_str(), "i" | "/i" | "b" | "/b" | "u" | "/u") {
            out.push_str(&format!("<{inner}>"));
        } else if close == '>' && !inner.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') {
            out.push_str(tag); // "<3", "a < b"
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    unescape(&out)
}

/// WebVTT text: also drops voice and class spans (`<v Roger>`, `<c.yellow>`) and inline
/// timestamps (karaoke)
fn clean_vtt(text: &str) -> String {
    clean_html(&strip_word_stamps(text))
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "‹").replace("&gt;", "›").replace("&nbsp;", " ").replace("&amp;", "&").replace('‹', "<").replace('›', ">")
}

/// ASS/SSA: `Dialogue:` lines, their fields in the order `Format:` gives
fn parse_ass(text: &str) -> Vec<Cue> {
    let mut fields: Vec<String> = ["layer", "start", "end", "style", "name", "marginl", "marginr", "marginv", "effect", "text"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut in_events = false;
    let mut cues = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        if line.starts_with('[') {
            in_events = line.eq_ignore_ascii_case("[events]");
            continue;
        }
        if in_events && let Some(format) = line.strip_prefix("Format:") {
            fields = format.split(',').map(|f| f.trim().to_ascii_lowercase()).collect();
            continue;
        }
        let Some(rest) = line.strip_prefix("Dialogue:") else { continue };
        let values: Vec<&str> = rest.splitn(fields.len(), ',').collect();
        let get = |name: &str| fields.iter().position(|f| f == name).and_then(|i| values.get(i)).map(|v| v.trim());
        let (Some(start), Some(end), Some(text)) = (get("start").and_then(timestamp), get("end").and_then(timestamp), get("text")) else {
            continue;
        };
        cues.push(Cue { start, end, text: clean_ass(text) });
    }
    cues
}

/// ASS text: `\N` breaks lines, `{\i1}`/`{\b1}`/`{\u1}` style, other overrides go
fn clean_ass(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    let mut open: Vec<char> = Vec::new();
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(len) = rest[start..].find('}') else {
            rest = &rest[start..];
            break;
        };
        for tag in rest[start + 1..start + len].split('\\') {
            for (style, on) in [('i', "i1"), ('b', "b1"), ('u', "u1")] {
                if tag == on && !open.contains(&style) {
                    out.push_str(&format!("<{style}>"));
                    open.push(style);
                } else if tag == format!("{style}0") && open.contains(&style) {
                    out.push_str(&format!("</{style}>"));
                    open.retain(|&s| s != style);
                }
            }
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    for style in open.iter().rev() {
        out.push_str(&format!("</{style}>"));
    }
    out.replace("\\N", "\n").replace("\\n", "\n").replace("\\h", " ")
}

fn is_lrc(text: &str) -> bool {
    let timed = text.lines().filter(|l| !lrc_stamps(l).0.is_empty()).count();
    timed >= 2 && !text.contains("-->")
}

/// The `[mm:ss.xx]` stamps at the start of an LRC line (a line sung twice has two), and
/// its text
fn lrc_stamps(line: &str) -> (Vec<f64>, &str) {
    let mut stamps = Vec::new();
    let mut rest = line.trim_start();
    while let Some(after) = rest.strip_prefix('[') {
        let Some(close) = after.find(']') else { break };
        match timestamp(&after[..close]) {
            Some(t) if after[..close].contains(':') => stamps.push(t),
            _ => break,
        }
        rest = &after[close + 1..];
    }
    (stamps, rest)
}

/// LRC lyrics: each line shows until the next starts; `[offset:+/-ms]` shifts them all.
/// Word-by-word `<mm:ss.xx>` stamps (enhanced LRC) are dropped.
fn parse_lrc(text: &str) -> Vec<Cue> {
    let mut offset = 0.0;
    let mut lines: Vec<(f64, String)> = Vec::new();
    for line in text.lines() {
        let (stamps, rest) = lrc_stamps(line);
        if stamps.is_empty() {
            if let Some(value) = line.trim().strip_prefix("[offset:").and_then(|v| v.strip_suffix(']')) {
                // Positive means the lyrics come sooner
                offset = value.trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
            }
            continue;
        }
        let words = strip_word_stamps(rest).trim().to_string();
        for stamp in stamps {
            lines.push((stamp, words.clone()));
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cues = Vec::new();
    for (i, (start, text)) in lines.iter().enumerate() {
        // The last line shows for a few seconds; an empty line only ends the one before
        let next = lines.get(i + 1).map_or(start + 4.0, |n| n.0);
        if !text.is_empty() {
            let start = (start - offset).max(0.0);
            cues.push(Cue { start, end: (next - offset).max(start).min(start + 10.0), text: text.clone() });
        }
    }
    cues
}

fn strip_word_stamps(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        match rest[open..].find('>') {
            Some(close) if timestamp(&rest[open + 1..open + close]).is_some() => rest = &rest[open + close + 1..],
            _ => {
                out.push('<');
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn sbv_times(line: &str) -> Option<(f64, f64)> {
    let (a, b) = line.trim().split_once(',')?;
    Some((timestamp(a)?, timestamp(b)?))
}

fn is_sbv(text: &str) -> bool {
    text.lines().filter(|l| sbv_times(l).is_some()).take(2).count() == 2
}

/// YouTube's SBV: `0:00:01.000,0:00:03.000` and the text below it
fn parse_sbv(text: &str) -> Vec<Cue> {
    let mut cues = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((start, end)) = sbv_times(line) else { continue };
        let mut body = Vec::new();
        while let Some(next) = lines.peek() {
            if next.trim().is_empty() || sbv_times(next).is_some() {
                break;
            }
            body.push(lines.next().unwrap());
        }
        cues.push(Cue { start, end, text: clean_html(&body.join("\n")) });
    }
    cues
}

// ─── TTML / DFXP, SAMI, MicroDVD ──────────────────────────────────────────

/// A TTML time: a clock (`00:01:02.500`, or `00:01:02:12` with frames), or an offset
/// (`62.5s`, `1500ms`, `90f`, `2h`, `1.5m`, `10000t` in ticks)
fn ttml_time(s: &str, frame_rate: f64, tick_rate: f64) -> Option<f64> {
    let s = s.trim();
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 4 {
        let clock = timestamp(&parts[..3].join(":"))?;
        return Some(clock + parts[3].parse::<f64>().ok()? / frame_rate);
    }
    if parts.len() >= 2 {
        return timestamp(s);
    }
    let unit_at = s.find(|c: char| c.is_ascii_alphabetic())?;
    let value: f64 = s[..unit_at].parse().ok()?;
    Some(match &s[unit_at..] {
        "h" => value * 3600.0,
        "m" => value * 60.0,
        "s" => value,
        "ms" => value / 1000.0,
        "f" => value / frame_rate,
        "t" => value / tick_rate,
        _ => return None,
    })
}

/// TTML (and DFXP, its older name): `<p begin end>` paragraphs, timed against the
/// `<body>` and `<div>` around them, with `<br/>` and styled `<span>`s inside
fn parse_ttml(text: &str) -> Vec<Cue> {
    if crate::office::xml_too_deep(text) {
        return vec![];
    }
    let Ok(doc) = roxmltree::Document::parse_with_options(text, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }) else {
        return vec![];
    };
    let root = doc.root_element();
    let attr = |node: roxmltree::Node, name: &str| node.attributes().find(|a| a.name() == name).map(|a| a.value().to_string());
    let frame_rate = attr(root, "frameRate").and_then(|r| r.parse::<f64>().ok()).filter(|r| *r > 0.0).unwrap_or(30.0)
        * attr(root, "frameRateMultiplier")
            .and_then(|m| m.split_once(' ').and_then(|(a, b)| Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)))
            .unwrap_or(1.0);
    let tick_rate = attr(root, "tickRate").and_then(|r| r.parse::<f64>().ok()).filter(|r| *r > 0.0).unwrap_or(frame_rate);
    let time = |node: roxmltree::Node, name: &str| attr(node, name).and_then(|t| ttml_time(&t, frame_rate, tick_rate));
    // Named styles, for spans that say style="s1" instead of tts:fontStyle
    let styles: std::collections::HashMap<String, roxmltree::Node> = doc
        .descendants()
        .filter(|n| n.tag_name().name() == "style")
        .filter_map(|n| Some((attr(n, "id")?, n)))
        .collect();
    let style_of = |node: roxmltree::Node, name: &str| {
        attr(node, name).or_else(|| attr(node, "style").and_then(|id| id.split_whitespace().find_map(|id| styles.get(id).and_then(|s| attr(*s, name)))))
    };

    fn body_text(node: roxmltree::Node, out: &mut String, style: &dyn Fn(roxmltree::Node, &str) -> Option<String>) {
        for child in node.children() {
            if child.is_text() {
                // Line breaks in the file are layout, not the subtitle's
                let t = child.text().unwrap_or("").replace(['\n', '\t'], " ");
                out.push_str(&t);
            } else if child.tag_name().name() == "br" {
                out.push('\n');
            } else if child.is_element() {
                let tags: Vec<&str> = [
                    (style(child, "fontStyle").is_some_and(|v| v == "italic" || v == "oblique"), "i"),
                    (style(child, "fontWeight").is_some_and(|v| v == "bold"), "b"),
                    (style(child, "textDecoration").is_some_and(|v| v.contains("underline")), "u"),
                ]
                .into_iter()
                .filter_map(|(on, tag)| on.then_some(tag))
                .collect();
                tags.iter().for_each(|t| out.push_str(&format!("<{t}>")));
                body_text(child, out, style);
                tags.iter().rev().for_each(|t| out.push_str(&format!("</{t}>")));
            }
        }
    }

    let mut cues = Vec::new();
    for p in doc.descendants().filter(|n| n.tag_name().name() == "p") {
        // A paragraph's times count from the begin of the body and divs it sits in
        let offset: f64 = p.ancestors().skip(1).filter_map(|a| time(a, "begin")).sum();
        let Some(begin) = time(p, "begin") else { continue };
        let Some(end) = time(p, "end").or_else(|| time(p, "dur").map(|d| begin + d)) else { continue };
        let mut text = String::new();
        let p_style = |n: roxmltree::Node, name: &str| style_of(n, name);
        body_text(p, &mut text, &p_style);
        let text = text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
        cues.push(Cue { start: offset + begin, end: offset + end, text: text.trim().to_string() });
    }
    cues
}

/// Microsoft's SAMI (.smi): `<SYNC Start=ms>` marks, each showing until the next; a
/// file with several languages (`<P Class=ENCC>`, `<P Class=KRCC>`) gives the first
fn parse_sami(text: &str) -> Vec<Cue> {
    let lower = text.to_ascii_lowercase();
    let mut syncs: Vec<(f64, usize, usize)> = Vec::new(); // start, where its text begins and ends
    let mut at = 0;
    while let Some(found) = lower[at..].find("<sync") {
        let tag_start = at + found;
        let Some(tag_len) = lower[tag_start..].find('>') else { break };
        let tag = &lower[tag_start..tag_start + tag_len];
        let start = tag.find("start").and_then(|i| {
            let digits: String = tag[i + 5..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<f64>().ok()
        });
        let body_start = tag_start + tag_len + 1;
        if let Some(last) = syncs.last_mut() {
            last.2 = tag_start;
        }
        if let Some(start) = start {
            syncs.push((start / 1000.0, body_start, lower.len()));
        }
        at = body_start;
    }
    if let Some(last) = syncs.last_mut() {
        last.2 = lower[last.1..].find("</body").map_or(lower.len(), |i| last.1 + i);
    }
    let class_of = |body: &str| body.find("class").map(|i| body[i + 5..].trim_start_matches(['=', ' ', '"']).chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>());
    let first_class = syncs.iter().find_map(|s| class_of(&lower[s.1..s.2]));
    let mut cues: Vec<Cue> = Vec::new();
    let mut last_start = f64::NEG_INFINITY;
    for (i, &(start, from, to)) in syncs.iter().enumerate() {
        let body = &text[from..to];
        if first_class.is_some() && class_of(&lower[from..to]).is_some_and(|c| Some(&c) != first_class.as_ref()) {
            continue;
        }
        let end = syncs[i + 1..].iter().map(|s| s.0).find(|&s| s > start).unwrap_or(start + 4.0);
        let body = body.replace("<br>", "\n").replace("<BR>", "\n").replace("<br/>", "\n").replace("<br />", "\n");
        let text = clean_html(&body).replace('\u{a0}', " ");
        let text = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
        if start == last_start {
            continue;
        }
        last_start = start;
        cues.push(Cue { start, end, text });
    }
    cues
}

/// A MicroDVD line, `{start frame}{end frame}text`
fn microdvd_line(line: &str) -> Option<(u64, Option<u64>, &str)> {
    let rest = line.trim_start().strip_prefix('{')?;
    let (a, rest) = rest.split_once('}')?;
    let rest = rest.strip_prefix('{')?;
    let (b, text) = rest.split_once('}')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok(), text))
}

fn is_microdvd(text: &str) -> bool {
    text.lines().filter(|l| !l.trim().is_empty()).take(3).all(|l| microdvd_line(l).is_some()) && text.lines().any(|l| microdvd_line(l).is_some())
}

/// MicroDVD (.sub): frames instead of times, at the frame rate its first line may give
/// (`{1}{1}23.976`), else 23.976 (most films); `|` breaks lines, `{y:i}` makes italics
fn parse_microdvd(text: &str) -> Vec<Cue> {
    let mut fps = 23.976;
    let mut cues = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some((a, b, body)) = microdvd_line(line) else { continue };
        if i == 0 && a <= 1 && b.is_some_and(|b| b <= 1) && let Ok(rate) = body.trim().parse::<f64>() && rate > 0.0 {
            fps = rate;
            continue;
        }
        let mut italic_all = false;
        let mut lines = Vec::new();
        for part in body.split('|') {
            let mut part = part.to_string();
            let mut italic = italic_all;
            // Style codes: {y:i} for this line, {Y:i} for the whole cue; others go
            while let Some(open) = part.find('{') {
                let Some(len) = part[open..].find('}') else { break };
                let code = part[open + 1..open + len].to_string();
                if code.eq_ignore_ascii_case("y:i") {
                    italic = true;
                    if code.starts_with('Y') {
                        italic_all = true;
                    }
                }
                part.replace_range(open..open + len + 1, "");
            }
            let part = part.trim();
            lines.push(if italic && !part.is_empty() { format!("<i>{part}</i>") } else { part.to_string() });
        }
        let start = a as f64 / fps;
        let end = b.map_or(start + 3.0, |b| b as f64 / fps);
        cues.push(Cue { start, end, text: lines.join("\n") });
    }
    cues
}

// ─── Writing ───────────────────────────────────────────────────────────────

fn stamp(seconds: f64, separator: char) -> String {
    let ms = (seconds.max(0.0) * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}{separator}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// Text without styling tags, for formats that have none
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        match rest[open..].find('>') {
            Some(close) if matches!(&rest[open + 1..open + close], "i" | "/i" | "b" | "/b" | "u" | "/u") => {
                rest = &rest[open + close + 1..]
            }
            _ => {
                out.push('<');
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn write_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        out.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(cue.start, ','), stamp(cue.end, ','), cue.text));
    }
    out
}

pub fn write_vtt(cues: &[Cue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        // A blank line would end the cue early; "-->" would start a new one
        let text = cue.text.replace("-->", "→").replace("\n\n", "\n");
        out.push_str(&format!("{} --> {}\n{}\n\n", stamp(cue.start, '.'), stamp(cue.end, '.'), text));
    }
    out
}

/// `H:MM:SS.cc`, ASS's own clock (hundredths)
fn ass_stamp(seconds: f64) -> String {
    let cs = (seconds.max(0.0) * 100.0).round() as u64;
    format!("{}:{:02}:{:02}.{:02}", cs / 360_000, cs / 6000 % 60, cs / 100 % 60, cs % 100)
}

/// ASS with one readable default style (white, outlined, at the bottom), sized for 1080p
pub fn write_ass(cues: &[Cue], title: &str) -> String {
    let mut out = format!(
        "[Script Info]\nTitle: {title}\nScriptType: v4.00+\nWrapStyle: 0\nScaledBorderAndShadow: yes\nPlayResX: 1920\nPlayResY: 1080\n\n\
         [V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n\
         Style: Default,Arial,64,&H00FFFFFF,&H000000FF,&H00000000,&H80000000,0,0,0,0,100,100,0,0,1,3,1,2,60,60,50,1\n\n\
         [Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n"
    );
    for cue in cues {
        let text = cue
            .text
            .replace('{', "(")
            .replace('}', ")")
            .replace("<i>", "{\\i1}")
            .replace("</i>", "{\\i0}")
            .replace("<b>", "{\\b1}")
            .replace("</b>", "{\\b0}")
            .replace("<u>", "{\\u1}")
            .replace("</u>", "{\\u0}")
            .replace('\n', "\\N");
        out.push_str(&format!("Dialogue: 0,{},{},Default,,0,0,0,,{text}\n", ass_stamp(cue.start), ass_stamp(cue.end)));
    }
    out
}

/// `[mm:ss.xx]`, LRC's clock (minutes may pass 59)
fn lrc_stamp(seconds: f64) -> String {
    let cs = (seconds.max(0.0) * 100.0).round() as u64;
    format!("[{:02}:{:02}.{:02}]", cs / 6000, cs / 100 % 60, cs % 100)
}

/// LRC: a line per cue, and an empty stamped line where a pause between cues would
/// otherwise keep the last line on screen
pub fn write_lrc(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        out.push_str(&format!("{}{}\n", lrc_stamp(cue.start), plain(&cue.text).replace('\n', " ")));
        let next = cues.get(i + 1).map(|n| n.start);
        if next.is_none_or(|n| n - cue.end > 1.0) {
            out.push_str(&format!("{}\n", lrc_stamp(cue.end)));
        }
    }
    out
}

fn sbv_stamp(seconds: f64) -> String {
    let ms = (seconds.max(0.0) * 1000.0).round() as u64;
    format!("{}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

pub fn write_sbv(cues: &[Cue]) -> String {
    let mut out = String::new();
    for cue in cues {
        out.push_str(&format!("{},{}\n{}\n\n", sbv_stamp(cue.start), sbv_stamp(cue.end), plain(&cue.text).replace("\n\n", "\n")));
    }
    out
}

/// TTML, as streaming services and broadcasters take it: one `<p>` a cue, styled spans
pub fn write_ttml(cues: &[Cue]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tt xmlns=\"http://www.w3.org/ns/ttml\" xmlns:tts=\"http://www.w3.org/ns/ttml#styling\">\n  <body>\n    <div>\n",
    );
    for cue in cues {
        let mut text = String::new();
        let mut rest = cue.text.as_str();
        while !rest.is_empty() {
            let tag = ["<i>", "</i>", "<b>", "</b>", "<u>", "</u>"].into_iter().find(|t| rest.starts_with(t));
            match tag {
                Some(t) => {
                    text.push_str(match t {
                        "<i>" => "<span tts:fontStyle=\"italic\">",
                        "<b>" => "<span tts:fontWeight=\"bold\">",
                        "<u>" => "<span tts:textDecoration=\"underline\">",
                        _ => "</span>",
                    });
                    rest = &rest[t.len()..];
                }
                None => {
                    let c = rest.chars().next().unwrap();
                    match c {
                        '<' => text.push_str("&lt;"),
                        '>' => text.push_str("&gt;"),
                        '&' => text.push_str("&amp;"),
                        '\n' => text.push_str("<br/>"),
                        c => text.push(c),
                    }
                    rest = &rest[c.len_utf8()..];
                }
            }
        }
        out.push_str(&format!("      <p begin=\"{}\" end=\"{}\">{text}</p>\n", stamp(cue.start, '.'), stamp(cue.end, '.')));
    }
    out.push_str("    </div>\n  </body>\n</tt>\n");
    out
}

/// The words only: a line per cue, lines of one cue joined
pub fn write_text(cues: &[Cue]) -> String {
    let mut out = String::new();
    for cue in cues {
        out.push_str(&plain(&cue.text).split('\n').map(str::trim).collect::<Vec<_>>().join(" "));
        out.push('\n');
    }
    out
}

/// Cues joined into paragraphs at pauses of two seconds or more, for documents
fn transcript_paragraphs(cues: &[Cue]) -> Vec<String> {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut last_end = f64::NEG_INFINITY;
    for cue in cues {
        let line = plain(&cue.text).split('\n').map(str::trim).collect::<Vec<_>>().join(" ");
        match paragraphs.last_mut() {
            Some(p) if cue.start - last_end < 2.0 && p.len() < 600 => {
                p.push(' ');
                p.push_str(&line);
            }
            _ => paragraphs.push(line),
        }
        last_end = cue.end;
    }
    paragraphs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cues(text: &str, name: &str) -> Vec<Cue> {
        parse(text, Path::new(name)).unwrap()
    }

    const SRT: &str = "1\r\n00:00:01,000 --> 00:00:03,500\r\n<i>Halo</i>, apa kabar?\r\nBaik.\r\n\r\n2\r\n00:00:04,000 --> 00:00:06,000\r\n<font color=\"#ff0\">Kuning</font> {\\an8}atas\r\n\r\n";

    #[test]
    fn reads_srt() {
        let c = cues(SRT, "a.srt");
        assert_eq!(c.len(), 2);
        assert_eq!(c[0], Cue { start: 1.0, end: 3.5, text: "<i>Halo</i>, apa kabar?\nBaik.".into() });
        assert_eq!(c[1].text, "Kuning atas");
    }

    #[test]
    fn reads_vtt_with_settings_ids_and_notes() {
        let vtt = "WEBVTT - film\n\nNOTE made by hand\n\nSTYLE\n::cue { color: red }\n\nintro\n00:01.000 --> 00:02.500 align:start line:0\n<v Roger>Hi &amp; bye\n\n01:00:00.000 --> 01:00:01.000\nLate\n";
        let c = cues(vtt, "a.vtt");
        assert_eq!(c, vec![Cue { start: 1.0, end: 2.5, text: "Hi & bye".into() }, Cue { start: 3600.0, end: 3601.0, text: "Late".into() }]);
    }

    #[test]
    fn reads_ass() {
        let ass = "[Script Info]\nTitle: x\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nComment: 0,0:00:00.00,0:00:01.00,Default,,0,0,0,,skip me\nDialogue: 0,0:00:01.50,0:00:04.00,Default,,0,0,0,,{\\an8\\i1}Miring{\\i0}, lalu\\Nbaris dua, dengan koma\n";
        let c = cues(ass, "a.ass");
        assert_eq!(c, vec![Cue { start: 1.5, end: 4.0, text: "<i>Miring</i>, lalu\nbaris dua, dengan koma".into() }]);
    }

    #[test]
    fn reads_lrc() {
        let lrc = "[ar:Band]\n[offset:500]\n[00:10.00][01:10.00]Chorus <00:10.50>line\n[00:15.00]Verse\n[00:20.00]\n";
        let c = cues(lrc, "a.lrc");
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], Cue { start: 9.5, end: 14.5, text: "Chorus line".into() });
        assert_eq!(c[1], Cue { start: 14.5, end: 19.5, text: "Verse".into() });
        assert_eq!(c[2].start, 69.5);
    }

    #[test]
    fn reads_sbv() {
        let c = cues("0:00:01.000,0:00:02.000\nSatu\n\n0:00:03.000,0:00:04.000\nDua\n", "a.sbv");
        assert_eq!(c[1], Cue { start: 3.0, end: 4.0, text: "Dua".into() });
    }

    #[test]
    fn reads_ttml_and_dfxp() {
        let ttml = r#"<?xml version="1.0" encoding="utf-8"?>
<!-- made by a tool --> 
<tt xmlns="http://www.w3.org/ns/ttml" xmlns:tts="http://www.w3.org/ns/ttml#styling" xmlns:ttp="http://www.w3.org/ns/ttml#parameter" ttp:frameRate="25">
  <head><styling><style xml:id="it" tts:fontStyle="italic"/></styling></head>
  <body>
    <div begin="10s">
      <p begin="00:00:01.000" end="00:00:03.500">Halo &amp; <span style="it">apa</span>
        kabar?<br/>Baik.</p>
      <p begin="5s" dur="1500ms"><span tts:fontWeight="bold">Tebal</span></p>
      <p begin="00:00:08:05" end="00:00:09:00">Bingkai</p>
    </div>
  </body>
</tt>"#;
        let c = cues(ttml, "a.ttml");
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], Cue { start: 11.0, end: 13.5, text: "Halo & <i>apa</i> kabar?\nBaik.".into() });
        assert_eq!(c[1], Cue { start: 15.0, end: 16.5, text: "<b>Tebal</b>".into() });
        assert!((c[2].start - 18.2).abs() < 1e-9 && c[2].end == 19.0);
        // DFXP, the same format under its older name and namespace, found by its contents
        let dfxp = r#"<tt xmlns="http://www.w3.org/2006/10/ttaf1"><body><div><p begin="1.5s" end="2.5s">Lama</p></div></body></tt>"#;
        assert_eq!(cues(dfxp, "a.xml"), vec![Cue { start: 1.5, end: 2.5, text: "Lama".into() }]);
    }

    #[test]
    fn reads_sami() {
        let smi = "<SAMI>\n<HEAD><TITLE>Film</TITLE><STYLE><!--\n.ENCC { Name: English; }\n.IDCC { Name: Indonesian; }\n--></STYLE></HEAD>\n<BODY>\n<SYNC Start=1000><P Class=ENCC>Hello<br>world\n<SYNC Start=1000><P Class=IDCC>Halo<br>dunia\n<SYNC Start=3500><P Class=ENCC>&nbsp;\n<SYNC Start=4000><P Class=ENCC><i>Bye</i>\n</BODY></SAMI>";
        let c = cues(smi, "film.smi");
        assert_eq!(c, vec![Cue { start: 1.0, end: 3.5, text: "Hello\nworld".into() }, Cue { start: 4.0, end: 8.0, text: "<i>Bye</i>".into() }]);
    }

    #[test]
    fn reads_microdvd_and_subviewer() {
        let mdvd = "{1}{1}25\n{25}{75}Satu|{y:i}dua\n{100}{150}{Y:i}Miring|semua\n";
        let c = cues(mdvd, "film.sub");
        assert_eq!(c[0], Cue { start: 1.0, end: 3.0, text: "Satu\n<i>dua</i>".into() });
        assert_eq!(c[1].text, "<i>Miring</i>\n<i>semua</i>");
        // Without a frame-rate line: 23.976 frames a second
        assert!((cues("{2397}{2497}Satu\n", "a.sub")[0].start - 99.979).abs() < 0.01);
        let subviewer = "[INFORMATION]\n[TITLE]Film\n[END INFORMATION]\n00:00:01.00,00:00:02.50\nBaris satu[br]baris dua\n\n00:00:03.00,00:00:04.00\nTiga\n";
        let c = cues(subviewer, "film.sub");
        assert_eq!(c[0], Cue { start: 1.0, end: 2.5, text: "Baris satu\nbaris dua".into() });
    }

    #[test]
    fn decodes_every_encoding() {
        assert_eq!(decode("\u{feff}Café".as_bytes()), "Café");
        let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("Café".encode_utf16().flat_map(|u| u.to_le_bytes())).collect();
        assert_eq!(decode(&utf16), "Café");
        let bare16: Vec<u8> = "1\n00:00:01,000".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert_eq!(decode(&bare16), "1\n00:00:01,000");
        assert_eq!(decode(b"Caf\xe9"), "Café");
    }

    #[test]
    fn writes_and_reads_back_every_format() {
        let original = cues(SRT, "a.srt");
        for (name, text) in [
            ("b.srt", write_srt(&original)),
            ("b.vtt", write_vtt(&original)),
            ("b.ass", write_ass(&original, "Film")),
            ("b.sbv", write_sbv(&original)),
            ("b.ttml", write_ttml(&original)),
        ] {
            let back = cues(&text, name);
            assert_eq!(back.len(), 2, "{name}");
            assert_eq!(back[0].start, 1.0, "{name}");
            assert_eq!(back[0].end, 3.5, "{name}");
            let expected = if name.ends_with("sbv") { "Halo, apa kabar?\nBaik." } else { "<i>Halo</i>, apa kabar?\nBaik." };
            assert_eq!(back[0].text, expected, "{name}");
        }
        let lrc = write_lrc(&original);
        assert_eq!(lrc, "[00:01.00]Halo, apa kabar? Baik.\n[00:04.00]Kuning atas\n[00:06.00]\n");
        let back = cues(&lrc, "b.lrc");
        assert_eq!(back[0], Cue { start: 1.0, end: 4.0, text: "Halo, apa kabar? Baik.".into() });
        assert_eq!(write_text(&original), "Halo, apa kabar? Baik.\nKuning atas\n");
    }

    #[test]
    fn converts_files() {
        let dir = std::env::temp_dir().join(format!("flipfile-subs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("film.srt");
        fs::write(&input, SRT).unwrap();
        for format in ["tr-vtt", "tr-ass", "tr-lrc", "tr-sbv", "tr-ttml", "tr-txt", "tr-md", "tr-docx"] {
            let out = convert_subtitles(&input, format, None).unwrap();
            assert!(Path::new(&out.path).exists(), "{format}");
            assert_eq!(out.note.as_deref(), Some("2 subtitles"));
        }
        assert!(dir.join("film.vtt").exists() && dir.join("film_transcript.docx").exists());
        assert!(convert_subtitles(&input, "tr-srt", None).err().unwrap().contains("already SRT"));
        fs::write(dir.join("empty.srt"), "nothing here").unwrap();
        assert!(convert_subtitles(&dir.join("empty.srt"), "tr-vtt", None).is_err());
    }
}
