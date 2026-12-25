//! The library database: tables, upgrades, health check and automatic backups.

use rusqlite::{backup::Backup, params, Connection, OpenFlags, OptionalExtension};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub type Result<T> = std::result::Result<T, String>;
pub fn text<E: std::fmt::Display>(e: E) -> String { e.to_string() }
pub fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64) }

/// Each entry upgrades the database by one version. Never change an entry that was released; add a new one.
const VERSIONS: &[&str] = &["
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;

-- The folders I chose. `volume` + `inside` find the folder again when Windows gives the drive another letter.
CREATE TABLE roots (
  id INTEGER PRIMARY KEY, path TEXT NOT NULL, volume TEXT NOT NULL, volume_name TEXT NOT NULL DEFAULT '', inside TEXT NOT NULL,
  removable INTEGER NOT NULL DEFAULT 0, read_only INTEGER NOT NULL DEFAULT 0, state TEXT NOT NULL DEFAULT 'connected',
  exclude TEXT NOT NULL DEFAULT '[]', added INTEGER NOT NULL, scanned INTEGER);

-- One row for every file. Files are never merged.
CREATE TABLE files (
  id INTEGER PRIMARY KEY, root INTEGER NOT NULL REFERENCES roots(id), path TEXT NOT NULL, folder TEXT NOT NULL, name TEXT NOT NULL, ext TEXT NOT NULL,
  size INTEGER NOT NULL, modified INTEGER NOT NULL, state TEXT NOT NULL DEFAULT 'present', online_only INTEGER NOT NULL DEFAULT 0,
  fingerprint TEXT, content INTEGER REFERENCES contents(id), stale INTEGER NOT NULL DEFAULT 0, guess_title TEXT NOT NULL, guess_key TEXT NOT NULL, guess_author TEXT NOT NULL DEFAULT '',
  tries INTEGER NOT NULL DEFAULT 0, reading INTEGER NOT NULL DEFAULT 0, problem TEXT NOT NULL DEFAULT '',
  added INTEGER NOT NULL, deleted INTEGER, badge TEXT NOT NULL DEFAULT '', hidden INTEGER NOT NULL DEFAULT 0, removed INTEGER,
  UNIQUE (root, path));
CREATE INDEX files_content ON files(content);
CREATE INDEX files_fingerprint ON files(fingerprint);
CREATE INDEX files_size ON files(size);
CREATE INDEX files_folder ON files(root, folder);
CREATE INDEX files_unmarked ON files(id) WHERE fingerprint IS NULL;
CREATE INDEX files_unread ON files(id) WHERE content IS NULL OR stale = 1;

-- What is inside. Byte-for-byte equal files share one row, so they share progress and notes.
CREATE TABLE contents (
  id INTEGER PRIMARY KEY, fingerprint TEXT NOT NULL, sha256 TEXT, book_key TEXT NOT NULL UNIQUE, size INTEGER NOT NULL,
  format TEXT NOT NULL, health TEXT NOT NULL, reason TEXT NOT NULL DEFAULT '',
  title TEXT NOT NULL, title_key TEXT NOT NULL, title_guessed INTEGER NOT NULL DEFAULT 0, copy_mark INTEGER,
  series TEXT NOT NULL DEFAULT '', series_key TEXT NOT NULL DEFAULT '', volume TEXT, volume_sort REAL,
  author TEXT NOT NULL DEFAULT '', author_key TEXT NOT NULL DEFAULT '', language TEXT NOT NULL DEFAULT '', publisher TEXT NOT NULL DEFAULT '',
  identifier TEXT NOT NULL DEFAULT '', description TEXT NOT NULL DEFAULT '', published TEXT NOT NULL DEFAULT '',
  pages INTEGER, words INTEGER NOT NULL DEFAULT 0, characters INTEGER NOT NULL DEFAULT 0,
  chapters INTEGER NOT NULL DEFAULT 0, first_chapter INTEGER, last_chapter INTEGER, detected INTEGER NOT NULL DEFAULT 0, has_toc INTEGER NOT NULL DEFAULT 0,
  images INTEGER NOT NULL DEFAULT 0, image_width INTEGER, image_height INTEGER, has_audio INTEGER NOT NULL DEFAULT 0, has_video INTEGER NOT NULL DEFAULT 0,
  scanned INTEGER NOT NULL DEFAULT 0, text_reliable INTEGER NOT NULL DEFAULT 0, has_cover INTEGER NOT NULL DEFAULT 0, cover_mark BLOB, text_marks BLOB,
  chapter_list BLOB, info BLOB, work INTEGER REFERENCES works(id), rating INTEGER, review TEXT NOT NULL DEFAULT '', quality TEXT NOT NULL DEFAULT '',
  favourite INTEGER NOT NULL DEFAULT 0, edits TEXT NOT NULL DEFAULT '{}', read_at INTEGER NOT NULL);
CREATE INDEX contents_fingerprint ON contents(fingerprint);
CREATE INDEX contents_title ON contents(title_key);
CREATE INDEX contents_series ON contents(series_key);
CREATE INDEX contents_work ON contents(work);
CREATE INDEX contents_identifier ON contents(identifier) WHERE identifier <> '';

CREATE TABLE authors (id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, name TEXT NOT NULL);
CREATE TABLE content_authors (content INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE, author INTEGER NOT NULL REFERENCES authors(id), place INTEGER NOT NULL, PRIMARY KEY (content, author)) WITHOUT ROWID;
CREATE INDEX content_authors_author ON content_authors(author);

-- Books that share a word, a cover pattern or a text mark are compared. Nothing else is.
CREATE TABLE clues (clue INTEGER NOT NULL, content INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE, PRIMARY KEY (clue, content)) WITHOUT ROWID;
CREATE INDEX clues_content ON clues(content);

-- The same novel in all its versions.
CREATE TABLE works (id INTEGER PRIMARY KEY, main_content INTEGER, main_chosen INTEGER NOT NULL DEFAULT 0);
CREATE TABLE matches (
  a INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE, b INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE,
  level TEXT NOT NULL, score REAL NOT NULL, look REAL NOT NULL DEFAULT 0, reasons TEXT NOT NULL, decision TEXT, PRIMARY KEY (a, b), CHECK (a < b)) WITHOUT ROWID;
CREATE INDEX matches_b ON matches(b);

CREATE TABLE progress (
  content INTEGER PRIMARY KEY REFERENCES contents(id) ON DELETE CASCADE, place TEXT NOT NULL DEFAULT '', fraction REAL NOT NULL DEFAULT 0, page INTEGER, pages INTEGER,
  chapter INTEGER, chapter_fraction REAL NOT NULL DEFAULT 0, status TEXT NOT NULL DEFAULT '', opened INTEGER, changed INTEGER NOT NULL DEFAULT 0, seconds INTEGER NOT NULL DEFAULT 0, finished INTEGER);
CREATE TABLE chapter_reads (content INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE, chapter INTEGER NOT NULL, read INTEGER NOT NULL, by_hand INTEGER NOT NULL DEFAULT 0, at INTEGER NOT NULL, PRIMARY KEY (content, chapter)) WITHOUT ROWID;
CREATE TABLE sessions (day TEXT NOT NULL, content INTEGER NOT NULL, seconds INTEGER NOT NULL DEFAULT 0, chapters INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (day, content)) WITHOUT ROWID;

CREATE TABLE tags (content INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE, kind TEXT NOT NULL, name TEXT NOT NULL, PRIMARY KEY (content, kind, name)) WITHOUT ROWID;
CREATE INDEX tags_name ON tags(kind, name);

CREATE TABLE changes (
  id INTEGER PRIMARY KEY, at INTEGER NOT NULL, kind TEXT NOT NULL, batch INTEGER NOT NULL, file INTEGER, content INTEGER, root INTEGER,
  path TEXT NOT NULL DEFAULT '', old_path TEXT NOT NULL DEFAULT '', details TEXT NOT NULL DEFAULT '{}', seen INTEGER NOT NULL DEFAULT 0);
CREATE INDEX changes_at ON changes(at);

CREATE TABLE shelves (id INTEGER PRIMARY KEY, name TEXT NOT NULL, view TEXT NOT NULL, place REAL NOT NULL, hidden INTEGER NOT NULL DEFAULT 0);

-- Bangla vowel signs belong to category M. Without M*, SQLite would cut Bangla words into pieces.
CREATE VIRTUAL TABLE search USING fts5(title, author, file, series, tokenize = \"unicode61 remove_diacritics 0 categories 'L* N* Co M*'\", prefix = '2 3');
", "
-- When I last changed what: needed to merge two devices (exchange.rs). A tag is \"tag:kind:name\", also after it was taken away.
CREATE TABLE marked (content INTEGER NOT NULL REFERENCES contents(id) ON DELETE CASCADE, field TEXT NOT NULL, at INTEGER NOT NULL, PRIMARY KEY (content, field)) WITHOUT ROWID;
CREATE TRIGGER marked_rating AFTER UPDATE OF rating ON contents WHEN OLD.rating IS NOT NEW.rating BEGIN
  DELETE FROM marked WHERE content = NEW.id AND field = 'rating';
  INSERT INTO marked VALUES (NEW.id, 'rating', CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
CREATE TRIGGER marked_review AFTER UPDATE OF review ON contents WHEN OLD.review IS NOT NEW.review BEGIN
  DELETE FROM marked WHERE content = NEW.id AND field = 'review';
  INSERT INTO marked VALUES (NEW.id, 'review', CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
CREATE TRIGGER marked_quality AFTER UPDATE OF quality ON contents WHEN OLD.quality IS NOT NEW.quality BEGIN
  DELETE FROM marked WHERE content = NEW.id AND field = 'quality';
  INSERT INTO marked VALUES (NEW.id, 'quality', CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
CREATE TRIGGER marked_favourite AFTER UPDATE OF favourite ON contents WHEN OLD.favourite IS NOT NEW.favourite BEGIN
  DELETE FROM marked WHERE content = NEW.id AND field = 'favourite';
  INSERT INTO marked VALUES (NEW.id, 'favourite', CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
CREATE TRIGGER marked_edits AFTER UPDATE OF edits ON contents WHEN OLD.edits IS NOT NEW.edits BEGIN
  DELETE FROM marked WHERE content = NEW.id AND field = 'edits';
  INSERT INTO marked VALUES (NEW.id, 'edits', CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
CREATE TRIGGER marked_tag_insert AFTER INSERT ON tags WHEN NEW.kind <> 'subject' AND EXISTS (SELECT 1 FROM contents WHERE id = NEW.content) BEGIN
  DELETE FROM marked WHERE content = NEW.content AND field = 'tag:' || NEW.kind || ':' || NEW.name;
  INSERT INTO marked VALUES (NEW.content, 'tag:' || NEW.kind || ':' || NEW.name, CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
CREATE TRIGGER marked_tag_delete AFTER DELETE ON tags WHEN OLD.kind <> 'subject' AND EXISTS (SELECT 1 FROM contents WHERE id = OLD.content) BEGIN
  DELETE FROM marked WHERE content = OLD.content AND field = 'tag:' || OLD.kind || ':' || OLD.name;
  INSERT INTO marked VALUES (OLD.content, 'tag:' || OLD.kind || ':' || OLD.name, CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER));
END;
-- From another device, about books that are not here (yet).
CREATE TABLE waiting (book_key TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE sessions_elsewhere (device TEXT NOT NULL, day TEXT NOT NULL, book_key TEXT NOT NULL, seconds INTEGER NOT NULL, chapters INTEGER NOT NULL, PRIMARY KEY (device, day, book_key)) WITHOUT ROWID;
CREATE VIEW all_sessions AS SELECT day, content, seconds, chapters FROM sessions UNION ALL SELECT e.day, c.id, e.seconds, e.chapters FROM sessions_elsewhere e LEFT JOIN contents c ON c.book_key = e.book_key;
ALTER TABLE shelves ADD COLUMN uid TEXT NOT NULL DEFAULT '';
ALTER TABLE shelves ADD COLUMN changed INTEGER NOT NULL DEFAULT 0;
UPDATE shelves SET uid = lower(hex(randomblob(8)));
CREATE TABLE shelves_gone (uid TEXT PRIMARY KEY, at INTEGER NOT NULL) WITHOUT ROWID;
", "
-- My own pictures as covers. They are kept here and not only as files, so that a backup has them.
CREATE TABLE own_covers (content INTEGER PRIMARY KEY REFERENCES contents(id) ON DELETE CASCADE, jpeg BLOB NOT NULL, at INTEGER NOT NULL);
", "
-- 1: this version understands the format better than the one that read the file, so it is read once more.
-- When a later version learns something, it only needs another UPDATE like this one.
ALTER TABLE contents ADD COLUMN again INTEGER NOT NULL DEFAULT 0;
UPDATE contents SET again = 1 WHERE format NOT IN ('epub', 'pdf');
", "
-- Before build 17, Android had no covers for PDF files.
UPDATE contents SET again = 1 WHERE format = 'pdf' AND has_cover = 0;
"];

pub struct Opened { pub db: Connection, pub message: Option<String> }

/// Negative: in KB. Light mode uses less.
pub const CACHE: i64 = -32_000;

fn configure(db: &Connection) -> rusqlite::Result<()> {
    db.busy_timeout(Duration::from_secs(10))?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    db.pragma_update(None, "foreign_keys", true)?;
    db.pragma_update(None, "cache_size", CACHE)?;
    db.pragma_update(None, "temp_store", "MEMORY")?;
    crate::query::prepare(db)
}

fn healthy(db: &Connection) -> bool {
    db.query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0)).is_ok_and(|s| s == "ok")
}

fn upgrade(db: &mut Connection) -> Result<()> {
    let version: usize = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).map_err(text)? as usize;
    if version > VERSIONS.len() { return Err("This library was made by a newer version of MyShelf. Install the newer version to open it.".into()) }
    for (i, sql) in VERSIONS.iter().enumerate().skip(version) {
        let step = db.transaction().map_err(text)?;
        step.execute_batch(sql).map_err(text)?;
        step.pragma_update(None, "user_version", i as i64 + 1).map_err(text)?;
        step.commit().map_err(text)?;
    }
    Ok(())
}

/// "Restore a backup": checks the file and uses it at the next start. The library of now is kept as a file.
pub fn restore_next_time(folder: &Path, backup: &Path) -> Result<()> {
    check_backup(backup)?;
    let part = folder.join("restore.tmp");
    std::fs::copy(backup, &part).map_err(text)?;
    check_backup(&part)?;
    std::fs::rename(part, folder.join("restore.db")).map_err(text)
}

fn restore_if_asked(folder: &Path) -> Result<Option<String>> {
    let (new, path) = (folder.join("restore.db"), folder.join("library.db"));
    if !new.exists() { return Ok(None) }
    if path.exists() {
        let aside = folder.join("backups").join(format!("library-before-restore-{}.db", now()));
        std::fs::create_dir_all(folder.join("backups")).map_err(text)?;
        // The newest changes may still be in the "-wal" file. Copying through SQLite includes them.
        if let Err(e) = Connection::open(&path).map_err(text).and_then(|db| copy_to(&db, &aside)) { return Err(format!("The backup was not restored, because the library of now could not be saved first: {e}")) }
        for end in ["-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{end}", path.display())); }
    }
    std::fs::rename(&new, &path).map_err(text)?;
    Ok(Some("The backup was restored. The library from before is still in the list of backups.".into()))
}

/// Opens the library. A damaged database is set aside, never deleted, and the newest good backup is used.
pub fn open(folder: &Path) -> Result<Opened> {
    std::fs::create_dir_all(folder.join("covers")).map_err(|e| format!("The data folder cannot be used: {e}"))?;
    let restored = restore_if_asked(folder)?;
    let path = folder.join("library.db");
    let attempt = |path: &Path| -> Result<Connection> {
        let mut db = Connection::open(path).map_err(text)?;
        if !healthy(&db) { return Err("damaged".into()) }
        configure(&db).map_err(text)?;
        upgrade(&mut db)?;
        Ok(db)
    };
    match attempt(&path) {
        Ok(db) => { if restored.is_some() { covers_again(folder, &db)? } Ok(Opened { db, message: restored }) }
        Err(e) if e.contains("newer version") || e.contains("locked") => Err(e),
        Err(e) => {
            let aside = folder.join(format!("library-damaged-{}.db", now()));
            for end in ["-wal", "-shm"] { let _ = std::fs::rename(format!("{}{end}", path.display()), format!("{}{end}", aside.display())); }
            std::fs::rename(&path, &aside).map_err(|m| format!("The library is damaged ({e}) and cannot be set aside: {m}"))?;
            for backup in backups(folder) {
                if check_backup(&backup).is_err() { continue }
                std::fs::copy(&backup, &path).map_err(text)?;
                if let Ok(db) = attempt(&path) {
                    covers_again(folder, &db)?;
                    let name = backup.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    return Ok(Opened { db, message: Some(format!("The library was damaged. The backup {name} is used now. The damaged file was kept: {}", aside.display())) });
                }
            }
            let db = attempt(&path)?;
            covers_again(folder, &db)?;
            Ok(Opened { db, message: Some(format!("The library was damaged and no backup was found, so it starts empty. Your books are not affected. The damaged file was kept: {}", aside.display())) })
        }
    }
}

pub const COVERS_AGAIN: &str = "covers_again";
/// The cover files are named after the numbers of the books, and another database has other numbers.
/// Without this, a book could show the cover of another one. The engine makes them again.
fn covers_again(folder: &Path, db: &Connection) -> Result<()> {
    set_setting(db, COVERS_AGAIN, "1")?;
    let covers = folder.join("covers");
    std::fs::remove_dir_all(&covers).and_then(|_| std::fs::create_dir_all(&covers)).map_err(|e| format!("The old covers cannot be removed: {e}"))
}

/// A second connection for the screen, so that reading never waits for the scan.
pub fn open_reader(folder: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(folder.join("library.db"), OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(text)?;
    configure(&db).map_err(text)?;
    db.pragma_update(None, "query_only", true).map_err(text)?;
    Ok(db)
}

/// Newest first.
pub fn backups(folder: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(folder.join("backups")).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "db")).collect();
    let age = |p: &PathBuf| p.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
    all.sort_by_key(|p| std::cmp::Reverse((age(p), p.clone())));
    all
}

pub fn check_backup(path: &Path) -> Result<()> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(text)?;
    let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(text)?;
    if version < 1 || version as usize > VERSIONS.len() { return Err("This file is not a MyShelf library".into()) }
    let ok = healthy(&db) && db.prepare("SELECT 1 FROM files, contents, progress LIMIT 1").is_ok();
    if ok { Ok(()) } else { Err("This backup is damaged".into()) }
}

pub fn copy_to(db: &Connection, target: &Path) -> Result<()> {
    let mut copy = Connection::open(target).map_err(text)?;
    Backup::new(db, &mut copy).map_err(text)?.run_to_completion(500, Duration::ZERO, None).map_err(text)?;
    // One plain file, without a second "-wal" file beside it.
    copy.pragma_update(None, "journal_mode", "DELETE").map_err(text)
}

/// One backup per day. The newest seven are kept.
pub fn daily_backup(db: &Connection, folder: &Path) -> Result<Option<PathBuf>> {
    let day: String = db.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0)).map_err(text)?;
    let place = folder.join("backups");
    std::fs::create_dir_all(&place).map_err(text)?;
    let target = place.join(format!("library-{day}.db"));
    if target.exists() { return Ok(None) }
    let part = place.join("unfinished.tmp");
    let _ = std::fs::remove_file(&part);
    copy_to(db, &part)?;
    check_backup(&part)?;
    std::fs::rename(&part, &target).map_err(text)?;
    // Only the automatic ones. Backups I made myself, and those from before a restore, stay.
    let automatic = |p: &PathBuf| p.file_stem().is_some_and(|n| n.len() == "library-2026-01-01".len());
    for old in backups(folder).into_iter().filter(automatic).skip(7) { std::fs::remove_file(old).map_err(text)? }
    Ok(Some(target))
}

pub fn setting(db: &Connection, key: &str) -> Option<String> {
    db.query_row("SELECT value FROM settings WHERE key = ?", [key], |r| r.get(0)).optional().ok().flatten()
}
pub fn set_setting(db: &Connection, key: &str, value: &str) -> Result<()> {
    db.execute("INSERT INTO settings VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value", params![key, value]).map_err(text).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_library_is_upgraded_and_keeps_its_shelves() {
        let folder = crate::testing::folder("upgrade");
        let old = Connection::open(folder.join("library.db")).unwrap();
        old.execute_batch(VERSIONS[0]).unwrap();
        old.pragma_update(None, "user_version", 1).unwrap();
        old.execute("INSERT INTO shelves (name, view, place) VALUES ('Mine', '{}', 1)", []).unwrap();
        drop(old);
        let now = open(&folder).unwrap();
        assert!(now.message.is_none());
        let (name, uid): (String, String) = now.db.query_row("SELECT name, uid FROM shelves", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((name.as_str(), uid.len()), ("Mine", 16));
    }
}
