//! The Changes page: what was added, deleted, moved and changed, newest first.

use crate::db::{text, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Filter { pub kind: String, pub root: Option<i64>, pub since: Option<i64>, pub until: Option<i64> }

/// Many files of one folder that changed together are one entry.
#[derive(Debug, Serialize)]
pub struct Change { pub id: i64, pub at: i64, pub kind: String, pub root: Option<i64>, pub root_path: String, pub folder: String, pub count: i64, pub path: String, pub old_path: String, pub title: String, pub file: Option<i64>, pub content: Option<i64>, pub details: serde_json::Value, pub unseen: bool, pub cover: bool, /// "Another copy of X: has 200 more chapters"
    pub copy_of: Option<(String, i64)> }

pub fn list(db: &Connection, filter: &Filter, offset: i64, limit: i64) -> Result<Vec<Change>> {
    let folder = "rtrim(rtrim(x.path, replace(x.path, '/', '')), '/')";
    let sql = format!("SELECT min(x.id), x.at, x.kind, x.root, coalesce(r.path, ''), {folder} d, count(*), min(x.path), min(x.old_path), coalesce(min(c.title), ''), min(x.file), min(coalesce(f.content, x.content)), min(x.details), max(x.seen = 0), coalesce(max(c.has_cover), 0)
        FROM changes x LEFT JOIN files f ON f.id = x.file LEFT JOIN contents c ON c.id = coalesce(f.content, x.content) LEFT JOIN roots r ON r.id = x.root
        WHERE (?1 = '' OR x.kind = ?1) AND (?2 IS NULL OR x.root = ?2) AND (?3 IS NULL OR x.at >= ?3) AND (?4 IS NULL OR x.at < ?4)
        GROUP BY x.batch, x.kind, x.root, d ORDER BY max(x.id) DESC LIMIT ?5 OFFSET ?6");
    let mut list: Vec<Change> = db.prepare_cached(&sql).map_err(text)?.query_map(params![filter.kind, filter.root, filter.since, filter.until, limit.clamp(1, 500), offset.max(0)], |r| Ok(Change {
        id: r.get(0)?, at: r.get(1)?, kind: r.get(2)?, root: r.get(3)?, root_path: r.get(4)?, folder: r.get(5)?, count: r.get(6)?, path: r.get(7)?, old_path: r.get(8)?, title: r.get(9)?, file: r.get(10)?, content: r.get(11)?,
        details: serde_json::from_str(&r.get::<_, String>(12)?).unwrap_or_default(), unseen: r.get(13)?, cover: r.get(14)?, copy_of: None,
    })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    for c in list.iter_mut().filter(|c| c.kind == "added" && c.count == 1) {
        let Some(id) = c.content else { continue };
        c.copy_of = db.prepare_cached("SELECT o.title, me.chapters - max(o.chapters) FROM contents me JOIN contents o ON o.work = me.work AND o.id <> me.id WHERE me.id = ? GROUP BY me.id").map_err(text)?.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).ok();
    }
    Ok(list)
}

/// The single files behind one entry.
pub fn open(db: &Connection, id: i64) -> Result<Vec<Change>> {
    let folder = |t: &str| format!("rtrim(rtrim({t}.path, replace({t}.path, '/', '')), '/')");
    let sql = format!("SELECT x.id, x.at, x.kind, x.root, coalesce(r.path, ''), x.path, x.old_path, coalesce(c.title, ''), x.file, coalesce(f.content, x.content), x.details, x.seen = 0, coalesce(c.has_cover, 0) FROM changes me JOIN changes x ON x.batch = me.batch AND x.kind = me.kind AND x.root IS me.root AND {} = {}
        LEFT JOIN files f ON f.id = x.file LEFT JOIN contents c ON c.id = coalesce(f.content, x.content) LEFT JOIN roots r ON r.id = x.root WHERE me.id = ? ORDER BY x.path COLLATE BYNUMBER LIMIT 5000", folder("x"), folder("me"));
    let list = db.prepare_cached(&sql).map_err(text)?.query_map([id], |r| Ok(Change {
        id: r.get(0)?, at: r.get(1)?, kind: r.get(2)?, root: r.get(3)?, root_path: r.get(4)?, folder: String::new(), count: 1, path: r.get(5)?, old_path: r.get(6)?, title: r.get(7)?, file: r.get(8)?, content: r.get(9)?,
        details: serde_json::from_str(&r.get::<_, String>(10)?).unwrap_or_default(), unseen: r.get(11)?, cover: r.get(12)?, copy_of: None,
    })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
    list
}

/// "Mark all as seen". The badges "New" and "Updated" go away too.
pub fn seen(db: &Connection) -> Result<()> { db.execute_batch("UPDATE changes SET seen = 1 WHERE seen = 0; UPDATE files SET badge = '' WHERE badge <> '';").map_err(text) }
