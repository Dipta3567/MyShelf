//! Reads details and text from a PDF. The file is mapped, not loaded, so a PDF of
//! 300 MB does not need 300 MB of memory. Nothing inside the PDF is ever run.
//!
//! The PDF library reads the raw objects; the text is decoded here, because real PDFs
//! are often slightly wrong and one bad page must not cost the whole book.

use crate::html::count_words;
use crate::info::{BookInfo, Chapter, Health, TextPart};
use crate::marks::TextMarks;
use crate::names::{heading_number, read_chapter, split_authors, ChapterKind};
use pdf::file::{Cache, FileOptions};
use pdf::object::{ParseOptions, PlainRef, Resolve, Stream};
use pdf::primitive::{Dictionary, Primitive};
use pdf::PdfError;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Keeps recently used objects. Without it, compressed PDFs would be unpacked again and again.
pub(crate) struct SmallCache<T> { map: RefCell<HashMap<PlainRef, T>>, most: usize }

impl<T> SmallCache<T> { pub(crate) fn new(most: usize) -> Self { SmallCache { map: RefCell::new(HashMap::new()), most } } }

impl<T: Clone> Cache<T> for SmallCache<T> {
    fn get_or_compute(&self, key: PlainRef, compute: impl FnOnce() -> T) -> T {
        if let Some(found) = self.map.borrow().get(&key) { return found.clone() }
        let value = compute();
        let mut map = self.map.borrow_mut();
        if map.len() >= self.most { map.clear() }
        map.insert(key, value.clone());
        value
    }
    fn clear(&self) { self.map.borrow_mut().clear() }
    fn remove(&self, key: PlainRef) { self.map.borrow_mut().remove(&key); }
}

pub(crate) fn follow(p: &Primitive, r: &impl Resolve) -> Option<Primitive> {
    match p {
        Primitive::Reference(id) => r.resolve(*id).ok(),
        Primitive::Null => None,
        other => Some(other.clone()),
    }
}
pub(crate) fn get(d: &Dictionary, key: &str, r: &impl Resolve) -> Option<Primitive> { d.get(key).and_then(|p| follow(p, r)) }
pub(crate) fn dict_of(p: Primitive) -> Option<Dictionary> { match p { Primitive::Dictionary(d) => Some(d), Primitive::Stream(s) => Some(s.info), _ => None } }
pub(crate) fn get_dict(d: &Dictionary, key: &str, r: &impl Resolve) -> Option<Dictionary> { get(d, key, r).and_then(dict_of) }
pub(crate) fn number(p: &Primitive) -> Option<f32> { match p { Primitive::Integer(i) => Some(*i as f32), Primitive::Number(n) => Some(*n), _ => None } }
pub(crate) fn stream_data(p: Primitive, r: &impl Resolve) -> Option<Vec<u8>> {
    let Primitive::Stream(s) = p else { return None };
    Stream::<()>::from_stream(s, r).ok()?.data(r).ok().map(|d| d.to_vec())
}

/// PDF text strings: UTF-16 with a mark, UTF-8 with a mark, or one byte per letter.
pub(crate) fn text_string(p: &Primitive) -> String {
    let Primitive::String(s) = p else { return String::new() };
    let b = s.as_bytes();
    let text = if b.starts_with(&[0xfe, 0xff]) || b.starts_with(&[0xff, 0xfe]) || b.starts_with(&[0xef, 0xbb, 0xbf]) { crate::html::decode_bytes(b) }
        else { b.iter().map(|c| latin(*c)).collect() };
    text.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string()
}

/// Windows-1252, the usual encoding of simple PDF fonts.
fn latin(b: u8) -> char {
    const HIGH: [char; 32] = ['€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ'];
    match b { 0x80..=0x9f => HIGH[(b - 0x80) as usize], b => b as char }
}

// ---------------------------------------------------------------- reading page commands

#[derive(Debug, Clone, PartialEq)]
enum Token { Number(f32), Text(Vec<u8>), Name(String), Op(String), Open, Close }

struct Lexer<'a> { data: &'a [u8], at: usize }

impl Lexer<'_> {
    fn next(&mut self) -> Option<Token> {
        let d = self.data;
        loop {
            while self.at < d.len() && (d[self.at].is_ascii_whitespace() || d[self.at] == 0) { self.at += 1 }
            if d.get(self.at) == Some(&b'%') { while self.at < d.len() && d[self.at] != b'\n' && d[self.at] != b'\r' { self.at += 1 } } else { break }
        }
        let c = *d.get(self.at)?;
        self.at += 1;
        let regular = |b: u8| !b.is_ascii_whitespace() && b != 0 && !b"()<>[]{}/%".contains(&b);
        Some(match c {
            b'(' => {
                let (mut out, mut depth) = (Vec::new(), 1);
                while let Some(&b) = d.get(self.at) {
                    self.at += 1;
                    match b {
                        b'(' => { depth += 1; out.push(b) }
                        b')' => { depth -= 1; if depth == 0 { break } out.push(b) }
                        b'\\' => {
                            let Some(&e) = d.get(self.at) else { break };
                            self.at += 1;
                            match e {
                                b'n' => out.push(b'\n'), b'r' => out.push(b'\r'), b't' => out.push(b'\t'), b'b' => out.push(8), b'f' => out.push(12),
                                b'0'..=b'7' => {
                                    let mut v = (e - b'0') as u32;
                                    for _ in 0..2 { if let Some(&o @ b'0'..=b'7') = d.get(self.at) { v = v * 8 + (o - b'0') as u32; self.at += 1 } }
                                    out.push(v as u8);
                                }
                                b'\r' => if d.get(self.at) == Some(&b'\n') { self.at += 1 },
                                b'\n' => {}
                                other => out.push(other),
                            }
                        }
                        b => out.push(b),
                    }
                }
                Token::Text(out)
            }
            b'<' if d.get(self.at) == Some(&b'<') => { self.at += 1; Token::Op("<<".into()) }
            b'>' if d.get(self.at) == Some(&b'>') => { self.at += 1; Token::Op(">>".into()) }
            b'<' => {
                let start = self.at;
                while self.at < d.len() && d[self.at] != b'>' { self.at += 1 }
                let digits: Vec<u8> = d[start..self.at].iter().filter_map(|b| (*b as char).to_digit(16).map(|v| v as u8)).collect();
                self.at += 1;
                Token::Text(digits.chunks(2).map(|p| p[0] << 4 | p.get(1).copied().unwrap_or(0)).collect())
            }
            b'[' => Token::Open,
            b']' => Token::Close,
            b'/' => {
                let start = self.at;
                while self.at < d.len() && regular(d[self.at]) { self.at += 1 }
                Token::Name(String::from_utf8_lossy(&d[start..self.at]).into_owned())
            }
            c if regular(c) => {
                let start = self.at - 1;
                while self.at < d.len() && regular(d[self.at]) { self.at += 1 }
                let word = String::from_utf8_lossy(&d[start..self.at]);
                match word.parse::<f32>() { Ok(n) => Token::Number(n), Err(_) => Token::Op(word.into_owned()) }
            }
            _ => Token::Op(String::new()),
        })
    }
}

// ---------------------------------------------------------------- fonts

#[derive(Default)]
struct FontText {
    map: HashMap<u32, String>,
    two_bytes: bool,
    /// Letters come out wrong: no table from codes to letters, or an old Bangla font.
    unreliable: bool,
}

fn parse_cmap(data: &[u8]) -> HashMap<u32, String> {
    let code = |b: &[u8]| b.iter().fold(0u32, |v, x| v << 8 | *x as u32);
    let text = |b: &[u8]| -> String { char::decode_utf16(b.chunks(2).map(|p| if p.len() == 2 { u16::from_be_bytes([p[0], p[1]]) } else { p[0] as u16 })).map(|c| c.unwrap_or('\u{fffd}')).collect() };
    let mut map = HashMap::new();
    let mut lexer = Lexer { data, at: 0 };
    let mut pending: Vec<Token> = Vec::new();
    while let Some(token) = lexer.next() {
        match token {
            Token::Op(op) if op == "endbfchar" => {
                for pair in pending.chunks(2) { if let [Token::Text(a), Token::Text(b)] = pair { map.insert(code(a), text(b)); } }
                pending.clear();
            }
            Token::Op(op) if op == "endbfrange" => {
                let mut i = 0;
                while i + 2 < pending.len() {
                    let (Token::Text(a), Token::Text(b)) = (&pending[i], &pending[i + 1]) else { i += 1; continue };
                    let (from, to) = (code(a), code(b).min(code(a).saturating_add(65_535)));
                    if let Token::Text(first) = &pending[i + 2] {
                        let mut letters: Vec<u8> = first.clone();
                        for c in from..=to {
                            map.insert(c, text(&letters));
                            for byte in letters.iter_mut().rev() { *byte = byte.wrapping_add(1); if *byte != 0 { break } }
                        }
                        i += 3;
                    } else {
                        i += 3;
                        let mut c = from;
                        while let Some(token) = pending.get(i) {
                            i += 1;
                            match token { Token::Text(t) => { map.insert(c, text(t)); c += 1 } _ => break }
                        }
                    }
                }
                pending.clear();
            }
            Token::Op(op) if op.starts_with("begin") => pending.clear(),
            t @ (Token::Text(_) | Token::Open | Token::Close) => pending.push(t),
            _ => {}
        }
        if map.len() > 200_000 { break }
    }
    map
}

fn glyph(name: &str) -> Option<String> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) { return Some(c.to_string()) }
    if let Some(hex) = name.strip_prefix("uni").filter(|h| h.len() >= 4 && h.is_ascii()) { return char::from_u32(u32::from_str_radix(&hex[..4], 16).ok()?).map(String::from) }
    Some(match name {
        "space" | "nbspace" => " ", "period" => ".", "comma" => ",", "hyphen" | "minus" => "-", "colon" => ":", "semicolon" => ";",
        "quoteright" | "quotesingle" => "'", "quoteleft" => "‘", "quotedblleft" => "“", "quotedblright" => "”", "exclam" => "!", "question" => "?",
        "parenleft" => "(", "parenright" => ")", "endash" => "–", "emdash" => "—", "fi" => "fi", "fl" => "fl", "ff" => "ff", "ffi" => "ffi", "ffl" => "ffl",
        "zero" => "0", "one" => "1", "two" => "2", "three" => "3", "four" => "4", "five" => "5", "six" => "6", "seven" => "7", "eight" => "8", "nine" => "9",
        "ellipsis" => "…", "slash" => "/", "ampersand" => "&",
        _ => return None,
    }.to_string())
}

fn load_font(font: &Dictionary, r: &impl Resolve) -> FontText {
    let mut out = FontText { two_bytes: matches!(get(font, "Subtype", r), Some(Primitive::Name(n)) if n == "Type0"), ..Default::default() };
    if let Some(data) = get(font, "ToUnicode", r).and_then(|p| stream_data(p, r)) { out.map = parse_cmap(&data) }
    let name = match get(font, "BaseFont", r) { Some(Primitive::Name(n)) => n.to_string(), _ => String::new() };
    if out.map.is_empty() {
        out.unreliable = out.two_bytes;
        if let Some(encoding) = get_dict(font, "Encoding", r) {
            if let Some(Primitive::Array(list)) = get(&encoding, "Differences", r) {
                let mut code = 0u32;
                for item in list {
                    match item {
                        Primitive::Integer(i) => code = i.max(0) as u32,
                        Primitive::Name(n) => { if let Some(t) = glyph(&n) { out.map.insert(code, t); } code += 1 }
                        _ => {}
                    }
                }
            }
        }
    }
    // Bijoy fonts (SutonnyMJ and family) draw Bangla shapes for Latin letters.
    let bare = name.split('+').next_back().unwrap_or("");
    let family = bare.split(['-', ',']).next().unwrap_or("");
    if family.ends_with("MJ") || bare.to_lowercase().contains("sutonny") && !bare.contains("OMJ") {
        out.unreliable = !out.map.values().any(|t| t.chars().any(|c| ('\u{980}'..='\u{9ff}').contains(&c)));
    }
    out
}

impl FontText {
    fn decode(&self, bytes: &[u8], out: &mut String) {
        if self.two_bytes {
            for p in bytes.chunks(2) {
                let code = if p.len() == 2 { (p[0] as u32) << 8 | p[1] as u32 } else { p[0] as u32 };
                if let Some(t) = self.map.get(&code) { out.push_str(t) }
            }
        } else {
            for b in bytes { match self.map.get(&(*b as u32)) { Some(t) => out.push_str(t), None => out.push(latin(*b)) } }
        }
    }
}

// ---------------------------------------------------------------- one page

struct Line { text: String, size: f32 }

struct PageReader<'a, R: Resolve> {
    r: &'a R,
    fonts: HashMap<PlainRef, Rc<FontText>>,
    images: HashSet<PlainRef>,
    largest: Option<(u32, u32)>,
    good_letters: u64,
    bad_letters: u64,
    /// One form can be drawn a million times on a page. Then this ends it.
    until: Instant,
}

impl<R: Resolve> PageReader<'_, R> {
    fn read(&mut self, content: &[u8], resources: &Dictionary, lines: &mut Vec<Line>, depth: u8) {
        let fonts = get_dict(resources, "Font", self.r).unwrap_or_default();
        let objects = get_dict(resources, "XObject", self.r).unwrap_or_default();
        let mut lexer = Lexer { data: content, at: 0 };
        let mut args: Vec<Token> = Vec::new();
        let mut font: Rc<FontText> = Rc::default();
        let (mut size, mut scale) = (0f32, 1f32);
        let mut line = String::new();
        let flush = |line: &mut String, size: f32, lines: &mut Vec<Line>| {
            if !line.trim().is_empty() { lines.push(Line { text: line.split_whitespace().collect::<Vec<_>>().join(" "), size }) }
            line.clear();
        };
        while let Some(token) = lexer.next() {
            let Token::Op(op) = token else { if args.len() < 100_000 { args.push(token) } continue };
            let num = |i: usize| match args.get(i) { Some(Token::Number(n)) => *n, _ => 0.0 };
            match op.as_str() {
                "BT" => scale = 1.0,
                "ET" => flush(&mut line, size * scale, lines),
                "Tf" => {
                    if let Some(Token::Name(name)) = args.first() {
                        let new_size = num(1);
                        if new_size != size { flush(&mut line, size * scale, lines) }
                        size = new_size;
                        font = match fonts.get(name) {
                            Some(Primitive::Reference(id)) => match self.fonts.get(id) {
                                Some(f) => f.clone(),
                                None => {
                                    let loaded = Rc::new(self.r.resolve(*id).ok().and_then(dict_of).map(|d| load_font(&d, self.r)).unwrap_or_default());
                                    self.fonts.insert(*id, loaded.clone());
                                    loaded
                                }
                            },
                            Some(Primitive::Dictionary(d)) => Rc::new(load_font(d, self.r)),
                            _ => Rc::default(),
                        };
                    }
                }
                "Tm" => { flush(&mut line, size * scale, lines); scale = num(3).abs().max(num(1).abs()) }
                "Td" | "TD" => if num(1).abs() > 0.5 { flush(&mut line, size * scale, lines) } else if !line.ends_with(' ') { line.push(' ') },
                "T*" => flush(&mut line, size * scale, lines),
                "Tj" | "'" | "\"" => {
                    if op != "Tj" { flush(&mut line, size * scale, lines) }
                    if let Some(Token::Text(t)) = args.last() { self.show(&font, t, &mut line) }
                }
                "TJ" => for a in &args {
                    match a {
                        Token::Text(t) => self.show(&font, t, &mut line),
                        Token::Number(n) if *n < -180.0 && !line.ends_with(' ') => line.push(' '),
                        _ => {}
                    }
                },
                "Do" if Instant::now() > self.until => break,
                "Do" => if let Some(Token::Name(name)) = args.first() {
                    if let Some(p @ Primitive::Reference(id)) = objects.get(name) {
                        if !self.images.contains(id) {
                            if let Some(object) = follow(p, self.r) { self.object(*id, object, resources, lines, depth) }
                        }
                    }
                },
                "BI" => {
                    // An image written directly into the page: jump over its bytes.
                    let rest = &content[lexer.at..];
                    match rest.windows(4).position(|w| w[0].is_ascii_whitespace() && &w[1..3] == b"EI" && w[3].is_ascii_whitespace()) { Some(p) => lexer.at += p + 3, None => return }
                }
                _ => {}
            }
            args.clear();
        }
        flush(&mut line, size * scale, lines);
    }

    fn show(&mut self, font: &FontText, bytes: &[u8], line: &mut String) {
        if font.unreliable { self.bad_letters += bytes.len() as u64; return }
        let before = line.len();
        font.decode(bytes, line);
        for c in line[before..].chars() {
            if c == '\u{fffd}' || ('\u{e000}'..='\u{f8ff}').contains(&c) || c.is_control() { self.bad_letters += 1 } else { self.good_letters += 1 }
        }
    }

    fn object(&mut self, id: PlainRef, object: Primitive, outer: &Dictionary, lines: &mut Vec<Line>, depth: u8) {
        let Primitive::Stream(s) = &object else { return };
        let info = s.info.clone();
        match get(&info, "Subtype", self.r) {
            Some(Primitive::Name(n)) if n == "Image" => {
                let side = |k| get(&info, k, self.r).as_ref().and_then(number).unwrap_or(0.0) as u32;
                let (w, h) = (side("Width"), side("Height"));
                self.images.insert(id);
                if self.largest.is_none_or(|(a, b)| w as u64 * h as u64 > a as u64 * b as u64) { self.largest = Some((w, h)) }
            }
            Some(Primitive::Name(n)) if n == "Form" && depth < 4 => {
                let own = get_dict(&info, "Resources", self.r);
                if let Some(data) = stream_data(object, self.r) { self.read(&data, own.as_ref().unwrap_or(outer), lines, depth + 1) }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- the whole file

pub fn read(path: &Path, budget: Duration, keep_text: bool) -> BookInfo {
    // The library may panic on a badly broken PDF. That must stay an error message.
    std::panic::catch_unwind(|| read_inner(path, budget, keep_text)).unwrap_or_else(|_| Err((Health::Damaged, "The PDF is badly damaged".into())))
        .unwrap_or_else(|(health, reason)| BookInfo::broken("pdf", health, reason))
}

fn read_inner(path: &Path, budget: Duration, keep_text: bool) -> Result<BookInfo, (Health, String)> {
    let started = Instant::now();
    let damaged = |r: &str| (Health::Damaged, r.to_string());
    let source = std::fs::File::open(path).map_err(|e| damaged(&format!("The file cannot be opened: {e}")))?;
    // SAFETY: the map is only read. If the drive disappears, only this reader process stops.
    let map = unsafe { memmap2::Mmap::map(&source) }.map_err(|e| damaged(&format!("The file cannot be read: {e}")))?;
    let tail = &map[map.len().saturating_sub(1024 * 1024)..];
    if !tail.windows(9).any(|w| w == b"startxref") { return Err(damaged("The file is cut off: its index at the end is missing")) }
    let file = FileOptions::uncached().parse_options(ParseOptions::tolerant()).cache(SmallCache::new(4000), SmallCache::new(200)).load(map)
        .map_err(|e| if is_password(&e) { (Health::Password, "This PDF needs a password".to_string()) } else { damaged("The PDF's index is damaged") })?;
    let r = file.resolver();
    let mut info = BookInfo { format: "pdf".into(), ..Default::default() };
    if let Some(d) = &file.trailer.info_dict {
        let text = |s: &Option<pdf::primitive::PdfString>| s.as_ref().map(|s| text_string(&Primitive::String(s.clone()))).unwrap_or_default();
        info.title = text(&d.title);
        info.authors = split_authors(&text(&d.author));
        info.subjects = text(&d.keywords).split([',', ';']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).take(30).collect();
    }
    // "Microsoft Word - draft.docx" and "untitled" are not titles.
    let lower = info.title.to_lowercase();
    if lower.starts_with("microsoft word") || lower.starts_with("untitled") || lower.ends_with(".indd") || lower.ends_with(".doc") || lower.ends_with(".docx") || info.title.chars().count() < 2 { info.title.clear() }

    let root = r.resolve(file.trailer.root.get_ref().get_inner()).ok().and_then(dict_of).ok_or_else(|| damaged("The PDF has no contents"))?;
    let mut pages: Vec<(Option<PlainRef>, Dictionary, Dictionary)> = Vec::new();
    if let Some(tree) = root.get("Pages") { collect_pages(tree, &r, &Dictionary::default(), &mut pages, &mut HashSet::new(), 0) }
    if pages.is_empty() { return Err(damaged("No pages were found in the PDF")) }
    info.pages = Some(pages.len() as u32);
    let page_index: HashMap<PlainRef, usize> = pages.iter().enumerate().filter_map(|(i, p)| p.0.map(|id| (id, i))).collect();

    // ---- outline (bookmarks)
    let mut outline: Vec<(usize, String, bool)> = Vec::new();
    if let Some(o) = get_dict(&root, "Outlines", &r) {
        let names = named_places(&root, &r);
        if let Some(first) = o.get("First") { read_outline(first, &r, &page_index, &names, &mut outline, &mut HashSet::new(), 0) }
    }
    info.has_toc = !outline.is_empty();

    // ---- text of every page
    let mut reader = PageReader { r: &r, fonts: HashMap::new(), images: HashSet::new(), largest: None, good_letters: 0, bad_letters: 0, until: started + budget };
    let mut texts: Vec<String> = Vec::with_capacity(pages.len());
    let mut headings: Vec<(usize, u32, String, f32)> = Vec::new();
    let mut sizes: HashMap<u32, u64> = HashMap::new();
    let mut read_pages = 0usize;
    let mut total_bytes = 0usize;
    for (i, (_, page, resources)) in pages.iter().enumerate() {
        if started.elapsed() > budget || total_bytes > 400_000_000 { break }
        let mut lines = Vec::new();
        let parts = match get(page, "Contents", &r) { Some(Primitive::Array(a)) => a, Some(p) => vec![p], None => vec![] };
        let mut content = Vec::new();
        // More text than the largest books have is no page.
        for p in &parts { if content.len() < 64_000_000 { if let Some(d) = follow(p, &r).and_then(|p| stream_data(p, &r)) { content.extend(d); content.push(b'\n') } } }
        total_bytes += content.len();
        reader.read(&content, resources, &mut lines, 0);
        if !info.has_video || !info.has_audio { find_media(page, &r, &mut info) }
        for (n, line) in lines.iter().enumerate() {
            *sizes.entry((line.size * 2.0) as u32).or_default() += line.text.len() as u64;
            if n < 12 { if let Some(number) = heading_number(&line.text) { headings.push((i, number, line.text.clone(), line.size)) } }
        }
        texts.push(lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n"));
        read_pages += 1;
    }
    info.images = reader.images.len() as u32;
    info.largest_image = reader.largest;
    let letters = reader.good_letters + reader.bad_letters;
    let words_seen: u32 = texts.iter().map(|t| count_words(t)).sum();
    info.scanned = info.images as usize * 2 >= read_pages && words_seen < read_pages as u32 * 15 && info.images > 0;
    info.text_reliable = !info.scanned && letters > 0 && reader.bad_letters * 20 < letters && words_seen > 0;
    if read_pages < pages.len() { info.reason = format!("Text was read from the first {read_pages} of {} pages only", pages.len()) }

    // ---- chapters
    let mut starts: Vec<(usize, String, ChapterKind, Option<u32>)> = outline.iter().map(|(page, title, parent)| {
        let (number, mut kind) = read_chapter(title);
        if *parent && number.is_none() && kind == ChapterKind::Chapter { kind = ChapterKind::Part }
        (*page, title.clone(), kind, number)
    }).collect();
    if info.text_reliable {
        // Without bookmarks: lines such as "Chapter 12" in larger letters than the text around them.
        let normal = sizes.iter().max_by_key(|x| x.1).map_or(0.0, |x| *x.0 as f32 / 2.0);
        let big: Vec<_> = headings.iter().filter(|h| h.3 > normal * 1.08).collect();
        let list: Vec<_> = if big.len() * 2 >= headings.len() { big } else { headings.iter().collect() };
        // A page full of chapter names is a table of contents, not the start of a chapter.
        let on_page = |p: usize| list.iter().filter(|h| h.0 == p).count();
        let mut found: Vec<_> = list.iter().filter(|h| on_page(h.0) <= 2).map(|h| (h.0, h.2.clone(), ChapterKind::Chapter, Some(h.1))).collect();
        // A running title ("Chapter 3" on top of every page) counts once.
        found.dedup_by(|b, a| b.3 == a.3);
        let numbered = starts.iter().filter(|s| s.3.is_some()).count();
        if found.len() >= 2 && (starts.is_empty() || numbered == 0 && found.len() > 2 * starts.len()) { starts = found; info.detected = true }
    }
    starts.sort_by_key(|s| s.0);
    if keep_text && info.text_reliable {
        info.parts = texts.iter().enumerate().map(|(i, t)| TextPart {
            title: starts.iter().take_while(|s| s.0 <= i).last().map(|s| s.1.chars().take(200).collect()).unwrap_or_default(),
            place: (i + 1).to_string(), text: t.clone(),
        }).collect();
    }
    let mut marks = TextMarks::default();
    let range = |a: usize, b: usize| texts.get(a.min(texts.len())..b.min(texts.len())).map(|t| t.join("\n")).unwrap_or_default();
    let mut add = |text: &str, info: &mut BookInfo| -> (u32, i64) {
        if !info.text_reliable { return (0, 0) }
        let words = count_words(text);
        info.words += words;
        info.characters += text.chars().count() as u64;
        (words, marks.add(text))
    };
    add(&range(0, starts.first().map_or(texts.len(), |s| s.0)), &mut info);
    for (i, s) in starts.iter().enumerate() {
        // Several bookmarks on one page: the last one gets the page's text.
        let end = starts.get(i + 1).map_or(texts.len(), |n| n.0);
        let text = range(s.0, end);
        let body = text.strip_prefix(s.1.trim()).unwrap_or(&text).to_string();
        let (words, mark) = add(&body, &mut info);
        info.chapters.push(Chapter { number: s.3, title: s.1.chars().take(200).collect(), kind: s.2, words, place: (s.0 + 1).to_string(), mark });
    }
    if read_pages > 0 && read_pages < pages.len() && info.text_reliable {
        info.words = (info.words as u64 * pages.len() as u64 / read_pages as u64) as u32;
    }
    info.marks = marks.finish();
    if info.language.is_empty() { if let Some(l) = get(&root, "Lang", &r) { info.language = text_string(&l).to_lowercase() } }
    Ok(info)
}

fn is_password(e: &PdfError) -> bool {
    match e {
        PdfError::InvalidPassword => true,
        PdfError::Try { source, .. } => is_password(source),
        PdfError::Shared { source } => is_password(source),
        _ => false,
    }
}

pub(crate) fn collect_pages(node: &Primitive, r: &impl Resolve, inherited: &Dictionary, out: &mut Vec<(Option<PlainRef>, Dictionary, Dictionary)>, seen: &mut HashSet<PlainRef>, depth: u32) {
    if depth > 60 || out.len() >= 200_000 { return }
    let id = if let Primitive::Reference(id) = node { if !seen.insert(*id) { return } Some(*id) } else { None };
    let Some(d) = follow(node, r).and_then(dict_of) else { return };
    let resources = get_dict(&d, "Resources", r).unwrap_or_else(|| inherited.clone());
    if let Some(Primitive::Array(kids)) = get(&d, "Kids", r) {
        for kid in &kids { collect_pages(kid, r, &resources, out, seen, depth + 1) }
    } else {
        out.push((id, d, resources));
    }
}

fn named_places(root: &Dictionary, r: &impl Resolve) -> HashMap<Vec<u8>, Primitive> {
    let mut out = HashMap::new();
    if let Some(old) = get_dict(root, "Dests", r) { for (k, v) in old.iter() { out.insert(k.as_bytes().to_vec(), v.clone()); } }
    fn tree(node: Dictionary, r: &impl Resolve, out: &mut HashMap<Vec<u8>, Primitive>, depth: u32) {
        if depth > 30 || out.len() > 100_000 { return }
        if let Some(Primitive::Array(list)) = get(&node, "Names", r) {
            for pair in list.chunks(2) { if let [Primitive::String(k), v] = pair { out.insert(k.as_bytes().to_vec(), v.clone()); } }
        }
        if let Some(Primitive::Array(kids)) = get(&node, "Kids", r) {
            for kid in &kids { if let Some(d) = follow(kid, r).and_then(dict_of) { tree(d, r, out, depth + 1) } }
        }
    }
    if let Some(d) = get_dict(root, "Names", r).and_then(|n| get_dict(&n, "Dests", r)) { tree(d, r, &mut out, 0) }
    out
}

fn target_page(dest: Primitive, r: &impl Resolve, index: &HashMap<PlainRef, usize>, names: &HashMap<Vec<u8>, Primitive>, depth: u32) -> Option<usize> {
    if depth > 6 { return None }
    match dest {
        Primitive::Array(list) => match list.first()? {
            Primitive::Reference(id) => index.get(id).copied(),
            Primitive::Integer(i) => usize::try_from(*i).ok().filter(|i| *i < index.len()),
            _ => None,
        },
        Primitive::Dictionary(d) => target_page(get(&d, "D", r)?, r, index, names, depth + 1),
        Primitive::String(s) => target_page(follow(names.get(s.as_bytes())?, r)?, r, index, names, depth + 1),
        Primitive::Name(n) => target_page(follow(names.get(n.as_bytes())?, r)?, r, index, names, depth + 1),
        _ => None,
    }
}

fn read_outline(first: &Primitive, r: &impl Resolve, index: &HashMap<PlainRef, usize>, names: &HashMap<Vec<u8>, Primitive>, out: &mut Vec<(usize, String, bool)>, seen: &mut HashSet<PlainRef>, depth: u32) {
    let mut next = Some(first.clone());
    while let Some(node) = next {
        if let Primitive::Reference(id) = &node { if !seen.insert(*id) { return } }
        if out.len() >= 30_000 || depth > 20 { return }
        let Some(d) = follow(&node, r).and_then(dict_of) else { return };
        let title = get(&d, "Title", r).map(|t| text_string(&t)).unwrap_or_default();
        let dest = get(&d, "Dest", r).or_else(|| get_dict(&d, "A", r).and_then(|a| get(&a, "D", r)));
        let children = d.get("First").cloned();
        if let Some(page) = dest.and_then(|p| target_page(p, r, index, names, 0)) {
            if !title.is_empty() { out.push((page, title, children.is_some())) }
        }
        if let Some(c) = children { read_outline(&c, r, index, names, out, seen, depth + 1) }
        next = d.get("Next").cloned();
    }
}

fn find_media(page: &Dictionary, r: &impl Resolve, info: &mut BookInfo) {
    let Some(Primitive::Array(list)) = get(page, "Annots", r) else { return };
    for a in list.iter().take(500) {
        let Some(d) = follow(a, r).and_then(dict_of) else { continue };
        if let Some(Primitive::Name(kind)) = get(&d, "Subtype", r) {
            match kind.as_str() {
                "RichMedia" | "Screen" | "Movie" | "FileAttachment" => match crate::pdf_media::kind_of(&d, r) { Some("audio") => info.has_audio = true, Some(_) => info.has_video = true, None => {} },
                "Sound" => info.has_audio = true,
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_page_commands() {
        let mut lexer = Lexer { data: b"/F1 12 Tf (a\\(b\\)\\101) Tj <4142> Tj [(x) -250 (y)] TJ", at: 0 };
        let mut all = vec![];
        while let Some(t) = lexer.next() { all.push(t) }
        assert_eq!(all[0], Token::Name("F1".into()));
        assert_eq!(all[3], Token::Text(b"a(b)A".to_vec()));
        assert_eq!(all[5], Token::Text(b"AB".to_vec()));
        for bad in [&b"("[..], b"<", b"<<", b"[", b"(\\", b"/", b"\\", b"BI ID", b"<4"] { let mut l = Lexer { data: bad, at: 0 }; while l.next().is_some() {} }
    }

    #[test]
    fn reads_letter_tables() {
        let map = parse_cmap(b"1 beginbfchar <01> <0985> endbfchar 1 beginbfrange <10> <12> <0041> <20> <21> [<0061> <0062>] endbfrange");
        assert_eq!((map[&1].as_str(), map[&0x11].as_str(), map[&0x21].as_str()), ("অ", "B", "b"));
    }
}
