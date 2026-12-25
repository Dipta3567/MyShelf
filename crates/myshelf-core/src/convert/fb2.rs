//! FictionBook, also inside a ZIP.

use super::draft::{escape, Draft};
use super::xml::{tree, Child, Node};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

pub fn load(path: &Path) -> Result<Vec<u8>, String> {
    let data = super::load(path)?;
    if !data.starts_with(b"PK") { return Ok(data) }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data)).map_err(|_| "The file is damaged")?;
    let number = (0..zip.len()).find(|i| zip.by_index_raw(*i).is_ok_and(|f| f.name().is_ok_and(|n| n.to_lowercase().ends_with(".fb2")))).ok_or("There is no book in this file")?;
    let mut out = Vec::new();
    zip.by_index(number).map_err(|_| "The file is damaged")?.take(super::UNPACKED).read_to_end(&mut out).map_err(|_| "The file is damaged")?;
    Ok(out)
}

pub fn read(data: &[u8]) -> Result<Draft, String> {
    let file = tree(&super::plain::as_utf8(data))?;
    let book = file.child("FictionBook").ok_or("The file is damaged")?;
    let mut out = Draft::default();
    let mut binaries = HashMap::new();
    for b in book.nodes().filter(|n| n.name == "binary") { if let Some(data) = base64(&b.text()) { binaries.insert(b.get("id").to_string(), data); } }
    let mut pictures = HashMap::new();
    if let Some(info) = book.at(&["description", "title-info"]) {
        let get = |n: &str| info.child(n).map(|n| n.text().trim().to_string()).unwrap_or_default();
        out.title = get("book-title");
        out.language = get("lang");
        out.description = get("annotation");
        out.authors = info.nodes().filter(|n| n.name == "author").map(|a| ["first-name", "middle-name", "last-name"].iter().filter_map(|k| a.child(k)).map(|n| n.text().trim().to_string()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ")).filter(|a| !a.is_empty()).collect();
        if let Some(s) = info.child("sequence") { out.series = s.get("name").into(); out.series_index = s.get("number").parse().ok() }
        if let Some(address) = info.at(&["coverpage", "image"]).and_then(|i| picture(i, &binaries, &mut pictures, &mut out)) {
            out.cover = address.trim_start_matches("../").into();
            out.add(&format!("<p><img src=\"{address}\" alt=\"\"/></p>"));
            out.finish_page();
        }
    }
    for body in book.nodes().filter(|n| n.name == "body") {
        out.finish_page();
        section(body, 0, &binaries, &mut pictures, &mut out);
    }
    Ok(out)
}

type Binaries = HashMap<String, Vec<u8>>;
type Pictures = HashMap<String, Option<String>>;

fn picture(n: &Node, binaries: &Binaries, known: &mut Pictures, out: &mut Draft) -> Option<String> {
    let id = n.get("href").trim_start_matches('#').to_string();
    known.entry(id.clone()).or_insert_with(|| binaries.get(&id).and_then(|d| out.picture(d.clone()))).clone()
}

fn section(n: &Node, depth: u8, binaries: &Binaries, known: &mut Pictures, out: &mut Draft) {
    for c in n.nodes() {
        match c.name.as_str() {
            "section" => section(c, (depth + 1).min(6), binaries, known, out),
            "title" => {
                let lines: Vec<String> = c.nodes().filter(|p| p.name == "p").map(|p| p.text().trim().to_string()).filter(|t| !t.is_empty()).collect();
                // Every section with a title is a page of its own, however deep it is.
                out.heading(depth.clamp(1, 2), &lines.join(" "), &lines.iter().map(|l| escape(l)).collect::<Vec<_>>().join("<br/>"));
            }
            _ => { let mut html = String::new(); block(c, binaries, known, out, &mut html); out.add(&html) }
        }
    }
}

fn block(n: &Node, binaries: &Binaries, known: &mut Pictures, out: &mut Draft, html: &mut String) {
    let wrap = match n.name.as_str() {
        "p" | "v" | "text-author" | "date" => "p", "subtitle" => "h3", "emphasis" => "em", "strong" => "strong", "strikethrough" => "s", "sub" => "sub", "sup" => "sup", "code" => "code",
        "epigraph" | "cite" | "poem" => "blockquote", "table" => "table", "tr" => "tr", "td" | "th" => "td", "a" => "span",
        "empty-line" => { html.push_str("<p>\u{a0}</p>"); return }
        "image" => { if let Some(a) = picture(n, binaries, known, out) { html.push_str(&format!("<img src=\"{a}\" alt=\"\"/>")) } return }
        _ => "div",
    };
    html.push_str(&format!("<{wrap}>"));
    for c in &n.children { match c { Child::Text(t) => html.push_str(&escape(t)), Child::Node(n) => block(n, binaries, known, out, html) } }
    html.push_str(&format!("</{wrap}>"));
}

pub fn base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut count) = (0u32, 0);
    for b in text.bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63, b'=' => break, b if b.is_ascii_whitespace() => continue, _ => return None };
        bits = bits << 6 | v as u32;
        count += 6;
        if count >= 8 { count -= 8; out.push((bits >> count) as u8); bits &= (1 << count) - 1 }
    }
    Some(out)
}
