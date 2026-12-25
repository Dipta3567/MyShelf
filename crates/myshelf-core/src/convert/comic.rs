//! Comics: pictures in a ZIP (CBZ) or RAR (CBR).

use crate::info::{BookInfo, Health};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

const ENDINGS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "avif", "jxl", "bmp"];

fn is_picture(name: &str) -> bool {
    let name = name.replace('\\', "/").to_lowercase();
    !name.contains("__macosx/") && !name.rsplit('/').next().unwrap_or("").starts_with('.') && name.rsplit_once('.').is_some_and(|x| ENDINGS.contains(&x.1))
}

/// "page 2" comes before "page 10".
fn order(name: &str) -> Vec<(u64, String)> {
    let mut out: Vec<(u64, String)> = Vec::new();
    let mut number = String::new();
    let mut word = String::new();
    for c in name.to_lowercase().chars().chain(['\0']) {
        if c.is_ascii_digit() { if !word.is_empty() { out.push((0, std::mem::take(&mut word))) } number.push(c) }
        else { if !number.is_empty() { out.push((number.parse().unwrap_or(u64::MAX), String::new())); number.clear() } if c != '\0' { word.push(c) } }
    }
    if !word.is_empty() { out.push((0, word)) }
    out
}

#[derive(Clone, Default)]
struct Into(Arc<Mutex<Vec<u8>>>);
impl Write for Into {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> { self.0.lock().map_err(|_| std::io::ErrorKind::Other)?.extend_from_slice(data); Ok(data.len()) }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

fn from_rar_pictures(path: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let bad = |e: rars::Error| { let e = e.to_string(); if e.to_lowercase().contains("password") || e.to_lowercase().contains("encrypt") { "This RAR file has a password".to_string() } else { format!("The RAR file is damaged: {e}") } };
    let archive = rars::ArchiveReader::read_path(path).map_err(bad)?;
    let options = rars::ArchiveReadOptions::new().with_max_member_output_bytes(200 << 20).with_max_total_output_bytes(super::LARGEST);
    let found: std::cell::RefCell<Vec<(String, Into)>> = Default::default();
    let result = archive.extract_to_with_options(options, |entry| {
        let name = entry.name_lossy();
        if !is_picture(&name) { return Ok(Box::new(std::io::sink())) }
        let data = Into::default();
        found.borrow_mut().push((name, data.clone()));
        Ok(Box::new(data))
    });
    let mut out: Vec<(String, Vec<u8>)> = found.into_inner().into_iter().map(|(n, d)| (n, d.0.lock().map(|mut d| std::mem::take(&mut *d)).unwrap_or_default())).filter(|p| !p.1.is_empty()).collect();
    // A damaged end: show the pages before it.
    if let Err(e) = result { if out.pop().is_none() || out.is_empty() { return Err(bad(e)) } }
    if out.is_empty() { return Err("There are no pictures in this RAR file".into()) }
    out.sort_by_cached_key(|p| order(&p.0));
    Ok(out)
}

pub fn from_rar(path: &Path) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (i, (name, data)) in from_rar_pictures(path)?.into_iter().enumerate() {
        let ending = name.rsplit_once('.').map_or("jpg", |x| x.1).to_lowercase();
        zip.start_file(format!("{:05}.{ending}", i + 1), plain).map_err(|e| e.to_string())?;
        zip.write_all(&data).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

pub fn info(path: &Path, format: &str) -> Result<BookInfo, String> {
    let (count, first) = if format == "cbr" {
        let all = from_rar_pictures(path)?;
        (all.len(), all.into_iter().next().map(|p| p.1).unwrap_or_default())
    } else {
        let file = std::fs::File::open(path).map_err(|e| format!("The file cannot be opened: {e}"))?;
        let mut zip = zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(|_| "The file is damaged")?;
        let mut names: Vec<String> = zip.file_names().flatten().filter(|n| is_picture(n)).map(|n| n.to_string()).collect();
        names.sort_by_cached_key(|n| order(n));
        let first = names.first().ok_or("There are no pictures in this file")?;
        let mut data = Vec::new();
        zip.by_name(first).map_err(|_| "The file is damaged")?.take(60 << 20).read_to_end(&mut data).map_err(|_| "The file is damaged")?;
        (names.len(), data)
    };
    let mut info = BookInfo { format: format.into(), health: Health::Ok, pages: Some(count as u32), images: count as u32, ..Default::default() };
    if let Some((jpeg, mark)) = crate::marks::read_cover(&first) { info.cover = Some(jpeg); info.cover_mark = mark; info.has_cover = true }
    Ok(info)
}

#[test]
fn pages_are_in_the_order_of_their_numbers() {
    let mut names = ["b/2.jpg", "a/page 10.jpg", "a/page 9.jpg", "a/page 009b.jpg", "cover.jpg"];
    names.sort_by_cached_key(|n| order(n));
    assert_eq!(names, ["a/page 9.jpg", "a/page 009b.jpg", "a/page 10.jpg", "b/2.jpg", "cover.jpg"]);
    assert!(is_picture("a\\1.JPG") && !is_picture("__MACOSX/a/._1.jpg") && !is_picture("a/.1.jpg") && !is_picture("read.txt"));
}
