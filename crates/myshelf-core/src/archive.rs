//! Books inside ZIP files. A ZIP has one row in the library. When I open a book in it, a copy is
//! unpacked into the app's own folder `Library/unpacked`, which is a normal folder of the library.
//! The ZIP itself is only read.
//!
//! A bundle is such a ZIP that MyShelf made: my books, and in `myshelf.json` what I know about them
//! (groups, tags, reading places). Any other program can open it too.

use crate::db::{now, text, Result};
use crate::disk;
use crate::files::valid_name;
use crate::reader::EXTENSIONS;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "unpacked";
const MOST_BOOKS: usize = 5000;
/// Larger than any real book. A tiny file that unpacks to more than this is an attack.
const LARGEST: u64 = 2 << 30;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Inside { pub number: usize, pub name: String, pub folder: String, pub format: String, pub size: u64 }

type Zip = zip::ZipArchive<BufReader<File>>;
fn open(path: &Path) -> Result<Zip> {
    let file = File::open(disk::long(path)).map_err(|e| format!("The file cannot be opened: {e}"))?;
    zip::ZipArchive::new(BufReader::new(file)).map_err(|_| "This ZIP file is damaged".to_string())
}

fn books(zip: &mut Zip) -> Vec<Inside> {
    let mut out = Vec::new();
    let bundle = zip.index_for_name(FACTS).is_some();
    for number in 0..zip.len() {
        let Ok(entry) = zip.by_index_raw(number) else { continue };
        if !entry.is_file() { continue }
        let Ok(name) = entry.name() else { continue };
        let full = name.replace('\\', "/");
        let (folder, name) = full.rsplit_once('/').unwrap_or(("", &full));
        let format = name.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default();
        // Web pages and text files inside a ZIP are mostly parts of something else, not books.
        if !EXTENSIONS.contains(&format.as_str()) || (!bundle && ["zip", "html", "htm", "xhtml", "txt", "md"].contains(&format.as_str())) || name.starts_with('.') || folder.starts_with("__MACOSX") { continue }
        out.push(Inside { number, name: name.into(), folder: folder.into(), format, size: entry.size() });
        if out.len() == MOST_BOOKS { break }
    }
    out
}

/// Reads only the list at the end of the file.
pub fn has_books(path: &Path) -> bool { open(path).is_ok_and(|mut z| !books(&mut z).is_empty()) }

pub fn list(path: &Path) -> Result<Vec<Inside>> { Ok(books(&mut open(path)?)) }

const FACTS: &str = "myshelf.json";
const LARGEST_FACTS: u64 = 64 << 20;

/// Writes copies of the books and what I know about them into one new file.
pub fn bundle(books: &[PathBuf], facts: &crate::exchange::Exchange, to: &Path) -> Result<()> {
    let target = disk::long(to);
    let file = File::create_new(&target).map_err(|e| format!("{} cannot be created: {e}", to.display()))?;
    let write = || -> Result<()> {
        let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(file));
        zip.start_file(FACTS, zip::write::SimpleFileOptions::default()).map_err(text)?;
        zip.write_all(&serde_json::to_vec(facts).map_err(text)?).map_err(text)?;
        let mut used = std::collections::HashSet::new();
        for path in books {
            let name = path.file_name().ok_or("no name")?.to_string_lossy().into_owned();
            let (stem, end) = name.rsplit_once('.').unwrap_or((&name, ""));
            let mut free = name.clone();
            for again in 2.. { if used.insert(free.to_lowercase()) { break } free = format!("{stem} ({again}).{end}"); }
            let mut from = File::open(disk::long(path)).map_err(|e| format!("The file cannot be opened: {name}: {e}"))?;
            // Books are compressed already, so they are only stored.
            let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(true);
            zip.start_file(free, options).map_err(text)?;
            std::io::copy(&mut from, &mut zip).map_err(|e| format!("The file cannot be copied: {name}: {e}"))?;
        }
        zip.finish().map_err(text)?.into_inner().map_err(text)?.sync_all().map_err(text)
    };
    let done = write();
    // Only the unfinished file that was created above.
    if done.is_err() { let _ = std::fs::remove_file(&target); }
    done
}

/// What a bundle tells about its books. None for any other ZIP.
pub fn facts(path: &Path) -> Result<Option<crate::exchange::Exchange>> {
    let mut zip = open(path)?;
    let Ok(entry) = zip.by_name(FACTS) else { return Ok(None) };
    let mut data = Vec::new();
    entry.take(LARGEST_FACTS + 1).read_to_end(&mut data).map_err(text)?;
    if data.len() as u64 > LARGEST_FACTS { return Err("The data in this file is far too large".into()) }
    // Another program may use the same name for something else.
    Ok(serde_json::from_slice(&data).ok())
}

/// Unpacks the books with these numbers. Returns where they are.
pub fn unpack(path: &Path, numbers: &[usize], target: &Path) -> Result<Vec<PathBuf>> {
    let mut zip = open(path)?;
    let known = books(&mut zip);
    // One folder for each ZIP, so that two books with the same name do not meet.
    let mut place: String = path.file_stem().map(|s| s.to_string_lossy().chars().take(80).collect()).unwrap_or_default();
    if valid_name(&place).is_err() { place = "ZIP".into() }
    let folder = target.join(place);
    std::fs::create_dir_all(disk::long(&folder)).map_err(|e| format!("The folder cannot be created: {e}"))?;
    let mut out = Vec::new();
    for number in numbers {
        let book = known.iter().find(|b| b.number == *number).ok_or("This book is not in the ZIP file")?;
        // Only the last part of the name is used, so "../../evil.epub" cannot leave the folder.
        let name = match valid_name(&book.name) { Ok(()) => book.name.clone(), Err(_) => format!("book-{number}.{}", book.format) };
        let entry = zip.by_index(*number).map_err(|e| if e.to_string().to_lowercase().contains("password") { "This ZIP file has a password. Unpack it with another program.".to_string() } else { format!("The book cannot be unpacked: {e}") })?;
        if entry.size() > LARGEST { return Err("This book is far too large when unpacked".into()) }
        let waiting = folder.join(format!("{number}-{}.part", now()));
        let copied = (|| -> Result<u64> {
            let mut to = File::create_new(disk::long(&waiting)).map_err(text)?;
            let size = std::io::copy(&mut entry.take(LARGEST + 1), &mut to).map_err(text)?;
            to.sync_all().map_err(text)?;
            Ok(size)
        })();
        let finish = || -> Result<PathBuf> {
            if copied.clone().map_err(|e| format!("The book cannot be unpacked: {e}"))? > LARGEST { return Err("This book is far too large when unpacked".into()) }
            let hash = disk::full_hash(&disk::long(&waiting)).map_err(text)?;
            for again in 1..1000 {
                let name = match name.rsplit_once('.') { Some((stem, end)) if again > 1 => format!("{stem} ({again}).{end}"), _ => name.clone() };
                let target = folder.join(name);
                if !disk::long(&target).exists() { std::fs::rename(disk::long(&waiting), disk::long(&target)).map_err(text)?; return Ok(target) }
                // Unpacked before: the same file is used again.
                if disk::full_hash(&disk::long(&target)).is_ok_and(|h| h == hash) { return Ok(target) }
            }
            Err("There are too many books with this name".into())
        };
        let done = finish();
        // Only the unfinished copy that was created above.
        if disk::long(&waiting).exists() { let _ = std::fs::remove_file(disk::long(&waiting)); }
        out.push(done?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make(path: &Path, files: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, data) in files { z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(data).unwrap(); }
        z.finish().unwrap();
    }

    #[test]
    fn lists_and_unpacks_only_books_and_stays_in_its_folder() {
        let base = crate::testing::folder("zip-inside");
        let zip = base.join("Novels.zip");
        make(&zip, &[("a/One.epub", b"first"), ("b/One.epub", b"second"), ("readme.txt", b"no"), ("../../evil.pdf", b"evil"), ("CON.pdf", b"bad name"), ("__MACOSX/._One.epub", b"no")]);
        let before = std::fs::read(&zip).unwrap();
        let books = list(&zip).unwrap();
        assert_eq!(books.iter().map(|b| (b.folder.as_str(), b.name.as_str())).collect::<Vec<_>>(), [("a", "One.epub"), ("b", "One.epub"), ("../..", "evil.pdf"), ("", "CON.pdf")]);
        let target = base.join("deep").join("er").join(FOLDER);
        let numbers: Vec<usize> = books.iter().map(|b| b.number).collect();
        let made = unpack(&zip, &numbers, &target).unwrap();
        assert!(made.iter().all(|p| p.starts_with(target.join("Novels")) && p.is_file()), "{made:?}");
        assert_eq!(made.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>(), ["One.epub", "One (2).epub", "evil.pdf", "book-4.pdf"]);
        assert_eq!(std::fs::read(&made[1]).unwrap(), b"second");
        assert_eq!(unpack(&zip, &numbers, &target).unwrap(), made, "a second time uses the same files");
        assert_eq!(std::fs::read_dir(target.join("Novels")).unwrap().count(), 4, "nothing unfinished stays");
        assert_eq!(std::fs::read(&zip).unwrap(), before, "the ZIP is only read");
        assert!(unpack(&zip, &[2], &target).is_err(), "a text file is not a book");
        make(&base.join("Photos.zip"), &[("a.jpg", b"x")]);
        assert!(has_books(&zip) && !has_books(&base.join("Photos.zip")));
    }
}
