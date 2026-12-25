//! DjVu becomes a PDF with the same pages, contents and text.

use crate::info::{BookInfo, Chapter, TextPart};
use crate::marks::TextMarks;
use djvu_rs::{Document, ParseOptions, ResourceLimits};
use std::path::Path;

fn open(path: &Path) -> Result<Document, String> {
    // A page of A3 with 600 points per inch has 70 million points. The size stands in the file, and
    // the wrong one would ask for gigabytes.
    let points = if super::PHONE { 80_000_000 } else { 160_000_000 };
    let limits = ResourceLimits::inherited().with_max_page_pixels(Some(points)).with_max_render_pixels(Some(points)).with_max_pages(Some(50_000));
    Document::from_bytes_with_options(super::load(path)?, &ParseOptions::default().with_limits(Some(limits))).map_err(|e| format!("The DjVu file is damaged: {e}"))
}

pub fn to_pdf(path: &Path) -> Result<Vec<u8>, String> {
    let options = djvu_rs::pdf::PdfOptions::default().with_dpi(200);
    djvu_rs::pdf::djvu_to_pdf(open(path)?.inner(), &options).map_err(|e| format!("The DjVu file cannot be shown: {e}"))
}

pub fn info(path: &Path, keep_text: bool) -> Result<BookInfo, String> {
    let file = open(path)?;
    let count = file.page_count();
    let mut info = BookInfo { format: "djvu".into(), pages: Some(count as u32), text_reliable: true, ..Default::default() };
    let mut marks = TextMarks::default();
    let mut all = String::new();
    let mut texts = Vec::with_capacity(count);
    for i in 0..count {
        let text = file.page(i).ok().and_then(|p| p.text().ok().flatten()).unwrap_or_default();
        info.words += crate::html::count_words(&text);
        info.characters += text.chars().filter(|c| !c.is_whitespace()).count() as u64;
        texts.push(text);
    }
    fn walk(list: &[djvu_rs::Bookmark], out: &mut Vec<(String, usize)>, depth: u8) {
        for b in list {
            if let Some(page) = b.url.trim_start_matches('#').trim_start_matches(|c: char| !c.is_ascii_digit()).split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok()) { out.push((b.title.clone(), page)) }
            if depth < 20 { walk(&b.children, out, depth + 1) }
        }
    }
    let mut starts = Vec::new();
    walk(&file.bookmarks().unwrap_or_default(), &mut starts, 0);
    starts.retain(|s| s.1 >= 1 && s.1 <= count);
    starts.sort_by_key(|s| s.1);
    info.has_toc = !starts.is_empty();
    for (i, (title, page)) in starts.iter().enumerate() {
        let end = starts.get(i + 1).map_or(count, |n| n.1 - 1).max(page - 1);
        let text = texts[page - 1..end].join("\n");
        let (number, kind) = crate::names::read_chapter(title);
        info.chapters.push(Chapter { number, title: title.clone(), kind, words: crate::html::count_words(&text), place: page.to_string(), mark: 0 });
    }
    for t in &texts { all.push_str(t); all.push('\n') }
    marks.add(&all);
    info.marks = marks.finish();
    info.scanned = info.words == 0;
    if keep_text { info.parts = texts.into_iter().enumerate().filter(|t| !t.1.trim().is_empty()).map(|(i, text)| TextPart { title: String::new(), place: (i + 1).to_string(), text }).collect() }
    // The first page is the cover.
    if let Ok(page) = file.page(0) {
        let (w, h) = (page.display_width().max(1), page.display_height().max(1));
        let scale = (900.0 / w.max(h) as f64).min(1.0);
        if let Ok(p) = page.render_to_size(((w as f64 * scale) as u32).max(1), ((h as f64 * scale) as u32).max(1)) {
            let (w, h) = (p.width, p.height);
            let mut png = std::io::Cursor::new(Vec::new());
            if let Some(image) = image::RgbaImage::from_raw(w, h, p.data) {
                if image::DynamicImage::ImageRgba8(image).to_rgb8().write_to(&mut png, image::ImageFormat::Png).is_ok() {
                    if let Some((jpeg, mark)) = crate::marks::read_cover(png.get_ref()) { info.cover = Some(jpeg); info.cover_mark = mark; info.has_cover = true }
                }
            }
        }
    }
    Ok(info)
}
