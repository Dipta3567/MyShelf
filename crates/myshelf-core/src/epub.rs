//! Reads an EPUB without running anything inside it. Every size is limited, so that a
//! "zip bomb" (a tiny file that unpacks to many gigabytes) gives an error, not a crash.

use crate::html::{count_words, decode_bytes, decode_entities, read_page, Page};
use crate::info::{BookInfo, Chapter, Health, TextPart};
use crate::marks::{read_cover, TextMarks};
use crate::names::{read_chapter, split_authors, ChapterKind};
use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use zip::ZipArchive;

const MAX_ENTRIES: usize = 60_000;
const MAX_TEXT_FILE: u64 = 48 * 1024 * 1024;
const MAX_TEXT_TOTAL: u64 = 512 * 1024 * 1024;
const MAX_COVER: u64 = 40 * 1024 * 1024;

pub trait Source: Read + std::io::Seek {}
impl<T: Read + std::io::Seek> Source for T {}
type Zip = ZipArchive<Box<dyn Source>>;

struct Book { zip: Zip, budget: u64 }

impl Book {
    fn read(&mut self, name: &str, limit: u64) -> Result<Vec<u8>, String> {
        let found = if self.zip.index_for_name(name).is_some() { name.to_string() } else {
            let decoded = percent_encoding::percent_decode_str(name).decode_utf8_lossy().into_owned();
            if self.zip.index_for_name(&decoded).is_some() { decoded } else {
                let lower = decoded.to_lowercase();
                self.zip.file_names().flatten().find(|n| n.to_lowercase() == lower).map(|n| n.to_string()).ok_or_else(|| format!("\"{name}\" is missing inside the file"))?
            }
        };
        let entry = self.zip.by_name(&found).map_err(|e| format!("\"{found}\" cannot be opened: {e}"))?;
        let mut data = Vec::new();
        let allowed = limit.min(self.budget);
        entry.take(allowed + 1).read_to_end(&mut data).map_err(|e| format!("\"{found}\" is damaged: {e}"))?;
        if data.len() as u64 > allowed { return Err(format!("\"{found}\" is far too large when unpacked")) }
        self.budget -= data.len() as u64;
        Ok(data)
    }

    fn text(&mut self, name: &str) -> Result<String, String> { Ok(decode_bytes(&self.read(name, MAX_TEXT_FILE)?)) }
}

/// "OEBPS/text" + "../img/a.png#x" gives "OEBPS/img/a.png". Never leaves the book.
fn join(folder: &str, target: &str) -> String {
    let target = target.split(['#', '?']).next().unwrap_or("");
    let mut parts: Vec<&str> = if target.starts_with('/') { vec![] } else { folder.split('/').filter(|p| !p.is_empty()).collect() };
    for p in target.split('/') {
        match p { "" | "." => {} ".." => { parts.pop(); } p => parts.push(p) }
    }
    parts.join("/")
}

fn folder_of(path: &str) -> &str { path.rsplit_once('/').map_or("", |x| x.0) }

fn attributes(tag: &BytesStart) -> HashMap<String, String> {
    tag.attributes().with_checks(false).flatten().map(|a| {
        let key = String::from_utf8_lossy(a.key.local_name().as_ref()).to_lowercase();
        (key, decode_entities(&String::from_utf8_lossy(&a.value)))
    }).collect()
}

/// Walks through XML: name of the tag, its attributes, and the text directly inside it.
fn walk_xml(xml: &str, mut visit: impl FnMut(&str, &HashMap<String, String>, &str, bool)) {
    let mut reader = quick_xml::Reader::from_str(xml);
    reader.config_mut().check_end_names = false;
    reader.config_mut().allow_unmatched_ends = true;
    let mut stack: Vec<(String, HashMap<String, String>, String)> = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => {
                let name = String::from_utf8_lossy(tag.local_name().as_ref()).to_lowercase();
                let attrs = attributes(&tag);
                visit(&name, &attrs, "", false);
                if stack.len() > 200 { return }
                stack.push((name, attrs, String::new()));
            }
            Ok(Event::Empty(tag)) => {
                let name = String::from_utf8_lossy(tag.local_name().as_ref()).to_lowercase();
                let attrs = attributes(&tag);
                visit(&name, &attrs, "", false);
                visit(&name, &attrs, "", true);
            }
            Ok(Event::Text(t)) => if let Some(top) = stack.last_mut() { top.2 += &decode_entities(&String::from_utf8_lossy(&t)) },
            Ok(Event::GeneralRef(r)) => if let Some(top) = stack.last_mut() { top.2 += &decode_entities(&format!("&{};", String::from_utf8_lossy(&r))) },
            Ok(Event::CData(t)) => if let Some(top) = stack.last_mut() { top.2 += &String::from_utf8_lossy(&t) },
            Ok(Event::End(_)) => if let Some((name, attrs, text)) = stack.pop() {
                visit(&name, &attrs, text.trim(), true);
                // "<a><span>Chapter</span> 1</a>": the outer tag needs the inner text too.
                if let Some(parent) = stack.last_mut() { if ["a", "text", "navlabel", "span", "li"].contains(&parent.0.as_str()) { parent.2 += &text } }
            },
            Ok(Event::Eof) => return,
            Err(_) => return,
            _ => {}
        }
    }
}

#[derive(Default)]
struct Item { href: String, kind: String, properties: String }

struct Entry { title: String, file: String, anchor: String, depth: usize, parent: bool }

pub fn read(path: &Path, keep_text: bool) -> BookInfo {
    match File::open(path) {
        Ok(file) => read_from(Box::new(BufReader::new(file)), keep_text),
        Err(e) => BookInfo::broken("epub", Health::Damaged, format!("The file cannot be opened: {e}")),
    }
}

pub fn read_from(source: Box<dyn Source>, keep_text: bool) -> BookInfo {
    read_inner(source, keep_text).unwrap_or_else(|(health, reason)| BookInfo::broken("epub", health, reason))
}

fn read_inner(source: Box<dyn Source>, keep_text: bool) -> Result<BookInfo, (Health, String)> {
    let damaged = |reason: String| (Health::Damaged, reason);
    let zip = ZipArchive::new(source).map_err(|_| damaged("The file is cut off or is not a real EPUB".into()))?;
    if zip.len() > MAX_ENTRIES { return Err(damaged("The file contains too many parts".into())) }
    let mut book = Book { zip, budget: MAX_TEXT_TOTAL };
    let mut info = BookInfo { format: "epub".into(), text_reliable: true, ..Default::default() };

    if let Ok(xml) = book.text("META-INF/encryption.xml") {
        // Hiding fonts is normal and harmless. Anything else is copy protection.
        let mut locked = false;
        walk_xml(&xml, |name, attrs, _, end| if name == "encryptionmethod" && !end {
            let a = attrs.get("algorithm").map_or("", String::as_str);
            locked |= !(a.contains("idpf.org/2008/embedding") || a.contains("ns.adobe.com/pdf/enc"));
        });
        if locked { return Err((Health::Protected, "The book has copy protection (DRM)".into())) }
    }

    let container = book.text("META-INF/container.xml").map_err(damaged)?;
    let mut opf_path = String::new();
    walk_xml(&container, |name, attrs, _, _| if name == "rootfile" && opf_path.is_empty() { opf_path = attrs.get("full-path").cloned().unwrap_or_default() });
    let opf = book.text(&opf_path).map_err(damaged)?;
    let base = folder_of(&opf_path).to_string();

    let mut items: HashMap<String, Item> = HashMap::new();
    let (mut spine, mut ncx_id, mut cover_id, mut guide_cover) = (Vec::new(), String::new(), String::new(), String::new());
    let mut identifiers: Vec<String> = Vec::new();
    walk_xml(&opf, |name, a, text, end| {
        let get = |k: &str| a.get(k).cloned().unwrap_or_default();
        if !end {
            match name {
                "item" => { items.insert(get("id"), Item { href: join(&base, &get("href")), kind: get("media-type"), properties: get("properties") }); }
                "itemref" => spine.push(get("idref")),
                "spine" => ncx_id = get("toc"),
                "reference" if get("type").to_lowercase() == "cover" => guide_cover = join(&base, &get("href")),
                "meta" => match get("name").as_str() {
                    "cover" => cover_id = get("content"),
                    "calibre:series" => info.series = get("content"),
                    "calibre:series_index" => info.series_index = get("content").parse().ok(),
                    n if n.starts_with("calibre:user_metadata:") => if let Ok(column) = serde_json::from_str(&get("content")) { calibre_column(&column, &mut info.columns) },
                    _ => {}
                },
                _ => {}
            }
        } else if !text.is_empty() {
            match name {
                "title" if info.title.is_empty() => info.title = text.into(),
                "creator" => info.authors.extend(split_authors(text)),
                "language" if info.language.is_empty() => info.language = text.to_lowercase(),
                "publisher" if info.publisher.is_empty() => info.publisher = text.into(),
                "description" if info.description.is_empty() => info.description = read_page(text).text.trim().chars().take(6000).collect(),
                "date" if info.published.is_empty() => info.published = text.chars().take(10).collect(),
                "subject" if info.subjects.len() < 30 => info.subjects.push(text.into()),
                "identifier" => identifiers.push(text.into()),
                "meta" => match a.get("property").map(String::as_str) {
                    Some("belongs-to-collection") if info.series.is_empty() => info.series = text.into(),
                    Some("calibre:user_metadata") => if let Ok(serde_json::Value::Object(all)) = serde_json::from_str(text) { for column in all.values() { calibre_column(column, &mut info.columns) } },
                    Some("group-position") if info.series_index.is_none() => info.series_index = text.parse().ok(),
                    _ => {}
                },
                _ => {}
            }
        }
    });
    info.identifier = identifiers.iter().find(|i| i.to_lowercase().contains("isbn") || crate::epub::isbn(i).is_some())
        .or(identifiers.first()).map(|i| isbn(i).unwrap_or_else(|| i.clone())).unwrap_or_default();
    if spine.is_empty() { return Err(damaged("The book has no pages listed inside".into())) }

    // ---- contents
    let mut entries: Vec<Entry> = Vec::new();
    let nav = items.values().find(|i| i.properties.split(' ').any(|p| p == "nav")).map(|i| i.href.clone());
    if let Some(nav_path) = &nav {
        if let Ok(xml) = book.text(nav_path) { entries = read_nav(&xml, folder_of(nav_path)) }
    }
    if entries.is_empty() {
        let ncx = items.get(&ncx_id).or_else(|| items.values().find(|i| i.kind.contains("dtbncx"))).map(|i| i.href.clone());
        if let Some(path) = ncx {
            if let Ok(xml) = book.text(&path) { entries = read_ncx(&xml, folder_of(&path)) }
        }
    }
    info.has_toc = !entries.is_empty();

    // ---- text
    let mut pages: Vec<(String, Page)> = Vec::new();
    let mut problems = 0;
    for id in &spine {
        let Some(item) = items.get(id) else { continue };
        if Some(&item.href) == nav.as_ref() || pages.iter().any(|p| p.0 == item.href) && pages.len() < 2000 { continue }
        match book.text(&item.href) {
            Ok(html) => pages.push((item.href.clone(), read_page(&html))),
            Err(reason) => {
                if book.budget == 0 || reason.contains("far too large") { return Err(damaged(reason)) }
                problems += 1;
            }
        }
    }
    if pages.is_empty() { return Err(damaged("None of the book's pages can be read".into())) }
    if problems > 0 {
        info.health = Health::Damaged;
        info.reason = format!("{problems} of {} parts are missing or damaged", problems + pages.len());
    }
    info.has_audio = pages.iter().any(|p| p.1.has_audio) || items.values().any(|i| i.kind.starts_with("audio/"));
    info.has_video = pages.iter().any(|p| p.1.has_video) || items.values().any(|i| i.kind.starts_with("video/"));

    // ---- chapters
    let index: HashMap<&str, usize> = pages.iter().enumerate().map(|(i, p)| (p.0.as_str(), i)).collect();
    let mut starts: Vec<(usize, usize, String, ChapterKind, Option<u32>, String)> = Vec::new();
    for e in &entries {
        let Some(&page) = index.get(e.file.as_str()) else { continue };
        let at = if e.anchor.is_empty() { 0 } else { pages[page].1.anchors.iter().find(|a| a.0 == e.anchor).map_or(0, |a| a.1) };
        let (number, mut kind) = read_chapter(&e.title);
        // "Volume 2" with chapters below it is a heading, not a chapter.
        if e.parent && number.is_none() && kind == ChapterKind::Chapter { kind = ChapterKind::Part }
        let place = if e.anchor.is_empty() { e.file.clone() } else { format!("{}#{}", e.file, e.anchor) };
        starts.push((page, at, e.title.clone(), kind, number, place));
    }
    let from_headings = headings_as_chapters(&pages);
    let numbered = |list: &[(usize, usize, String, ChapterKind, Option<u32>, String)]| list.iter().filter(|s| s.4.is_some()).count();
    // Some books list only a few entries although hundreds of numbered chapters exist.
    if starts.is_empty() || (numbered(&from_headings) >= 5 && numbered(&from_headings) > 2 * starts.len()) {
        starts = from_headings;
        info.detected = !starts.is_empty();
    }
    starts.sort_by_key(|s| (s.0, s.1));
    starts.dedup_by(|b, a| (a.0, a.1) == (b.0, b.1) && (b.4 == a.4 || a.3 != ChapterKind::Part) && { true });

    let mut marks = TextMarks::default();
    let slice = |from: (usize, usize), to: (usize, usize)| -> String {
        let mut out = String::new();
        for (p, (_, page)) in pages.iter().enumerate().take(to.0 + 1).skip(from.0) {
            let a = if p == from.0 { from.1.min(page.text.len()) } else { 0 };
            let b = if p == to.0 { to.1.min(page.text.len()) } else { page.text.len() };
            if a < b { out.push_str(page.text.get(a..b).unwrap_or("")); out.push('\n') }
        }
        out
    };
    let end = (pages.len() - 1, usize::MAX);
    let first = starts.first().map_or(end, |s| (s.0, s.1));
    let intro = slice((0, 0), first);
    if !starts.is_empty() { marks.add(&intro); }
    info.words = count_words(&intro);
    info.characters = intro.chars().count() as u64;
    if keep_text { info.parts.push(TextPart { place: pages[0].0.clone(), text: intro.clone(), ..Default::default() }) }
    if !starts.is_empty() {
        for i in 0..starts.len() {
            let to = starts.get(i + 1).map_or(end, |s| (s.0, s.1));
            let text = slice((starts[i].0, starts[i].1), to);
            // The heading itself is not part of the chapter's text.
            let body = text.trim_start().strip_prefix(starts[i].2.trim()).unwrap_or(&text);
            let words = count_words(body);
            info.words += words;
            info.characters += text.chars().count() as u64;
            let s = &starts[i];
            if keep_text { info.parts.push(TextPart { title: s.2.chars().take(200).collect(), place: s.5.clone(), text: text.clone() }) }
            info.chapters.push(Chapter { number: s.4, title: s.2.chars().take(200).collect(), kind: s.3, words, place: s.5.clone(), mark: marks.add(body) });
        }
    } else {
        marks.add(&intro);
    }
    info.marks = marks.finish();
    if info.title.is_empty() { info.title = pages.iter().map(|p| p.1.title.clone()).find(|t| !t.is_empty()).filter(|t| read_chapter(t).0.is_none()).unwrap_or_default() }

    // ---- images: sizes from the first bytes only, nothing is decoded
    let mut pictures: Vec<&Item> = items.values().filter(|i| i.kind.starts_with("image/")).collect();
    pictures.sort_by(|a, b| a.href.cmp(&b.href));
    info.images = pictures.len() as u32;
    for item in pictures.iter().take(1500) {
        let Ok(entry) = book.zip.by_name(&item.href) else { continue };
        let mut head = Vec::new();
        if entry.take(48 * 1024).read_to_end(&mut head).is_err() { continue }
        if let Ok(size) = imagesize::blob_size(&head) {
            let (w, h) = (size.width as u32, size.height as u32);
            if info.largest_image.is_none_or(|(a, b)| w as u64 * h as u64 > a as u64 * b as u64) { info.largest_image = Some((w, h)) }
        }
    }

    // ---- cover
    let by_id = items.get(&cover_id).filter(|i| i.kind.starts_with("image/"));
    let cover = items.values().find(|i| i.properties.contains("cover-image")).or(by_id).map(|i| i.href.clone())
        .or_else(|| items.iter().find(|(id, i)| i.kind.starts_with("image/") && (id.to_lowercase().contains("cover") || i.href.to_lowercase().contains("cover"))).map(|x| x.1.href.clone()))
        .or_else(|| {
            let page = pages.iter().find(|p| p.0 == guide_cover).or(pages.first())?;
            (page.1.text.trim().len() < 200).then(|| page.1.images.first().map(|src| join(folder_of(&page.0), src))).flatten()
        });
    if let Some((jpeg, mark)) = cover.and_then(|c| { book.budget = book.budget.max(MAX_COVER); book.read(&c, MAX_COVER).ok() }).and_then(|b| read_cover(&b)) {
        info.has_cover = true;
        info.cover = Some(jpeg);
        info.cover_mark = mark;
    }
    Ok(info)
}

/// "978-0-306-40615-7" and similar. The check digit must be right.
pub fn isbn(text: &str) -> Option<String> {
    let digits: String = text.chars().filter(|c| c.is_ascii_digit() || matches!(c, 'x' | 'X')).collect::<String>().to_uppercase();
    let value = |c: char| if c == 'X' { 10 } else { c as u32 - '0' as u32 };
    let ok = match digits.len() {
        13 => (digits.starts_with("978") || digits.starts_with("979")) && !digits.contains('X')
            && digits.chars().enumerate().map(|(i, c)| value(c) * if i % 2 == 0 { 1 } else { 3 }).sum::<u32>() % 10 == 0,
        10 => !digits[..9].contains('X') && digits.chars().enumerate().map(|(i, c)| value(c) * (10 - i as u32)).sum::<u32>() % 11 == 0 && text.to_lowercase().contains("isbn"),
        _ => false,
    };
    ok.then_some(digits)
}

fn read_nav(xml: &str, folder: &str) -> Vec<Entry> {
    let (mut out, mut inside, mut depth) = (Vec::<Entry>::new(), false, 0usize);
    let mut link: Option<String> = None;
    walk_xml(xml, |name, a, text, end| match (name, end) {
        ("nav", false) => { let t = a.get("type").map_or("toc", String::as_str); inside = t.split(' ').any(|x| x == "toc") }
        ("nav", true) => inside = false,
        ("ol", false) if inside => { depth += 1; if depth > 1 { if let Some(last) = out.last_mut() { last.parent = true } } }
        ("ol", true) if inside => depth = depth.saturating_sub(1),
        ("a", false) if inside => link = a.get("href").cloned(),
        ("a", true) if inside => if let Some(href) = link.take() { push_entry(&mut out, folder, &href, text, depth) },
        _ => {}
    });
    out
}

fn read_ncx(xml: &str, folder: &str) -> Vec<Entry> {
    let (mut out, mut depth, mut label) = (Vec::<Entry>::new(), 0usize, String::new());
    walk_xml(xml, |name, a, text, end| match (name, end) {
        ("navpoint", false) => { depth += 1; label.clear(); if depth > 1 { if let Some(last) = out.last_mut() { if last.depth < depth { last.parent = true } } } }
        ("navpoint", true) => depth = depth.saturating_sub(1),
        ("text", true) if depth > 0 => label = text.to_string(),
        ("content", false) if depth > 0 => if let Some(src) = a.get("src") { push_entry(&mut out, folder, src, &label, depth) },
        _ => {}
    });
    out
}

fn push_entry(out: &mut Vec<Entry>, folder: &str, href: &str, title: &str, depth: usize) {
    if out.len() >= 30_000 { return }
    let decoded = percent_encoding::percent_decode_str(href).decode_utf8_lossy().into_owned();
    let anchor = decoded.split_once('#').map_or("", |x| x.1).to_string();
    out.push(Entry { title: title.split_whitespace().collect::<Vec<_>>().join(" "), file: join(folder, &decoded), anchor, depth, parent: false });
}

#[allow(clippy::type_complexity)]
fn headings_as_chapters(pages: &[(String, Page)]) -> Vec<(usize, usize, String, ChapterKind, Option<u32>, String)> {
    let mut out = Vec::new();
    for (i, (file, page)) in pages.iter().enumerate() {
        let before = out.len();
        for (_, at, title) in page.headings.iter().take(5000) {
            let (number, kind) = read_chapter(title);
            // Several headings on one page count only when they are numbered chapters.
            if out.len() == before || number.is_some() { out.push((i, *at, title.clone(), kind, number, file.clone())) }
        }
        if out.len() == before {
            let line = page.text.trim_start().lines().next().unwrap_or("");
            if let Some(n) = crate::names::heading_number(line) {
                out.push((i, 0, line.to_string(), ChapterKind::Chapter, Some(n), file.clone()));
            } else if !page.title.is_empty() && read_chapter(&page.title).0.is_some() {
                let (number, kind) = read_chapter(&page.title);
                out.push((i, 0, page.title.clone(), kind, number, file.clone()));
            }
        }
    }
    out
}
/// {"name": "Genre", "#value#": "Opera", ...} as "Genre: Opera".
fn calibre_column(column: &serde_json::Value, out: &mut Vec<String>) {
    use serde_json::Value;
    let name = column["name"].as_str().unwrap_or_default().replace(':', " ");
    let one = |v: &Value| match v { Value::String(s) => Some(s.trim().to_string()), Value::Number(n) => Some(n.to_string()), Value::Bool(b) => Some(if *b { "yes" } else { "no" }.to_string()), _ => None };
    let values: Vec<String> = match &column["#value#"] { Value::Array(list) => list.iter().filter_map(one).collect(), v => one(v).into_iter().collect() };
    for value in values.into_iter().filter(|v| !v.is_empty()) {
        if out.len() < 30 && !name.trim().is_empty() { out.push(format!("{}: {value}", name.trim()).chars().take(200).collect()) }
    }
}

