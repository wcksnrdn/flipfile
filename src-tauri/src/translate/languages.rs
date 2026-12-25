// The languages Translate offers, and which one a document is written in.

/// A language the model translates into: its code, the name the model knows it by, and the
/// name its speakers do
#[derive(Debug, serde::Serialize)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    pub own: &'static str,
}

const fn language(code: &'static str, name: &'static str, own: &'static str) -> Language {
    Language { code, name, own }
}

/// Those written left to right in the scripts flipfile has been tried with come first
pub static LANGUAGES: [Language; 24] = [
    language("en", "English", "English"),
    language("id", "Indonesian", "Bahasa Indonesia"),
    language("ms", "Malay", "Bahasa Melayu"),
    language("jv", "Javanese", "Basa Jawa"),
    language("su", "Sundanese", "Basa Sunda"),
    language("es", "Spanish", "Español"),
    language("fr", "French", "Français"),
    language("de", "German", "Deutsch"),
    language("pt", "Portuguese", "Português"),
    language("it", "Italian", "Italiano"),
    language("nl", "Dutch", "Nederlands"),
    language("pl", "Polish", "Polski"),
    language("cs", "Czech", "Čeština"),
    language("sv", "Swedish", "Svenska"),
    language("tr", "Turkish", "Türkçe"),
    language("vi", "Vietnamese", "Tiếng Việt"),
    language("tl", "Filipino", "Filipino"),
    language("ru", "Russian", "Русский"),
    language("uk", "Ukrainian", "Українська"),
    language("el", "Greek", "Ελληνικά"),
    language("zh", "Chinese", "简体中文"),
    language("ja", "Japanese", "日本語"),
    language("ko", "Korean", "한국어"),
    language("th", "Thai", "ไทย"),
];

pub fn find(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

/// A letter of the language that many fonts lack, and fonts made for it, by platform
pub fn script(code: &str) -> Option<(char, &'static [&'static str])> {
    Some(match code {
        "zh" => ('译', &["PingFang SC", "Microsoft YaHei", "Noto Sans CJK SC", "Noto Sans SC", "Source Han Sans SC", "Hiragino Sans GB", "Songti SC", "SimSun", "WenQuanYi Micro Hei"]),
        "ja" => ('あ', &["Hiragino Sans", "Yu Gothic", "Meiryo", "Noto Sans CJK JP", "Noto Sans JP", "MS Gothic", "IPAexGothic", "Hiragino Mincho ProN"]),
        "ko" => ('한', &["Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans CJK KR", "Noto Sans KR", "NanumGothic", "AppleGothic"]),
        "th" => ('ไ', &["Thonburi", "Leelawadee UI", "Tahoma", "Noto Sans Thai", "Loma", "Garuda", "Sukhumvit Set"]),
        _ => return None,
    })
}

/// Whether the language puts no spaces between its words
pub fn unspaced(code: &str) -> bool {
    matches!(code, "zh" | "ja" | "th")
}

/// Common short words of the languages in Latin letters
const WORDS: [(&str, &str); 14] = [
    ("en", "the of and to in is that for with are this be on as by or not from which"),
    ("id", "yang dan di dengan untuk pada dari ini adalah dalam tidak atau oleh akan ke dapat telah sebagai"),
    ("ms", "yang dan di dengan untuk pada daripada ini ialah dalam tidak atau oleh akan ke boleh telah sebagai"),
    ("es", "el la los las de que y en un una por con para es del se no como"),
    ("fr", "le la les de des et en un une que est pour dans par sur du au ce qui ne"),
    ("de", "der die das und ist von zu den mit nicht für ein eine auf dem des im sich"),
    ("pt", "o a os as de que e em um uma por com para é do da não como dos"),
    ("it", "il la lo gli di che e un una per con è del della non sono nel le"),
    ("nl", "de het een van en in is dat op te voor met niet zijn aan door ook"),
    ("pl", "i w na z do się nie jest że to o jak przez od dla są"),
    ("cs", "a v na se je že s z do to pro o jako od by jsou"),
    ("sv", "och att det i en som på är av för med den till inte om ett"),
    ("tr", "ve bir bu için ile da de olarak daha olan gibi ne çok"),
    ("vi", "và của là có trong được cho không các một những với"),
];

/// The language most of `text` is written in, when it is clear
pub fn detect(text: &str) -> Option<&'static Language> {
    let (mut han, mut kana, mut hangul, mut cyrillic, mut ukrainian, mut greek, mut thai, mut latin) = (0, 0, 0, 0, 0, 0, 0, 0);
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        match c as u32 {
            0x3040..=0x30FF => kana += 1,
            0x3400..=0x9FFF => han += 1,
            0xAC00..=0xD7AF => hangul += 1,
            0x0400..=0x04FF => {
                cyrillic += 1;
                ukrainian += usize::from("іїєґІЇЄҐ".contains(c));
            }
            0x0370..=0x03FF => greek += 1,
            0x0E00..=0x0E7F => thai += 1,
            _ => latin += 1,
        }
    }
    let total = han + kana + hangul + cyrillic + greek + thai + latin;
    if total == 0 {
        return None;
    }
    let most = |n: usize| n * 2 > total;
    if most(han + kana) {
        // Japanese always has its kana; Chinese never does
        return find(if kana * 10 > han { "ja" } else { "zh" });
    }
    for (n, code) in [(hangul, "ko"), (cyrillic, if ukrainian * 50 > cyrillic { "uk" } else { "ru" }), (greek, "el"), (thai, "th")] {
        if most(n) {
            return find(code);
        }
    }
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    let mut scores: Vec<(usize, &str)> =
        WORDS.iter().map(|(code, common)| (words.iter().filter(|w| common.split(' ').any(|c| c == **w)).count(), *code)).collect();
    // (stable: of two alike, the one listed first)
    scores.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    let (best, code) = scores[0];
    (best >= 3 && best * 12 > words.len()).then(|| find(code)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_are_recognised() {
        let is = |text: &str, code: &str| assert_eq!(detect(text).map(|l| l.code), Some(code), "{text}");
        is("The form is used by a person who is required to file an information return with the IRS.", "en");
        is("Formulir ini digunakan oleh orang yang wajib menyampaikan laporan informasi kepada kantor pajak dan tidak dapat diwakilkan.", "id");
        is("Das Formular wird von einer Person verwendet, die nicht in der Liste ist und das weiß.", "de");
        is("Le formulaire est utilisé par une personne qui ne figure pas dans la liste des membres.", "fr");
        is("この書類は税務署に提出する人が使います。", "ja");
        is("本表格供需要向税务局提交信息申报表的人使用。", "zh");
        is("Эта форма используется лицом, которое обязано подать декларацию.", "ru");
        assert!(detect("12345 --- 67").is_none());
        assert!(detect("Nimbus Quarx 2000").is_none());
    }

    #[test]
    fn every_language_is_listed_once() {
        for l in &LANGUAGES {
            assert_eq!(LANGUAGES.iter().filter(|o| o.code == l.code || o.name == l.name).count(), 1);
        }
        assert!(WORDS.iter().all(|(code, _)| find(code).is_some()));
    }
}
