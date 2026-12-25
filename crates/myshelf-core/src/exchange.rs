//! What I know and decided about my books, without paths or files, so that another device can use it.
//! The backup file and Wi-Fi sync both carry this.
//!
//! Every fact has the time of its last change. When two devices disagree, the later change wins,
//! fact by fact: a rating from the phone and a tag from the PC both stay. A book that this device
//! does not have yet waits in its own table until the file arrives.

use crate::db::{now, setting, set_setting, text, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place { pub place: String, pub fraction: f64, pub page: Option<i64>, pub pages: Option<i64>, pub chapter: Option<i64>, pub chapter_fraction: f64, pub opened: Option<i64> }

/// A fact and the time it was last changed.
pub type Fact = (Value, i64);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    /// Only so that a person can read the file.
    pub title: String,
    pub author: String,
    pub place: Option<(Place, i64)>,
    pub finished: Option<i64>,
    /// chapter -> (read, by hand, when)
    pub read: BTreeMap<i64, (bool, bool, i64)>,
    /// status, rating, review, quality, favourite, edits, main, "tag:kind:name", "match:key of the other book"
    pub facts: BTreeMap<String, Fact>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session { pub device: String, pub day: String, pub book: String, pub seconds: i64, pub chapters: i64 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shelf { pub uid: String, pub name: String, pub view: Value, pub place: f64, pub hidden: bool, pub changed: i64, pub gone: bool }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Exchange {
    pub kind: String,
    pub version: u32,
    pub device: String,
    pub made: i64,
    pub books: BTreeMap<String, Book>,
    pub sessions: Vec<Session>,
    pub shelves: Vec<Shelf>,
}

const KIND: &str = "myshelf-exchange";
const VERSION: u32 = 1;

fn newer<T: Clone + Serialize>(mine: &(T, i64), theirs: &(T, i64)) -> bool {
    // Same time, different value: both devices must still choose the same one.
    theirs.1 > mine.1 || (theirs.1 == mine.1 && serde_json::to_string(&theirs.0).unwrap_or_default() > serde_json::to_string(&mine.0).unwrap_or_default())
}

impl Book {
    /// Takes over everything that is newer in `other`. The order of merging does not matter.
    pub fn merge(&mut self, other: &Book) {
        if self.title.is_empty() { (self.title, self.author) = (other.title.clone(), other.author.clone()) }
        if let Some(theirs) = &other.place { if self.place.as_ref().is_none_or(|mine| newer(mine, theirs)) { self.place = Some(theirs.clone()) } }
        self.finished = match (self.finished, other.finished) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
        for (chapter, theirs) in &other.read {
            let mine = self.read.entry(*chapter).or_insert(*theirs);
            if (theirs.2, theirs.0, theirs.1) > (mine.2, mine.0, mine.1) { *mine = *theirs }
        }
        for (field, theirs) in &other.facts {
            match self.facts.get_mut(field) {
                Some(mine) => if newer(mine, theirs) { *mine = theirs.clone() },
                None => { self.facts.insert(field.clone(), theirs.clone()); }
            }
        }
    }

    fn says_nothing(&self) -> bool { self.place.is_none() && self.read.is_empty() && self.facts.is_empty() }
}

/// A name for this device that never changes and says nothing about it.
pub fn device(db: &Connection) -> Result<String> {
    if let Some(id) = setting(db, "device") { return Ok(id) }
    let id: String = db.query_row("SELECT lower(hex(randomblob(8)))", [], |r| r.get(0)).map_err(text)?;
    set_setting(db, "device", &id)?;
    Ok(id)
}

/// Notes the time of a change that has no trigger in the database (see `VERSIONS` in db.rs).
pub fn touch(db: &Connection, content: i64, field: &str, at: i64) -> Result<()> {
    db.prepare_cached("INSERT INTO marked VALUES (?1, ?2, ?3) ON CONFLICT DO UPDATE SET at = ?3").map_err(text)?.execute(params![content, field, at]).map_err(text).map(|_| ())
}

fn key_of(db: &Connection, content: i64) -> Result<Option<String>> {
    db.prepare_cached("SELECT book_key FROM contents WHERE id = ?").map_err(text)?.query_row([content], |r| r.get(0)).optional().map_err(text)
}

/// A decision about two books belongs to the one whose key comes first, on every device.
pub fn touch_pair(db: &Connection, a: i64, b: i64, at: i64) -> Result<()> {
    let (Some(x), Some(y)) = (key_of(db, a)?, key_of(db, b)?) else { return Ok(()) };
    if x < y { touch(db, a, &format!("match:{y}"), at) } else { touch(db, b, &format!("match:{x}"), at) }
}

fn load(db: &Connection, id: i64, key: &str) -> Result<Book> {
    let mut book = Book::default();
    let times: BTreeMap<String, i64> = db.prepare_cached("SELECT field, at FROM marked WHERE content = ?").map_err(text)?.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let time = |field: &str| times.get(field).copied();
    // A fact is worth telling when it was changed once, or when it is there from before the times were kept.
    let mut fact = |field: String, value: Value, empty: bool| { if let Some(at) = time(&field).or((!empty).then_some(0)) { book.facts.insert(field, (value, at)); } };
    let (title, author) = db.prepare_cached("SELECT title, author, rating, review, quality, favourite, edits, EXISTS (SELECT 1 FROM works w WHERE w.main_content = c.id AND w.main_chosen = 1) FROM contents c WHERE id = ?").map_err(text)?.query_row([id], |r| {
        let (rating, review, quality, favourite, edits, main): (Option<i64>, String, String, bool, String, bool) = (r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?);
        fact("rating".into(), json!(rating), rating.is_none());
        fact("review".into(), json!(review), review.is_empty());
        fact("quality".into(), json!(quality), quality.is_empty());
        fact("favourite".into(), json!(favourite), !favourite);
        fact("edits".into(), serde_json::from_str(&edits).unwrap_or(json!({})), edits == "{}");
        fact("main".into(), json!(main), !main);
        Ok((r.get(0)?, r.get(1)?))
    }).map_err(text)?;
    let mut tags = db.prepare_cached("SELECT kind, name FROM tags WHERE content = ? AND kind <> 'subject'").map_err(text)?;
    let there: Vec<String> = tags.query_map([id], |r| Ok(format!("tag:{}:{}", r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    for field in times.keys().filter(|f| f.starts_with("tag:") && !there.contains(f)) { fact(field.clone(), json!(false), false) }
    for field in there { fact(field, json!(true), false) }
    // A decision about two books is told once, by the one whose key comes first.
    let mut pairs = db.prepare_cached("SELECT o.book_key, m.decision FROM matches m JOIN contents o ON o.id = CASE m.a WHEN ?1 THEN m.b ELSE m.a END WHERE (m.a = ?1 OR m.b = ?1) AND o.book_key > ?2").map_err(text)?;
    for pair in pairs.query_map(params![id, key], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))).map_err(text)? {
        let (other, decision) = pair.map_err(text)?;
        fact(format!("match:{other}"), json!(decision), decision.is_none());
    }
    let progress = db.prepare_cached("SELECT place, fraction, page, pages, chapter, chapter_fraction, opened, changed, status, finished FROM progress WHERE content = ?").map_err(text)?.query_row([id], |r| Ok((
        Place { place: r.get(0)?, fraction: r.get(1)?, page: r.get(2)?, pages: r.get(3)?, chapter: r.get(4)?, chapter_fraction: r.get(5)?, opened: r.get(6)? }, r.get::<_, i64>(7)?, r.get::<_, String>(8)?, r.get::<_, Option<i64>>(9)?))).optional().map_err(text)?;
    if let Some((place, changed, status, finished)) = progress {
        fact("status".into(), json!(status), status.is_empty());
        if place.opened.is_some() || place.fraction > 0.0 || place.chapter.is_some() { book.place = Some((place, time("place").unwrap_or(changed))) }
        book.finished = finished;
    }
    let mut reads = db.prepare_cached("SELECT chapter, read, by_hand, at FROM chapter_reads WHERE content = ?").map_err(text)?;
    book.read = reads.query_map([id], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?)))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    (book.title, book.author) = (title, author);
    Ok(book)
}

/// Writes what is different. Returns the facts that must wait, because they are about a book that is not here.
fn write(db: &Connection, id: i64, key: &str, old: &Book, new: &Book) -> Result<BTreeMap<String, Fact>> {
    let mut waiting = BTreeMap::new();
    if new.place != old.place || new.finished != old.finished {
        db.execute("INSERT OR IGNORE INTO progress (content, changed) VALUES (?, 0)", [id]).map_err(text)?;
        if let Some((p, at)) = &new.place {
            db.prepare_cached("UPDATE progress SET place = ?2, fraction = ?3, page = ?4, pages = ?5, chapter = ?6, chapter_fraction = ?7, opened = ?8, changed = max(changed, ?9) WHERE content = ?1").map_err(text)?
                .execute(params![id, p.place, p.fraction.clamp(0.0, 1.0), p.page, p.pages, p.chapter, p.chapter_fraction.clamp(0.0, 1.0), p.opened, at]).map_err(text)?;
            touch(db, id, "place", *at)?;
        }
        db.execute("UPDATE progress SET finished = ? WHERE content = ?", params![new.finished, id]).map_err(text)?;
    }
    for (chapter, (read, by_hand, at)) in new.read.iter().filter(|(c, r)| old.read.get(c) != Some(r)) {
        db.prepare_cached("INSERT OR REPLACE INTO chapter_reads VALUES (?, ?, ?, ?, ?)").map_err(text)?.execute(params![id, chapter, read, by_hand, at]).map_err(text)?;
    }
    for (field, (value, at)) in new.facts.iter().filter(|(f, v)| old.facts.get(*f) != Some(v)) {
        let word = value.as_str().unwrap_or("");
        let set = |sql: &str, v: &dyn rusqlite::ToSql| db.execute(sql, params![v, id]).map_err(text).map(|_| ());
        // Values come from another device, so they are checked like anything else from outside.
        match field.split(':').next().unwrap_or("") {
            "rating" => set("UPDATE contents SET rating = ? WHERE id = ?", &value.as_i64().filter(|r| (1..=10).contains(r)))?,
            "review" => set("UPDATE contents SET review = ? WHERE id = ?", &word)?,
            "quality" if ["", "good", "bad"].contains(&word) => set("UPDATE contents SET quality = ? WHERE id = ?", &word)?,
            "favourite" => set("UPDATE contents SET favourite = ? WHERE id = ?", &value.as_bool().unwrap_or(false))?,
            "edits" => {
                let mut changes = value.as_object().cloned().unwrap_or_default();
                if let Some((Value::Object(before), _)) = old.facts.get("edits") { for k in before.keys() { changes.entry(k.clone()).or_insert(Value::Null); } }
                if !changes.is_empty() { crate::store::edit(db, id, &changes)? }
            }
            "status" if crate::progress::STATUSES.contains(&word) => {
                db.execute("INSERT INTO progress (content, status, changed) VALUES (?1, ?2, ?3) ON CONFLICT DO UPDATE SET status = ?2, changed = max(changed, ?3)", params![id, word, at]).map_err(text)?;
            }
            "tag" => {
                let mut parts = field.splitn(3, ':').skip(1);
                let (kind, name) = (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim());
                if !["tag", "collection", "group", "place"].contains(&kind) || name.is_empty() || name.chars().count() > 100 { continue }
                if value.as_bool().unwrap_or(false) { db.execute("INSERT OR IGNORE INTO tags VALUES (?, ?, ?)", params![id, kind, name]) } else { db.execute("DELETE FROM tags WHERE content = ? AND kind = ? AND name = ?", params![id, kind, name]) }.map_err(text)?;
            }
            "main" => if value == true {
                // Another copy may have been chosen later, here.
                let later: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM works w JOIN marked m ON m.content = w.main_content AND m.field = 'main' WHERE w.main_chosen = 1 AND m.at > ?2 AND w.id = (SELECT work FROM contents WHERE id = ?1))", params![id, at], |r| r.get(0)).map_err(text)?;
                if !later { db.execute("UPDATE works SET main_content = ?1, main_chosen = 1 WHERE id = (SELECT work FROM contents WHERE id = ?1)", [id]).map_err(text)?; }
            },
            "match" => {
                let other = field.trim_start_matches("match:");
                if other == key { continue }
                let Some(other) = crate::progress::content_of(db, other)? else { waiting.insert(field.clone(), (value.clone(), *at)); continue };
                crate::matching::decide(db, id, other, value.as_str().filter(|d| ["same", "not"].contains(d)))?;
            }
            _ => continue,
        }
        // The triggers noted "now". The change is older than that.
        touch(db, id, field, *at)?;
    }
    Ok(waiting)
}

fn take_in(db: &Connection, key: &str, theirs: &Book) -> Result<bool> {
    let stored: Option<String> = db.prepare_cached("SELECT data FROM waiting WHERE book_key = ?").map_err(text)?.query_row([key], |r| r.get(0)).optional().map_err(text)?;
    let mut all: Book = stored.as_deref().and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
    all.merge(theirs);
    let Some(id) = crate::progress::content_of(db, key)? else {
        if all.says_nothing() { return Ok(false) }
        let new = serde_json::to_string(&all).map_err(text)?;
        if stored.as_ref() == Some(&new) { return Ok(false) }
        db.execute("INSERT INTO waiting VALUES (?1, ?2) ON CONFLICT DO UPDATE SET data = ?2", params![key, new]).map_err(text)?;
        return Ok(true);
    };
    let old = load(db, id, key)?;
    let mut new = old.clone();
    new.merge(&all);
    let facts = write(db, id, key, &old, &new)?;
    if facts.is_empty() { db.execute("DELETE FROM waiting WHERE book_key = ?", [key]).map_err(text)?; }
    else { db.execute("INSERT INTO waiting VALUES (?1, ?2) ON CONFLICT DO UPDATE SET data = ?2", params![key, serde_json::to_string(&Book { facts, ..Default::default() }).map_err(text)?]).map_err(text)?; }
    Ok(new != old)
}

/// A book was read for the first time: is there something from another device for it?
pub fn arrived(db: &Connection, content: i64) -> Result<()> {
    if !db.prepare_cached("SELECT EXISTS (SELECT 1 FROM waiting)").map_err(text)?.query_row([], |r| r.get::<_, bool>(0)).map_err(text)? { return Ok(()) }
    let Some(key) = key_of(db, content)? else { return Ok(()) };
    take_in(db, &key, &Book::default())?;
    // Decisions of other books that waited for this one.
    let others: Vec<String> = db.prepare_cached("SELECT book_key FROM waiting WHERE instr(data, ?) > 0").map_err(text)?.query_map([format!("match:{key}")], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    for other in others { take_in(db, &other, &Book::default())?; }
    Ok(())
}

pub fn export(db: &Connection) -> Result<Exchange> {
    let device = device(db)?;
    let mut books = BTreeMap::new();
    let mut find = db.prepare("SELECT id, book_key FROM contents WHERE id IN (SELECT content FROM progress UNION SELECT content FROM chapter_reads UNION SELECT content FROM marked UNION SELECT content FROM tags WHERE kind <> 'subject' UNION SELECT a FROM matches WHERE decision IS NOT NULL UNION SELECT b FROM matches WHERE decision IS NOT NULL UNION SELECT main_content FROM works WHERE main_chosen = 1)
        OR rating IS NOT NULL OR review <> '' OR quality <> '' OR favourite = 1 OR edits <> '{}'").map_err(text)?;
    for row in find.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).map_err(text)? {
        let (id, key) = row.map_err(text)?;
        let book = load(db, id, &key)?;
        if !book.says_nothing() { books.insert(key, book); }
    }
    let mut find = db.prepare("SELECT book_key, data FROM waiting").map_err(text)?;
    for row in find.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(text)? {
        let (key, data) = row.map_err(text)?;
        books.entry(key).or_default().merge(&serde_json::from_str(&data).map_err(text)?);
    }
    let mut find = db.prepare("SELECT ?1, s.day, c.book_key, s.seconds, s.chapters FROM sessions s JOIN contents c ON c.id = s.content UNION ALL SELECT device, day, book_key, seconds, chapters FROM sessions_elsewhere ORDER BY 1, 2, 3").map_err(text)?;
    let sessions = find.query_map([&device], |r| Ok(Session { device: r.get(0)?, day: r.get(1)?, book: r.get(2)?, seconds: r.get(3)?, chapters: r.get(4)? })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let mut find = db.prepare("SELECT uid, name, view, place, hidden, changed, 0 FROM shelves UNION ALL SELECT uid, '', '{}', 0, 0, at, 1 FROM shelves_gone ORDER BY 1").map_err(text)?;
    let shelves = find.query_map([], |r| Ok(Shelf { uid: r.get(0)?, name: r.get(1)?, view: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(), place: r.get(3)?, hidden: r.get(4)?, changed: r.get(5)?, gone: r.get(6)? })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    Ok(Exchange { kind: KIND.into(), version: VERSION, device, made: now(), books, sessions, shelves })
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Report { pub books: i64, pub changed: i64, pub waiting: i64, pub shelves: i64 }

/// Takes over everything newer. All or nothing: after an error the library is as before.
pub fn import(db: &mut Connection, from: &Exchange) -> Result<Report> {
    if from.kind != KIND { return Err("This is not from MyShelf".into()) }
    if from.version > VERSION { return Err("This was made by a newer version of MyShelf. Update the app first.".into()) }
    // A clock that is wrong by years would win every time.
    let limit = now() + 24 * 3600 * 1000;
    let late = |b: &Book| b.place.iter().map(|p| p.1).chain(b.read.values().map(|r| r.2)).chain(b.facts.values().map(|f| f.1)).any(|t| t > limit);
    if from.made > limit || from.books.values().any(late) || from.shelves.iter().any(|s| s.changed > limit) { return Err("The clocks of the two devices differ by more than a day. Set the right date and time, then try again.".into()) }
    let mine = device(db)?;
    let step = db.transaction().map_err(text)?;
    let mut report = Report { books: from.books.len() as i64, ..Default::default() };
    for (key, book) in &from.books {
        if key.is_empty() || key.len() > 64 || !key.bytes().all(|b| b.is_ascii_alphanumeric()) { return Err("The data is damaged".into()) }
        if take_in(&step, key, book)? { report.changed += 1 }
    }
    for s in &from.sessions {
        if s.seconds < 0 || s.chapters < 0 || s.day.len() != 10 { return Err("The data is damaged".into()) }
        if s.device == mine {
            let Some(id) = crate::progress::content_of(&step, &s.book)? else { continue };
            step.prepare_cached("INSERT INTO sessions VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO UPDATE SET seconds = max(seconds, ?3), chapters = max(chapters, ?4)").map_err(text)?.execute(params![s.day, id, s.seconds, s.chapters]).map_err(text)?;
        } else {
            step.prepare_cached("INSERT INTO sessions_elsewhere VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO UPDATE SET seconds = max(seconds, ?4), chapters = max(chapters, ?5)").map_err(text)?.execute(params![s.device, s.day, s.book, s.seconds, s.chapters]).map_err(text)?;
        }
    }
    for shelf in &from.shelves {
        let here: Option<i64> = step.query_row("SELECT max(at) FROM (SELECT changed at FROM shelves WHERE uid = ?1 UNION ALL SELECT at FROM shelves_gone WHERE uid = ?1)", [&shelf.uid], |r| r.get(0)).map_err(text)?;
        if here.is_some_and(|at| at >= shelf.changed) { continue }
        if !shelf.gone && serde_json::from_value::<crate::query::View>(shelf.view.clone()).is_err() { continue }
        step.execute("DELETE FROM shelves WHERE uid = ?", [&shelf.uid]).map_err(text)?;
        step.execute("DELETE FROM shelves_gone WHERE uid = ?", [&shelf.uid]).map_err(text)?;
        if shelf.gone { step.execute("INSERT INTO shelves_gone VALUES (?, ?)", params![shelf.uid, shelf.changed]).map_err(text)?; }
        else { step.execute("INSERT INTO shelves (uid, name, view, place, hidden, changed) VALUES (?, ?, ?, ?, ?, ?)", params![shelf.uid, shelf.name, shelf.view.to_string(), shelf.place, shelf.hidden, shelf.changed]).map_err(text)?; }
        report.shelves += 1;
    }
    report.waiting = step.query_row("SELECT count(*) FROM waiting", [], |r| r.get(0)).map_err(text)?;
    step.commit().map_err(text)?;
    Ok(report)
}
