//! Word files since 2007.

use super::draft::{escape, Draft};
use super::xml::{Child, Node, Parts};
use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;

struct Reader { parts: Parts, targets: HashMap<String, String>, styles: HashMap<String, u8>, notes: Vec<String>, seen: HashMap<String, usize> }

pub fn read(path: &Path) -> Result<Draft, String> {
    let mut parts = Parts::open(path)?;
    let mut out = Draft::default();
    if let Some(about) = parts.tree("docProps/core.xml") {
        let get = |n: &str| about.find(n).map(|n| n.text().trim().to_string()).unwrap_or_default();
        out.title = get("title");
        out.authors = crate::names::split_authors(&get("creator"));
        out.language = get("language");
        out.description = get("description");
    }
    let mut targets = HashMap::new();
    if let Some(links) = parts.tree("word/_rels/document.xml.rels").as_ref().and_then(|t| t.child("Relationships")) {
        for l in links.nodes().filter(|l| l.get("TargetMode") != "External") { targets.insert(l.get("Id").to_string(), l.get("Target").to_string()); }
    }
    let mut styles = HashMap::new();
    if let Some(all) = parts.tree("word/styles.xml").as_ref().and_then(|t| t.child("styles")) {
        for s in all.nodes().filter(|n| n.name == "style") {
            let name = s.child("name").map(|n| n.get("val").to_lowercase()).unwrap_or_default();
            let level = name.strip_prefix("heading ").and_then(|n| n.trim().parse().ok()).or_else(|| s.at(&["pPr", "outlineLvl"]).and_then(|n| n.get("val").parse::<u8>().ok()).filter(|n| *n < 6).map(|n| n + 1)).or((name == "title").then_some(1));
            if let Some(level) = level { styles.insert(s.get("styleId").to_string(), level); }
        }
    }
    let document = parts.tree("word/document.xml").ok_or("The file is damaged")?;
    let footnotes = parts.tree("word/footnotes.xml");
    let mut r = Reader { parts, targets, styles, notes: Vec::new(), seen: HashMap::new() };
    let body = document.at(&["document", "body"]).ok_or("The file is damaged")?;
    r.blocks(body, &mut out);
    let notes = std::mem::take(&mut r.notes);
    if !notes.is_empty() {
        out.finish_page();
        for (i, id) in notes.iter().enumerate() {
            let text = footnotes.as_ref().and_then(|f| f.child("footnotes")).and_then(|f| f.nodes().find(|n| n.get("id") == id)).map(Node::text).unwrap_or_default();
            out.add(&format!("<p id=\"n{0}\">{0}. {1}</p>", i + 1, escape(text.trim())));
        }
        out.finish_page();
    }
    Ok(out)
}

impl Reader {
    fn blocks(&mut self, body: &Node, out: &mut Draft) {
        for n in body.nodes() {
            match n.name.as_str() {
                "p" => {
                    let (mut text, mut html) = (String::new(), String::new());
                    self.inside(n, &mut text, &mut html, out);
                    let style = n.at(&["pPr", "pStyle"]).map(|s| s.get("val")).unwrap_or("");
                    let own = n.at(&["pPr", "outlineLvl"]).and_then(|l| l.get("val").parse::<u8>().ok()).filter(|l| *l < 6).map(|l| l + 1);
                    match own.or_else(|| self.styles.get(style).copied()) { Some(level) if !text.trim().is_empty() => out.heading(level, &text, &html), _ => out.paragraph(&text, &html) }
                }
                "tbl" => { let mut html = String::new(); self.table(n, &mut html, out); out.add(&html) }
                "sdt" => if let Some(c) = n.child("sdtContent") { self.blocks(c, out) },
                _ => {}
            }
        }
    }

    fn table(&mut self, table: &Node, html: &mut String, out: &mut Draft) {
        html.push_str("<table>");
        for row in table.nodes().filter(|n| n.name == "tr") {
            html.push_str("<tr>");
            for cell in row.nodes().filter(|n| n.name == "tc") {
                html.push_str("<td>");
                for n in cell.nodes() {
                    if n.name == "p" { html.push_str("<p>"); self.inside(n, &mut String::new(), html, out); html.push_str("</p>") } else if n.name == "tbl" { self.table(n, html, out) }
                }
                html.push_str("</td>");
            }
            html.push_str("</tr>");
        }
        html.push_str("</table>");
    }

    fn inside(&mut self, n: &Node, text: &mut String, html: &mut String, out: &mut Draft) {
        for n in n.nodes() {
            match n.name.as_str() {
                "r" => {
                    let look = n.child("rPr");
                    let on = |k: &str| look.and_then(|l| l.child(k)).is_some_and(|v| !matches!(v.get("val"), "0" | "false" | "none"));
                    let raised = look.and_then(|l| l.child("vertAlign")).map_or("", |v| v.get("val"));
                    let tags: Vec<&str> = [("b", on("b")), ("i", on("i")), ("u", on("u")), ("s", on("strike")), ("sup", raised == "superscript"), ("sub", raised == "subscript")].iter().filter(|t| t.1).map(|t| t.0).collect();
                    let mut run = String::new();
                    self.run(n, text, &mut run, out);
                    if run.is_empty() { continue }
                    for t in &tags { let _ = write!(html, "<{t}>"); }
                    html.push_str(&run);
                    for t in tags.iter().rev() { let _ = write!(html, "</{t}>"); }
                }
                // Text that was deleted while "track changes" was on, and settings.
                "del" | "moveFrom" | "pPr" | "rPr" => {}
                _ => self.inside(n, text, html, out),
            }
        }
    }

    fn run(&mut self, run: &Node, text: &mut String, html: &mut String, out: &mut Draft) {
        for n in run.nodes() {
            match n.name.as_str() {
                "t" => for c in &n.children { if let Child::Text(t) = c { text.push_str(t); html.push_str(&escape(t)) } },
                "tab" => { text.push(' '); html.push_str("\u{2003}") }
                "br" | "cr" => if n.get("type") != "page" { text.push(' '); html.push_str("<br/>") },
                "noBreakHyphen" => { text.push('-'); html.push('\u{2011}') }
                "footnoteReference" => {
                    let id = n.get("id").to_string();
                    let next = self.notes.len() + 1;
                    let number = *self.seen.entry(id.clone()).or_insert(next);
                    if number == next { self.notes.push(id) }
                    let _ = write!(html, "<sup>[{number}]</sup>");
                }
                "drawing" | "pict" | "object" => self.pictures(n, html, out),
                "AlternateContent" => if let Some(c) = n.child("Choice") { self.run(c, text, html, out) },
                _ => {}
            }
        }
    }

    fn pictures(&mut self, n: &Node, html: &mut String, out: &mut Draft) {
        let mut found = Vec::new();
        n.all("blip", &mut found);
        n.all("imagedata", &mut found);
        for p in found {
            let id = if p.get("embed").is_empty() { p.get("id") } else { p.get("embed") };
            let Some(target) = self.targets.get(id) else { continue };
            let name = if let Some(whole) = target.strip_prefix('/') { whole.to_string() } else { format!("word/{target}") };
            if let Some(address) = self.parts.read(&name).and_then(|d| out.picture(d)) { let _ = write!(html, "<img src=\"{address}\" alt=\"\"/>"); }
        }
    }
}
