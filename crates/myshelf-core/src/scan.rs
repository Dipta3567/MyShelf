//! Keeps the list of files equal to what is on the disk.
//!
//! Listing is separate from reading, so that all files are visible at once. A missing drive or
//! an unreadable folder never counts as "deleted".

use crate::db::{now, text, Result};
use crate::disk::{self, Drives, Volume};
use crate::names::clean_file_name;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Root { pub id: i64, pub path: PathBuf, pub volume: String, pub inside: String, pub removable: bool, pub read_only: bool, pub state: String, pub exclude: Vec<String>, pub scanned: bool }

pub fn roots(db: &Connection) -> Result<Vec<Root>> {
    let mut find = db.prepare_cached("SELECT id, path, volume, inside, removable, read_only, state, exclude, scanned FROM roots ORDER BY id").map_err(text)?;
    let all = find.query_map([], |r| Ok(Root {
        id: r.get(0)?, path: r.get::<_, String>(1)?.into(), volume: r.get(2)?, inside: r.get(3)?, removable: r.get(4)?, read_only: r.get(5)?, state: r.get(6)?,
        exclude: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or_default(), scanned: r.get::<_, Option<i64>>(8)?.is_some(),
    })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
    all
}

fn slashes(path: &str) -> String { path.replace('\\', "/").trim_end_matches('/').to_string() }
fn same_letters(path: &str) -> String { if cfg!(windows) { path.to_lowercase() } else { path.to_string() } }

/// Adds a folder. A folder inside a chosen one is refused; a folder around chosen ones takes them over.
pub fn add_root(db: &mut Connection, drives: &dyn Drives, path: &Path, exclude: &[String]) -> Result<i64> {
    let real = std::fs::canonicalize(path).map_err(|e| format!("The folder cannot be opened: {e}"))?;
    if !real.is_dir() { return Err("This is not a folder".into()) }
    let full = slashes(&disk::plain(&real));
    let volume = drives.volume_of(Path::new(&disk::plain(&real))).ok_or("The drive of this folder cannot be recognised")?;
    let inside = full.get(slashes(&volume.mount.to_string_lossy()).len()..).unwrap_or("").trim_start_matches('/').to_string();
    let step = db.transaction().map_err(text)?;
    let id = {
        let mut children = Vec::new();
        for root in roots(&step)? {
            if root.volume != volume.id { continue }
            let (old, new) = (same_letters(&root.inside), same_letters(&inside));
            if old == new { return Err("This folder is already in the library".into()) }
            if old.is_empty() || new.starts_with(&format!("{old}/")) { return Err(format!("This folder is already included, because it is inside {}", root.path.display())) }
            if new.is_empty() || old.starts_with(&format!("{new}/")) { children.push(root) }
        }
        step.execute("INSERT INTO roots (path, volume, volume_name, inside, removable, read_only, exclude, added) VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7)",
            params![full, volume.id, volume.name, inside, volume.removable, serde_json::to_string(exclude).map_err(text)?, now()]).map_err(text)?;
        let id = step.last_insert_rowid();
        for child in children {
            let prefix = child.inside.get(if inside.is_empty() { 0 } else { inside.len() + 1 }..).unwrap_or("").to_string() + "/";
            step.execute("UPDATE files SET root = ?1, path = ?2 || path, folder = CASE folder WHEN '' THEN ?3 ELSE ?2 || folder END WHERE root = ?4", params![id, prefix, prefix.trim_end_matches('/'), child.id]).map_err(text)?;
            step.execute("UPDATE changes SET root = ?1 WHERE root = ?2", params![id, child.id]).map_err(text)?;
            step.execute("DELETE FROM roots WHERE id = ?", [child.id]).map_err(text)?;
        }
        id
    };
    step.commit().map_err(text)?;
    Ok(id)
}

/// Looks which drives are connected and updates the paths. Returns true if something changed.
pub fn find_drives(db: &Connection, drives: &dyn Drives) -> Result<bool> {
    let mut connected: Option<Vec<Volume>> = None;
    let mut changed = false;
    for root in roots(db)? {
        let here = drives.volume_of(&root.path).filter(|v| v.id == root.volume && root.path.is_dir());
        let (state, path) = match here {
            Some(_) => ("connected", root.path.clone()),
            None => {
                let all = connected.get_or_insert_with(|| drives.connected());
                match all.iter().filter(|v| v.id == root.volume).map(|v| v.mount.join(&root.inside)).find(|p| p.is_dir()) {
                    Some(path) => ("connected", path),
                    None => ("missing", root.path.clone()),
                }
            }
        };
        // Only I can say that a changed place is right (`confirm_root`), or the known files come back.
        let state = if state == "connected" && root.state != "connected" && !sample_fits(db, root.id, &path)? { "unsure" } else { state };
        let path = slashes(&path.to_string_lossy());
        if state != root.state || path != slashes(&root.path.to_string_lossy()) {
            db.execute("UPDATE roots SET state = ?, path = ? WHERE id = ?", params![state, path, root.id]).map_err(text)?;
            changed = true;
        }
    }
    Ok(changed)
}

/// The same, but the library counts as changed only if something really changed.
pub fn find_drives_quietly(engine: &crate::engine::Engine) -> Result<bool> {
    let before: Vec<(String, PathBuf)> = engine.read(roots)?.into_iter().map(|r| (r.state, r.path)).collect();
    let same = before.iter().all(|(state, path)| (state == "connected") == path.is_dir());
    if same && before.iter().all(|(state, _)| state == "connected" || state == "unsure") { return Ok(false) }
    engine.find_drives()
}

/// I confirm that this is my folder, although its files are different now.
pub fn confirm_root(db: &Connection, root: i64) -> Result<()> { db.execute("UPDATE roots SET state = 'connected' WHERE id = ? AND state = 'unsure'", [root]).map_err(text).map(|_| ()) }

/// A drive that comes back must contain some files that I know from it.
fn sample_fits(db: &Connection, root: i64, path: &Path) -> Result<bool> {
    let mut find = db.prepare("SELECT path, size FROM files WHERE root = ? AND state = 'present' ORDER BY size DESC LIMIT 20").map_err(text)?;
    let known: Vec<(String, u64)> = find.query_map([root], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let found = known.iter().filter(|(p, size)| std::fs::metadata(disk::long(&path.join(p))).is_ok_and(|m| m.len() == *size)).count();
    Ok(known.is_empty() || found * 4 >= known.len())
}

struct Found { size: u64, modified: i64, online_only: bool }

#[derive(Debug, Clone)]
pub struct Limits { pub formats: Vec<String>, pub min_size: u64 }
impl Default for Limits { fn default() -> Self { Limits { formats: crate::reader::EXTENSIONS.iter().map(|s| s.to_string()).collect(), min_size: 0 } } }

/// `*` stands for any letters.
fn fits(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = name.strip_prefix(first) else { return false };
    let parts: Vec<&str> = parts.collect();
    if parts.is_empty() { return rest.is_empty() }
    for (i, part) in parts.iter().enumerate() {
        if i == parts.len() - 1 { return rest.ends_with(part) }
        match rest.find(part) { Some(at) => rest = &rest[at + part.len()..], None => return false }
    }
    true
}

pub fn excluded(patterns: &[String], path: &str) -> bool {
    let path = path.to_lowercase();
    patterns.iter().map(|p| slashes(&p.to_lowercase())).filter(|p| !p.is_empty()).any(|p| fits(&p, &path) || fits(&format!("{p}/*"), &path) || !p.contains('/') && path.split('/').any(|part| fits(&p, part)))
}

type Listing = (HashMap<String, Found>, Vec<String>);

/// All book files below the folder, and the folders that could not be read. Links are not followed, so a loop is impossible.
fn list(root: &Root, limits: &Limits) -> std::io::Result<Listing> {
    let base = disk::long(&root.path);
    std::fs::read_dir(&base)?;
    let inside = |p: &Path| p.strip_prefix(&base).ok().map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
    let (mut files, mut broken) = (HashMap::new(), Vec::new());
    let walk = walkdir::WalkDir::new(&base).follow_links(false).into_iter().filter_entry(|e| {
        let name = e.file_name().to_string_lossy();
        e.depth() == 0 || !(name.starts_with('.') || name.eq_ignore_ascii_case("$RECYCLE.BIN") || name.eq_ignore_ascii_case("System Volume Information")) && !excluded(&root.exclude, &inside(e.path()))
    });
    for entry in walk {
        let entry = match entry { Ok(e) => e, Err(e) => { broken.push(e.path().map(&inside).unwrap_or_default()); continue } };
        if !entry.file_type().is_file() { continue }
        let name = entry.file_name().to_string_lossy();
        let extension = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
        // "book.epub.crdownload", "book.part" and "book.tmp" are left out, because their last part is not a book format.
        if !limits.formats.contains(&extension) || name.starts_with("~$") { continue }
        let Ok(meta) = entry.metadata() else { broken.push(inside(entry.path())); continue };
        if meta.len() < limits.min_size { continue }
        // A ZIP is shown only if it has books inside. Files in the cloud are not downloaded to find out.
        if extension == "zip" && (disk::online_only(&meta) || !crate::archive::has_books(entry.path())) { continue }
        let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
        files.insert(inside(entry.path()), Found { size: meta.len(), modified, online_only: disk::online_only(&meta) });
    }
    Ok((files, broken))
}

/// FAT drives round the time, and may shift it by whole time zones.
fn same_time(a: i64, b: i64, removable: bool) -> bool {
    let gap = (a - b).abs();
    const QUARTER: i64 = 15 * 60 * 1000;
    gap <= 2000 || removable && gap <= 14 * 4 * QUARTER + 2000 && (gap % QUARTER <= 2000 || gap % QUARTER >= QUARTER - 2000)
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Summary { pub added: usize, pub deleted: usize, pub returned: usize, pub moved: usize, pub changed: usize, pub total: usize, pub first_time: bool }

struct Row { id: i64, size: i64, modified: i64, present: bool }

pub fn log(db: &Connection, batch: i64, kind: &str, file: Option<i64>, root: Option<i64>, path: &str, old: &str, details: &serde_json::Value) -> Result<()> {
    db.prepare_cached("INSERT INTO changes (at, kind, batch, file, content, root, path, old_path, details) VALUES (?1, ?2, ?3, ?4, (SELECT content FROM files WHERE id = ?4), ?5, ?6, ?7, ?8)").map_err(text)?
        .execute(params![now(), kind, batch, file, root, path, old, details.to_string()]).map_err(text).map(|_| ())
}

/// Compares one folder with the database and writes down the differences.
pub fn compare(db: &mut Connection, root: &Root, limits: &Limits) -> Result<Summary> {
    let (mut found, broken) = list(root, limits).map_err(|e| format!("{} cannot be read: {e}", root.path.display()))?;
    if found.is_empty() {
        let known: i64 = db.query_row("SELECT count(*) FROM files WHERE root = ? AND state = 'present'", [root.id], |r| r.get(0)).map_err(text)?;
        // A whole library does not disappear at once. More likely the drive or a cloud folder is not ready.
        if known >= 10 {
            db.execute("UPDATE roots SET state = 'unsure' WHERE id = ?", [root.id]).map_err(text)?;
            return Err(format!("{} is empty now, but it had {known} books. Nothing was changed. Confirm the folder if this is right.", root.path.display()));
        }
    }
    let step = db.transaction().map_err(text)?;
    let batch = now();
    let mut result = Summary { total: found.len(), first_time: !root.scanned, ..Default::default() };
    let mut known: HashMap<String, Row> = HashMap::new();
    {
        let mut all = step.prepare("SELECT path, id, size, modified, state = 'present' FROM files WHERE root = ?").map_err(text)?;
        for row in all.query_map([root.id], |r| Ok((r.get::<_, String>(0)?, Row { id: r.get(1)?, size: r.get(2)?, modified: r.get(3)?, present: r.get(4)? }))).map_err(text)? { let (p, r) = row.map_err(text)?; known.insert(p, r); }
    }
    let mut missing: HashSet<i64> = HashSet::new();
    for (path, row) in &known {
        match found.remove(path) {
            Some(f) => {
                let changed = f.size as i64 != row.size || !same_time(f.modified, row.modified, root.removable);
                if !row.present {
                    step.prepare_cached("UPDATE files SET state = 'present', deleted = NULL, removed = NULL WHERE id = ?").map_err(text)?.execute([row.id]).map_err(text)?;
                    log(&step, batch, "returned", Some(row.id), Some(root.id), path, "", &serde_json::json!({}))?;
                    result.returned += 1;
                }
                if changed {
                    // Read again. Until that is done, the old details stay visible.
                    step.prepare_cached("UPDATE files SET size = ?, modified = ?, online_only = ?, fingerprint = NULL, stale = content IS NOT NULL, tries = 0, reading = 0 WHERE id = ?").map_err(text)?.execute(params![f.size as i64, f.modified, f.online_only, row.id]).map_err(text)?;
                    result.changed += 1;
                } else if f.modified != row.modified {
                    step.prepare_cached("UPDATE files SET modified = ? WHERE id = ?").map_err(text)?.execute(params![f.modified, row.id]).map_err(text)?;
                }
            }
            None if row.present && !broken.iter().any(|b| b.is_empty() || path == b || path.starts_with(&format!("{b}/"))) => { missing.insert(row.id); }
            None => {}
        }
    }
    // New paths: a moved or returned file is recognised by its fingerprint.
    let mut new: Vec<(String, Found)> = found.into_iter().collect();
    new.sort_by(|a, b| a.0.cmp(&b.0));
    for (path, f) in new {
        let name = path.rsplit('/').next().unwrap_or(&path).to_string();
        let folder = path.strip_suffix(&name).unwrap_or("").trim_end_matches('/').to_string();
        let extension = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
        let full = disk::long(&root.path.join(&path));
        let mut fingerprint = None;
        let candidates: Vec<(i64, String, String, bool, i64, String)> = if f.online_only { vec![] } else {
            step.prepare_cached("SELECT f.id, f.path, f.fingerprint, f.state = 'present', f.root, r.path || '/' || f.path FROM files f JOIN roots r ON r.id = f.root WHERE f.size = ? AND f.fingerprint IS NOT NULL AND (f.state = 'deleted' OR r.state = 'connected') ORDER BY f.name = ? DESC, f.state = 'present' DESC, f.deleted DESC").map_err(text)?
                .query_map(params![f.size as i64, name], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?
        };
        let mut old = None;
        for c in candidates {
            // A present file counts only if it is gone from its old place (here or in another chosen folder).
            if c.3 && !(missing.contains(&c.0) || c.4 != root.id && matches!(std::fs::symlink_metadata(disk::long(Path::new(&c.5))), Err(e) if e.kind() == std::io::ErrorKind::NotFound)) { continue }
            if fingerprint.is_none() { fingerprint = disk::fingerprint(&full).ok() }
            if fingerprint.as_deref() == Some(&c.2) { old = Some(c); break }
        }
        let guess = clean_file_name(&name, None);
        if let Some((id, old_path, _, was_present, old_root, _)) = old {
            missing.remove(&id);
            step.prepare_cached("UPDATE files SET root = ?, path = ?, folder = ?, name = ?, ext = ?, modified = ?, state = 'present', deleted = NULL, removed = NULL, guess_title = ?, guess_key = ?, guess_author = ? WHERE id = ?").map_err(text)?
                .execute(params![root.id, path, folder, name, extension, f.modified, guess.title, guess.key, guess.author.unwrap_or_default(), id]).map_err(text)?;
            let kind = if was_present { result.moved += 1; "moved" } else { result.returned += 1; "returned" };
            log(&step, batch, kind, Some(id), Some(root.id), &path, &old_path, &serde_json::json!({ "old_root": old_root }))?;
            continue;
        }
        step.prepare_cached("INSERT INTO files (root, path, folder, name, ext, size, modified, online_only, fingerprint, guess_title, guess_key, guess_author, added, badge) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)").map_err(text)?
            .execute(params![root.id, path, folder, name, extension, f.size as i64, f.modified, f.online_only, fingerprint, guess.title, guess.key, guess.author.unwrap_or_default(), batch, if root.scanned { "new" } else { "" }]).map_err(text)?;
        let id = step.last_insert_rowid();
        step.prepare_cached("INSERT INTO search (rowid, title, author, file, series) VALUES (?, ?, ?, ?, '')").map_err(text)?.execute(params![id, guess.title, "", name]).map_err(text)?;
        if root.scanned { log(&step, batch, "added", Some(id), Some(root.id), &path, "", &serde_json::json!({}))? }
        result.added += 1;
    }
    for id in &missing {
        step.prepare_cached("UPDATE files SET state = 'deleted', deleted = ? WHERE id = ?").map_err(text)?.execute(params![batch, id]).map_err(text)?;
        let path: String = step.prepare_cached("SELECT path FROM files WHERE id = ?").map_err(text)?.query_row([id], |r| r.get(0)).map_err(text)?;
        log(&step, batch, "deleted", Some(*id), Some(root.id), &path, "", &serde_json::json!({}))?;
    }
    result.deleted = missing.len();
    if !root.scanned { log(&step, batch, "scanned", None, Some(root.id), "", "", &serde_json::json!({ "files": result.added }))? }
    step.execute("UPDATE roots SET scanned = ? WHERE id = ?", params![batch, root.id]).map_err(text)?;
    step.commit().map_err(text)?;
    Ok(result)
}

/// The real path of a file, and whether it can be opened now.
pub fn locate(db: &Connection, file: i64) -> Result<Option<(PathBuf, Root)>> {
    let row: Option<(i64, String)> = db.prepare_cached("SELECT root, path FROM files WHERE id = ?").map_err(text)?.query_row([file], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(text)?;
    let Some((root, path)) = row else { return Ok(None) };
    Ok(roots(db)?.into_iter().find(|r| r.id == root).map(|r| (r.path.join(path), r)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusions() {
        let p = |s: &str| vec![s.to_string()];
        assert!(excluded(&p("Private"), "Novels/private/a.epub"));
        assert!(excluded(&p("Novels/Old"), "Novels/Old/x/a.epub"));
        assert!(excluded(&p("*sample*"), "Novels/my Sample 1.pdf"));
        assert!(!excluded(&p("Old"), "Novels/Older/a.epub"));
        assert!(!excluded(&p(""), "a.epub"));
    }

    #[test]
    fn times_on_portable_drives() {
        assert!(same_time(1_000_000, 1_001_900, false));
        assert!(!same_time(0, 6 * 3_600_000, false));
        assert!(same_time(0, 6 * 3_600_000 + 1000, true));
        assert!(!same_time(0, 6 * 3_600_000 + 400_000, true));
    }
}
