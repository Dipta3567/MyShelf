//! Searches inside all books. The text lives in a file of its own (`text.db`), because it is large,
//! is only made when I switch it on, and can be made again at any time. It is never in a backup.
//!
//! How a search works: SQLite's word index gives the parts of books that may match. Those parts are
//! unpacked and searched exactly, so the result never depends on how the index splits words.

use crate::db::{text, Result};
use crate::info::TextPart;
use regex::Regex;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use unicode_normalization::UnicodeNormalization;

const VERSION: i64 = 1;
/// Marks (Mn, Mc) belong to words. Without them, Bangla vowel signs would cut words into pieces.
const TABLES: &str = "
CREATE TABLE IF NOT EXISTS done (content INTEGER PRIMARY KEY, fingerprint TEXT NOT NULL, letters INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS parts (id INTEGER PRIMARY KEY, content INTEGER NOT NULL, number INTEGER NOT NULL, title TEXT NOT NULL, place TEXT NOT NULL, data BLOB NOT NULL);
CREATE INDEX IF NOT EXISTS parts_content ON parts (content, number);
CREATE VIRTUAL TABLE IF NOT EXISTS words USING fts5 (body, content='', contentless_delete=1, tokenize=\"unicode61 remove_diacritics 0 categories 'L* N* Co Mn Mc'\");
CREATE VIRTUAL TABLE IF NOT EXISTS vocabulary USING fts5vocab (words, 'row');
";
const HITS: usize = 5;
const BOOKS: usize = 300;
const PATIENCE: Duration = Duration::from_secs(20);

pub fn file(folder: &Path) -> PathBuf { folder.join("text.db") }

pub fn open(folder: &Path) -> Result<Connection> {
    let attempt = || -> Result<Connection> {
        let db = Connection::open(file(folder)).map_err(text)?;
        db.busy_timeout(Duration::from_secs(20)).map_err(text)?;
        db.pragma_update(None, "journal_mode", "WAL").map_err(text)?;
        db.pragma_update(None, "synchronous", "NORMAL").map_err(text)?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(text)?;
        if version != 0 && version != VERSION { return Err("another version".into()) }
        db.execute_batch(TABLES).map_err(text)?;
        db.pragma_update(None, "user_version", VERSION).map_err(text)?;
        Ok(db)
    };
    // Damaged or from another version: it only holds copies of text, so it is simply made again.
    attempt().or_else(|_| { remove(folder)?; attempt() })
}

pub fn remove(folder: &Path) -> Result<()> {
    for end in ["", "-wal", "-shm"] {
        let path = folder.join(format!("text.db{end}"));
        if path.exists() { std::fs::remove_file(&path).map_err(|e| format!("The text index cannot be deleted: {e}"))? }
    }
    Ok(())
}

pub fn size(folder: &Path) -> u64 {
    ["", "-wal"].iter().filter_map(|end| std::fs::metadata(folder.join(format!("text.db{end}"))).ok()).map(|m| m.len()).sum()
}

fn pack(text: &str) -> Vec<u8> {
    let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    // Writing into memory cannot fail.
    let _ = out.write_all(text.as_bytes());
    out.finish().unwrap_or_default()
}
fn unpack(data: &[u8]) -> String {
    let mut out = String::new();
    // A damaged part is searched as far as it goes.
    let _ = flate2::read::DeflateDecoder::new(data).take(256 << 20).read_to_string(&mut out);
    out
}

/// Which contents still need their text. Also forgets contents that are gone or were changed.
pub fn missing(db: &mut Connection, wanted: &HashMap<i64, String>) -> Result<Vec<i64>> {
    let known: HashMap<i64, String> = db.prepare("SELECT content, fingerprint FROM done").map_err(text)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let old: Vec<i64> = known.iter().filter(|(c, f)| wanted.get(c) != Some(f)).map(|x| *x.0).collect();
    if !old.is_empty() {
        let step = db.transaction().map_err(text)?;
        for content in old { forget(&step, content)? }
        step.commit().map_err(text)?;
    }
    let mut out: Vec<i64> = wanted.iter().filter(|(c, f)| known.get(c) != Some(f)).map(|x| *x.0).collect();
    out.sort();
    Ok(out)
}

fn forget(db: &Connection, content: i64) -> Result<()> {
    db.execute("DELETE FROM words WHERE rowid IN (SELECT id FROM parts WHERE content = ?)", [content]).map_err(text)?;
    db.execute("DELETE FROM parts WHERE content = ?", [content]).map_err(text)?;
    db.execute("DELETE FROM done WHERE content = ?", [content]).map_err(text).map(|_| ())
}

pub fn add(db: &Connection, content: i64, fingerprint: &str, parts: &[TextPart]) -> Result<()> {
    forget(db, content)?;
    let mut letters = 0;
    for (number, part) in parts.iter().enumerate() {
        // One way to write each letter: "é" and Bangla "য়" exist in two forms.
        let body: String = part.text.nfc().collect();
        if body.trim().is_empty() { continue }
        letters += body.len();
        db.prepare_cached("INSERT INTO parts (content, number, title, place, data) VALUES (?, ?, ?, ?, ?)").map_err(text)?.execute(params![content, number as i64, part.title, part.place, pack(&body)]).map_err(text)?;
        db.prepare_cached("INSERT INTO words (rowid, body) VALUES (?, ?)").map_err(text)?.execute(params![db.last_insert_rowid(), body]).map_err(text)?;
    }
    db.execute("INSERT INTO done VALUES (?, ?, ?)", params![content, fingerprint, letters as i64]).map_err(text).map(|_| ())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How { Contains, Words, Near, Fuzzy, Pattern }

#[derive(Debug, Clone, Serialize)]
pub struct Hit { pub title: String, pub place: String, pub before: String, pub found: String, pub after: String }
#[derive(Debug, Clone, Serialize)]
pub struct Found { pub content: i64, /** Parts of the book that may contain it. */ pub parts: usize, pub hits: Vec<Hit> }
#[derive(Debug, Default, Serialize)]
pub struct Results { pub books: Vec<Found>, /** Not everything was searched, because it took too long or there is too much. */ pub stopped: bool }

fn words_of(query: &str) -> Vec<String> {
    // The same rule as the word index: letters, digits and marks.
    let split = Regex::new(r"[\p{L}\p{N}\p{Mn}\p{Mc}]+").expect("a fixed pattern");
    split.find_iter(&query.to_lowercase()).map(|m| m.as_str().to_string()).collect()
}
fn quoted(word: &str) -> String { format!("\"{}\"", word.replace('"', "\"\"")) }

/// Number of typing mistakes between two words (a wrong, missing or extra letter, or two letters
/// in the wrong order), or more than `most`.
fn distance(a: &[char], b: &[char], most: usize) -> usize {
    if a.len().abs_diff(b.len()) > most { return most + 1 }
    let (mut two_up, mut up) = (Vec::new(), (0..=b.len()).collect::<Vec<usize>>());
    for i in 1..=a.len() {
        let mut row = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            row[j] = (up[j - 1] + usize::from(a[i - 1] != b[j - 1])).min(up[j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { row[j] = row[j].min(two_up[j - 2] + 1) }
        }
        if row.iter().min().is_some_and(|m| *m > most) && up.iter().min().is_some_and(|m| *m > most) { return most + 1 }
        two_up = std::mem::replace(&mut up, row);
    }
    up[b.len()]
}

/// The question for the word index (None: look at everything, empty: nothing fits), and the exact pattern.
fn plan(db: &Connection, query: &str, how: How) -> Result<(Option<String>, Regex)> {
    let query: String = query.trim().nfc().collect();
    let words = words_of(&query);
    let build = |pattern: &str| regex::RegexBuilder::new(pattern).case_insensitive(true).size_limit(20 << 20).build().map_err(|e| format!("This pattern has a mistake: {}", e.to_string().lines().last().unwrap_or_default()));
    if how == How::Pattern {
        if query.is_empty() { return Err("Type something to search for".into()) }
        let pattern = build(&query)?;
        if pattern.is_match("") { return Err("This pattern fits everything".into()) }
        return Ok((None, pattern));
    }
    if words.is_empty() { return Err("Type at least one letter or number".into()) }
    // Spaces in the question also fit line ends in the book.
    let flexible = query.split_whitespace().map(regex::escape).collect::<Vec<_>>().join(r"\s+");
    let vocabulary = |fits: &dyn Fn(&str) -> bool, most: usize| -> Result<Option<Vec<String>>> {
        let mut out = Vec::new();
        let mut find = db.prepare("SELECT term FROM vocabulary").map_err(text)?;
        let mut rows = find.query([]).map_err(text)?;
        while let Some(row) = rows.next().map_err(text)? {
            let term = row.get_ref(0).map_err(text)?.as_str().map_err(text)?;
            if fits(term) { if out.len() == most { return Ok(None) } out.push(term.to_string()) }
        }
        Ok(Some(out))
    };
    let any = |terms: &[String]| format!("({})", terms.iter().map(|t| quoted(t)).collect::<Vec<_>>().join(" OR "));
    Ok(match how {
        How::Words => (Some(quoted(&words.join(" "))), build(&format!(r"\b{flexible}\b")).or_else(|_| build(&flexible))?),
        How::Near => {
            let list: Vec<String> = words.iter().map(|w| quoted(w)).collect();
            let between = r"(?:[^\p{L}\p{N}\p{M}]+[\p{L}\p{N}\p{M}]+){0,10}?[^\p{L}\p{N}\p{M}]+";
            let pattern = match words.as_slice() {
                [a, b] => format!(r"\b{a}{between}{b}\b|\b{b}{between}{a}\b"),
                _ => format!(r"\b(?:{})\b", words.join("|")),
            };
            (Some(if list.len() == 1 { list[0].clone() } else { format!("NEAR({}, 10)", list.join(" ")) }), build(&pattern)?)
        }
        How::Contains => {
            let mut asked = Vec::new();
            for word in &words {
                // Too many fitting words: the index does not help with this one.
                if let Some(terms) = vocabulary(&|t| t.contains(word.as_str()), 400)? {
                    if terms.is_empty() { return Ok((Some(String::new()), build(&flexible)?)) }
                    asked.push(any(&terms));
                }
            }
            ((!asked.is_empty()).then(|| asked.join(" AND ")), build(&flexible)?)
        }
        How::Fuzzy => {
            let (mut asked, mut patterns) = (Vec::new(), Vec::new());
            for word in &words {
                let letters: Vec<char> = word.chars().collect();
                let most = match letters.len() { 0..=3 => 0, 4..=7 => 1, _ => 2 };
                let mut terms = vocabulary(&|t| distance(&letters, &t.chars().collect::<Vec<_>>(), most) <= most, 200)?.unwrap_or_default();
                if terms.is_empty() { terms.push(word.clone()) }
                asked.push(any(&terms));
                patterns.push(format!("(?:{})", terms.iter().map(|t| regex::escape(t)).collect::<Vec<_>>().join("|")));
            }
            (Some(asked.join(" AND ")), build(&format!(r"\b(?:{})\b", patterns.join("|")))?)
        }
        How::Pattern => unreachable!("answered above"),
    })
}

fn around(body: &str, from: usize, to: usize) -> (String, String) {
    let clean = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let start = body[..from].char_indices().rev().nth(70).map_or(0, |x| x.0);
    let end = body[to..].char_indices().nth(90).map_or(body.len(), |x| to + x.0);
    // Whole words at the ends of the line.
    let start = if start == 0 { 0 } else { body[start..from].find(char::is_whitespace).map_or(start, |i| start + i) };
    let end = if end == body.len() { end } else { body[to..end].rfind(char::is_whitespace).map_or(end, |i| to + i) };
    let (before, after) = (&body[start..from], &body[to..end]);
    let space = |on: bool| if on { " " } else { "" };
    (format!("{}{}", clean(before), space(before.ends_with(char::is_whitespace))), format!("{}{}", space(after.starts_with(char::is_whitespace)), clean(after)))
}

/// Searches the given contents. The order of `among` is kept for books with equally many results.
pub fn search(folder: &Path, query: &str, how: How, among: &[i64]) -> Result<Results> {
    if !file(folder).exists() { return Err("Search inside books is switched off".into()) }
    let connect = || -> Result<Connection> {
        let db = Connection::open_with_flags(file(folder), OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(text)?;
        db.busy_timeout(Duration::from_secs(20)).map_err(text)?;
        db.pragma_update(None, "query_only", true).map_err(text)?;
        Ok(db)
    };
    let db = connect()?;
    let started = Instant::now();
    let (asked, pattern) = plan(&db, query, how)?;
    if asked.as_deref() == Some("") { return Ok(Results::default()) }
    let order: HashMap<i64, usize> = among.iter().enumerate().map(|(i, c)| (*c, i)).collect();
    let mut by_book: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut collect = |row: &rusqlite::Row| -> rusqlite::Result<()> {
        let (id, content): (i64, i64) = (row.get(0)?, row.get(1)?);
        if order.contains_key(&content) { by_book.entry(content).or_default().push(id) }
        Ok(())
    };
    match &asked {
        Some(q) => db.prepare("SELECT p.id, p.content FROM words JOIN parts p ON p.id = words.rowid WHERE words MATCH ? ORDER BY p.id").map_err(text)?.query_map([q], |r| collect(r)).map_err(text)?.collect::<rusqlite::Result<()>>(),
        None => db.prepare("SELECT id, content FROM parts INDEXED BY parts_content ORDER BY content, number").map_err(text)?.query_map([], |r| collect(r)).map_err(text)?.collect::<rusqlite::Result<()>>(),
    }.map_err(text)?;
    let mut books: Vec<(i64, Vec<i64>)> = by_book.into_iter().collect();
    // Most parts first. Without the index the number says nothing, so the order of the list is kept.
    books.sort_by_key(|(c, parts)| (if asked.is_some() { usize::MAX - parts.len() } else { 0 }, order[c]));

    let (next, found, enough) = (AtomicUsize::new(0), Mutex::new(Vec::<(usize, Found)>::new()), AtomicUsize::new(0));
    let failed = Mutex::new(None);
    std::thread::scope(|scope| for _ in 0..4 {
        scope.spawn(|| {
            let work = || -> Result<()> {
                let db = connect()?;
                let mut read = db.prepare("SELECT title, place, data FROM parts WHERE id = ?").map_err(text)?;
                while enough.load(Relaxed) < BOOKS && started.elapsed() < PATIENCE {
                    let at = next.fetch_add(1, Relaxed);
                    let Some((content, parts)) = books.get(at) else { break };
                    let (mut hits, mut fitting) = (Vec::new(), 0);
                    for id in parts {
                        if hits.len() >= HITS && asked.is_some() || started.elapsed() > PATIENCE { break }
                        let Some((title, place, data)) = read.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Vec<u8>>(2)?))).optional().map_err(text)? else { continue };
                        let body = unpack(&data);
                        let before = hits.len();
                        for m in pattern.find_iter(&body).filter(|m| !m.is_empty()).take(HITS.saturating_sub(hits.len()).max(1)) {
                            if hits.len() < HITS {
                                let (before, after) = around(&body, m.start(), m.end());
                                hits.push(Hit { title: title.clone(), place: place.clone(), before, found: m.as_str().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect(), after });
                            } else { fitting += 1 }
                        }
                        fitting += usize::from(hits.len() > before);
                    }
                    if hits.is_empty() { continue }
                    enough.fetch_add(1, Relaxed);
                    let parts = if hits.len() >= HITS && asked.is_some() { parts.len() } else { fitting };
                    found.lock().unwrap_or_else(|e| e.into_inner()).push((at, Found { content: *content, parts, hits }));
                }
                Ok(())
            };
            if let Err(e) = work() { *failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(e) }
        });
    });
    if let Some(e) = failed.into_inner().unwrap_or_else(|e| e.into_inner()) { return Err(e) }
    let mut found = found.into_inner().unwrap_or_else(|e| e.into_inner());
    found.sort_by_key(|x| x.0);
    Ok(Results { stopped: next.load(Relaxed) < books.len() || started.elapsed() > PATIENCE, books: found.into_iter().map(|x| x.1).collect() })
}

/// How many books have their text in the index.
pub fn count(folder: &Path) -> i64 {
    if !file(folder).exists() { return 0 }
    Connection::open_with_flags(file(folder), OpenFlags::SQLITE_OPEN_READ_WRITE).ok().and_then(|db| db.query_row("SELECT count(*) FROM done", [], |r| r.get(0)).ok()).unwrap_or(0)
}

/// One content can have several files. The screen shows the first one of the current list.
pub fn contents_of(db: &Connection, files: &[i64]) -> Result<Vec<(i64, i64)>> {
    let mut find = db.prepare_cached("SELECT content FROM files WHERE id = ? AND state = 'present'").map_err(text)?;
    let (mut out, mut seen) = (Vec::new(), HashSet::new());
    for f in files { if let Some(c) = find.query_row([f], |r| r.get::<_, Option<i64>>(0)).optional().map_err(text)?.flatten() { if seen.insert(c) { out.push((c, *f)) } } }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library(name: &str) -> PathBuf {
        let folder = crate::testing::folder(name);
        let db = open(&folder).unwrap();
        let part = |title: &str, body: &str| TextPart { title: title.into(), place: format!("{title}.xhtml"), text: body.into() };
        add(&db, 1, "a", &[part("one", "The silver lantern was\nbroken. Nobody saw it."), part("two", "A lanterne in the café.")]).unwrap();
        add(&db, 2, "b", &[part("ek", "আমার সোনার বাংলা, আমি তোমায় ভালোবাসি।"), part("dui", "নদীর ধারে বাড়ি")]).unwrap();
        add(&db, 3, "c", &[part("x", "Broken things. Later, after some time, a silver coin.")]).unwrap();
        folder
    }
    fn ask(folder: &Path, query: &str, how: How) -> Vec<(i64, String)> {
        let mut out: Vec<_> = search(folder, query, how, &[1, 2, 3]).unwrap().books.into_iter().flat_map(|b| b.hits.into_iter().map(move |h| (b.content, h.found))).collect();
        out.sort();
        out
    }
    fn pairs(list: &[(i64, &str)]) -> Vec<(i64, String)> { list.iter().map(|x| (x.0, x.1.to_string())).collect() }

    #[test]
    fn every_way_to_search_finds_what_it_should() {
        let f = library("text-ways");
        assert_eq!(ask(&f, "lantern", How::Words), pairs(&[(1, "lantern")]), "whole words only");
        assert_eq!(ask(&f, "ante", How::Contains), pairs(&[(1, "ante"), (1, "ante")]), "inside a word");
        assert_eq!(ask(&f, "was broken", How::Words), pairs(&[(1, "was broken")]), "over the end of a line");
        assert_eq!(ask(&f, "zebra", How::Contains), pairs(&[]));
        assert_eq!(ask(&f, "lantren", How::Fuzzy).len(), 1, "one spelling mistake");
        assert_eq!(ask(&f, "silver broken", How::Near), pairs(&[(1, "silver lantern was broken"), (3, "Broken things. Later, after some time, a silver")]));
        assert_eq!(ask(&f, r"\bs\w+r\b", How::Pattern), pairs(&[(1, "silver"), (3, "silver")]));
        assert!(search(&f, "(", How::Pattern, &[1]).unwrap_err().contains("mistake"));
        assert!(search(&f, "?!", How::Words, &[1]).is_err());
        assert!(search(&f, "a*", How::Pattern, &[1]).is_err(), "fits everything");
    }

    #[test]
    fn bangla_words_stay_whole() {
        let f = library("text-bangla");
        assert_eq!(ask(&f, "বাংলা", How::Words), pairs(&[(2, "বাংলা")]));
        assert_eq!(ask(&f, "বাংল", How::Words), pairs(&[]), "part of a word is not a whole word");
        assert_eq!(ask(&f, "বাংল", How::Contains), pairs(&[(2, "বাংল")]));
        // The same letter written in its other form.
        assert_eq!(ask(&f, "বা\u{09dc}ি", How::Words).len(), 1);
        assert_eq!(ask(&f, "বা\u{09a1}\u{09bc}ি", How::Words).len(), 1);
    }

    #[test]
    fn only_asked_books_are_searched_and_old_ones_are_forgotten() {
        let f = library("text-forget");
        assert_eq!(search(&f, "silver", How::Words, &[3]).unwrap().books.len(), 1);
        let wanted: HashMap<i64, String> = [(1, "a".to_string()), (3, "changed".to_string()), (4, "d".to_string())].into();
        assert_eq!(missing(&mut open(&f).unwrap(), &wanted).unwrap(), [3, 4]);
        assert_eq!(ask(&f, "silver", How::Words), pairs(&[(1, "silver")]));
        assert_eq!(ask(&f, "বাংলা", How::Contains), pairs(&[]));
        assert_eq!(count(&f), 1);
    }

    #[test]
    fn a_damaged_index_is_made_again() {
        let f = library("text-damaged");
        std::fs::write(file(&f), b"not a database, but long enough to look like one").unwrap();
        for end in ["-wal", "-shm"] { let _ = std::fs::remove_file(f.join(format!("text.db{end}"))); }
        open(&f).unwrap();
        assert_eq!(count(&f), 0);
    }
}
