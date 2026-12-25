//! Turns messy file names and titles into names that can be compared.
//!
//! Removed: copy marks, site names, chapter ranges, file extensions.
//! Kept: volume, book and part numbers, because "Vol 1" and "Vol 2" are different books.

use regex::Regex;
use std::sync::LazyLock;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CleanName {
    /// Readable title without copy marks and site names.
    pub title: String,
    /// For comparing: lower case, no punctuation, volume number kept.
    pub key: String,
    /// The series as it is written, without the volume number. Empty without a volume.
    pub series: String,
    /// The same without the volume number. All volumes of a series share it.
    pub series_key: String,
    /// "2", "2.1" for volume 2 part 1.
    pub volume: Option<String>,
    /// From "c1-500".
    pub chapters: Option<(u32, u32)>,
    /// From "Title (1)". Only a hint: it can also be a volume number.
    pub copy_mark: Option<u32>,
    /// From "Author - Title", only when the file has no author inside.
    pub author: Option<String>,
}

fn re(pattern: &str) -> Regex {
    // Text is normalised (NFKC) before matching, so patterns must be too.
    // Otherwise the Bangla letter "য়" would never match.
    Regex::new(&pattern.nfkc().collect::<String>()).expect("a fixed pattern in the source code")
}

const UNITS: &[(&str, u32)] = &[
    ("one", 1), ("two", 2), ("three", 3), ("four", 4), ("five", 5), ("six", 6), ("seven", 7),
    ("eight", 8), ("nine", 9), ("ten", 10), ("eleven", 11), ("twelve", 12), ("thirteen", 13),
    ("fourteen", 14), ("fifteen", 15), ("sixteen", 16), ("seventeen", 17), ("eighteen", 18),
    ("nineteen", 19), ("twenty", 20), ("thirty", 30), ("forty", 40), ("fifty", 50), ("sixty", 60),
    ("seventy", 70), ("eighty", 80), ("ninety", 90),
    ("first", 1), ("second", 2), ("third", 3), ("fourth", 4), ("fifth", 5), ("sixth", 6),
    ("seventh", 7), ("eighth", 8), ("ninth", 9), ("tenth", 10),
];
const BANGLA: &[(&str, u32)] = &[
    ("এক", 1), ("দুই", 2), ("তিন", 3), ("চার", 4), ("পাঁচ", 5), ("ছয়", 6), ("সাত", 7), ("আট", 8),
    ("নয়", 9), ("দশ", 10), ("এগারো", 11), ("বারো", 12), ("প্রথম", 1), ("দ্বিতীয়", 2), ("তৃতীয়", 3),
    ("চতুর্থ", 4), ("পঞ্চম", 5), ("ষষ্ঠ", 6), ("সপ্তম", 7), ("অষ্টম", 8), ("নবম", 9), ("দশম", 10),
];

const WORD_NUMBER: &str = r"(?:(?:twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety)[- ])?(?:one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety|first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth)";
const BANGLA_NUMBER: &str = r"(?:এক|দুই|তিন|চার|পাঁচ|ছয়|সাত|আট|নয়|দশ|এগারো|বারো|প্রথম|দ্বিতীয়|তৃতীয়|চতুর্থ|পঞ্চম|ষষ্ঠ|সপ্তম|অষ্টম|নবম|দশম)";

/// Bangla (০-৯) and other digits become 0-9. Compatibility forms are unified.
pub fn normalise(text: &str) -> String {
    text.nfkc()
        .map(|c| match c {
            '০'..='৯' => char::from(b'0' + (c as u32 - '০' as u32) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            '०'..='९' => char::from(b'0' + (c as u32 - '०' as u32) as u8),
            '\u{200b}' | '\u{feff}' | '\u{ad}' | '\0' => ' ',
            '\u{2010}'..='\u{2015}' => '-',
            '\u{2018}' | '\u{2019}' => '\'',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

fn roman(text: &str) -> Option<u32> {
    // Up to 399 only: larger ones are never chapters, and "mix" (1009) is a normal word.
    let value = |c| Some(match c { 'i' => 1, 'v' => 5, 'x' => 10, 'l' => 50, 'c' => 100, _ => return None });
    let digits: Vec<u32> = text.to_lowercase().chars().map(value).collect::<Option<_>>()?;
    let mut total = 0;
    for (i, d) in digits.iter().enumerate() {
        if digits.get(i + 1).is_some_and(|next| next > d) { total -= *d as i64 } else { total += *d as i64 }
    }
    // Writing the number back proves that it was a real Roman number ("ic" or "mix" is not).
    let number = u32::try_from(total).ok().filter(|n| (1..400).contains(n))?;
    let (mut rest, mut back) = (number, String::new());
    for (n, s) in [(100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
        while rest >= n { back += s; rest -= n }
    }
    (back == text.to_lowercase()).then_some(number)
}

/// Reads "12", "১২", "XII", "twelve", "twenty-one", "দ্বিতীয়".
pub fn read_number(text: &str) -> Option<u32> {
    let t = normalise(text).trim().to_lowercase();
    if let Ok(n) = t.parse() { return Some(n) }
    let find = |list: &[(&str, u32)], w: &str| list.iter().find(|(name, _)| name.nfkc().eq(w.chars())).map(|x| x.1);
    if let Some(n) = find(BANGLA, &t) { return Some(n) }
    let words: Vec<&str> = t.split([' ', '-']).filter(|w| !w.is_empty()).collect();
    match words.as_slice() {
        [one] => find(UNITS, one).or_else(|| roman(one)),
        [tens, unit] => {
            let (a, b) = (find(UNITS, tens)?, find(UNITS, unit)?);
            (a >= 20 && a % 10 == 0 && b < 10).then_some(a + b)
        }
        _ => None,
    }
}

static NUMBER: LazyLock<String> = LazyLock::new(|| format!(r"(?:\d{{1,5}}(?:\.\d{{1,2}})?|{WORD_NUMBER}|{BANGLA_NUMBER}|[ivxlcdm]{{1,9}})"));
static RANGE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:\b(?:chapters?|chaps?|chs?|c|episodes?|eps?)\b?|অধ্যায়|পর্ব)\.?\s*#?(\d{1,5})\s*(?:-|~|to|থেকে)\s*(?:chapters?|ch|c)?\.?\s*(\d{1,5})\b"));
static BARE_RANGE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|\s)(\d{1,4})\s*[-~]\s*(\d{1,5})\s*$"));
static VOLUME: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i)(?:\b(?P<k>volumes?|vols?|books?|bks?|parts?|pts?|tome|v)\b?\.?\s*#?|(?P<h>#)\s*|(?P<b>খণ্ড|ভলিউম|পর্ব|ভাগ)\s*-?\s*)(?P<n>{})(?:$|[^\p{{L}}\p{{N}}])", *NUMBER)));
static BANGLA_VOLUME: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?P<n>\d{{1,4}}|{BANGLA_NUMBER})\s*(?:ম|য়|র্থ|ষ্ঠ|তম)?\s*(?:খণ্ড|ভলিউম|পর্ব|ভাগ)")));
static BRACKET: LazyLock<Regex> = LazyLock::new(|| re(r"\(([^()]*)\)|\[([^\[\]]*)\]|\{([^{}]*)\}|【([^【】]*)】"));
static SITE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(?:https?://)?(?:www\.)?[a-z0-9-]+(?:\.[a-z0-9-]+)*\.(?:com|net|org|info|io|co|xyz|me|cc|in|bd|ru|to|site|club|online|blogspot)\b(?:/\S*)?"));
static NOISE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:final|copy|copy \d+|complete|completed|full|full book|epub|pdf|mobi|azw3|e-?book|retail|fixed|edited|proofread|updated?|new|ocr|scan(?:ned)?|hq|hd|z-?lib(?:rary)?|libgen|anna'?s archive|download(?:ed)?|free|unknown|\d{4}|v\d+(?:\.\d+)+|সম্পূর্ণ|কপি)$"));
static TAIL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:\s+-)?\s+(?:copy|epub|pdf|mobi|azw3|e-?book|retail|z-?library|libgen)\s*$|\s+-\s+(?:final|complete|full)\s*$"));
static EXTENSION: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\.(?:epub|pdf|mobi|azw3?|fb2|cbz|cbr|txt|md|html?|docx?|odt|rtf|djvu|chm|zip)$"));

/// Lower case, no accents on Latin letters, no punctuation, single spaces.
/// Bangla vowel signs are kept: without them, different words would look the same.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in normalise(text).nfd() {
        if ('\u{300}'..='\u{36f}').contains(&c) || c == '\'' { continue }
        if c.is_alphanumeric() || is_combining_mark(c) || c == '\u{200d}' {
            out.extend(c.to_lowercase());
        } else if !out.ends_with(' ') && !out.is_empty() {
            out.push(' ');
        }
    }
    out.trim_end().nfc().collect()
}

fn drop_article(key: &str) -> &str {
    ["the ", "a ", "an "].iter().find_map(|a| key.strip_prefix(a)).filter(|rest| !rest.is_empty()).unwrap_or(key)
}

fn squeeze(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.trim_matches(|c: char| c.is_whitespace() || "-_,.:;~|".contains(c)).to_string()
}

fn volume_label(number: &str) -> Option<String> {
    if number.contains('.') {
        return Some(number.trim_start_matches('0').to_string());
    }
    read_number(number).map(|n| n.to_string())
}

pub fn clean_title(raw: &str) -> CleanName {
    let mut out = CleanName::default();
    let mut text = EXTENSION.replace(normalise(raw).trim(), "").to_string();
    if !text.trim().contains(' ') {
        text = text.replace('.', " ").replace('+', " ");
    }
    text = text.replace('_', " ");
    text = SITE.replace_all(&text, " ").to_string();

    // Brackets. Square ones and known noise words go; "(Vol 2)" and "(Illustrated)" stay.
    text = BRACKET.replace_all(&text, |c: &regex::Captures| {
        let round = c.get(1).is_some();
        let inner = squeeze((1..=4).find_map(|i| c.get(i)).map_or("", |m| m.as_str()));
        if round && inner.len() <= 2 && inner.parse::<u32>().is_ok() {
            out.copy_mark = inner.parse().ok();
            return " ".to_string();
        }
        let padded = format!(" {inner} ");
        if RANGE.is_match(&padded) || VOLUME.is_match(&padded) || BANGLA_VOLUME.is_match(&padded) {
            return padded;
        }
        if BARE_RANGE.is_match(&padded) { return format!(" ch {inner} ") }
        if !round || inner.is_empty() || NOISE.is_match(&inner) { " ".to_string() } else { padded }
    }).to_string();
    text = squeeze(&text);
    if let Some(rest) = text.to_lowercase().strip_prefix("copy of ") {
        text = text[text.len() - rest.len()..].to_string();
    }
    while let Some(m) = TAIL.find(&text) {
        if squeeze(&text[..m.start()]).is_empty() { break }
        text = squeeze(&text[..m.start()]);
    }

    for pattern in [&*RANGE, &*BARE_RANGE] {
        let found = pattern.captures(&text).and_then(|c| {
            let (a, b) = (c[1].parse::<u32>().ok()?, c[2].parse::<u32>().ok()?);
            (a < b).then(|| (a, b, c.get(0).unwrap().range()))
        });
        if let Some((a, b, at)) = found {
            let rest = squeeze(&format!("{} {}", &text[..at.start], &text[at.end..]));
            if rest.is_empty() { continue }
            out.chapters = Some((a, b));
            text = rest;
            break;
        }
    }

    // Volume and part numbers. "Vol 2 Part 1" becomes "2.1".
    let mut parts = Vec::new();
    let mut rest = text.clone();
    while parts.len() < 3 {
        let hit = VOLUME.captures(&rest).or_else(|| BANGLA_VOLUME.captures(&rest)).and_then(|c| {
            let n = c.name("n")?;
            let label = volume_label(n.as_str())?;
            // "Book I" is a volume, but "book mix" or "part of" is not: volume_label refused those.
            Some((c.get(0)?.start(), n.end().max(c.get(0)?.end().min(n.end())), label, c.get(0)?.end()))
        });
        let Some((start, end, label, whole)) = hit else { break };
        // Bangla form "2য় খণ্ড": the word follows the number, so remove the whole match.
        let end = if rest[end..whole].chars().count() > 1 { whole } else { end };
        parts.push(label);
        rest = format!("{} {}", &rest[..start], &rest[end..]);
    }
    let mut series = squeeze(&rest);
    if parts.is_empty() {
        // "Title 3" or "Title III". A title that is only a number ("1984") stays as it is.
        if let Some((head, last)) = text.rsplit_once(' ') {
            let number = if last.len() <= 5 && last.bytes().all(|b| b.is_ascii_digit()) { last.parse().ok() }
                else if last.len() >= 2 && last.chars().all(|c| "IVX".contains(c)) { roman(last) } else { None };
            if let Some(n) = number {
                parts.push(n.to_string());
                series = squeeze(head);
            }
        }
    }
    if text.is_empty() { text = squeeze(raw) }
    let base = if series.is_empty() && parts.is_empty() { fold(&text) } else { fold(&series) };
    out.title = text;
    let base = drop_article(&base).to_string();
    out.volume = (!parts.is_empty()).then(|| parts.join("."));
    if out.volume.is_some() { out.series = series.trim_end_matches([',', ':', '-', '–', '—', ' ']).to_string() }
    out.key = match &out.volume {
        Some(v) if base.is_empty() => format!("v{v}"),
        Some(v) => format!("{base} v{v}"),
        None => base.clone(),
    };
    out.series_key = if base.is_empty() { out.key.clone() } else { base };
    out
}

fn looks_like_person(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    (2..=4).contains(&words.len())
        && !text.chars().any(|c| c.is_ascii_digit())
        && words.iter().all(|w| w.chars().next().is_some_and(|c| c.is_uppercase() || ('\u{980}'..='\u{9ff}').contains(&c)))
        && !["The", "A", "An", "Of", "And", "In"].contains(&words[0])
}

/// Reads a file name. `known_author` comes from inside the file, if there is one.
pub fn clean_file_name(name: &str, known_author: Option<&str>) -> CleanName {
    let stem = EXTENSION.replace(name, "").to_string();
    let spaced = normalise(&stem).replace('_', " ");
    if let Some((left, right)) = spaced.split_once(" - ") {
        let (left, right) = (left.trim(), right.trim());
        if let Some(author) = known_author.map(author_key).filter(|a| !a.is_empty()) {
            if author_key(left) == author { return clean_title(right) }
            if author_key(right) == author { return clean_title(left) }
        } else if looks_like_person(left) && clean_title(right).title.chars().count() > 1 && !TAIL.is_match(&format!("x - {right}")) {
            return CleanName { author: Some(left.to_string()), ..clean_title(right) };
        }
    }
    clean_title(&spaced)
}

/// "Rowling, J. K." and "J.K. Rowling" give the same key: "jk rowling".
pub fn author_key(name: &str) -> String {
    let name = normalise(name);
    let ordered = match name.split_once(',') {
        Some((last, first)) if !first.trim().is_empty() => format!("{first} {last}"),
        _ => name,
    };
    let folded = fold(&ordered.replace('.', " "));
    let mut key = String::new();
    let mut previous_initial = false;
    for word in folded.split(' ').filter(|w| !w.is_empty()) {
        let initial = word.chars().count() == 1 && word.is_ascii();
        if !key.is_empty() && !(initial && previous_initial) { key.push(' ') }
        key += word;
        previous_initial = initial;
    }
    if matches!(key.as_str(), "unknown" | "unknown author" | "anonymous" | "various" | "author" | "n a" | "none") { String::new() } else { key }
}

/// Splits "A & B; C" into single names, without breaking "Rowling, J. K.".
pub fn split_authors(raw: &str) -> Vec<String> {
    let mut names = Vec::new();
    for part in normalise(raw).split([';', '&', '/', '|']).flat_map(|p| p.split(" and ").map(str::to_string).collect::<Vec<_>>()) {
        let commas: Vec<&str> = part.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        if commas.len() > 1 && commas.iter().all(|s| s.split_whitespace().count() > 1) {
            names.extend(commas.iter().map(|s| s.to_string()));
        } else {
            names.push(squeeze_keep_dot(&part));
        }
    }
    names.retain(|n| !author_key(n).is_empty());
    names
}

fn squeeze_keep_dot(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches([',', '-', ' ']).to_string()
}

/// Same last name and first names that do not contradict each other
/// ("J. R. R. Tolkien" and "John Tolkien").
pub fn authors_compatible(a: &str, b: &str) -> bool {
    if a == b { return true }
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split(' ').collect(), b.split(' ').collect());
    let (Some(x), Some(y)) = (a.last(), b.last()) else { return false };
    x == y && x.chars().count() > 2 && a.len() > 1 && b.len() > 1 && {
        let (p, q) = (a[0], b[0]);
        let short = p.is_ascii() && q.is_ascii() && (p.len() <= 3 || q.len() <= 3);
        short && p.chars().next() == q.chars().next()
    }
}

/// 0.0 to 1.0: how similar two cleaned names are. Uses whole words and letter pairs.
pub fn similarity(a: &str, b: &str) -> f64 {
    if a == b { return if a.is_empty() { 0.0 } else { 1.0 } }
    let words = |s: &str| -> Vec<String> {
        let all: Vec<String> = s.split(' ').filter(|w| !w.is_empty()).map(String::from).collect();
        let main: Vec<String> = all.iter().filter(|w| !["of", "the", "and", "a", "an", "in", "to"].contains(&w.as_str())).cloned().collect();
        if main.is_empty() { all } else { main }
    };
    let (wa, wb) = (words(a), words(b));
    if wa.is_empty() || wb.is_empty() { return 0.0 }
    let common = |x: &[String], y: &[String]| {
        let mut rest = y.to_vec();
        x.iter().filter(|w| rest.iter().position(|r| r == *w).map(|i| rest.swap_remove(i)).is_some()).count()
    };
    let token = 2.0 * common(&wa, &wb) as f64 / (wa.len() + wb.len()) as f64;
    let pairs = |w: &[String]| -> Vec<String> {
        let c: Vec<char> = w.join(" ").chars().collect();
        c.windows(2).map(|p| p.iter().collect()).collect()
    };
    let (pa, pb) = (pairs(&wa), pairs(&wb));
    let letter = if pa.is_empty() || pb.is_empty() { token } else { 2.0 * common(&pa, &pb) as f64 / (pa.len() + pb.len()) as f64 };
    0.5 * token + 0.5 * letter
}

// ------------------------------------------------------------------ chapter titles

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChapterKind {
    Chapter,
    /// Cover, copyright, contents and similar pages. Never counted.
    Front,
    /// "Part One": a heading above chapters. Never counted.
    Part,
}

static CHAPTER: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i)^(?:\W*(?:volume|vol|book|part|v)\.?\s*\w+\W+)?\W*(?:chapter|chap|ch|c|episode|ep|অধ্যায়|পর্ব|পরিচ্ছেদ)\b?\.?\s*[-:#]?\s*(?P<n>{})(?:$|[^\p{{L}}\p{{N}}])", *NUMBER)));
static BANGLA_CHAPTER: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"^\W*(?P<n>\d{{1,4}}|{BANGLA_NUMBER})\s*(?:ম|য়|র্থ|ষ্ঠ|তম)?\s*(?:অধ্যায়|পর্ব|পরিচ্ছেদ)")));
static LEADING: LazyLock<Regex> = LazyLock::new(|| re(r"^\W*(\d{1,5})(?:\s*[.:)\-–|]\s*\S|\s+\p{L}|\s*\.?\s*$)"));
static FRONT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^\W*(?:(?:front |back )?cover(?: page| image)?|title ?page|half ?title|copyright(?: page| notice)?|(?:table of )?contents|toc|index|dedication|epigraph|acknowledge?ments?|about (?:the )?(?:author|publisher|translator|book)|also by.*|other books.*|books by.*|imprint|colophon|newsletter.*|landmarks|title|প্রচ্ছদ|সূচিপত্র|সূচি|উৎসর্গ|প্রকাশনা তথ্য)\W*$"));
static PART: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i)^\W*(?:part|volume|vol|book|section|খণ্ড)\b?\.?\s*(?:{})(?:$|\W.*$)", *NUMBER)));

/// Number and kind of a chapter title. The number may be missing ("Prologue").
pub fn read_chapter(title: &str) -> (Option<u32>, ChapterKind) {
    let t = normalise(title);
    let t = t.trim();
    if FRONT.is_match(t) { return (None, ChapterKind::Front) }
    let number = CHAPTER.captures(t).or_else(|| BANGLA_CHAPTER.captures(t))
        .and_then(|c| read_number(c.name("n")?.as_str().split('.').next()?))
        .or_else(|| LEADING.captures(t).and_then(|c| c[1].parse().ok()));
    if number.is_none() && PART.is_match(t) { return (None, ChapterKind::Part) }
    let alone = number.or_else(|| (t.len() <= 9).then(|| roman(t.trim_matches(['.', ' ']))).flatten());
    (alone, ChapterKind::Chapter)
}

/// A line of text that is certainly a chapter heading ("Chapter 12", "অধ্যায় ১২").
pub fn heading_number(line: &str) -> Option<u32> {
    let t = normalise(line);
    let t = t.trim();
    if t.chars().count() > 90 { return None }
    CHAPTER.captures(t).filter(|_| !t.to_lowercase().starts_with("c ") && !t.to_lowercase().starts_with("ep ")).or_else(|| BANGLA_CHAPTER.captures(t))
        .and_then(|c| read_number(c.name("n")?.as_str().split('.').next()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(s: &str) -> String { clean_title(s).key }

    #[test]
    fn numbers_in_every_form() {
        for (text, n) in [("12", 12), ("১২", 12), ("XII", 12), ("twelve", 12), ("twenty-one", 21), ("দ্বিতীয়", 2), ("iv", 4), ("০৯", 9)] {
            assert_eq!(read_number(text), Some(n), "{text}");
        }
        for text in ["mix", "ic", "the", "", "vv", "iiii"] { assert_eq!(read_number(text), None, "{text}") }
    }

    #[test]
    fn r5_copies_have_the_same_clean_name() {
        for name in ["My Novel", "my_novel", "My Novel (1)", "My Novel - Copy", "My Novel - Copy (2)", "My Novel (final) [site]",
            "My Novel c1-500", "My Novel ch 1-1200", "My Novel Chapters 1 to 90", "[www.books.com] My Novel", "My Novel.epub", "Copy of My Novel", "The My Novel", "My.Novel.epub", "My Novel 1-500", "My Novel (complete)", "My Novel (Chapter 1-50)"] {
            assert_eq!(key(name), "my novel", "{name}");
        }
        assert_eq!(clean_title("My Novel c1-500").chapters, Some((1, 500)));
        assert_eq!(clean_title("My Novel (1)").copy_mark, Some(1));
    }

    #[test]
    fn volumes_stay_different() {
        let forms = ["Novel Vol 2", "Novel Volume II", "Novel, Book Two", "Novel (Vol. 2)", "Novel v2", "Novel #2", "Novel 2", "Novel II", "Novel vol.02"];
        for name in forms {
            let c = clean_title(name);
            assert_eq!((c.key.as_str(), c.volume.as_deref(), c.series_key.as_str()), ("novel v2", Some("2"), "novel"), "{name}");
        }
        assert_eq!(clean_title("Novel Vol 2 Part 1").volume.as_deref(), Some("2.1"));
        assert_ne!(key("Novel Vol 1"), key("Novel Vol 2"));
        assert_eq!(clean_title("Novel Vol 2 c1-100").chapters, Some((1, 100)));
    }

    #[test]
    fn bangla_volumes_and_ranges() {
        for name in ["নীল আকাশ খণ্ড ২", "নীল আকাশ ২য় খণ্ড", "নীল আকাশ দ্বিতীয় খণ্ড", "নীল আকাশ ২"] {
            let c = clean_title(name);
            assert_eq!(c.volume.as_deref(), Some("2"), "{name} {c:?}");
            assert_eq!(c.series_key, fold("নীল আকাশ"), "{name}");
        }
        assert_eq!(clean_title("নীল আকাশ অধ্যায় ১-৫০").chapters, Some((1, 50)));
        // Different vowel signs are different words.
        assert_ne!(fold("কাল"), fold("কলা"));
    }

    #[test]
    fn names_that_must_not_be_damaged() {
        assert_eq!(key("1984"), "1984");
        assert_eq!(key("Book of Dust"), "book of dust");
        assert_eq!(key("The Mix"), "mix");
        assert_eq!(clean_title("Part of Your World").volume, None);
        assert_eq!(key("Catch-22"), "catch 22");
        assert_eq!(key("Dune (Illustrated)"), "dune illustrated");
        assert_eq!(key("(1)"), "1");
        assert_eq!(key("Final"), "final");
    }

    #[test]
    fn author_from_file_name() {
        let c = clean_file_name("Mira Falk - Silent River (1).epub", None);
        assert_eq!((c.author.as_deref(), c.key.as_str()), (Some("Mira Falk"), "silent river"));
        assert_eq!(clean_file_name("Silent River - Mira Falk.pdf", Some("Falk, Mira")).key, "silent river");
        assert_eq!(clean_file_name("Silent River - Copy.pdf", None).author, None);
    }

    #[test]
    fn r2_author_spelling_variants() {
        for name in ["J.K. Rowling", "Rowling, J. K.", "J K Rowling", "j. k. rowling"] { assert_eq!(author_key(name), "jk rowling", "{name}") }
        assert_eq!(author_key("Unknown Author"), "");
        assert_eq!(split_authors("Terry Pratchett & Neil Gaiman"), ["Terry Pratchett", "Neil Gaiman"]);
        assert_eq!(split_authors("Rowling, J. K."), ["Rowling, J. K."]);
        assert_eq!(split_authors("Ann Lee, Bob Ray"), ["Ann Lee", "Bob Ray"]);
        assert!(authors_compatible("jrr tolkien", "john tolkien"));
        assert!(!authors_compatible("mira falk", "nadia falk"));
    }

    #[test]
    fn chapter_titles() {
        use ChapterKind::*;
        for (t, n, k) in [("Chapter 12", Some(12), Chapter), ("Ch. 12: The End", Some(12), Chapter), ("অধ্যায় ১২", Some(12), Chapter), ("পর্ব ১২", Some(12), Chapter),
            ("12. The End", Some(12), Chapter), ("Vol 2 Chapter 5", Some(5), Chapter), ("XIV", Some(14), Chapter), ("Chapter Twenty-One", Some(21), Chapter),
            ("Prologue", None, Chapter), ("Cover", None, Front), ("Table of Contents", None, Front), ("Part One", None, Part), ("Copyright", None, Front),
            ("The 7 Kings", None, Chapter), ("দ্বিতীয় অধ্যায়", Some(2), Chapter), ("7", Some(7), Chapter)] {
            assert_eq!(read_chapter(t), (n, k), "{t}");
        }
        assert_eq!(heading_number("Chapter 3 - Rain"), Some(3));
        assert_eq!(heading_number("The chapter was long and 3 people read it"), None);
    }

    #[test]
    fn similar_names() {
        let (a, b) = (key("Eternal Oracle of Mistral 1"), key("Eternal Oracle - Mistral 1 (final) [site]"));
        assert!(similarity(&a, &b) > 0.85, "{}", similarity(&a, &b));
        assert!(similarity(&key("Silent River"), &key("Burning Mountain")) < 0.4);
    }
}
