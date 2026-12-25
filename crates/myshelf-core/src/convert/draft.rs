//! A book that is being put together, and the small EPUB that it becomes.

use crate::names::{read_chapter, ChapterKind};
use std::fmt::Write as _;
use std::io::Write as _;

pub struct File { pub name: String, pub media: &'static str, pub data: Vec<u8> }
struct Page { name: String, title: String }

#[derive(Default)]
pub struct Draft {
    pub title: String,
    pub authors: Vec<String>,
    pub language: String,
    pub description: String,
    pub series: String,
    pub series_index: Option<f64>,
    /// The name of a picture in `files`.
    pub cover: String,
    pub files: Vec<File>,
    pages: Vec<Page>,
    /// Contents with places inside a page (address, title). Empty: every page is one entry.
    pub contents: Vec<(String, String)>,
    /// The page that is being written.
    body: String,
    heading: String,
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // XML does not allow the other control characters at all.
            '\t' | '\n' => out.push(c),
            c if c < ' ' || c == '\u{fffe}' || c == '\u{ffff}' => {}
            c => out.push(c),
        }
    }
    out
}

pub fn picture_type(data: &[u8]) -> Option<(&'static str, &'static str)> {
    Some(match () {
        _ if data.starts_with(&[0xff, 0xd8]) => ("jpg", "image/jpeg"),
        _ if data.starts_with(b"\x89PNG") => ("png", "image/png"),
        _ if data.starts_with(b"GIF8") => ("gif", "image/gif"),
        _ if data.starts_with(b"BM") => ("bmp", "image/bmp"),
        _ if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") => ("webp", "image/webp"),
        _ if data.iter().take(400).copied().collect::<Vec<_>>().windows(4).any(|w| w == b"<svg") => ("svg", "image/svg+xml"),
        _ => return None,
    })
}

impl Draft {
    /// Adds XHTML to the page.
    pub fn add(&mut self, html: &str) { self.body.push_str(html) }

    /// A heading. The first two levels start a new page.
    pub fn heading(&mut self, level: u8, text: &str, html: &str) {
        let level = level.clamp(1, 6);
        if text.trim().is_empty() { return }
        // "Part One" directly above "Chapter 1" stays on the same page only if it has text of its own.
        if level <= 2 { self.finish_page(); self.heading = text.split_whitespace().collect::<Vec<_>>().join(" ") }
        let _ = write!(self.body, "<h{level}>{html}</h{level}>");
    }

    /// A paragraph. A short line such as "Chapter 5" starts a new page.
    pub fn paragraph(&mut self, text: &str, html: &str) {
        let line = text.trim();
        if line.is_empty() && !html.contains("<img") { self.body.push_str("<p>\u{a0}</p>"); return }
        if is_chapter(line) { self.heading(2, line, html) } else { let _ = write!(self.body, "<p>{html}</p>"); }
    }

    pub fn finish_page(&mut self) {
        let body = std::mem::take(&mut self.body);
        let title = std::mem::take(&mut self.heading);
        if body.replace("<p>\u{a0}</p>", "").trim().is_empty() { return }
        let name = format!("text/{}.xhtml", self.pages.len() + 1);
        let data = format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{}</title></head><body>{body}</body></html>", escape(&title));
        self.whole_page(name, "application/xhtml+xml", data.into_bytes(), title);
    }

    /// A page that exists already, such as one of a CHM file.
    pub fn whole_page(&mut self, name: String, media: &'static str, data: Vec<u8>, title: String) {
        self.files.push(File { name: name.clone(), media, data });
        self.pages.push(Page { name, title });
    }

    /// Returns the address for `<img src>`. None if it is not a picture that can be shown.
    pub fn picture(&mut self, data: Vec<u8>) -> Option<String> {
        let (ending, media) = picture_type(&data)?;
        // The same picture is often used many times.
        if let Some(same) = self.files.iter().find(|f| f.media == media && f.data == data) { return Some(format!("../{}", same.name)) }
        let name = format!("images/{}.{ending}", self.files.len() + 1);
        self.files.push(File { name: name.clone(), media, data });
        Some(format!("../{name}"))
    }

    pub fn epub(mut self) -> Result<Vec<u8>, String> {
        self.finish_page();
        if self.pages.is_empty() { return Err("No text was found in this file".into()) }
        let bad = |e: &dyn std::fmt::Display| format!("The copy for the reader could not be made: {e}");
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let packed = zip::write::SimpleFileOptions::default();
        let plain = packed.compression_method(zip::CompressionMethod::Stored);
        let mut put = |name: &str, data: &[u8], how| -> Result<(), String> { zip.start_file(name, how).map_err(|e| bad(&e))?; zip.write_all(data).map_err(|e| bad(&e)) };
        put("mimetype", b"application/epub+zip", plain)?;
        put("META-INF/container.xml", br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#, packed)?;
        let mut opf = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">myshelf-copy</dc:identifier>");
        let _ = write!(opf, "<dc:title>{}</dc:title>", escape(&self.title));
        for a in &self.authors { let _ = write!(opf, "<dc:creator>{}</dc:creator>", escape(a)); }
        if !self.language.is_empty() { let _ = write!(opf, "<dc:language>{}</dc:language>", escape(&self.language)); }
        if !self.description.is_empty() { let _ = write!(opf, "<dc:description>{}</dc:description>", escape(&self.description)); }
        if !self.series.is_empty() { let _ = write!(opf, "<meta name=\"calibre:series\" content=\"{}\"/>", escape(&self.series)); }
        if let Some(n) = self.series_index { let _ = write!(opf, "<meta name=\"calibre:series_index\" content=\"{n}\"/>"); }
        opf.push_str("</metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>");
        for (i, f) in self.files.iter().enumerate() {
            let cover = if f.name == self.cover { " properties=\"cover-image\"" } else { "" };
            let _ = write!(opf, "<item id=\"f{i}\" href=\"{}\" media-type=\"{}\"{cover}/>", escape(&f.name), f.media);
        }
        opf.push_str("</manifest><spine>");
        let place: std::collections::HashMap<&str, usize> = self.files.iter().enumerate().map(|(i, f)| (f.name.as_str(), i)).collect();
        for p in &self.pages { if let Some(i) = place.get(p.name.as_str()) { let _ = write!(opf, "<itemref idref=\"f{i}\"/>"); } }
        opf.push_str("</spine></package>");
        put("book.opf", opf.as_bytes(), packed)?;
        let mut nav = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Contents</title></head><body><nav epub:type=\"toc\"><ol>");
        let pages: Vec<(String, String)> = self.pages.iter().map(|p| (p.name.clone(), p.title.clone())).collect();
        for (address, title) in if self.contents.is_empty() { &pages } else { &self.contents } {
            if title.is_empty() { continue }
            let _ = write!(nav, "<li><a href=\"{}\">{}</a></li>", escape(address), escape(title));
        }
        nav.push_str("</ol></nav></body></html>");
        put("nav.xhtml", nav.as_bytes(), packed)?;
        for f in &self.files { put(&f.name, &f.data, if f.media.starts_with("image/") && f.media != "image/bmp" { plain } else { packed })?; }
        zip.finish().map(|c| c.into_inner()).map_err(|e| bad(&e))
    }
}

/// A line that is only a chapter's name. Lines such as "3 apples lay there." are not.
pub fn is_chapter(line: &str) -> bool {
    if line.is_empty() || line.chars().count() > 90 || line.ends_with([',', ';', '…']) { return false }
    let (number, kind) = read_chapter(line);
    let starts_with_word = line.chars().find(|c| c.is_alphanumeric()).is_some_and(|c| !c.is_ascii_digit());
    match kind {
        ChapterKind::Part => line.chars().count() < 60,
        ChapterKind::Chapter => {
            let bangla = line.contains("অধ্যায়") || line.contains("পর্ব") || line.contains("পরিচ্ছেদ");
            let known = matches!(line.to_lowercase().trim_matches(|c: char| !c.is_alphabetic()), "prologue" | "epilogue" | "interlude" | "afterword" | "foreword" | "preface");
            known || number.is_some() && (starts_with_word || bangla)
        }
        ChapterKind::Front => false,
    }
}
