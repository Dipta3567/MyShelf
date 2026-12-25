//! Compiled HTML Help. The web pages inside stay as they are.

use super::draft::{picture_type, Draft};
use libchm::{ChmFile, EntrySel};
use regex::Regex;
use std::collections::HashSet;
use std::path::Path;

pub fn read(path: &Path) -> Result<Draft, String> {
    let mut file = ChmFile::open(path).map_err(|e| format!("The file is damaged: {e}"))?;
    let entries = file.entries(EntrySel::NORMAL | EntrySel::FILES).map_err(|e| format!("The file is damaged: {e}"))?;
    let mut out = Draft::default();
    let mut left: u64 = super::UNPACKED;
    let (mut contents, mut pages) = (String::new(), Vec::new());
    for entry in entries.iter().take(60_000) {
        let name = entry.path.trim_start_matches('/').to_string();
        let lower = name.to_lowercase();
        if name.is_empty() || name.split('/').any(|p| p == "..") { continue }
        let html = lower.ends_with(".htm") || lower.ends_with(".html");
        if !html && ![".hhc", ".css", ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".svg"].iter().any(|e| lower.ends_with(e)) { continue }
        left = left.checked_sub(entry.length).ok_or("The file is far too large when unpacked")?;
        // One damaged picture does not stop the book.
        let Ok(data) = file.read(entry) else { continue };
        if lower.ends_with(".hhc") { contents = super::plain::as_utf8(&data) }
        else if html { pages.push((name, data)) }
        else if lower.ends_with(".css") { out.files.push(super::draft::File { name, media: "text/css", data: super::plain::as_utf8(&data).into_bytes() }) }
        else if let Some((_, media)) = picture_type(&data) { out.files.push(super::draft::File { name, media, data }) }
    }
    if pages.is_empty() { return Err("No pages were found in this file".into()) }
    // The order of the contents list, then every page that is not in it.
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for (title, address) in list(&contents) {
        let file = address.split(['#', '?']).next().unwrap_or("").replace('\\', "/").trim_start_matches('/').to_lowercase();
        if seen.insert(file.clone()) { names.push((title, file)) }
    }
    let mut pages: Vec<Option<(String, Vec<u8>)>> = pages.into_iter().map(Some).collect();
    let place: std::collections::HashMap<String, usize> = pages.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?.0.to_lowercase(), i))).collect();
    let put = |out: &mut Draft, title: String, (name, data): (String, Vec<u8>)| {
        let html = super::plain::as_utf8(&data);
        let title = if title.is_empty() { crate::html::read_page(&html).title.trim().to_string() } else { title };
        out.whole_page(name, "text/html", html.into_bytes(), title);
    };
    for (title, file) in names { if let Some(page) = place.get(&file).and_then(|i| pages[*i].take()) { put(&mut out, title, page) } }
    for page in pages.into_iter().flatten() { put(&mut out, String::new(), page) }
    Ok(out)
}

/// (title, address) of each line in the contents.
fn list(html: &str) -> Vec<(String, String)> {
    let object = Regex::new(r"(?is)<object[^>]*>(.*?)</object>").expect("fixed pattern");
    let param = Regex::new(r#"(?is)<param\s+name\s*=\s*"?(name|local)"?\s+value\s*=\s*"([^"]*)""#).expect("fixed pattern");
    object.captures_iter(html).filter_map(|o| {
        let (mut title, mut address) = (String::new(), String::new());
        for p in param.captures_iter(&o[1]) {
            let value = crate::html::decode_entities(&p[2]);
            if p[1].eq_ignore_ascii_case("name") { if title.is_empty() { title = value } } else if address.is_empty() { address = value }
        }
        (!address.is_empty()).then_some((title, address))
    }).collect()
}
