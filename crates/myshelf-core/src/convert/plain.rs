//! Text, Markdown and web pages.

use super::draft::{escape, Draft};
use std::path::Path;

pub fn text(all: &str) -> Draft {
    let mut out = Draft::default();
    let lines: Vec<&str> = all.lines().map(str::trim_end).collect();
    let full: Vec<usize> = lines.iter().map(|l| l.trim().chars().count()).filter(|n| *n > 0).collect();
    let empty = lines.len() - full.len();
    // Some files break each line after about 70 letters and put an empty line between paragraphs.
    let wrapped = empty * 12 > full.len() && !full.is_empty() && {
        let mut sorted = full.clone();
        sorted.sort_unstable();
        let (middle, most) = (sorted[sorted.len() / 2], sorted[sorted.len() * 98 / 100]);
        (45..=100).contains(&middle) && most <= 110
    };
    let mut waiting: Vec<&str> = Vec::new();
    fn flush(waiting: &mut Vec<&str>, out: &mut Draft) {
        if waiting.is_empty() { return }
        let text = waiting.join(" ");
        out.paragraph(&text, &escape(&text));
        waiting.clear();
    }
    for line in lines {
        let line = line.trim();
        if line.is_empty() { flush(&mut waiting, &mut out); continue }
        if !wrapped || super::draft::is_chapter(line) { flush(&mut waiting, &mut out); out.paragraph(line, &escape(line)); continue }
        waiting.push(line);
    }
    flush(&mut waiting, &mut out);
    out
}

pub fn markdown(all: &str, path: &Path) -> Draft {
    use pulldown_cmark::{html::push_html, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
    let mut out = Draft::default();
    let mut waiting: Vec<Event> = Vec::new();
    let mut heading: Option<(u8, String, usize)> = None;
    let mut names: Vec<String> = Vec::new();
    // Text between two "---" lines at the start is about the file.
    let all = match all.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n")) {
        Some((about, rest)) => {
            for line in about.lines() { match line.split_once(':') { Some(("title", v)) => out.title = v.trim().trim_matches('"').into(), Some(("author", v)) => out.authors = vec![v.trim().trim_matches('"').into()], _ => {} } }
            rest
        }
        None => all,
    };
    for event in Parser::new_ext(all, Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_STRIKETHROUGH) {
        match event {
            Event::Start(Tag::Heading { level, .. }) if level <= HeadingLevel::H2 => heading = Some((level as u8, String::new(), waiting.len())),
            Event::End(TagEnd::Heading(level)) if level <= HeadingLevel::H2 => {
                let Some((level, text, from)) = heading.take() else { continue };
                let (mut before, mut html) = (String::new(), String::new());
                let name = waiting.split_off(from);
                push_html(&mut before, waiting.drain(..));
                push_html(&mut html, name.into_iter());
                out.add(&before);
                if level == 1 { names.push(text.clone()) }
                out.heading(level, &text, &html);
            }
            // HTML inside Markdown may be broken, so it is shown as text.
            Event::Html(t) | Event::InlineHtml(t) => waiting.push(Event::Text(t)),
            Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
                let address = beside(path, &dest_url).and_then(|d| out.picture(d));
                waiting.push(Event::Start(Tag::Image { link_type, dest_url: address.map_or(CowStr::Borrowed(""), |a| a.into()), title, id }));
            }
            other => {
                if let (Some((_, text, _)), Event::Text(t) | Event::Code(t)) = (&mut heading, &other) { text.push_str(t) }
                waiting.push(other);
            }
        }
    }
    let mut rest = String::new();
    push_html(&mut rest, waiting.into_iter());
    out.add(&rest);
    // Only a single large heading names the book. Several are chapters, and so is "Chapter 1".
    if let ([name], true) = (names.as_slice(), out.title.is_empty()) {
        if crate::names::heading_number(name).is_none() { out.title = name.clone() }
    }
    out
}

/// A picture beside the file. Never from another folder or from the web.
fn beside(path: &Path, address: &str) -> Option<Vec<u8>> {
    let name = percent_encoding::percent_decode_str(address.split(['?', '#']).next()?).decode_utf8().ok()?.replace('\\', "/");
    if name.is_empty() || name.contains(':') || name.starts_with('/') || name.split('/').any(|p| p == "..") { return None }
    let folder = std::fs::canonicalize(path.parent()?).ok()?;
    let file = std::fs::canonicalize(folder.join(&name)).ok()?;
    // A link in the folder could point to anywhere.
    if !file.starts_with(&folder) || std::fs::metadata(&file).ok()?.len() > 60 << 20 { return None }
    std::fs::read(file).ok()
}

/// One saved web page. It stays as it is; the reader never runs its scripts.
pub fn page(data: &[u8], path: &Path) -> Draft {
    let html = as_utf8(data);
    let read = crate::html::read_page(&html);
    let mut out = Draft::default();
    out.title = read.title.trim().to_string();
    let mut html = html;
    for address in read.images {
        if let Some(name) = beside(path, &address).and_then(|d| out.picture(d)) {
            for quote in ['"', '\''] { html = html.replace(&format!("{quote}{address}{quote}"), &format!("{quote}{name}{quote}")) }
        }
    }
    let title = if out.title.is_empty() { read.headings.first().map(|h| h.2.clone()).unwrap_or_default() } else { out.title.clone() };
    out.contents = mark_headings(&mut html, "text/1.html");
    out.whole_page("text/1.html".into(), "text/html", html.into_bytes(), title);
    out
}

/// Gives each heading an address and returns them as contents. Fewer than two are no chapters.
fn mark_headings(html: &mut String, page: &str) -> Vec<(String, String)> {
    use std::sync::LazyLock;
    // Comments, scripts and styles come first, so a heading inside them is not found.
    static PARTS: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?is)<!--.*?-->|<script\b.*?</script\s*>|<style\b.*?</style\s*>|<h([12])\b([^>]*)>(.*?)</h[12]\s*>").expect("fixed pattern"));
    static ID: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r#"(?i)\sid\s*=\s*(?:"([^"\s]+)"|'([^'\s]+)')"#).expect("fixed pattern"));
    // (level, start of the text after "<h1", address, title)
    let found: Vec<(char, usize, Option<String>, String)> = PARTS.captures_iter(html).filter_map(|c| {
        let title = crate::html::read_page(&c.get(3)?.as_str()).text.split_whitespace().collect::<Vec<_>>().join(" ");
        let id = ID.captures(&c[2]).and_then(|i| i.get(1).or(i.get(2)).map(|m| m.as_str().to_string()));
        (!title.is_empty()).then(|| (c[1].chars().next().unwrap_or('1'), c.get(2).map_or(0, |m| m.start()), id, title))
    }).collect();
    let count = |level| found.iter().filter(|h| h.0 == level).count();
    let name_only = count('1') == 1 && count('2') > 1;
    let chapters: Vec<_> = found.into_iter().filter(|h| !(name_only && h.0 == '1')).collect();
    if chapters.len() < 2 { return Vec::new() }
    let mut contents = Vec::new();
    // From the end, so that the positions before stay right.
    for (number, (_, at, id, title)) in chapters.into_iter().enumerate().rev() {
        let id = id.unwrap_or_else(|| { let new = format!("myshelf-{}", number + 1); html.insert_str(at, &format!(" id=\"{new}\"")); new });
        contents.push((format!("{page}#{id}"), title));
    }
    contents.reverse();
    contents
}

/// The page in UTF-8, whatever it was before, and without a line that says something else.
pub fn as_utf8(data: &[u8]) -> String {
    use std::sync::LazyLock;
    static NAMED: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r#"(?i)(charset\s*=\s*["']?|encoding\s*=\s*["'])([\w-]+)"#).expect("fixed pattern"));
    let head = String::from_utf8_lossy(&data[..data.len().min(2048)]).into_owned();
    let named = NAMED.captures(&head).and_then(|c| encoding_rs::Encoding::for_label(c[2].as_bytes()));
    let text = match named { Some(e) if std::str::from_utf8(data).is_err() => e.decode(data).0.into_owned(), _ => crate::html::decode_any(data) };
    let end = text.char_indices().map(|(i, _)| i).take_while(|i| *i < 2048).last().unwrap_or(0);
    format!("{}{}", NAMED.replace_all(&text[..end], "${1}utf-8"), &text[end..])
}
