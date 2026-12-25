//! Everything the screen can ask the library for. The app has one command, `library`, which
//! passes a question like {"do": "rows", "view": {...}, "offset": 0, "limit": 100} to `answer`.
//!
//! Folders and files that come from a dialog are checked by the app before they get here.

use crate::db::{self, now, text, Result};
use crate::engine::{self, Engine};
use crate::progress::{self, Position};
use crate::query::{self, View};
use crate::{changes, compare, disk, exchange, files, fulltext, matching, scan, store};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Ask {
    // The list
    Status,
    MessageSeen,
    Tabs,
    Groups { view: View, offset: i64, limit: i64 },
    Rows { view: View, offset: i64, limit: i64 },
    Ids { view: View },
    Files { files: Vec<i64> },
    Versions { work: i64 },
    Names { kind: String },
    Authors,
    MergeAuthors { from: String, to: String },
    Details { file: i64 },
    Compare { files: Vec<i64> },
    // Folders and scanning
    Roots,
    AddRoot { path: String, #[serde(default)] exclude: Vec<String> },
    SetRoot { root: i64, read_only: bool, exclude: Vec<String> },
    ConfirmRoot { root: i64 },
    RemoveRoot { root: i64 },
    Folders { root: i64 },
    Scan,
    Pause { on: bool },
    Hurry { files: Vec<i64> },
    Retry { files: Vec<i64> },
    // Changes
    Changes { filter: changes::Filter, offset: i64, limit: i64 },
    Change { id: i64 },
    Seen,
    // What I say about books
    Edit { files: Vec<i64>, changes: Map<String, Value> },
    SetStatus { files: Vec<i64>, status: String },
    Mark { content: i64, chapters: Vec<i64>, read: bool },
    CopyProgress { from: i64, to: i64, overwrite: bool },
    Decide { a: i64, b: i64, decision: Option<String> },
    ChooseMain { content: i64 },
    Tag { files: Vec<i64>, kind: String, name: String, on: bool },
    RenameTag { kind: String, from: String, to: String },
    /// Own columns: writes one value, or takes the column away from these books when it is empty.
    Column { files: Vec<i64>, name: String, value: String },
    Favourite { files: Vec<i64>, on: bool },
    Rate { files: Vec<i64>, rating: Option<i64> },
    Review { content: i64, review: String },
    /// Files of the books that the reader has notes for, and of all books with a review.
    Notebook { keys: Vec<String> },
    Quality { files: Vec<i64>, quality: String },
    /// `picture`: a JPEG, PNG, GIF or WebP in base64. Null brings back the cover of the book.
    SetCover { content: i64, picture: Option<String> },
    Hide { files: Vec<i64>, on: bool },
    // Files. Each of these needs its own button and a confirmation on the screen.
    Remove { files: Vec<i64> },
    /// Files I took out of the list.
    Removed,
    PutBack { files: Vec<i64> },
    Recycle { files: Vec<i64> },
    Rename { file: i64, name: String },
    MoveInto { files: Vec<i64>, folder: String },
    CopyTo { files: Vec<i64>, folder: String },
    /// Copies of the books and what I know about them, in one new ZIP file.
    Bundle { files: Vec<i64>, folder: String, name: String },
    Relocate { file: i64, path: String },
    // Reading
    Open { file: i64 },
    /// The same for the reader, which knows only the key of the book (last opened books, links).
    OpenKey { book_key: String },
    /// The library's number for a file that Windows or Android asked to open. Null if it is not in the library.
    FindPath { path: String },
    Progress { book_key: String },
    SaveProgress { book_key: String, position: Position },
    Statistics,
    // Shelves and settings
    Shelves,
    SaveShelf { id: Option<i64>, name: String, view: Value, #[serde(default)] hidden: bool },
    OrderShelves { ids: Vec<i64> },
    DeleteShelf { id: i64 },
    Setting { key: String },
    SetSetting { key: String, value: String },
    /// Light mode: what I chose, and whether it is on.
    Light,
    // Backup
    Backups,
    BackupNow { path: Option<String> },
    Restore { path: String },
    /// Everything about my books that another device can use, without paths.
    Export,
    /// Not `Exchange` itself: inside this enum, serde cannot read maps with numbers as keys.
    Import { data: Value },
    /// The books in a ZIP file.
    Inside { file: i64 },
    Unpack { file: i64, numbers: Vec<usize> },
    TextStatus,
    TextSwitch { on: bool },
    /// Searches inside the books of the current list.
    TextSearch { query: String, how: fulltext::How, view: Box<View> },
}

/// Paths that must have been chosen by me in a dialog.
impl Ask {
    pub fn chosen_path(&self) -> Option<&str> {
        match self {
            Ask::AddRoot { path, .. } | Ask::Relocate { path, .. } | Ask::BackupNow { path: Some(path) } => Some(path),
            Ask::CopyTo { folder, .. } | Ask::Bundle { folder, .. } => Some(folder),
            _ => None,
        }
    }
}

fn value(v: impl Serialize) -> Result<Value> { serde_json::to_value(v).map_err(text) }

/// The settings the screen may change. Everything else is refused.
const SETTINGS: &[&str] = &["formats", "min_kb", "ranges_size", "ranges_chapters", "ranges_pages", "readers", "view", "screen", "kids", "light"];

/// Runs `f` for every content behind the files once.
fn each_content(engine: &Engine, ids: &[i64], f: impl Fn(&Connection, i64) -> Result<()>) -> Result<Value> {
    engine.write(|db| {
        let step = db.transaction().map_err(text)?;
        let mut done = std::collections::HashSet::new();
        for id in ids {
            let content: Option<i64> = step.query_row("SELECT content FROM files WHERE id = ?", [id], |r| r.get(0)).optional().map_err(text)?.flatten();
            if let Some(c) = content.filter(|c| done.insert(*c)) { f(&step, c)? }
        }
        step.commit().map_err(text)?;
        value(done.len())
    })
}

/// Runs an action on files one after the other. One failure does not stop the rest; all of them are reported.
fn each_file(ids: &[i64], mut f: impl FnMut(i64) -> Result<()>) -> Result<Value> {
    let (mut done, mut problems) = (0, Vec::new());
    for id in ids { match f(*id) { Ok(()) => done += 1, Err(e) => problems.push(json!({ "file": id, "problem": e })) } }
    Ok(json!({ "done": done, "problems": problems }))
}

pub fn answer(engine: &Engine, ask: Ask) -> Result<Value> {
    match ask {
        Ask::Status => value(json!({ "status": engine.status(), "version": engine.version.load(Relaxed), "message": engine.message(), "folder": engine.folder })),
        Ask::Inside { file } => { let (path, _) = engine.read(|db| scan::locate(db, file))?.ok_or("This file is not in the library")?; value(crate::archive::list(&path)?) }
        Ask::Unpack { file, numbers } => value(engine.unpack(file, &numbers)?),
        Ask::TextStatus => engine.text_status(),
        Ask::TextSwitch { on } => { engine.text_switch(on)?; engine.text_status() }
        Ask::TextSearch { query, how, view } => {
            let (contents, _) = engine.read(|db| Ok((fulltext::contents_of(db, &query::all_ids(db, &view)?)?, ())))?;
            let results = fulltext::search(&engine.folder, &query, how, &contents.iter().map(|c| c.0).collect::<Vec<_>>())?;
            let file: std::collections::HashMap<i64, i64> = contents.into_iter().collect();
            let rows = engine.read(|db| query::files(db, &results.books.iter().filter_map(|b| file.get(&b.content).copied()).collect::<Vec<_>>()))?;
            let books: Vec<Value> = rows.iter().zip(&results.books).map(|(row, b)| json!({ "row": row, "parts": b.parts, "hits": b.hits })).collect();
            value(json!({ "books": books, "stopped": results.stopped }))
        }
        Ask::MessageSeen => { engine.message_seen(); Ok(Value::Null) }
        Ask::Tabs => engine.read(|db| value(query::tabs(db)?)),
        Ask::Groups { view, offset, limit } => engine.read(|db| value(query::groups(db, &view, offset, limit)?)),
        Ask::Rows { view, offset, limit } => engine.read(|db| value(query::rows(db, &view, offset, limit)?)),
        Ask::Ids { view } => engine.read(|db| value(query::all_ids(db, &view)?)),
        Ask::Files { files } => engine.read(|db| value(query::files(db, &files)?)),
        Ask::Versions { work } => engine.read(|db| value(query::files_of_work(db, work)?)),
        Ask::Names { kind } => engine.read(|db| value(query::names(db, &kind)?)),
        Ask::Authors => engine.read(|db| {
            let mut find = db.prepare_cached("SELECT a.name, count(*) FROM authors a JOIN content_authors c ON c.author = a.id GROUP BY a.id ORDER BY a.name COLLATE NOCASE").map_err(text)?;
            let list: Vec<(String, i64)> = find.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
            value(list)
        }),
        Ask::MergeAuthors { from, to } => engine.write(|db| value(query::merge_authors(db, &from, &to)?)),
        Ask::Details { file } => { engine.hurry(&[file]); engine.read(|db| details(db, file)) }
        Ask::Compare { files } => { engine.hurry(&files); engine.read(|db| value(compare::compare(db, &files)?)) }

        Ask::Roots => engine.read(roots),
        Ask::AddRoot { path, exclude } => { let id = engine.add_root(Path::new(&path), &exclude)?; engine.wanted.store(true, Relaxed); value(id) }
        Ask::SetRoot { root, read_only, exclude } => engine.write(|db| {
            db.execute("UPDATE roots SET read_only = ?, exclude = ? WHERE id = ?", params![read_only, serde_json::to_string(&exclude).map_err(text)?, root]).map_err(text)?;
            engine.wanted.store(true, Relaxed);
            Ok(Value::Null)
        }),
        Ask::ConfirmRoot { root } => { engine.write(|db| scan::confirm_root(db, root))?; engine.wanted.store(true, Relaxed); Ok(Value::Null) }
        Ask::RemoveRoot { root } => engine.write(|db| value(files::remove_root(db, root)?)),
        Ask::Folders { root } => engine.read(|db| {
            let mut find = db.prepare_cached("SELECT DISTINCT folder FROM files WHERE root = ? AND state = 'present' ORDER BY folder COLLATE BYNUMBER").map_err(text)?;
            let list: Vec<String> = find.query_map([root], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
            value(list)
        }),
        Ask::Scan => { engine.wanted.store(true, Relaxed); Ok(Value::Null) }
        Ask::Pause { on } => { engine.paused.store(on, Relaxed); Ok(Value::Null) }
        Ask::Hurry { files } => { engine.hurry(&files); Ok(Value::Null) }
        Ask::Retry { files } => { engine.write(|db| { for id in &files { engine::retry(db, *id)? } Ok(()) })?; engine.wanted.store(true, Relaxed); Ok(Value::Null) }

        Ask::Changes { filter, offset, limit } => engine.read(|db| value(changes::list(db, &filter, offset, limit)?)),
        Ask::Change { id } => engine.read(|db| value(changes::open(db, id)?)),
        Ask::Seen => engine.write(|db| value(changes::seen(db)?)),

        Ask::Edit { files, changes } => each_content(engine, &files, |db, c| store::edit(db, c, &changes)),
        Ask::SetStatus { files, status } => each_content(engine, &files, |db, c| progress::set_status(db, c, &status)),
        Ask::Mark { content, chapters, read } => engine.write(|db| value(progress::mark(db, content, &chapters, read)?)),
        Ask::CopyProgress { from, to, overwrite } => engine.write(|db| value(progress::copy(db, from, to, overwrite)?)),
        Ask::Decide { a, b, decision } => engine.write(|db| {
            let step = db.transaction().map_err(text)?;
            matching::decide(&step, a, b, decision.as_deref())?;
            step.commit().map_err(text)?;
            Ok(Value::Null)
        }),
        Ask::ChooseMain { content } => engine.write(|db| {
            let step = db.transaction().map_err(text)?;
            let done = step.execute("UPDATE works SET main_content = ?1, main_chosen = 1 WHERE id = (SELECT work FROM contents WHERE id = ?1)", [content]).map_err(text)?;
            exchange::touch(&step, content, "main", now())?;
            step.commit().map_err(text)?;
            value(done)
        }),
        Ask::Tag { files, kind, name, on } => {
            let name = name.trim().to_string();
            if !["tag", "collection", "group", "place"].contains(&kind.as_str()) || name.is_empty() || name.chars().count() > 100 { return Err("This name cannot be used".into()) }
            each_content(engine, &files, |db, c| {
                // A book stands at one place and in one hand-made group.
                if on && (kind == "place" || kind == "group") { db.execute("DELETE FROM tags WHERE content = ? AND kind = ?", params![c, kind]).map_err(text)?; }
                let sql = if on { "INSERT OR IGNORE INTO tags VALUES (?, ?, ?)" } else { "DELETE FROM tags WHERE content = ? AND kind = ? AND name = ?" };
                db.execute(sql, params![c, kind, name]).map_err(text).map(|_| ())
            })
        }
        Ask::Column { files, name, value } => {
            let (name, value) = (name.trim().to_string(), value.trim().to_string());
            if name.is_empty() || name.contains([':', '"']) || name.chars().count() > 40 || value.chars().count() > 150 { return Err("This name cannot be used".into()) }
            each_content(engine, &files, |db, c| {
                db.execute("DELETE FROM tags WHERE content = ?1 AND kind = 'column' AND substr(name, 1, length(?2)) = ?2 AND name <> ?2 || ?3", params![c, format!("{name}: "), value]).map_err(text)?;
                if !value.is_empty() { db.execute("INSERT OR IGNORE INTO tags VALUES (?, 'column', ?)", params![c, format!("{name}: {value}")]).map_err(text)?; }
                Ok(())
            })
        }
        Ask::RenameTag { kind, from, to } => engine.write(|db| {
            if kind == "subject" { return Err("Subjects come from the book files".into()) }
            let step = db.transaction().map_err(text)?;
            if !to.trim().is_empty() { step.execute("INSERT OR IGNORE INTO tags SELECT content, kind, ?3 FROM tags WHERE kind = ?1 AND name = ?2", params![kind, from, to.trim()]).map_err(text)?; }
            if to.trim() != from { step.execute("DELETE FROM tags WHERE kind = ? AND name = ?", params![kind, from]).map_err(text)?; }
            step.commit().map_err(text)?;
            Ok(Value::Null)
        }),
        Ask::Favourite { files, on } => each_content(engine, &files, |db, c| db.execute("UPDATE contents SET favourite = ? WHERE id = ?", params![on, c]).map_err(text).map(|_| ())),
        Ask::Rate { files, rating } => {
            if rating.is_some_and(|r| !(1..=10).contains(&r)) { return Err("A rating is 1 to 10".into()) }
            each_content(engine, &files, |db, c| db.execute("UPDATE contents SET rating = ? WHERE id = ?", params![rating, c]).map_err(text).map(|_| ()))
        }
        Ask::Notebook { keys } => engine.read(|db| {
            let found: Vec<(i64, String)> = db.prepare_cached("SELECT f.id, c.review, max(f.state = 'present') FROM contents c JOIN files f ON f.content = c.id WHERE f.removed IS NULL AND (c.review <> '' OR c.book_key IN (SELECT value FROM json_each(?))) GROUP BY c.id").map_err(text)?
                .query_map([json!(keys).to_string()], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
            let rows = query::files(db, &found.iter().map(|f| f.0).collect::<Vec<_>>())?;
            Ok(json!(rows.into_iter().map(|row| { let review = found.iter().find(|f| f.0 == row.file).map_or("", |f| f.1.as_str()); json!({ "row": row, "review": review }) }).collect::<Vec<_>>()))
        }),
        Ask::Review { content, review } => engine.write(|db| value(db.execute("UPDATE contents SET review = ? WHERE id = ?", params![review, content]).map_err(text)?)),
        Ask::Quality { files, quality } => {
            if !["", "good", "bad"].contains(&quality.as_str()) { return Err("Unknown mark".into()) }
            each_content(engine, &files, |db, c| db.execute("UPDATE contents SET quality = ? WHERE id = ?", params![quality, c]).map_err(text).map(|_| ()))
        }
        Ask::SetCover { content, picture } => {
            use base64::Engine as _;
            let bytes = picture.map(|p| base64::engine::general_purpose::STANDARD.decode(p)).transpose().map_err(|_| "This picture cannot be used as a cover")?;
            engine.set_cover(content, bytes.as_deref())?;
            Ok(Value::Null)
        }
        Ask::Hide { files, on } => engine.write(|db| each_file(&files, |id| db.execute("UPDATE files SET hidden = ? WHERE id = ?", params![on, id]).map_err(text).map(|_| ()))),

        Ask::Remove { files: ids } => engine.write(|db| each_file(&ids, |id| files::remove_from_library(db, id))),
        Ask::Removed => engine.read(|db| {
            let ids: Vec<i64> = db.prepare_cached("SELECT id FROM files WHERE removed IS NOT NULL ORDER BY removed DESC LIMIT 2000").map_err(text)?.query_map([], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
            value(query::files(db, &ids)?)
        }),
        Ask::PutBack { files: ids } => engine.write(|db| each_file(&ids, |id| files::put_back(db, id))),
        Ask::Recycle { files: ids } => { let trash = engine.folder.join("trash"); each_file(&ids, |id| engine.write(|db| files::recycle(db, id, &trash))) }
        Ask::Rename { file, name } => engine.write(|db| value(files::rename(db, file, &name)?)),
        Ask::MoveInto { files: ids, folder } => each_file(&ids, |id| engine.write(|db| files::move_into(db, id, &folder))),
        Ask::CopyTo { files: ids, folder } => each_file(&ids, |id| {
            // Copying can take long, so the library is not held meanwhile.
            let source = Connection::open_with_flags(engine.folder.join("library.db"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(text)?;
            files::copy_to(&source, id, Path::new(&folder)).map(|_| ())
        }),
        Ask::Bundle { files: ids, folder, name } => value(engine.bundle(&ids, Path::new(&folder), &name)?),
        Ask::Relocate { file, path } => engine.write(|db| value(files::relocate(db, file, Path::new(&path))?)),

        Ask::Open { file } => { let found = engine.read(|db| open(db, &engine.folder, file))?; for_reader(engine, found) }
        Ask::OpenKey { book_key } => { let found = engine.read(|db| {
            let file: Option<i64> = db.prepare_cached("SELECT f.id FROM files f JOIN contents c ON c.id = f.content WHERE c.book_key = ? AND f.removed IS NULL ORDER BY f.state = 'present' DESC, f.id LIMIT 1").map_err(text)?.query_row([&book_key], |r| r.get(0)).optional().map_err(text)?;
            file.map_or(Ok(Value::Null), |f| open(db, &engine.folder, f))
        })?; if found.is_null() { Ok(found) } else { for_reader(engine, found) } }
        Ask::FindPath { path } => engine.read(|db| value(find_path(db, Path::new(&path))?)),
        Ask::Progress { book_key } => engine.read(|db| match progress::content_of(db, &book_key)? { Some(c) => value(json!({ "content": c, "progress": progress::load(db, c)? })), None => Ok(Value::Null) }),
        Ask::SaveProgress { book_key, position } => engine.write(|db| match progress::content_of(db, &book_key)? { Some(c) => value(progress::save(db, c, &position)?), None => Ok(Value::Null) }),
        Ask::Statistics => engine.read(|db| value(progress::statistics(db)?)),

        Ask::Shelves => engine.read(|db| {
            let mut find = db.prepare_cached("SELECT id, name, view, hidden FROM shelves ORDER BY place, id").map_err(text)?;
            let list: Vec<Value> = find.query_map([], |r| Ok(json!({ "id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "view": serde_json::from_str::<Value>(&r.get::<_, String>(2)?).unwrap_or_default(), "hidden": r.get::<_, bool>(3)? }))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
            value(list)
        }),
        Ask::SaveShelf { id, name, view, hidden } => engine.write(|db| {
            // A view that the library cannot understand would break the shelf later.
            serde_json::from_value::<View>(view.clone()).map_err(text)?;
            if name.trim().is_empty() { return Err("A shelf needs a name".into()) }
            match id {
                Some(id) => { db.execute("UPDATE shelves SET name = ?, view = ?, hidden = ?, changed = ? WHERE id = ?", params![name.trim(), view.to_string(), hidden, now(), id]).map_err(text)?; value(id) }
                None => { db.execute("INSERT INTO shelves (uid, name, view, place, hidden, changed) VALUES (lower(hex(randomblob(8))), ?, ?, (SELECT coalesce(max(place), 0) + 1 FROM shelves), ?, ?)", params![name.trim(), view.to_string(), hidden, now()]).map_err(text)?; value(db.last_insert_rowid()) }
            }
        }),
        Ask::OrderShelves { ids } => engine.write(|db| { for (i, id) in ids.iter().enumerate() { db.execute("UPDATE shelves SET place = ?1, changed = ?3 WHERE id = ?2 AND place <> ?1", params![i as f64, id, now()]).map_err(text)?; } Ok(Value::Null) }),
        Ask::DeleteShelf { id } => engine.write(|db| {
            let step = db.transaction().map_err(text)?;
            step.execute("INSERT OR REPLACE INTO shelves_gone SELECT uid, ?2 FROM shelves WHERE id = ?1", params![id, now()]).map_err(text)?;
            let done = step.execute("DELETE FROM shelves WHERE id = ?", [id]).map_err(text)?;
            step.commit().map_err(text)?;
            value(done)
        }),
        Ask::Setting { key } => engine.read(|db| value(db::setting(db, &key))),
        Ask::SetSetting { key, value: new } => {
            if !SETTINGS.contains(&key.as_str()) { return Err(format!("Unknown setting {key}")) }
            if key == "readers" { new.parse::<usize>().map_err(text)?; }
            engine.write(|db| db::set_setting(db, &key, &new))?;
            if key == "readers" || key == "light" { crate::light::apply(engine)?; }
            Ok(Value::Null)
        }
        Ask::Light => value(crate::light::state(engine)?),

        Ask::Backups => {
            let list: Vec<Value> = db::backups(&engine.folder).into_iter().map(|p| json!({ "path": p, "name": p.file_stem().map(|n| n.to_string_lossy().into_owned()), "size": p.metadata().map_or(0, |m| m.len()), "time": p.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|t| t.as_millis() as u64) })).collect();
            value(list)
        }
        Ask::BackupNow { path } => {
            let target = path.map(PathBuf::from).unwrap_or_else(|| engine.folder.join("backups").join(format!("library-{}.db", now())));
            if target.exists() { return Err("There is already a file with this name".into()) }
            if let Some(folder) = target.parent() { std::fs::create_dir_all(folder).map_err(text)? }
            engine.read(|db| db::copy_to(db, &target))?;
            db::check_backup(&target)?;
            value(target)
        }
        Ask::Export => engine.read(|db| value(exchange::export(db)?)),
        Ask::Import { data } => { let data: exchange::Exchange = serde_json::from_value(data).map_err(|e| format!("The data is damaged: {e}"))?; engine.write(|db| value(exchange::import(db, &data)?)) }
        Ask::Restore { path } => {
            // Only what `backups` lists, not any file that the screen names.
            let backup = db::backups(&engine.folder).into_iter().find(|b| *b == Path::new(&path)).ok_or("This backup is not in the list")?;
            db::restore_next_time(&engine.folder, &backup)?;
            Ok(Value::Null)
        }
    }
}

fn roots(db: &Connection) -> Result<Value> {
    let mut find = db.prepare_cached("SELECT r.id, r.path, r.volume_name, r.removable, r.read_only, r.state, r.exclude, r.scanned, count(f.id), coalesce(sum(f.size), 0), count(f.id) FILTER (WHERE f.content IS NULL AND f.online_only = 0)
        FROM roots r LEFT JOIN files f ON f.root = r.id AND f.state = 'present' AND f.removed IS NULL GROUP BY r.id ORDER BY r.path COLLATE NOCASE").map_err(text)?;
    let list: Vec<Value> = find.query_map([], |r| Ok(json!({
        "id": r.get::<_, i64>(0)?, "path": r.get::<_, String>(1)?, "drive": r.get::<_, String>(2)?, "removable": r.get::<_, bool>(3)?, "read_only": r.get::<_, bool>(4)?, "state": r.get::<_, String>(5)?,
        "exclude": serde_json::from_str::<Value>(&r.get::<_, String>(6)?).unwrap_or_default(), "scanned": r.get::<_, Option<i64>>(7)?, "files": r.get::<_, i64>(8)?, "size": r.get::<_, i64>(9)?, "waiting": r.get::<_, i64>(10)?,
    }))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    value(list)
}

pub(crate) fn find_path(db: &Connection, path: &Path) -> Result<Option<i64>> {
    // A file that does not exist is simply not in the library.
    let Ok(real) = std::fs::canonicalize(path) else { return Ok(None) };
    let real = disk::plain(&real).replace('\\', "/");
    for root in scan::roots(db)? {
        let folder = root.path.to_string_lossy().replace('\\', "/");
        let Some(inside) = real.get(..folder.len()).filter(|start| start.eq_ignore_ascii_case(&folder)).and_then(|_| real[folder.len()..].strip_prefix('/')) else { continue };
        let sql = if cfg!(windows) { "SELECT id FROM files WHERE root = ? AND path = ? COLLATE NOCASE AND removed IS NULL AND state = 'present'" } else { "SELECT id FROM files WHERE root = ? AND path = ? AND removed IS NULL AND state = 'present'" };
        if let Some(id) = db.prepare_cached(sql).map_err(text)?.query_row(params![root.id, inside], |r| r.get(0)).optional().map_err(text)? { return Ok(Some(id)) }
    }
    Ok(None)
}

/// Where the reader finds the book. Only files of the library can be opened this way.
fn open(db: &Connection, folder: &Path, file: i64) -> Result<Value> {
    let row = query::files(db, &[file])?.into_iter().next().ok_or("This file is not in the library")?;
    // Another copy with exactly the same bytes does as well.
    let mut ids = vec![file];
    if let Some(c) = row.content {
        let mut find = db.prepare_cached("SELECT id FROM files WHERE content = ? AND id <> ? AND state = 'present' ORDER BY id").map_err(text)?;
        let twins: Vec<i64> = find.query_map([c, file], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
        ids.extend(twins);
    }
    for id in ids {
        let Some((path, root)) = scan::locate(db, id)? else { continue };
        if root.state != "connected" || !disk::long(&path).is_file() { continue }
        let key = match &row.book_key { Some(k) => k.clone(), None => disk::reader_key(&disk::long(&path)).map_err(text)? };
        let cover = row.content.filter(|_| row.has_cover || row.own_cover > 0).map(|c| if row.own_cover > 0 { engine::own_cover_file(folder, c) } else { engine::cover_file(folder, c, false) });
        return Ok(json!({ "path": path, "key": key, "row": row, "cover": cover }));
    }
    Err(match row.state.as_str() {
        "away" => "Connect the drive to read this book".into(),
        "deleted" => "This file was deleted or moved outside of the app".into(),
        _ => "The file cannot be found. Refresh the library.".to_string(),
    })
}

/// Goes up when the converters become better, so that old copies are made again.
const CONVERTERS: u32 = 1;
const COPIES: u64 = 2 << 30;

/// Adds "format", the form that the reader gets, and makes a copy in this form if needed.
fn for_reader(engine: &Engine, mut found: Value) -> Result<Value> {
    let path = PathBuf::from(found["path"].as_str().unwrap_or_default());
    let mut format = found["row"]["format"].as_str().unwrap_or_default().to_string();
    // Not read yet, so only its name is known.
    if found["row"]["content"].is_null() { if let Ok(real) = crate::reader::sniff(&disk::long(&path)) { format = real } }
    if let Some(form) = crate::convert::becomes(&format) {
        let folder = engine.folder.join("converted");
        std::fs::create_dir_all(&folder).map_err(text)?;
        let key: String = found["key"].as_str().unwrap_or_default().chars().filter(char::is_ascii_alphanumeric).collect();
        let copy = folder.join(format!("{key}-{CONVERTERS}.{form}"));
        if !copy.is_file() {
            let part = folder.join(format!("{key}-{}.part", now()));
            let made = crate::worker::convert(engine.program.as_deref(), &path, &format, &part).and_then(|()| std::fs::rename(&part, &copy).map_err(text));
            if made.is_err() { let _ = std::fs::remove_file(&part); }
            made?;
            tidy(&folder, &copy);
        }
        found["path"] = json!(copy);
        format = form.into();
    }
    found["format"] = json!(format);
    Ok(found)
}

/// The copies can always be made again, so only the newest 2 GB stay.
fn tidy(folder: &Path, keep: &Path) {
    let mut all: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| { let m = e.metadata().ok().filter(|m| m.is_file())?; Some((m.modified().ok()?, m.len(), e.path())) }).collect();
    all.sort_by_key(|f| std::cmp::Reverse(f.0));
    let mut sum = 0;
    for (_, size, path) in all { sum += size; if sum > COPIES && path != keep { let _ = std::fs::remove_file(path); } }
}

/// The "about this book" page.
fn details(db: &Connection, file: i64) -> Result<Value> {
    let row = query::files(db, &[file])?.into_iter().next().ok_or("This file is not in the library")?;
    let Some(id) = row.content else { return Ok(json!({ "row": row })) };
    let more = db.query_row("SELECT publisher, identifier, description, published, detected, has_toc, image_width, image_height, has_audio, has_video, text_reliable, sha256, review, edits, characters FROM contents WHERE id = ?", [id], |r| Ok(json!({
        "publisher": r.get::<_, String>(0)?, "identifier": r.get::<_, String>(1)?, "description": r.get::<_, String>(2)?, "published": r.get::<_, String>(3)?, "detected": r.get::<_, bool>(4)?, "has_toc": r.get::<_, bool>(5)?,
        "image_width": r.get::<_, Option<i64>>(6)?, "image_height": r.get::<_, Option<i64>>(7)?, "has_audio": r.get::<_, bool>(8)?, "has_video": r.get::<_, bool>(9)?, "text_reliable": r.get::<_, bool>(10)?, "sha256": r.get::<_, Option<String>>(11)?,
        "review": r.get::<_, String>(12)?, "edits": serde_json::from_str::<Value>(&r.get::<_, String>(13)?).unwrap_or_default(), "characters": r.get::<_, i64>(14)?,
    }))).map_err(text)?;
    let mut find = db.prepare_cached("SELECT kind, name FROM tags WHERE content = ? ORDER BY name COLLATE NOCASE").map_err(text)?;
    let tags: Vec<(String, String)> = find.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let mut find = db.prepare_cached("SELECT id FROM files WHERE content = ? AND removed IS NULL ORDER BY id").map_err(text)?;
    let same: Vec<i64> = find.query_map([id], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    // Books that may be the same novel, and my earlier decisions.
    let mut find = db.prepare_cached("SELECT CASE a WHEN ?1 THEN b ELSE a END other, level, score, reasons, decision FROM matches WHERE (a = ?1 OR b = ?1) AND (level = 'possible' OR decision IS NOT NULL) ORDER BY score DESC LIMIT 50").map_err(text)?;
    let near: Vec<(i64, String, f64, String, Option<String>)> = find.query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let mut possible = Vec::new();
    for (other, level, score, reasons, decision) in near {
        let first: Option<i64> = db.query_row("SELECT min(id) FROM files WHERE content = ? AND removed IS NULL", [other], |r| r.get(0)).map_err(text)?;
        let Some(other_row) = first.map(|f| query::files(db, &[f])).transpose()?.and_then(|l| l.into_iter().next()) else { continue };
        possible.push(json!({ "row": other_row, "level": level, "score": score, "reasons": serde_json::from_str::<Value>(&reasons).unwrap_or_default(), "decision": decision }));
    }
    let main: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM works WHERE main_content = ?)", [id], |r| r.get(0)).map_err(text)?;
    Ok(json!({ "row": row, "more": more, "tags": tags, "same": query::files(db, &same)?, "possible": possible, "main": main, "chapters": store::chapters(db, id)?, "progress": progress::load(db, id)? }))
}
