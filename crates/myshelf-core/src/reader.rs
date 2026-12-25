//! Opens one file, decides by its content what it is, and reads its details.

use crate::info::{BookInfo, Health};
use std::io::Read;
use std::path::Path;
use std::time::Duration;

pub const EXTENSIONS: &[&str] = &[
    "epub", "pdf", "mobi", "azw", "azw3", "fb2", "cbz", "txt", "md", "html", "htm", "xhtml", "docx", "odt", "rtf", "doc", "djvu", "cbr", "chm", "zip",
];

/// The format from the first bytes. A wrong extension does not matter, except for formats
/// that are plain text and cannot be told apart by content.
pub fn sniff(path: &Path) -> Result<String, String> {
    let mut head = Vec::new();
    std::fs::File::open(path).map_err(|e| e.to_string())?.take(4096).read_to_end(&mut head).map_err(|e| e.to_string())?;
    let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let has = |needle: &[u8]| head.windows(needle.len()).any(|w| w == needle);
    let known = |e: &str| if EXTENSIONS.contains(&e) { e.to_string() } else { "unknown".into() };
    Ok(match () {
        _ if head.is_empty() => known(&extension),
        _ if head[..head.len().min(1024)].windows(5).any(|w| w == b"%PDF-") => "pdf".into(),
        _ if head.starts_with(b"PK") => {
            if has(b"application/epub+zip") { "epub".into() } else {
                match zip_kind(path) { Some(kind) => kind.into(), None => known(&extension) }
            }
        }
        _ if head.len() > 68 && (&head[60..68] == b"BOOKMOBI" || &head[60..68] == b"TEXtREAd") => if extension.starts_with("azw") { extension } else { "mobi".into() },
        _ if head.starts_with(b"Rar!") => "cbr".into(),
        _ if head.starts_with(b"{\\rtf") => "rtf".into(),
        _ if head.starts_with(b"AT&TFORM") => "djvu".into(),
        _ if head.starts_with(b"ITSF") => "chm".into(),
        _ if head.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) => "doc".into(),
        _ if has(b"<FictionBook") => "fb2".into(),
        _ => known(&extension),
    })
}

fn zip_kind(path: &Path) -> Option<&'static str> {
    let zip = zip::ZipArchive::new(std::io::BufReader::new(std::fs::File::open(path).ok()?)).ok()?;
    let names: Vec<String> = zip.file_names().flatten().take(5000).map(|n| n.to_lowercase()).collect();
    let any = |f: &dyn Fn(&str) -> bool| names.iter().any(|n| f(n));
    if any(&|n| n == "meta-inf/container.xml") { return Some("epub") }
    if any(&|n| n == "word/document.xml") { return Some("docx") }
    if any(&|n| n == "content.xml") { return Some("odt") }
    if any(&|n| n.ends_with(".fb2")) { return Some("fb2") }
    let pictures = names.iter().filter(|n| [".jpg", ".jpeg", ".png", ".webp", ".gif"].iter().any(|e| n.ends_with(e))).count();
    (pictures > 0 && pictures * 2 >= names.len()).then_some("cbz")
}

pub fn read_book(path: &Path, budget: Duration) -> BookInfo {
    let format = match sniff(path) {
        Ok(f) => f,
        Err(e) => return BookInfo::broken(&path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default(), Health::Damaged, format!("The file cannot be opened: {e}")),
    };
    if std::fs::metadata(path).is_ok_and(|m| m.len() == 0) { return BookInfo::broken(&format, Health::Damaged, "The file is empty") }
    match format.as_str() {
        "epub" => crate::epub::read(path, false),
        "pdf" => {
            let mut info = crate::pdf_book::read(path, budget, false);
            if info.health == Health::Ok {
                if let Some((jpeg, mark)) = crate::pdf_cover::first_page(path).and_then(|b| crate::marks::read_cover(&b)) {
                    info.cover = Some(jpeg);
                    info.cover_mark = mark;
                    info.has_cover = true;
                }
            }
            info
        }
        // Not read yet: only the reader itself opens these.
        "mobi" | "azw" | "azw3" | "zip" => BookInfo { format, ..Default::default() },
        other => crate::convert::info(path, other, false),
    }
}

/// The text of a book in parts. Empty when the format has no text that this library can read.
pub fn read_text(path: &Path, budget: Duration) -> Vec<crate::info::TextPart> {
    match sniff(path).as_deref() {
        Ok("epub") => crate::epub::read(path, true).parts,
        Ok("pdf") => crate::pdf_book::read(path, budget, true).parts,
        Ok("mobi" | "azw" | "azw3" | "zip" | "cbz" | "cbr" | "unknown") | Err(_) => Vec::new(),
        Ok(other) => crate::convert::info(path, other, true).parts,
    }
}
