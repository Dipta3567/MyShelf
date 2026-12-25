//! The reader shows EPUB, PDF and comics (CBZ). Other files are copied into one of these forms,
//! in the app's own folder. The file itself is only read.
//!
//! Every converter gives a `Draft`: pages of simple XHTML and pictures. `draft.rs` makes it an EPUB.

mod chm;
mod comic;
mod djvu;
mod doc;
mod docx;
mod draft;
mod fb2;
mod odt;
mod plain;
mod rtf;
mod xml;
#[cfg(test)]
mod tests;

use crate::info::{BookInfo, Health};
use std::path::Path;

// Larger than any real book. They stop small files that would become giants (tests/damaged_books.rs).
// Android has less memory, and there the app itself reads the book.
const PHONE: bool = cfg!(target_os = "android");
/// Bytes of a file.
const LARGEST: u64 = if PHONE { 512 << 20 } else { 1 << 30 };
/// Bytes of everything inside one file.
const UNPACKED: u64 = if PHONE { 256 << 20 } else { 512 << 20 };
/// Bytes of text. "War and Peace" has 3 million letters.
const TEXT: usize = if PHONE { 64 << 20 } else { 128 << 20 };
/// Elements and texts in one XML file.
const ELEMENTS: usize = if PHONE { 2_000_000 } else { 4_000_000 };
const TOO_LONG: &str = "The text in this file is far too long";

/// The form in which the reader gets a format. None: it reads the file itself.
pub fn becomes(format: &str) -> Option<&'static str> {
    Some(match format {
        "docx" | "odt" | "rtf" | "doc" | "chm" | "fb2" | "txt" | "md" | "html" | "htm" | "xhtml" => "epub",
        "cbr" => "cbz",
        "djvu" => "pdf",
        _ => return None,
    })
}

fn load(path: &Path) -> Result<Vec<u8>, String> {
    let size = std::fs::metadata(path).map_err(|e| format!("The file cannot be opened: {e}"))?.len();
    if size > LARGEST { return Err("The file is too large".into()) }
    std::fs::read(path).map_err(|e| format!("The file cannot be opened: {e}"))
}

/// A file that is only text.
fn load_text(path: &Path) -> Result<Vec<u8>, String> {
    let data = load(path)?;
    if data.len() > TEXT { Err(TOO_LONG.into()) } else { Ok(data) }
}

/// The bytes of the new file.
pub fn convert(path: &Path, format: &str) -> Result<Vec<u8>, String> {
    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut draft = match format {
        "docx" => docx::read(path)?,
        "odt" => odt::read(path)?,
        "rtf" => rtf::read(&load(path)?)?,
        "doc" => doc::read(path)?,
        "chm" => chm::read(path)?,
        "fb2" => fb2::read(&fb2::load(path)?)?,
        "txt" => plain::text(&crate::html::decode_any(&load_text(path)?)),
        "md" => plain::markdown(&crate::html::decode_any(&load_text(path)?), path),
        "html" | "htm" | "xhtml" => plain::page(&load_text(path)?, path),
        "cbr" => return comic::from_rar(path),
        "djvu" => return djvu::to_pdf(path),
        _ => return Err(format!("{format} files cannot be read")),
    };
    if draft.title.trim().is_empty() { draft.title = name }
    draft.epub()
}

/// What the library wants to know about such a file.
pub fn info(path: &Path, format: &str, keep_text: bool) -> BookInfo {
    let mut info = match format {
        "cbr" | "cbz" => comic::info(path, format),
        "djvu" => djvu::info(path, keep_text),
        _ => convert(path, format).map(|data| crate::epub::read_from(Box::new(std::io::Cursor::new(data)), keep_text)),
    }.unwrap_or_else(|problem| BookInfo::broken(format, if problem.contains("password") { Health::Password } else { Health::Damaged }, problem));
    info.format = format.into();
    info
}
