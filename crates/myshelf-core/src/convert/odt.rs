//! OpenDocument text, from LibreOffice and others.

use super::draft::{escape, Draft};
use super::xml::{Child, Node, Parts};
use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;

struct Reader { parts: Parts, looks: HashMap<String, Vec<&'static str>>, notes: Vec<String> }

pub fn read(path: &Path) -> Result<Draft, String> {
    let mut parts = Parts::open(path)?;
    let mut out = Draft::default();
    if let Some(about) = parts.tree("meta.xml") {
        let get = |n: &str| about.find(n).map(|n| n.text().trim().to_string()).unwrap_or_default();
        out.title = get("title");
        let author = get("initial-creator");
        out.authors = crate::names::split_authors(if author.is_empty() { get("creator") } else { author }.as_str());
        out.language = get("language");
        out.description = get("description");
    }
    if parts.read("META-INF/manifest.xml").is_some_and(|m| String::from_utf8_lossy(&m).contains("encryption-data")) { return Err("This document has a password".into()) }
    let content = parts.tree("content.xml").ok_or("The file is damaged")?;
    let mut looks = HashMap::new();
    let mut styles = Vec::new();
    content.all("style", &mut styles);
    for s in styles {
        let Some(p) = s.child("text-properties") else { continue };
        let mut tags = Vec::new();
        if p.get("font-weight") == "bold" { tags.push("b") }
        if p.get("font-style") == "italic" { tags.push("i") }
        if !matches!(p.get("text-underline-style"), "" | "none") { tags.push("u") }
        if p.get("text-position").starts_with("super") { tags.push("sup") }
        if p.get("text-position").starts_with("sub") { tags.push("sub") }
        looks.insert(s.get("name").to_string(), tags);
    }
    let text = content.at(&["document-content", "body", "text"]).ok_or("The file is damaged")?;
    let mut r = Reader { parts, looks, notes: Vec::new() };
    r.blocks(text, &mut out);
    let notes = std::mem::take(&mut r.notes);
    if !notes.is_empty() {
        out.finish_page();
        for (i, n) in notes.iter().enumerate() { out.add(&format!("<p>{}. {}</p>", i + 1, escape(n))) }
        out.finish_page();
    }
    Ok(out)
}

impl Reader {
    fn blocks(&mut self, body: &Node, out: &mut Draft) {
        for n in body.nodes() {
            match n.name.as_str() {
                "p" | "h" => {
                    let (mut text, mut html) = (String::new(), String::new());
                    self.inside(n, &mut text, &mut html, out);
                    let tags = self.looks.get(n.get("style-name")).cloned().unwrap_or_default();
                    if !html.is_empty() { for t in tags { html = format!("<{t}>{html}</{t}>") } }
                    if n.name == "h" { out.heading(n.get("outline-level").parse().unwrap_or(1), &text, &html) } else { out.paragraph(&text, &html) }
                }
                "table" => { let mut html = String::new(); self.table(n, &mut html, out); out.add(&html) }
                // Changes that were deleted, and settings of the document.
                "tracked-changes" | "sequence-decls" | "variable-decls" | "forms" => {}
                _ => self.blocks(n, out),
            }
        }
    }

    fn table(&mut self, table: &Node, html: &mut String, out: &mut Draft) {
        html.push_str("<table>");
        let mut rows = Vec::new();
        table.rows(&mut rows);
        for row in rows {
            html.push_str("<tr>");
            for cell in row.nodes().filter(|n| n.name == "table-cell") { html.push_str("<td>"); self.inside(cell, &mut String::new(), html, out); html.push_str("</td>") }
            html.push_str("</tr>");
        }
        html.push_str("</table>");
    }

    fn inside(&mut self, n: &Node, text: &mut String, html: &mut String, out: &mut Draft) {
        for c in &n.children {
            let n = match c { Child::Text(t) => { text.push_str(t); html.push_str(&escape(t)); continue } Child::Node(n) => n };
            match n.name.as_str() {
                "s" => { let many = n.get("c").parse::<usize>().unwrap_or(1).min(200); text.push(' '); html.push_str(&"\u{a0}".repeat(many)) }
                "tab" => { text.push(' '); html.push_str("\u{2003}") }
                "line-break" => { text.push(' '); html.push_str("<br/>") }
                "note" => { self.notes.push(n.child("note-body").map(|b| b.text().trim().to_string()).unwrap_or_default()); let _ = write!(html, "<sup>[{}]</sup>", self.notes.len()); }
                "image" => if let Some(address) = self.parts.read(n.get("href").trim_start_matches("./")).and_then(|d| out.picture(d)) { let _ = write!(html, "<img src=\"{address}\" alt=\"\"/>"); },
                "annotation" | "annotation-end" | "desc" | "title" => {}
                "p" => { self.inside(n, text, html, out); html.push_str("<br/>") }
                _ => {
                    let tags = if n.name == "span" { self.looks.get(n.get("style-name")).cloned().unwrap_or_default() } else { Vec::new() };
                    for t in &tags { let _ = write!(html, "<{t}>"); }
                    self.inside(n, text, html, out);
                    for t in tags.iter().rev() { let _ = write!(html, "</{t}>"); }
                }
            }
        }
    }
}
