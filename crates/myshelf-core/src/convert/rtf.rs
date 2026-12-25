//! Rich Text Format: words, headings, bold and the like, and pictures.

use super::draft::{escape, Draft};
use std::collections::HashMap;

#[derive(Clone, Default, PartialEq)]
enum To { #[default] Body, Skip, Styles, Title, Author, Picture }

#[derive(Clone, Default)]
struct State { to: To, bold: bool, italic: bool, under: bool, raised: i8, hidden: bool, skip: usize, style: i32, level: Option<u8> }

struct Reader { out: Draft, text: String, html: String, looks: (bool, bool, bool, i8), bytes: Vec<u8>, page: &'static encoding_rs::Encoding, half: Option<u16>, styles: HashMap<i32, u8>, name: String, title: String, author: String, picture: Vec<u8>, digit: Option<u8>, left: usize }

fn code_page(n: i32) -> &'static encoding_rs::Encoding {
    let name = match n { 932 => "shift_jis".into(), 936 => "gbk".into(), 949 => "euc-kr".into(), 950 => "big5".into(), 65001 => "utf-8".into(), 10000 => "macintosh".into(), n => format!("windows-{n}") };
    encoding_rs::Encoding::for_label(name.as_bytes()).unwrap_or(encoding_rs::WINDOWS_1252)
}

pub fn read(data: &[u8]) -> Result<Draft, String> {
    if !data.starts_with(b"{\\rtf") { return Err("The file is damaged".into()) }
    let mut r = Reader { out: Draft::default(), text: String::new(), html: String::new(), looks: Default::default(), bytes: Vec::new(), page: encoding_rs::WINDOWS_1252, half: None, styles: HashMap::new(), name: String::new(), title: String::new(), author: String::new(), picture: Vec::new(), digit: None, left: 0 };
    let mut now = State { skip: 1, ..Default::default() };
    let mut stack: Vec<State> = Vec::new();
    let mut at = 0;
    while at < data.len() {
        let c = data[at];
        at += 1;
        match c {
            b'{' => { r.flush(&now); if stack.len() > 5000 { return Err("The file is damaged".into()) } stack.push(now.clone()) }
            b'}' => {
                r.flush(&now);
                if now.to == To::Picture && stack.last().is_none_or(|s| s.to != To::Picture) { r.end_picture() }
                if now.to == To::Styles { r.end_style(&now) }
                match stack.pop() { Some(s) => now = s, None => break }
            }
            b'\r' | b'\n' => {}
            b'\\' => {
                let Some(&next) = data.get(at) else { break };
                if !next.is_ascii_alphabetic() {
                    at += 1;
                    match next {
                        b'\'' => {
                            let hex = data.get(at..at + 2).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
                            at += 2;
                            if r.left > 0 { r.left -= 1 } else if let Some(b) = hex { r.bytes.push(b) }
                        }
                        b'*' => { r.flush(&now); now.to = To::Skip }
                        b'~' => r.put(&now, "\u{a0}"), b'_' => r.put(&now, "\u{2011}"), b'-' => {}
                        b'\r' | b'\n' => { r.flush(&now); r.end_paragraph(&now) }
                        other => r.put(&now, &(other as char).to_string()),
                    }
                    continue;
                }
                let start = at;
                while data.get(at).is_some_and(u8::is_ascii_alphabetic) { at += 1 }
                let word = std::str::from_utf8(&data[start..at]).unwrap_or("");
                let from = at;
                if data.get(at) == Some(&b'-') { at += 1 }
                while data.get(at).is_some_and(u8::is_ascii_digit) && at - from < 11 { at += 1 }
                let number: Option<i32> = std::str::from_utf8(&data[from..at]).ok().and_then(|n| n.parse().ok());
                if data.get(at) == Some(&b' ') { at += 1 }
                if word == "bin" { at = at.saturating_add(number.unwrap_or(0).max(0) as usize); continue }
                if word != "u" { r.flush(&now) }
                r.word(word, number, &mut now);
            }
            c if now.to == To::Picture => {
                let Some(v) = (c as char).to_digit(16) else { continue };
                match r.digit.take() { Some(high) => r.picture.push(high << 4 | v as u8), None => r.digit = Some(v as u8) }
            }
            c => if r.left > 0 { r.left -= 1 } else { r.bytes.push(c) },
        }
    }
    r.flush(&now);
    r.end_paragraph(&now);
    r.out.title = r.title.trim().into();
    r.out.authors = crate::names::split_authors(&r.author);
    Ok(r.out)
}

impl Reader {
    fn word(&mut self, word: &str, number: Option<i32>, now: &mut State) {
        let on = number != Some(0);
        match word {
            "fonttbl" | "colortbl" | "header" | "headerl" | "headerr" | "headerf" | "footer" | "footerl" | "footerr" | "footerf" | "footnote" | "listtable" | "listoverridetable" | "revtbl" | "rsidtbl" | "generator" | "fldinst" | "themedata" | "nonshppict" | "xmlnstbl" | "operator" | "creatim" | "revtim" | "printim" | "comment" | "company" | "keywords" | "subject" | "doccomm" => now.to = To::Skip,
            "stylesheet" => now.to = To::Styles,
            "title" if now.to == To::Body => now.to = To::Title,
            "author" if now.to == To::Body => now.to = To::Author,
            "pict" => { now.to = To::Picture; self.picture.clear(); self.digit = None }
            // Word writes a picture for new programs as "{\*\shppict{\pict ...}}".
            "shppict" => now.to = To::Body,
            "ansicpg" => self.page = code_page(number.unwrap_or(1252)),
            "mac" => self.page = code_page(10000),
            "uc" => now.skip = number.unwrap_or(1).clamp(0, 20) as usize,
            "u" => {
                self.flush(now);
                let unit = number.unwrap_or(63) as u16;
                self.left = now.skip;
                let text = match (self.half.take(), unit) {
                    (_, 0xd800..=0xdbff) => { self.half = Some(unit); return }
                    (Some(high), 0xdc00..=0xdfff) => String::from_utf16_lossy(&[high, unit]),
                    _ => String::from_utf16_lossy(&[unit]),
                };
                self.put(now, &text);
            }
            "plain" => *now = State { to: now.to.clone(), skip: now.skip, style: now.style, level: now.level, ..Default::default() },
            "pard" => { now.style = 0; now.level = None }
            "s" => now.style = number.unwrap_or(0),
            "outlinelevel" => now.level = number.filter(|n| (0..6).contains(n)).map(|n| n as u8 + 1),
            "b" => now.bold = on, "i" => now.italic = on, "ul" => now.under = on, "ulnone" => now.under = false, "v" => now.hidden = on,
            "super" => now.raised = 1, "sub" => now.raised = -1, "nosupersub" => now.raised = 0,
            "par" | "sect" | "page" | "row" => self.end_paragraph(now),
            "line" => if now.to == To::Body && !now.hidden { self.look(&State::default()); self.html.push_str("<br/>"); self.text.push(' ') },
            "tab" | "cell" => self.put(now, "\u{2003}"),
            "emdash" => self.put(now, "—"), "endash" => self.put(now, "–"), "bullet" => self.put(now, "•"),
            "lquote" => self.put(now, "‘"), "rquote" => self.put(now, "’"), "ldblquote" => self.put(now, "“"), "rdblquote" => self.put(now, "”"),
            "emspace" | "enspace" => self.put(now, " "),
            _ => {}
        }
    }

    fn flush(&mut self, now: &State) {
        if self.bytes.is_empty() { return }
        let bytes = std::mem::take(&mut self.bytes);
        let text = self.page.decode_without_bom_handling(&bytes).0.into_owned();
        self.put(now, &text);
    }

    fn look(&mut self, now: &State) {
        let want = (now.bold, now.italic, now.under, now.raised);
        if want == self.looks { return }
        let (b, i, u, r) = self.looks;
        for (on, end) in [(r > 0, "</sup>"), (r < 0, "</sub>"), (u, "</u>"), (i, "</i>"), (b, "</b>")] { if on { self.html.push_str(end) } }
        let (b, i, u, r) = want;
        for (on, start) in [(b, "<b>"), (i, "<i>"), (u, "<u>"), (r < 0, "<sub>"), (r > 0, "<sup>")] { if on { self.html.push_str(start) } }
        self.looks = want;
    }

    fn put(&mut self, now: &State, text: &str) {
        if !self.bytes.is_empty() && !text.is_empty() {
            let bytes = std::mem::take(&mut self.bytes);
            let before = self.page.decode_without_bom_handling(&bytes).0.into_owned();
            self.put(now, &before);
        }
        match now.to {
            To::Body if !now.hidden => { self.look(now); self.text.push_str(text); self.html.push_str(&escape(text)) }
            To::Styles => self.name.push_str(text), To::Title => self.title.push_str(text), To::Author => self.author.push_str(text),
            _ => {}
        }
    }

    fn end_paragraph(&mut self, now: &State) {
        if now.to != To::Body { return }
        self.look(&State::default());
        let (text, html) = (std::mem::take(&mut self.text), std::mem::take(&mut self.html));
        match now.level.or_else(|| self.styles.get(&now.style).copied()).filter(|_| now.style != 0 || now.level.is_some()) { Some(level) if !text.trim().is_empty() => self.out.heading(level, &text, &html), _ => self.out.paragraph(&text, &html) }
    }

    fn end_style(&mut self, now: &State) {
        let name = std::mem::take(&mut self.name).trim_end_matches(';').trim().to_lowercase();
        let level = name.strip_prefix("heading ").and_then(|n| n.trim().parse::<u8>().ok()).or((name == "title").then_some(1));
        if let Some(level) = level { self.styles.insert(now.style, level); }
    }

    fn end_picture(&mut self) {
        let data = std::mem::take(&mut self.picture);
        if let Some(address) = self.out.picture(data) { self.html.push_str(&format!("<img src=\"{address}\" alt=\"\"/>")) }
    }
}
