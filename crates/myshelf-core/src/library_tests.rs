//! The whole library working together, with small generated books inside `testdata/engine`.

use crate::disk::{Drives, Volume};
use crate::engine::Engine;
use crate::query::{self, View};
use crate::testing::folder;
use crate::{changes, compare, files, matching, progress, scan};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub fn epub(path: &Path, title: &str, author: &str, chapters: impl IntoIterator<Item = u32>, seed: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let mut put = |name: &str, text: String| { z.start_file(name, options).unwrap(); z.write_all(text.as_bytes()).unwrap(); };
    put("mimetype", "application/epub+zip".into());
    put("META-INF/container.xml", r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="c.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.into());
    let list: Vec<u32> = chapters.into_iter().collect();
    let items: String = list.iter().map(|n| format!(r#"<item id="c{n}" href="c{n}.xhtml" media-type="application/xhtml+xml"/>"#)).collect();
    let spine: String = list.iter().map(|n| format!(r#"<itemref idref="c{n}"/>"#)).collect();
    let nav: String = list.iter().map(|n| format!(r#"<li><a href="c{n}.xhtml">Chapter {n}</a></li>"#)).collect();
    put("c.opf", format!(r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{title}</dc:title><dc:creator>{author}</dc:creator><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>{items}</manifest><spine>{spine}</spine></package>"#));
    put("nav.xhtml", format!(r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol>{nav}</ol></nav></body></html>"#));
    for n in list { let words: String = (0..80).map(|i| format!("{seed}{} ", (n * 31 + i * i * 7) % 997)).collect(); put(&format!("c{n}.xhtml"), format!(r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><h1>Chapter {n}</h1><p>{words}</p></body></html>"#)); }
    z.finish().unwrap();
}

/// Pretend drives: folders that can be connected and disconnected.
#[derive(Clone, Default)]
struct Pretend(Arc<Mutex<Vec<Volume>>>);
impl Pretend {
    fn connect(&self, id: &str, mount: &Path, removable: bool) { self.0.lock().unwrap().push(Volume { id: id.into(), name: id.into(), removable, mount: std::path::absolute(mount).unwrap() }) }
    fn unplug(&self, id: &str) { self.0.lock().unwrap().retain(|v| v.id != id) }
}
impl Drives for Pretend {
    fn volume_of(&self, path: &Path) -> Option<Volume> { let p = path.to_string_lossy().replace('/', "\\").to_lowercase(); self.connected().into_iter().filter(|v| p.starts_with(&v.mount.to_string_lossy().to_lowercase())).max_by_key(|v| v.mount.as_os_str().len()) }
    fn connected(&self) -> Vec<Volume> { self.0.lock().unwrap().clone() }
}

struct Library { engine: Arc<Engine>, base: PathBuf, books: PathBuf, drives: Pretend }
fn library(name: &str) -> Library {
    let base = folder(name);
    let books = base.join("disk").join("Books");
    std::fs::create_dir_all(&books).unwrap();
    let drives = Pretend::default();
    drives.connect("internal", &base.join("disk"), false);
    let (engine, message) = Engine::open(&base.join("data"), Box::new(drives.clone()), None).unwrap();
    assert!(message.is_none());
    Library { engine, base, books, drives }
}
impl Library {
    fn rows(&self) -> Vec<query::Row> { self.engine.read(|db| query::rows(db, &View::default(), 0, 500)).unwrap().rows }
    fn scan(&self) -> scan::Summary { self.engine.scan().unwrap().into_iter().next().unwrap_or_default() }
    fn one(&self, name: &str) -> query::Row { self.rows().into_iter().find(|r| r.name == name).unwrap_or_else(|| panic!("{name} is not in the library")) }
    fn allow_changes(&self) { self.engine.write(|db| db.execute("UPDATE roots SET read_only = 0", []).map_err(|e| e.to_string())).unwrap(); }
}

#[test]
fn a_better_version_of_the_app_reads_old_files_again() {
    let l = library("read-again");
    std::fs::write(l.books.join("Lamp.md"), "# Dawn\n\nsome words\n\n# Dusk\n\nmore words\n").unwrap();
    std::fs::copy(l.books.join("Lamp.md"), l.books.join("Lamp copy.md")).unwrap();
    std::fs::write(l.books.join("Gone.md"), "# One\n\na\n\n# Two\n\nb\n").unwrap();
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    // As an old version left it: known, rated, but without chapters.
    l.engine.write(|db| db.execute_batch("UPDATE contents SET chapters = 0, title = 'Dawn', rating = 8, review = 'mine', again = 1; DELETE FROM changes; UPDATE files SET badge = '';").map_err(|e| e.to_string())).unwrap();
    std::fs::remove_file(l.books.join("Gone.md")).unwrap();
    let before = l.one("Lamp.md");
    l.scan();
    let after = l.one("Lamp.md");
    assert_eq!((after.content, after.chapters, after.badge.as_str()), (before.content, 2, ""));
    assert!(after.title.starts_with("Lamp"), "{}", after.title);
    let one = |sql: &str| l.engine.read(|db| db.query_row(sql, [], |r| r.get::<_, i64>(0)).map_err(|e| e.to_string())).unwrap();
    assert_eq!(one("SELECT count(*) FROM contents WHERE rating = 8 AND review = 'mine'"), 2, "what I said about it stays");
    assert_eq!(one("SELECT count(*) FROM changes WHERE kind <> 'deleted'"), 0, "the file did not change");
    assert_eq!(one("SELECT count(*) FROM contents WHERE again = 1"), 1, "a file that is away waits until it is back");
}

#[test]
fn every_file_is_shown_and_copies_are_grouped() {
    let l = library("every-file");
    epub(&l.books.join("Storm Song.epub"), "Storm Song", "Ann Lee", 1..=12, "a");
    std::fs::copy(l.books.join("Storm Song.epub"), l.books.join("Storm Song (1).epub")).unwrap();
    epub(&l.books.join("other/storm_song c1-6.epub"), "Storm Song", "Lee, Ann", 1..=6, "a");
    epub(&l.books.join("other/Storm Song new translation.epub"), "Storm Song", "Ann Lee", 1..=12, "b");
    epub(&l.books.join("Storm Song Vol 1.epub"), "Storm Song Vol 1", "Ann Lee", 1..=5, "c");
    epub(&l.books.join("Storm Song Vol 2.epub"), "Storm Song Vol 2", "Ann Lee", 1..=5, "d");
    std::fs::write(l.books.join("broken.epub"), "this is not a book").unwrap();
    std::fs::write(l.books.join("half.epub.crdownload"), "x").unwrap();
    l.engine.add_root(&l.books, &[]).unwrap();
    assert_eq!(l.scan().added, 7);
    let rows = l.rows();
    assert_eq!(rows.len(), 7, "every file has its own row");
    assert_eq!(l.one("Storm Song.epub").identical, 2);
    assert_eq!(l.one("Storm Song.epub").copies, 4, "two identical files, a shorter one and another translation");
    assert_ne!(l.one("Storm Song Vol 1.epub").work, l.one("Storm Song Vol 2.epub").work);
    assert_ne!(l.one("broken.epub").health, "ok");
    // My decision stays, also after a new scan.
    let (a, b) = (l.one("Storm Song.epub").content.unwrap(), l.one("Storm Song new translation.epub").content.unwrap());
    l.engine.write(|db| matching::decide(db, a, b, Some("not"))).unwrap();
    l.scan();
    assert_ne!(l.one("Storm Song.epub").work, l.one("Storm Song new translation.epub").work);
    l.engine.write(|db| matching::decide(db, a, b, Some("same"))).unwrap();
    assert_eq!(l.one("Storm Song.epub").work, l.one("Storm Song new translation.epub").work);
    // R7
    let ids: Vec<i64> = ["other/storm_song c1-6.epub", "Storm Song.epub"].iter().map(|n| l.one(n.rsplit('/').next().unwrap()).file).collect();
    let c = l.engine.read(|db| compare::compare(db, &ids)).unwrap();
    assert_eq!(c.verdict.sentence, "Copy B is the most complete: 12 chapters against 6.");
    assert_eq!((c.lines.len(), c.copies[0].missing.as_str()), (12, "7–12"));
}

#[test]
fn deleted_returned_moved_and_changed_files() {
    let l = library("changes");
    let (a, b) = (l.books.join("Alpha.epub"), l.books.join("Beta.epub"));
    epub(&a, "Alpha", "Ann Lee", 1..=10, "a");
    epub(&b, "Beta", "Bob Ray", 1..=10, "b");
    l.engine.add_root(&l.books, &[]).unwrap();
    assert!(l.scan().first_time);
    let alpha = l.one("Alpha.epub");
    let place = progress::Position { place: "epubcfi(/6/4)".into(), fraction: 0.35, href: "c4.xhtml".into(), chapter_fraction: 0.5, seconds: 30, ..Default::default() };
    l.engine.write(|db| progress::save(db, alpha.content.unwrap(), &place)).unwrap();

    // Deleted: stays visible, with its progress.
    let saved = std::fs::read(&a).unwrap();
    std::fs::remove_file(&a).unwrap();
    assert_eq!(l.scan().deleted, 1);
    let gone = l.one("Alpha.epub");
    assert_eq!((gone.state.as_str(), gone.fraction, gone.chapter), ("deleted", 0.35, Some(3)));
    assert!(gone.deleted.is_some());

    // Returned in another folder with another name: the same row again.
    std::fs::create_dir_all(l.books.join("New")).unwrap();
    std::fs::write(l.books.join("New/Alpha again.epub"), &saved).unwrap();
    let s = l.scan();
    assert_eq!((s.returned, s.added), (1, 0));
    let back = l.one("Alpha again.epub");
    assert_eq!((back.file, back.state.as_str(), back.fraction), (alpha.file, "present", 0.35));

    // Moved while the app was closed: not one deleted and one new book.
    std::fs::rename(&b, l.books.join("New/Beta 2nd.epub")).unwrap();
    let s = l.scan();
    assert_eq!((s.moved, s.added, s.deleted), (1, 0, 0));

    // Replaced by a longer version: details are read again, my place is kept.
    epub(&l.books.join("New/Alpha again.epub"), "Alpha", "Ann Lee", 1..=14, "a");
    assert_eq!(l.scan().changed, 1);
    let longer = l.one("Alpha again.epub");
    assert_eq!((longer.file, longer.chapters, longer.chapter, longer.badge.as_str()), (alpha.file, 14, Some(3), "updated"));
    assert!(longer.fraction > 0.2 && longer.fraction < 0.3, "{}", longer.fraction);
    assert_eq!(l.scan(), scan::Summary { total: 2, ..Default::default() }, "nothing is read twice");

    let kinds: Vec<String> = l.engine.read(|db| changes::list(db, &Default::default(), 0, 50)).unwrap().into_iter().map(|c| c.kind).collect();
    assert_eq!(kinds, ["changed", "moved", "returned", "deleted", "scanned"]);
}

#[test]
fn r17_a_portable_drive_comes_and_goes() {
    let l = library("drive");
    let mount = l.base.join("driveE");
    epub(&mount.join("Novels/One.epub"), "One", "Ann Lee", 1..=8, "a");
    epub(&mount.join("Novels/Two.epub"), "Two", "Ann Lee", 1..=8, "b");
    l.drives.connect("ssd", &mount, true);
    l.engine.add_root(&mount.join("Novels"), &[]).unwrap();
    l.scan();
    assert!(l.engine.read(scan::roots).unwrap()[0].read_only, "a portable drive is read-only at first");
    let before = crate::disk::full_hash(&mount.join("Novels/One.epub")).unwrap();

    // Unplugged: nothing is deleted.
    let away = l.base.join("unplugged");
    std::fs::rename(&mount, &away).unwrap();
    l.drives.unplug("ssd");
    l.scan();
    assert!(l.rows().iter().all(|r| r.state == "away"));
    // Another drive with the same letter is not mine.
    epub(&mount.join("Novels/Stranger.epub"), "Stranger", "X", 1..=2, "z");
    l.drives.connect("stranger", &mount, true);
    l.scan();
    assert_eq!(l.rows().len(), 2, "files of an unknown drive are never read");
    assert!(l.rows().iter().all(|r| r.state == "away"));
    // Back under another letter.
    let other = l.base.join("driveF");
    std::fs::rename(&away, &other).unwrap();
    l.drives.connect("ssd", &other, true);
    let s = l.scan();
    assert_eq!((s.added, s.deleted, s.moved, s.changed, s.total), (0, 0, 0, 0, 2));
    assert!(l.rows().iter().all(|r| r.state == "present" && r.folder.contains("driveF")));
    // Nothing was written to the drive.
    assert_eq!(crate::disk::full_hash(&other.join("Novels/One.epub")).unwrap(), before);
    assert_eq!(walkdir::WalkDir::new(&other).into_iter().flatten().filter(|e| e.file_type().is_file()).count(), 2);

    // The same volume number but completely different files: ask, do not touch the list.
    l.drives.unplug("ssd");
    l.scan();
    std::fs::rename(other.join("Novels"), other.join("Old")).unwrap();
    epub(&other.join("Novels/Else.epub"), "Else", "Y", 1..=3, "q");
    l.drives.connect("ssd", &other, true);
    l.scan();
    assert_eq!(l.engine.read(scan::roots).unwrap()[0].state, "unsure");
    assert_eq!(l.rows().len(), 2);
}

#[test]
fn an_empty_or_unreadable_place_deletes_nothing() {
    let l = library("empty");
    for i in 0..12 { epub(&l.books.join(format!("B{i}.epub")), &format!("Book {}", ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"][i]), "A", 1..=2, &format!("s{i}")); }
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    std::fs::rename(&l.books, l.base.join("disk/elsewhere")).unwrap();
    l.scan();
    assert!(l.rows().iter().all(|r| r.state == "away"), "the whole folder is gone: not connected, not deleted");
    std::fs::create_dir_all(&l.books).unwrap();
    l.scan();
    assert!(l.rows().iter().all(|r| r.state == "away"), "an empty folder in its place is not trusted");
}

#[test]
fn overlapping_folders_show_a_file_once() {
    let l = library("overlap");
    epub(&l.books.join("Novels/One.epub"), "One", "A", 1..=3, "a");
    epub(&l.books.join("Two.epub"), "Two", "B", 1..=3, "b");
    l.engine.add_root(&l.books.join("Novels"), &[]).unwrap();
    l.scan();
    let one = l.one("One.epub").file;
    l.engine.add_root(&l.books, &[]).unwrap();
    assert!(l.engine.add_root(&l.books.join("Novels"), &[]).is_err());
    l.scan();
    assert_eq!(l.rows().len(), 2);
    assert_eq!(l.one("One.epub").file, one, "the known file keeps its row");
}

#[test]
fn r15_book_files_change_only_when_i_ask() {
    let l = library("safety");
    let file = l.books.join("Keep.epub");
    epub(&file, "Keep", "A", 1..=3, "a");
    epub(&l.books.join("Other.epub"), "Other", "B", 1..=3, "b");
    let before = crate::disk::full_hash(&file).unwrap();
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let id = l.one("Keep.epub").file;
    // Reading, removing from the library and removing the folder never touch the file.
    l.engine.write(|db| files::remove_from_library(db, id)).unwrap();
    l.scan();
    assert_eq!(l.rows().len(), 1, "removed books do not come back by themselves");
    l.engine.write(|db| files::put_back(db, id)).unwrap();
    // A read-only folder refuses everything.
    l.engine.write(|db| db.execute("UPDATE roots SET read_only = 1", []).map_err(|e| e.to_string())).unwrap();
    let trash = l.base.join("trash");
    assert!(l.engine.write(|db| files::recycle(db, id, &trash)).is_err());
    assert!(l.engine.write(|db| files::rename(db, id, "x")).is_err());
    l.allow_changes();
    // Never over another file, never outside of the folder.
    assert!(l.engine.write(|db| files::rename(db, id, "Other")).is_err());
    for bad in ["../x", "a/b", "", "nul"] { assert!(l.engine.write(|db| files::rename(db, id, bad)).is_err(), "{bad}"); }
    for bad in ["../..", "C:/Windows", "a/../../b"] { assert!(l.engine.write(|db| files::move_into(db, id, bad)).is_err(), "{bad}"); }
    assert_eq!(crate::disk::full_hash(&file).unwrap(), before);
    l.engine.write(|db| files::rename(db, id, "Kept")).unwrap();
    l.engine.write(|db| files::move_into(db, id, "Good/Best")).unwrap();
    let moved = l.books.join("Good/Best/Kept.epub");
    assert_eq!(crate::disk::full_hash(&moved).unwrap(), before);
    assert_eq!(l.scan(), scan::Summary { total: 2, ..Default::default() });
    // A copy is a new file, and it never replaces one.
    let target = l.base.join("copies");
    std::fs::create_dir_all(&target).unwrap();
    l.engine.read(|db| files::copy_to(db, id, &target)).unwrap();
    assert!(l.engine.read(|db| files::copy_to(db, id, &target)).is_err());
    // Another file under the same name is not deleted by mistake.
    std::fs::write(&moved, "something else that came later").unwrap();
    assert!(l.engine.write(|db| files::recycle(db, id, &trash)).is_err());
    assert!(moved.exists());
    std::fs::copy(target.join("Kept.epub"), &moved).unwrap();
    l.engine.write(|db| files::recycle(db, id, &trash)).unwrap();
    assert!(!moved.exists());
    assert_eq!(l.one("Kept.epub").state, "deleted");
    l.engine.write(|db| files::remove_root(db, 1)).unwrap();
    assert!(l.books.join("Other.epub").exists());
}

#[test]
fn progress_follows_the_chapters() {
    let l = library("progress");
    epub(&l.books.join("A.epub"), "Saga", "Ann Lee", 1..=10, "a");
    epub(&l.books.join("B.epub"), "Saga", "Ann Lee", 1..=20, "a");
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let (a, b) = (l.one("A.epub").content.unwrap(), l.one("B.epub").content.unwrap());
    let at = |c: u32, inside: f64| progress::Position { href: format!("c{c}.xhtml"), chapter_fraction: inside, fraction: c as f64 / 10.0, seconds: 60, ..Default::default() };
    let save = |c, i| l.engine.write(|db| progress::save(db, a, &at(c, i))).unwrap();
    save(1, 0.2);
    assert_eq!(save(1, 1.0).read, [0], "the end of chapter 1 was reached");
    save(2, 0.9);
    assert_eq!(save(3, 0.1).read, [0, 1], "turning the page finishes chapter 2");
    assert_eq!(save(8, 1.0).read, [0, 1], "a jump does not count as reading");
    let ended = [4, 5].map(|c| progress::End { href: format!("c{c}.xhtml"), ..Default::default() }).to_vec();
    let quick = progress::Position { ended, ..at(6, 0.1) };
    assert_eq!(l.engine.write(|db| progress::save(db, a, &quick)).unwrap().read, [0, 1, 3, 4], "short chapters between two saves");
    save(8, 1.0);
    assert_eq!(l.engine.read(|db| progress::statistics(db)).unwrap().streak, 1);
    assert!(l.engine.write(|db| progress::copy(db, a, b, false)).unwrap());
    let copy = l.engine.read(|db| progress::load(db, b)).unwrap().unwrap();
    assert_eq!((copy.chapter, copy.read.len()), (Some(7), 4));
    assert!(!l.engine.write(|db| progress::copy(db, a, b, false)).unwrap(), "my place in the other copy is not overwritten");
}

#[test]
fn a_damaged_library_is_restored_from_its_backup() {
    let l = library("backup");
    epub(&l.books.join("A.epub"), "Saga", "Ann Lee", 1..=3, "a");
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let data = l.base.join("data");
    assert!(l.engine.write(|db| crate::db::daily_backup(db, &data)).unwrap().is_some());
    assert!(l.engine.write(|db| crate::db::daily_backup(db, &data)).unwrap().is_none(), "one per day");
    drop(l.engine);
    let file = data.join("library.db");
    let mut bytes = std::fs::read(&file).unwrap();
    let end = bytes.len();
    bytes[1000..end].fill(0x55);
    std::fs::write(&file, &bytes).unwrap();
    let opened = crate::db::open(&data).unwrap();
    assert!(opened.message.unwrap().contains("backup"));
    assert_eq!(opened.db.query_row("SELECT count(*) FROM files", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    assert!(std::fs::read_dir(&data).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("library-damaged")), "the damaged file is kept");
}

#[test]
fn covers_belong_to_the_right_book_after_a_restore_and_mine_stay() {
    let picture = |shade: u8| { let mut out = std::io::Cursor::new(Vec::new()); image::RgbImage::from_fn(60, 90, |x, y| image::Rgb([shade, (x * 4) as u8, (y * 2) as u8])).write_to(&mut out, image::ImageFormat::Png).unwrap(); out.into_inner() };
    let comic = |path: &Path, shade: u8| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for page in 1..4 { z.start_file(format!("{page}.png"), zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(&picture(shade)).unwrap(); }
        z.finish().unwrap();
    };
    let l = library("covers");
    comic(&l.books.join("Red.cbz"), 250);
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let red = l.one("Red.cbz");
    assert!(red.has_cover && red.own_cover == 0);
    use base64::Engine as _;
    say(&l, serde_json::json!({ "do": "set_cover", "content": red.content, "picture": base64::engine::general_purpose::STANDARD.encode(picture(120)) }));
    assert!(crate::api::answer(&l.engine, serde_json::from_value(serde_json::json!({ "do": "set_cover", "content": red.content, "picture": "bm8=" })).unwrap()).is_err());
    let red = l.one("Red.cbz");
    assert!(red.own_cover > 0);
    let shade = |path: std::path::PathBuf| image::open(path).unwrap().to_rgb8().get_pixel(30, 40)[0] as i32;
    let opened = say(&l, serde_json::json!({ "do": "open", "file": red.file }));
    assert!((shade(opened["cover"].as_str().unwrap().into()) - 120).abs() < 12, "the reader shows my cover too");

    let backup = l.base.join("backup.db");
    say(&l, serde_json::json!({ "do": "backup_now", "path": backup }));
    // Another library uses the same number for another book.
    let other = library("covers-other");
    comic(&other.books.join("Blue.cbz"), 5);
    other.engine.add_root(&other.books, &[]).unwrap();
    other.scan();
    let (data, drives) = (other.base.join("data"), l.drives.clone());
    // Only backups in the library's own folder can be restored.
    std::fs::create_dir_all(data.join("backups")).unwrap();
    std::fs::copy(&backup, data.join("backups/library-1.db")).unwrap();
    let backup = data.join("backups").join("library-1.db");
    assert_eq!(other.one("Blue.cbz").content, red.content);
    say(&other, serde_json::json!({ "do": "restore", "path": backup }));
    drop(other.engine);
    let (engine, message) = Engine::open(&data, Box::new(drives), None).unwrap();
    assert!(message.is_some() && !crate::engine::cover_file(&data, red.content.unwrap(), false).exists(), "the old covers are gone at once");
    engine.scan().unwrap();
    assert!((shade(crate::engine::cover_file(&data, red.content.unwrap(), false)) - 250).abs() < 12, "the cover of the restored book");
    assert!((shade(crate::engine::own_cover_file(&data, red.content.unwrap())) - 120).abs() < 12, "my own picture is in the backup");
    engine.write(|db| Ok(assert!(crate::db::setting(db, crate::db::COVERS_AGAIN).is_none()))).unwrap();
    engine.set_cover(red.content.unwrap(), None).unwrap();
    assert_eq!(engine.read(|db| query::rows(db, &View::default(), 0, 9)).unwrap().rows[0].own_cover, 0);
}

#[test]
fn searches_and_groups() {
    let l = library("groups");
    epub(&l.books.join("ঝড়.epub"), "ঝড়ের রাতে", "হুমায়ূন আহমেদ", 1..=3, "k");
    epub(&l.books.join("P1.epub"), "Road c1-5", "J. K. Rowling", 1..=5, "a");
    epub(&l.books.join("P2.epub"), "Road c11-15", "Rowling, J.K.", 11..=15, "b");
    epub(&l.books.join("V1.epub"), "Sea Vol 1", "Bob Ray", 1..=3, "c");
    epub(&l.books.join("V3.epub"), "Sea Vol 3", "Bob Ray", 1..=3, "d");
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let find = |s: &str| l.engine.read(|db| query::rows(db, &View { search: s.into(), sort: vec!["title".into()], ..Default::default() }, 0, 50)).unwrap().rows.into_iter().map(|r| r.name).collect::<Vec<_>>();
    assert_eq!(find("ঝড়"), ["ঝড়.epub"]);
    assert_eq!(find("author:rowling -title:\"c1\""), ["P2.epub"]);
    assert_eq!(find("sea or ঝড়ের").len(), 3);
    assert_eq!(find("chapters:>4").len(), 2);
    assert_eq!(find("/vol [3-9]/"), ["V3.epub"]);
    let groups = |g: &str| l.engine.read(|db| query::groups(db, &View { groups: vec![g.into()], strict: 0.8, ..Default::default() }, 0, 50)).unwrap().rows;
    let authors = groups("author");
    assert_eq!(authors.iter().map(|g| g.files).collect::<Vec<_>>().iter().sum::<i64>(), 5);
    assert_eq!(authors.len(), 3, "J. K. Rowling is one author");
    assert_eq!(groups("parts").iter().map(|g| (g.files, g.note.as_str())).collect::<Vec<_>>(), [(2, "6–10")]);
    assert_eq!(groups("series").iter().map(|g| (g.files, g.note.as_str())).collect::<Vec<_>>(), [(2, "2")]);
    for g in query::GROUPINGS {
        let list = groups(g);
        for group in list { let n = l.engine.read(|db| query::rows(db, &View { groups: vec![g.to_string()], path: vec![group.key.clone()], strict: 0.8, ..Default::default() }, 0, 50)).unwrap().total; assert_eq!(n, group.files, "{g}: {}", group.key); }
    }
    // Two levels: format, then author.
    let two = View { groups: vec!["format".into(), "author".into()], path: vec!["epub".into()], ..Default::default() };
    assert_eq!(l.engine.read(|db| query::groups(db, &two, 0, 50)).unwrap().rows.len(), 3);
}

#[test]
fn new_files_are_noticed_and_the_screen_can_ask() {
    use crate::api::{answer, Ask};
    let l = library("watch");
    epub(&l.books.join("A.epub"), "Saga", "Ann Lee", 1..=3, "a");
    let ask = |json: serde_json::Value| answer(&l.engine, serde_json::from_value::<Ask>(json).unwrap());
    ask(serde_json::json!({ "do": "add_root", "path": l.books })).unwrap();
    let engine = l.engine.clone();
    let background = std::thread::spawn(move || crate::watch::run(&engine, |_| {}));
    let wait_for = |n: usize| {
        let start = std::time::Instant::now();
        loop {
            let rows = ask(serde_json::json!({ "do": "rows", "view": {}, "offset": 0, "limit": 10 })).unwrap();
            let read = rows["rows"].as_array().unwrap().iter().filter(|r| r["chapters"] == 3).count();
            if read == n { return rows }
            assert!(start.elapsed().as_secs() < 25, "waited too long for {n} books: {rows}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    };
    wait_for(1);
    std::thread::sleep(std::time::Duration::from_millis(500));
    epub(&l.books.join("B.epub"), "Other", "Bob Ray", 1..=3, "b");
    let rows = wait_for(2);
    let file = rows["rows"][0]["file"].as_i64().unwrap();
    ask(serde_json::json!({ "do": "tag", "files": [file], "kind": "tag", "name": " good ", "on": true })).unwrap();
    ask(serde_json::json!({ "do": "set_status", "files": [file], "status": "reading" })).unwrap();
    ask(serde_json::json!({ "do": "edit", "files": [file], "changes": { "title": "My title" } })).unwrap();
    let details = ask(serde_json::json!({ "do": "details", "file": file })).unwrap();
    assert_eq!(details["tags"], serde_json::json!([["tag", "good"]]));
    assert_eq!((&details["row"]["title"], &details["row"]["status"]), (&"My title".into(), &"reading".into()));
    let open = ask(serde_json::json!({ "do": "open", "file": file })).unwrap();
    assert!(std::path::Path::new(open["path"].as_str().unwrap()).is_file());
    // The reader asks by the book's key, Windows by the path.
    let by_key = ask(serde_json::json!({ "do": "open_key", "book_key": open["key"] })).unwrap();
    assert_eq!(by_key["path"], open["path"]);
    assert_eq!(ask(serde_json::json!({ "do": "open_key", "book_key": "unknown" })).unwrap(), serde_json::Value::Null);
    assert_eq!(ask(serde_json::json!({ "do": "find_path", "path": open["path"] })).unwrap(), file);
    assert_eq!(ask(serde_json::json!({ "do": "find_path", "path": l.base.join("else.epub") })).unwrap(), serde_json::Value::Null);
    assert!(ask(serde_json::json!({ "do": "set_setting", "key": "nonsense", "value": "1" })).is_err());
    // A backup, a change after it, and back.
    let saved = l.base.join("mine.db");
    ask(serde_json::json!({ "do": "backup_now", "path": saved })).unwrap();
    assert!(ask(serde_json::json!({ "do": "restore", "path": saved })).is_err(), "only a backup from the list");
    let backup = l.engine.folder.join("backups").join("mine.db");
    ask(serde_json::json!({ "do": "backup_now", "path": backup })).unwrap();
    ask(serde_json::json!({ "do": "edit", "files": [file], "changes": { "title": "After" } })).unwrap();
    ask(serde_json::json!({ "do": "restore", "path": backup })).unwrap();
    let bad = l.engine.folder.join("backups").join("bad.db");
    std::fs::write(&bad, b"nothing").unwrap();
    assert!(ask(serde_json::json!({ "do": "restore", "path": bad })).is_err(), "a damaged backup is refused");
    l.engine.stopping.store(true, std::sync::atomic::Ordering::Relaxed);
    background.join().unwrap();
    let data = l.engine.folder.clone();
    drop(l.engine);
    let opened = crate::db::open(&data).unwrap();
    assert!(opened.message.unwrap().contains("restored"));
    assert_eq!(opened.db.query_row("SELECT count(*) FROM contents WHERE title = 'My title'", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    assert!(crate::db::backups(&data).iter().any(|p| p.to_string_lossy().contains("before-restore")));
}

/// Two devices with the same books, each with its own library.
fn two_devices(name: &str) -> (Library, Library) {
    let (pc, phone) = (library(&format!("{name}-pc")), library(&format!("{name}-phone")));
    for device in [&pc, &phone] {
        epub(&device.books.join("Alpha.epub"), "Alpha", "Ann Lee", 1..=10, "alpha");
        epub(&device.books.join("Alpha old.epub"), "Alpha", "Ann Lee", 1..=6, "old");
        epub(&device.books.join("Beta.epub"), "Beta", "Bob Ray", 1..=5, "beta");
        device.engine.add_root(&device.books, &[]).unwrap();
        device.scan();
    }
    (pc, phone)
}
fn pass(from: &Library, to: &Library) -> serde_json::Value {
    // The whole way of the app: as text, and through the same question that the screen asks.
    let sent = serde_json::to_string(&say(from, serde_json::json!({ "do": "export" }))).unwrap();
    let ask = format!(r#"{{ "do": "import", "data": {sent} }}"#);
    crate::api::answer(&to.engine, serde_json::from_str(&ask).unwrap()).unwrap()
}
fn say(at: &Library, ask: serde_json::Value) -> serde_json::Value { std::thread::sleep(std::time::Duration::from_millis(3)); crate::api::answer(&at.engine, serde_json::from_value(ask).unwrap()).unwrap() }
fn facts(at: &Library) -> serde_json::Value {
    let all = at.engine.read(crate::exchange::export).unwrap();
    serde_json::json!({ "books": all.books, "sessions": all.sessions, "shelves": all.shelves })
}

#[test]
fn changes_on_two_devices_are_merged_without_loss() {
    let (pc, phone) = two_devices("merge");
    let id = |at: &Library, name: &str| at.one(name).file;
    // Read on the PC, rated on the phone, and both tag the same book.
    let read = |at: &Library, chapter: u32, fraction: f64| {
        let key = at.one("Alpha.epub").book_key.unwrap();
        let ended: Vec<_> = (1..chapter).map(|c| serde_json::json!({ "href": format!("c{c}.xhtml") })).collect();
        say(at, serde_json::json!({ "do": "save_progress", "book_key": key, "position": { "place": format!("epubcfi({chapter})"), "fraction": fraction, "href": format!("c{chapter}.xhtml"), "seconds": 60, "ended": ended } }))
    };
    read(&pc, 4, 0.35);
    say(&phone, serde_json::json!({ "do": "rate", "files": [id(&phone, "Alpha.epub")], "rating": 9 }));
    say(&phone, serde_json::json!({ "do": "tag", "files": [id(&phone, "Alpha.epub")], "kind": "tag", "name": "রহস্য", "on": true }));
    say(&pc, serde_json::json!({ "do": "tag", "files": [id(&pc, "Alpha.epub")], "kind": "tag", "name": "best", "on": true }));
    say(&pc, serde_json::json!({ "do": "edit", "files": [id(&pc, "Beta.epub")], "changes": { "title": "Beta, corrected" } }));
    say(&phone, serde_json::json!({ "do": "save_shelf", "id": null, "name": "Phone shelf", "view": {} }));
    let (a, b) = (phone.one("Alpha.epub").content.unwrap(), phone.one("Beta.epub").content.unwrap());
    say(&phone, serde_json::json!({ "do": "decide", "a": a, "b": b, "decision": "not" }));
    read(&phone, 2, 0.12);
    read(&pc, 6, 0.55);

    pass(&pc, &phone);
    pass(&phone, &pc);
    assert_eq!(facts(&pc), facts(&phone), "both devices know the same");
    let row = phone.one("Alpha.epub");
    assert_eq!((row.fraction, row.rating), (0.55, Some(9)), "the later place and the rating");
    let tags = say(&pc, serde_json::json!({ "do": "details", "file": id(&pc, "Alpha.epub") }))["tags"].to_string();
    assert!(tags.contains("best") && tags.contains("রহস্য"), "{tags}");
    assert_eq!(phone.one("Beta.epub").title, "Beta, corrected");
    assert_eq!(say(&pc, serde_json::json!({ "do": "shelves" }))[0]["name"], "Phone shelf");
    // 60 seconds three times: two on the PC and one on the phone, on both devices.
    for device in [&pc, &phone] { assert_eq!(say(device, serde_json::json!({ "do": "statistics" }))["seconds"], 180) }
    // Doing it again changes nothing.
    assert_eq!((pass(&pc, &phone)["changed"].as_i64(), pass(&phone, &pc)["changed"].as_i64()), (Some(0), Some(0)));

    // Taking something away is a change too, and must not come back.
    say(&pc, serde_json::json!({ "do": "tag", "files": [id(&pc, "Alpha.epub")], "kind": "tag", "name": "best", "on": false }));
    say(&phone, serde_json::json!({ "do": "rate", "files": [id(&phone, "Alpha.epub")], "rating": null }));
    let shelf = say(&pc, serde_json::json!({ "do": "shelves" }))[0]["id"].clone();
    say(&pc, serde_json::json!({ "do": "delete_shelf", "id": shelf }));
    pass(&phone, &pc);
    pass(&pc, &phone);
    assert_eq!(facts(&pc), facts(&phone));
    assert_eq!(phone.one("Alpha.epub").rating, None);
    assert_eq!(say(&phone, serde_json::json!({ "do": "shelves" })), serde_json::json!([]));
    assert!(!say(&phone, serde_json::json!({ "do": "details", "file": id(&phone, "Alpha.epub") }))["tags"].to_string().contains("best"));
}

#[test]
fn facts_about_a_missing_book_wait_until_it_arrives() {
    let (pc, _) = two_devices("arrive");
    let phone = library("arrive-later");
    phone.engine.add_root(&phone.books, &[]).unwrap();
    let file = pc.one("Alpha.epub");
    say(&pc, serde_json::json!({ "do": "rate", "files": [file.file], "rating": 8 }));
    say(&pc, serde_json::json!({ "do": "set_status", "files": [file.file], "status": "hold" }));
    say(&pc, serde_json::json!({ "do": "decide", "a": file.content, "b": pc.one("Beta.epub").content, "decision": "not" }));
    assert_eq!(pass(&pc, &phone)["waiting"].as_i64().unwrap(), pc.engine.read(crate::exchange::export).unwrap().books.len() as i64);
    // The first book comes, later the second one. A third device would get everything meanwhile.
    std::fs::copy(pc.books.join("Alpha.epub"), phone.books.join("My Alpha.epub")).unwrap();
    phone.scan();
    let row = phone.one("My Alpha.epub");
    assert_eq!((row.rating, row.status.as_str()), (Some(8), "hold"));
    std::fs::copy(pc.books.join("Beta.epub"), phone.books.join("Beta.epub")).unwrap();
    phone.scan();
    assert_eq!(facts(&pc)["books"], facts(&phone)["books"]);
    let decided: i64 = phone.engine.read(|db| db.query_row("SELECT count(*) FROM matches WHERE decision = 'not'", [], |r| r.get(0)).map_err(|e| e.to_string())).unwrap();
    assert_eq!(decided, 1);
}

#[test]
fn damaged_or_wrong_data_changes_nothing() {
    let (pc, phone) = two_devices("wrong");
    say(&pc, serde_json::json!({ "do": "rate", "files": [pc.one("Alpha.epub").file], "rating": 8 }));
    let good = pc.engine.read(crate::exchange::export).unwrap();
    let refuse = |change: &dyn Fn(&mut crate::exchange::Exchange)| {
        let mut bad = good.clone();
        change(&mut bad);
        phone.engine.write(|db| crate::exchange::import(db, &bad)).unwrap_err()
    };
    assert!(refuse(&|b| b.kind = "something".into()).contains("not from MyShelf"));
    assert!(refuse(&|b| b.version = 99).contains("newer version"));
    assert!(refuse(&|b| { let book = b.books.values_mut().next().unwrap(); book.facts.insert("rating".into(), (serde_json::json!(1), i64::MAX)); }).contains("clocks"));
    assert!(refuse(&|b| { b.sessions.push(crate::exchange::Session { device: "x".into(), day: "x".into(), book: "x".into(), seconds: 5, chapters: 0 }) }).contains("damaged"));
    assert_eq!(phone.one("Alpha.epub").rating, None, "nothing was taken over");
}

#[test]
fn search_inside_books_is_off_until_i_switch_it_on() {
    let l = library("text-search");
    epub(&l.books.join("One.epub"), "One", "A", 1..=3, "alpha");
    epub(&l.books.join("Two.epub"), "Two", "B", 1..=2, "beta");
    std::fs::copy(l.books.join("Two.epub"), l.books.join("Two again.epub")).unwrap();
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let ask = |query: &str, view: serde_json::Value| crate::api::answer(&l.engine, serde_json::from_value(serde_json::json!({ "do": "text_search", "query": query, "how": "contains", "view": view })).unwrap());
    assert!(ask("alpha", serde_json::json!({})).unwrap_err().contains("switched off"));
    assert!(!crate::fulltext::file(&l.engine.folder).exists());

    say(&l, serde_json::json!({ "do": "text_switch", "on": true }));
    l.scan();
    let status = say(&l, serde_json::json!({ "do": "text_status" }));
    assert_eq!((status["done"].as_i64(), status["total"].as_i64()), (Some(2), Some(2)));
    let found = ask("beta", serde_json::json!({})).unwrap();
    assert_eq!(found["books"].as_array().unwrap().len(), 1, "two identical files are one result");
    assert_eq!(found["books"][0]["parts"], 2);
    assert_eq!(found["books"][0]["hits"][0]["title"], "Chapter 1");
    assert_eq!(found["books"][0]["hits"][0]["place"], "c1.xhtml");
    assert_eq!(ask("beta", serde_json::json!({ "search": "author:A" })).unwrap()["books"].as_array().unwrap().len(), 0, "only the books of the current list");

    std::fs::remove_file(l.books.join("One.epub")).unwrap();
    l.scan();
    assert_eq!(ask("alpha", serde_json::json!({})).unwrap()["books"].as_array().unwrap().len(), 0, "a deleted book is not found");

    say(&l, serde_json::json!({ "do": "text_switch", "on": false }));
    assert!(!crate::fulltext::file(&l.engine.folder).exists(), "switching off gives the space back");
}

#[test]
fn a_zip_with_books_is_shown_and_its_books_can_be_opened() {
    let l = library("zip-library");
    epub(&l.base.join("disk").join("source.epub"), "Inside", "A", 1..=2, "zip");
    let mut z = zip::ZipWriter::new(std::fs::File::create(l.books.join("Pack.zip")).unwrap());
    z.start_file("novels/Inside.epub", zip::write::SimpleFileOptions::default()).unwrap();
    z.write_all(&std::fs::read(l.base.join("disk").join("source.epub")).unwrap()).unwrap();
    z.finish().unwrap();
    std::fs::write(l.books.join("Broken.zip"), b"PK but nothing else").unwrap();
    l.engine.add_root(&l.books, &[]).unwrap();
    // The app's own folder is on a drive too.
    l.drives.connect("app", &l.engine.folder, false);
    l.scan();
    assert_eq!(l.rows().iter().map(|r| (r.name.as_str(), r.format.as_str())).collect::<Vec<_>>(), [("Pack.zip", "zip")]);
    let zip = l.one("Pack.zip").file;
    let list = say(&l, serde_json::json!({ "do": "inside", "file": zip }));
    let made = say(&l, serde_json::json!({ "do": "unpack", "file": zip, "numbers": [list[0]["number"]] }));
    let opened = say(&l, serde_json::json!({ "do": "open", "file": made[0] }));
    assert!(opened["path"].as_str().unwrap().replace('\\', "/").ends_with("unpacked/Pack/Inside.epub"), "{opened}");
    l.engine.scan().unwrap();
    assert_eq!(l.one("Inside.epub").title, "Inside");
    assert_eq!(l.rows().len(), 2);
}

#[test]
fn a_bundle_brings_books_and_groups_to_another_device() {
    let pc = library("bundle-pc");
    epub(&pc.books.join("One.epub"), "One", "A", 1..=2, "one");
    std::fs::copy(pc.books.join("One.epub"), pc.books.join("One copy.epub")).unwrap();
    epub(&pc.books.join("sub/One.epub"), "Two", "B", 1..=2, "two");
    std::fs::write(pc.books.join("Plain.txt"), "Chapter 1\nA text about nothing that is long enough to be a book.\n".repeat(20)).unwrap();
    epub(&pc.books.join("Secret.epub"), "Secret", "C", 1..=2, "secret");
    pc.engine.add_root(&pc.books, &[]).unwrap();
    pc.scan();
    let all: Vec<i64> = pc.rows().iter().map(|r| r.file).collect();
    say(&pc, serde_json::json!({ "do": "tag", "files": all, "kind": "group", "name": "Holiday", "on": true }));
    let some: Vec<i64> = pc.rows().iter().filter(|r| r.title != "Secret").map(|r| r.file).collect();
    let made = say(&pc, serde_json::json!({ "do": "bundle", "files": some, "folder": pc.base, "name": "For my phone" }));
    let made = std::path::PathBuf::from(made.as_str().unwrap());
    assert!(crate::api::answer(&pc.engine, serde_json::from_value(serde_json::json!({ "do": "bundle", "files": some, "folder": pc.base, "name": "For my phone" })).unwrap()).is_err(), "an existing file is never replaced");
    assert!(crate::api::answer(&pc.engine, serde_json::from_value(serde_json::json!({ "do": "bundle", "files": some, "folder": pc.base, "name": "../away" })).unwrap()).is_err());
    let inside = crate::archive::facts(&made).unwrap().unwrap();
    assert!(inside.books.len() == 3 && inside.books.values().all(|b| b.title != "Secret"), "nothing about books that I did not choose");

    let phone = library("bundle-phone");
    std::fs::copy(&made, phone.books.join("Bundle.zip")).unwrap();
    phone.engine.add_root(&phone.books, &[]).unwrap();
    phone.drives.connect("app", &phone.engine.folder, false);
    phone.scan();
    let zip = phone.one("Bundle.zip").file;
    let list = say(&phone, serde_json::json!({ "do": "inside", "file": zip }));
    let numbers: Vec<_> = list.as_array().unwrap().iter().map(|b| b["number"].clone()).collect();
    assert_eq!(numbers.len(), 3, "{list}");
    say(&phone, serde_json::json!({ "do": "unpack", "file": zip, "numbers": numbers }));
    phone.engine.scan().unwrap();
    let holiday = say(&phone, serde_json::json!({ "do": "rows", "view": { "search": "group:Holiday" }, "offset": 0, "limit": 50 }));
    let mut titles: Vec<_> = holiday["rows"].as_array().unwrap().iter().map(|r| r["title"].as_str().unwrap().to_string()).collect();
    titles.sort();
    assert_eq!(titles, ["One", "Plain", "Two"], "{holiday}");
}

#[test]
fn a_foreign_zip_cannot_change_what_i_know_about_my_books() {
    let l = library("foreign-zip");
    epub(&l.books.join("Mine.epub"), "Mine", "A", 1..=2, "mine");
    l.engine.add_root(&l.books, &[]).unwrap();
    l.drives.connect("app", &l.engine.folder, false);
    l.scan();
    let mine = l.one("Mine.epub").file;
    say(&l, serde_json::json!({ "do": "rate", "files": [mine], "rating": 5 }));
    // The ZIP claims to know better, with a later time, and brings a shelf and another copy of my book.
    let mut facts = l.engine.read(crate::exchange::export).unwrap();
    for book in facts.books.values_mut() { book.facts.insert("rating".into(), (serde_json::json!(1), crate::db::now() + 3_600_000)); }
    facts.shelves.push(serde_json::from_value(serde_json::json!({ "uid": "evil", "name": "Evil", "view": {}, "place": 1.0, "hidden": false, "changed": crate::db::now(), "gone": false })).unwrap());
    epub(&l.base.join("New.epub"), "New", "B", 1..=2, "new");
    // It also says that the new book and mine are the same novel, and that the new one is the best copy.
    let key = |name: &std::path::Path| crate::disk::reader_key(name).unwrap();
    let later = crate::db::now() + 3_600_000;
    let mut new = crate::exchange::Book::default();
    new.facts.insert("rating".into(), (serde_json::json!(8), later));
    new.facts.insert("main".into(), (serde_json::json!(true), later));
    new.facts.insert(format!("match:{}", key(&l.books.join("Mine.epub"))), (serde_json::json!("same"), later));
    facts.books.insert(key(&l.base.join("New.epub")), new);
    std::fs::copy(l.books.join("Mine.epub"), l.base.join("Again.epub")).unwrap();
    crate::archive::bundle(&[l.base.join("New.epub"), l.base.join("Again.epub")], &facts, &l.books.join("Foreign.zip")).unwrap();
    l.scan();
    let zip = l.one("Foreign.zip").file;
    let list = say(&l, serde_json::json!({ "do": "inside", "file": zip }));
    let numbers: Vec<_> = list.as_array().unwrap().iter().map(|b| b["number"].clone()).collect();
    assert_eq!(numbers.len(), 2);
    say(&l, serde_json::json!({ "do": "unpack", "file": zip, "numbers": numbers }));
    l.engine.scan().unwrap();
    assert_eq!(say(&l, serde_json::json!({ "do": "files", "files": [mine] }))[0]["rating"], 5, "my rating stays");
    assert_eq!(say(&l, serde_json::json!({ "do": "shelves" })).as_array().unwrap().iter().filter(|s| s["name"] == "Evil").count(), 0);
    let new = l.one("New.epub").file;
    assert_eq!(say(&l, serde_json::json!({ "do": "files", "files": [new] }))[0]["rating"], 8, "what it says about its own new book counts");
    let work = |file: i64| l.engine.read(|db| db.query_row("SELECT c.work FROM files f JOIN contents c ON c.id = f.content WHERE f.id = ?", [file], |r| r.get::<_, i64>(0)).map_err(crate::db::text)).unwrap();
    assert_ne!(work(new), work(mine), "it cannot put its book into the group of mine");
}

#[test]
fn a_book_that_stopped_the_app_twice_is_not_read_for_the_search_again() {
    let l = library("text-crash");
    for name in ["Good", "Bad"] { epub(&l.books.join(format!("{name}.epub")), name, "A", 1..=2, &format!("{name}word")); }
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    // What the start of the app finds after two crashes while this book was read.
    l.engine.write(|db| db.execute("UPDATE files SET tries = 2 WHERE name = 'Bad.epub'", []).map_err(crate::db::text)).unwrap();
    say(&l, serde_json::json!({ "do": "text_switch", "on": true }));
    l.scan();
    let db = crate::fulltext::open(&l.engine.folder).unwrap();
    let parts = |name: &str| { let id: i64 = l.engine.read(|db| db.query_row("SELECT content FROM files WHERE name = ?", [name], |r| r.get(0)).map_err(crate::db::text)).unwrap(); db.query_row("SELECT count(*) FROM parts WHERE content = ?", [id], |r| r.get::<_, i64>(0)).unwrap() };
    assert!(parts("Good.epub") > 0);
    assert_eq!(parts("Bad.epub"), 0);
    let status = say(&l, serde_json::json!({ "do": "text_status" }));
    assert_eq!(status["done"], status["total"], "it does not wait for the book forever");
    let marked: i64 = l.engine.read(|db| db.query_row("SELECT count(*) FROM files WHERE reading = 1", [], |r| r.get(0)).map_err(crate::db::text)).unwrap();
    assert_eq!(marked, 0);
}

#[test]
fn other_formats_have_chapters_and_open_as_a_copy() {
    let l = library("other-formats");
    let words = "The old house stood on the hill and nobody had lived there for many years. ".repeat(5);
    let book = format!("Chapter 1\n{words}\nChapter 2\n{words}\n");
    std::fs::write(l.books.join("House.txt"), &book).unwrap();
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let row = l.one("House.txt");
    assert_eq!((row.format.as_str(), row.chapters, row.health.as_str()), ("txt", 2, "ok"));
    let opened = say(&l, serde_json::json!({ "do": "open", "file": row.file }));
    let copy = std::path::PathBuf::from(opened["path"].as_str().unwrap());
    assert!(copy.starts_with(l.engine.folder.join("converted")) && opened["format"] == "epub", "{opened}");
    let first = std::fs::metadata(&copy).unwrap().modified().unwrap();
    let again = say(&l, serde_json::json!({ "do": "open_key", "book_key": opened["key"] }));
    assert_eq!((again["path"].clone(), std::fs::metadata(&copy).unwrap().modified().unwrap()), (opened["path"].clone(), first), "the copy is used again");
    assert_eq!(std::fs::read_to_string(l.books.join("House.txt")).unwrap(), book, "the file is only read");
    say(&l, serde_json::json!({ "do": "save_progress", "book_key": opened["key"], "position": { "fraction": 0.6, "href": "text/2.xhtml" } }));
    assert_eq!(l.one("House.txt").chapter, Some(1));
}

#[test]
fn notebook_finds_books_with_notes_or_reviews() {
    let l = library("notebook");
    for name in ["One", "Two", "Three"] { std::fs::write(l.books.join(format!("{name}.txt")), format!("Chapter 1\nThis is the story of {name}. ").repeat(20)).unwrap(); }
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let (one, two) = (l.one("One.txt"), l.one("Two.txt"));
    say(&l, serde_json::json!({ "do": "review", "content": two.content, "review": "Good \"book\"" }));
    let found = say(&l, serde_json::json!({ "do": "notebook", "keys": [one.book_key, "nobody's"] }));
    let mut names: Vec<_> = found.as_array().unwrap().iter().map(|f| (f["row"]["name"].as_str().unwrap(), f["review"].as_str().unwrap())).collect();
    names.sort();
    assert_eq!(names, [("One.txt", ""), ("Two.txt", "Good \"book\"")]);
}

#[test]
fn own_columns_group_filter_and_travel() {
    let l = library("columns");
    for name in ["One", "Two", "Three"] { std::fs::write(l.books.join(format!("{name}.txt")), format!("Chapter 1\nThis is the story of {name}. ").repeat(20)).unwrap(); }
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let id = |n: &str| l.one(&format!("{n}.txt")).file;
    let set = |files: Vec<i64>, name: &str, value: &str| say(&l, serde_json::json!({ "do": "column", "files": files, "name": name, "value": value }));
    set(vec![id("One"), id("Two")], "Lent to", "Rafi");
    set(vec![id("Two")], "Lent to", "Mina");
    set(vec![id("Two")], "Shelf_mark", "50%");
    let found = |search: &str| { let mut v: Vec<String> = say(&l, serde_json::json!({ "do": "rows", "view": { "search": search }, "offset": 0, "limit": 10 }))["rows"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap().replace(".txt", "")).collect(); v.sort(); v.join(" ") };
    assert_eq!((found("#lent_to:mina"), found("#lent_to:Rafi"), found("-#lent_to:rafi"), found("#shelf_mark:0%")), ("Two".into(), "One".into(), "Three Two".into(), "Two".into()));
    let groups = say(&l, serde_json::json!({ "do": "groups", "view": { "groups": ["column:Lent to", "column:Shelf_mark"] }, "offset": 0, "limit": 10 }));
    let mut keys: Vec<String> = groups["rows"].as_array().unwrap_or_else(|| panic!("{groups}")).iter().map(|g| g["key"].as_str().unwrap().into()).collect();
    keys.sort();
    assert_eq!(keys, ["", "Mina", "Rafi"]);
    let inside = say(&l, serde_json::json!({ "do": "rows", "view": { "groups": ["column:Lent to", "column:Shelf_mark"], "path": ["Mina", "50%"] }, "offset": 0, "limit": 10 }));
    assert_eq!(inside["rows"].as_array().unwrap().len(), 1);
    set(vec![id("One"), id("Two")], "Lent to", "");
    assert_eq!(found("#lent_to:mina or #lent_to:rafi"), "");
    assert!(crate::api::answer(&l.engine, serde_json::from_value(serde_json::json!({ "do": "column", "files": [], "name": "a:b", "value": "x" })).unwrap()).is_err());
}

#[test]
fn calibre_columns_come_from_the_file_until_i_write_my_own() {
    let l = library("calibre-columns");
    let path = l.books.join("Cal.epub");
    let write = |genre: &str| {
        epub(&path, "Cal", "Ann", 1..4, "cal");
        let mut old = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for i in 0..old.len() {
            let mut entry = old.by_index(i).unwrap();
            let mut data = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut data).unwrap();
            let name = entry.name().unwrap().to_string();
            if name == "c.opf" { data = String::from_utf8(data).unwrap().replace("</metadata>", &format!(r##"<meta name="calibre:user_metadata:#genre" content="{{&quot;name&quot;: &quot;Genre&quot;, &quot;#value#&quot;: [&quot;{genre}&quot;, &quot;Sea&quot;]}}"/><meta property="calibre:user_metadata">{{"#owned": {{"name": "Owned", "#value#": true}}, "#empty": {{"name": "Empty", "#value#": null}}}}</meta></metadata>"##)).into_bytes() }
            out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut out, &data).unwrap();
        }
        std::fs::write(&path, out.finish().unwrap().into_inner()).unwrap();
    };
    write("Opera");
    l.engine.add_root(&l.books, &[]).unwrap();
    l.scan();
    let columns = || { let d = say(&l, serde_json::json!({ "do": "details", "file": l.one("Cal.epub").file })); let mut v: Vec<String> = d["tags"].as_array().unwrap().iter().filter(|t| t[0] == "column").map(|t| t[1].as_str().unwrap().into()).collect(); v.sort(); v };
    assert_eq!(columns(), ["Genre: Opera", "Genre: Sea", "Owned: yes"]);
    assert!(!facts(&l).to_string().contains("\"tag:column:Genre: Opera\":[true,1"), "words of the file have no time");
    say(&l, serde_json::json!({ "do": "column", "files": [l.one("Cal.epub").file], "name": "Genre", "value": "Mine" }));
    assert_eq!(columns(), ["Genre: Mine", "Owned: yes"]);
}

#[test]
fn light_mode_reads_one_book_at_a_time_and_keeps_less_in_memory() {
    use std::sync::atomic::Ordering::Relaxed;
    let at = library("light");
    let cache = || at.engine.read(|db| db.query_row("PRAGMA cache_size", [], |r| r.get::<_, i64>(0)).map_err(|e| e.to_string())).unwrap();
    let set = |mode: &str| { say(&at, serde_json::json!({ "do": "set_setting", "key": "light", "value": mode })); say(&at, serde_json::json!({ "do": "light" })) };
    say(&at, serde_json::json!({ "do": "set_setting", "key": "readers", "value": "4" }));
    let on = set("on");
    assert_eq!((on["on"].as_bool(), at.engine.readers.load(Relaxed), cache()), (Some(true), 1, -8_000));
    let off = set("off");
    assert_eq!((off["on"].as_bool(), at.engine.readers.load(Relaxed), cache()), (Some(false), 4, crate::db::CACHE));
    let auto = set("auto");
    assert_eq!(auto["on"], auto["weak"], "automatic follows the device");
}
