//! Writes what was read from a book into the database.

use crate::db::{now, text, Result};
use crate::info::{BookInfo, Chapter};
use crate::names::{author_key, clean_file_name, clean_title, fold, split_authors};
use rusqlite::{params, Connection, OptionalExtension};
use std::io::{Read, Write};

pub fn pack(bytes: &[u8]) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    // Writing into memory cannot fail.
    z.write_all(bytes).expect("memory");
    z.finish().expect("memory")
}
pub fn unpack(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    match flate2::read::ZlibDecoder::new(bytes).take(64 << 20).read_to_end(&mut out) { Ok(_) => out, Err(_) => Vec::new() }
}
pub fn chapters(db: &Connection, content: i64) -> Result<Vec<Chapter>> {
    let blob: Option<Vec<u8>> = db.prepare_cached("SELECT chapter_list FROM contents WHERE id = ?").map_err(text)?.query_row([content], |r| r.get(0)).optional().map_err(text)?.flatten();
    Ok(blob.and_then(|b| serde_json::from_slice(&unpack(&b)).ok()).unwrap_or_default())
}

/// Details from the file, corrected by me. My corrections always win.
struct Shown { title: String, guessed: bool, authors: Vec<String>, series: String, volume: Option<String>, language: String, key: String, series_key: String, copy_mark: Option<u32> }

fn shown(info: &BookInfo, file_name: &str, edits: &serde_json::Value) -> Shown {
    let edit = |k: &str| edits.get(k).and_then(|v| v.as_str()).map(|s| s.trim().to_string());
    let from_file = clean_file_name(file_name, info.authors.first().map(String::as_str));
    let guessed = edit("title").is_none() && info.title.is_empty();
    let raw = edit("title").unwrap_or_else(|| if info.title.is_empty() { file_name.rsplit_once('.').map_or(file_name, |x| x.0).to_string() } else { info.title.clone() });
    let name = if guessed { from_file.clone() } else { clean_title(&raw) };
    let authors = match edit("author") { Some(a) => split_authors(&a), None if info.authors.is_empty() => from_file.author.iter().cloned().collect(), None => info.authors.clone() };
    let series = edit("series").unwrap_or_else(|| info.series.clone());
    let index = info.series_index.filter(|_| !series.is_empty()).map(|i| if i.fract() == 0.0 { format!("{i:.0}") } else { i.to_string() });
    // The file name counts only if it talks about the same book ("Novel Vol 2.epub" with the title "Novel").
    let volume = match edit("volume") { Some(v) => Some(v).filter(|v| !v.is_empty()), None => name.volume.clone().or(index).or(from_file.volume.filter(|_| from_file.series_key == name.series_key)) };
    let series = if series.is_empty() && name.volume.is_some() { name.series.clone() } else { series };
    Shown { title: if guessed { name.title.clone() } else { raw }, guessed, authors, series, volume, language: edit("language").unwrap_or_else(|| info.language.clone()), key: name.key, series_key: name.series_key, copy_mark: name.copy_mark }
}

/// What identifies the content of a file.
pub struct Identity { pub fingerprint: String, pub sha256: Option<String>, pub reader_key: String, pub size: u64 }

/// Saves a book that was read for the first time and returns its number.
pub fn save(db: &Connection, who: &Identity, info: &BookInfo, file_name: &str) -> Result<i64> {
    // Two different books may have the same reader key, because it covers only parts of the file. Then the second one gets its own.
    let taken: bool = db.prepare_cached("SELECT EXISTS (SELECT 1 FROM contents WHERE book_key = ?)").map_err(text)?.query_row([&who.reader_key], |r| r.get(0)).map_err(text)?;
    let key = if taken { crate::disk::hex(&<md5::Md5 as md5::Digest>::digest(format!("{}{}{}", who.fingerprint, who.sha256.as_deref().unwrap_or(""), who.size))) } else { who.reader_key.clone() };
    db.prepare_cached("INSERT INTO contents (fingerprint, sha256, book_key, size, format, health, title, title_key, read_at) VALUES (?, ?, ?, ?, '', '', '', '', 0)").map_err(text)?
        .execute(params![who.fingerprint, who.sha256, key, who.size as i64]).map_err(text)?;
    let id = db.last_insert_rowid();
    write_details(db, id, info, file_name)?;
    crate::exchange::arrived(db, id)?;
    Ok(id)
}

/// Fills in all details, for a new book, after reading it again, or after a correction.
pub fn write_details(db: &Connection, id: i64, info: &BookInfo, file_name: &str) -> Result<()> {
    let edits: String = db.prepare_cached("SELECT edits FROM contents WHERE id = ?").map_err(text)?.query_row([id], |r| r.get(0)).map_err(text)?;
    let s = shown(info, file_name, &serde_json::from_str(&edits).unwrap_or_default());
    let keys: Vec<(String, &String)> = s.authors.iter().map(|a| (author_key(a), a)).filter(|a| !a.0.is_empty()).collect();
    let numbers: std::collections::BTreeSet<u32> = info.main_chapters().filter_map(|c| c.number).collect();
    let count = if numbers.is_empty() { info.main_chapters().count() } else { numbers.len() + info.main_chapters().filter(|c| c.number.is_none()).count() };
    let health = serde_json::to_value(info.health).map_err(text)?;
    let marks: Vec<u8> = info.marks.iter().flat_map(|m| m.to_le_bytes()).collect();
    let mut rest = info.clone();
    let list = pack(&serde_json::to_vec(&std::mem::take(&mut rest.chapters)).map_err(text)?);
    rest.marks.clear();
    db.prepare_cached("UPDATE contents SET format = ?2, health = ?3, reason = ?4, title = ?5, title_key = ?6, title_guessed = ?7, copy_mark = ?8, series = ?9, series_key = ?10, volume = ?11, volume_sort = ?12,
        author = ?13, author_key = ?14, language = ?15, publisher = ?16, identifier = ?17, description = ?18, published = ?19, pages = ?20, words = ?21, characters = ?22, chapters = ?23, first_chapter = ?24, last_chapter = ?25,
        detected = ?26, has_toc = ?27, images = ?28, image_width = ?29, image_height = ?30, has_audio = ?31, has_video = ?32, scanned = ?33, text_reliable = ?34, has_cover = ?35, cover_mark = ?36, text_marks = ?37, chapter_list = ?38, info = ?39, read_at = ?40 WHERE id = ?1").map_err(text)?
        .execute(params![id, info.format, health.as_str(), info.reason, s.title, s.key, s.guessed, s.copy_mark, s.series, s.series_key, s.volume, s.volume.as_ref().and_then(|v| v.parse::<f64>().ok()),
            keys.iter().map(|a| a.1.as_str()).collect::<Vec<_>>().join(", "), keys.first().map(|a| a.0.as_str()).unwrap_or(""), language(&s.language), info.publisher, info.identifier, info.description, info.published, info.pages, info.words, info.characters as i64, count as i64, numbers.first(), numbers.last(),
            info.detected, info.has_toc, info.images, info.largest_image.map(|i| i.0), info.largest_image.map(|i| i.1), info.has_audio, info.has_video, info.scanned, info.text_reliable, info.has_cover, info.cover_mark, marks, list, pack(&serde_json::to_vec(&rest).map_err(text)?), now()]).map_err(text)?;
    db.prepare_cached("DELETE FROM content_authors WHERE content = ?").map_err(text)?.execute([id]).map_err(text)?;
    for (i, (key, name)) in keys.iter().enumerate() {
        db.prepare_cached("INSERT OR IGNORE INTO content_authors VALUES (?, ?, ?)").map_err(text)?.execute(params![id, author(db, key, name)?, i as i64]).map_err(text)?;
    }
    db.prepare_cached("DELETE FROM tags WHERE content = ? AND kind = 'subject'").map_err(text)?.execute([id]).map_err(text)?;
    for column in &info.columns {
        // What I wrote myself in this column counts more than what the file says.
        let name = format!("{}: ", column.split(": ").next().unwrap_or_default());
        let mine: bool = db.prepare_cached("SELECT EXISTS (SELECT 1 FROM marked WHERE content = ?1 AND substr(field, 1, length(?2)) = ?2)").map_err(text)?.query_row(params![id, format!("tag:column:{name}")], |r| r.get(0)).map_err(text)?;
        if mine { continue }
        db.prepare_cached("INSERT OR IGNORE INTO tags VALUES (?, 'column', ?)").map_err(text)?.execute(params![id, column]).map_err(text)?;
        // The file's own words are no decision of mine, so they have no time.
        db.prepare_cached("DELETE FROM marked WHERE content = ? AND field = ?").map_err(text)?.execute(params![id, format!("tag:column:{column}")]).map_err(text)?;
    }
    for subject in info.subjects.iter().take(30) { db.prepare_cached("INSERT OR IGNORE INTO tags VALUES (?, 'subject', ?)").map_err(text)?.execute(params![id, subject]).map_err(text)?; }
    crate::matching::place(db, id)?;
    index(db, id)
}

/// Spelling variants of one author get one entry ("J. R. R. Tolkien", "John Tolkien").
fn author(db: &Connection, key: &str, name: &str) -> Result<i64> {
    if let Some(id) = db.prepare_cached("SELECT id FROM authors WHERE key = ?").map_err(text)?.query_row([key], |r| r.get(0)).optional().map_err(text)? { return Ok(id) }
    db.prepare_cached("INSERT INTO authors (key, name) VALUES (?, ?)").map_err(text)?.execute(params![key, name]).map_err(text)?;
    Ok(db.last_insert_rowid())
}

fn language(code: &str) -> String {
    let short = code.split(['-', '_']).next().unwrap_or("").to_lowercase();
    match short.as_str() { "eng" | "english" => "en".into(), "ben" | "bengali" | "bangla" => "bn".into(), "und" | "unknown" | "mul" => String::new(), _ => short }
}

/// Refreshes the search entries of all files with this content.
pub fn index(db: &Connection, content: i64) -> Result<()> {
    db.prepare_cached("DELETE FROM search WHERE rowid IN (SELECT id FROM files WHERE content = ?)").map_err(text)?.execute([content]).map_err(text)?;
    db.prepare_cached("INSERT INTO search (rowid, title, author, file, series) SELECT f.id, c.title, c.author, f.name, c.series FROM files f JOIN contents c ON c.id = f.content WHERE c.id = ?").map_err(text)?.execute([content]).map_err(text).map(|_| ())
}

/// Connects a file with its content. If the file had another content before, the reading place goes along.
pub fn attach(db: &Connection, file: i64, content: i64, fingerprint: &str) -> Result<()> {
    let (old, stale, path, root): (Option<i64>, bool, String, i64) = db.prepare_cached("SELECT content, stale, path, root FROM files WHERE id = ?").map_err(text)?.query_row([file], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(text)?;
    db.prepare_cached("UPDATE files SET content = ?, fingerprint = ?, stale = 0, reading = 0, tries = 0, problem = '', badge = CASE WHEN ? THEN 'updated' ELSE badge END WHERE id = ?").map_err(text)?.execute(params![content, fingerprint, stale && old != Some(content), file]).map_err(text)?;
    if let Some(old) = old.filter(|o| stale && *o != content) {
        let numbers = |id: i64| db.query_row("SELECT chapters, words, size FROM contents WHERE id = ?", [id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))).map_err(text);
        let (before, after) = (numbers(old)?, numbers(content)?);
        crate::scan::log(db, now(), "changed", Some(file), Some(root), &path, "", &serde_json::json!({ "chapters": [before.0, after.0], "words": [before.1, after.1], "size": [before.2, after.2] }))?;
        crate::progress::carry_over(db, old, content)?;
        // What I said about the old version is also true for the new one.
        db.execute("UPDATE contents SET edits = o.edits, rating = o.rating, review = o.review, quality = o.quality, favourite = o.favourite FROM (SELECT * FROM contents WHERE id = ?1) o WHERE contents.id = ?2 AND contents.edits = '{}'", params![old, content]).map_err(text)?;
        db.execute("INSERT OR IGNORE INTO tags SELECT ?2, kind, name FROM tags WHERE content = ?1 AND kind <> 'subject'", params![old, content]).map_err(text)?;
        refresh(db, content)?;
    }
    index(db, content)
}

/// Writes the details again from what was read, after a correction.
pub fn refresh(db: &Connection, content: i64) -> Result<()> {
    let (info, list, marks): (Vec<u8>, Vec<u8>, Vec<u8>) = db.query_row("SELECT info, chapter_list, text_marks FROM contents WHERE id = ?", [content], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(text)?;
    let mut info: BookInfo = serde_json::from_slice(&unpack(&info)).map_err(text)?;
    info.chapters = serde_json::from_slice(&unpack(&list)).map_err(text)?;
    info.marks = marks.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap_or_default())).collect();
    let name: String = db.query_row("SELECT name FROM files WHERE content = ? ORDER BY id LIMIT 1", [content], |r| r.get(0)).optional().map_err(text)?.unwrap_or_default();
    write_details(db, content, &info, &name)
}

/// Saves a correction. An empty value for title, author, series, volume or language is allowed, null removes the correction.
pub fn edit(db: &Connection, content: i64, changes: &serde_json::Map<String, serde_json::Value>) -> Result<()> {
    let old: String = db.query_row("SELECT edits FROM contents WHERE id = ?", [content], |r| r.get(0)).map_err(text)?;
    let mut all: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&old).unwrap_or_default();
    for (key, value) in changes {
        if !["title", "author", "series", "volume", "language"].contains(&key.as_str()) { return Err(format!("\"{key}\" cannot be corrected")) }
        if value.is_null() { all.remove(key); } else if value.is_string() { all.insert(key.clone(), value.clone()); } else { return Err("Only text can be saved here".into()) }
    }
    db.execute("UPDATE contents SET edits = ? WHERE id = ?", params![serde_json::to_string(&all).map_err(text)?, content]).map_err(text)?;
    refresh(db, content)
}

pub fn fold_for_search(value: &str) -> String { fold(value) }
