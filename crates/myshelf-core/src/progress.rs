//! Reading progress. It belongs to the content of a book, so it survives moving, renaming and deleting the file.

use crate::db::{now, text, Result};
use crate::info::Chapter;
use crate::names::{fold, ChapterKind};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// What the reader reports while I read.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Position {
    /// The reader's own address of the place (EPUB CFI, or page for PDF).
    pub place: String,
    pub fraction: f64,
    pub page: Option<i64>,
    pub pages: Option<i64>,
    /// File inside the EPUB, with #anchor when known.
    pub href: String,
    pub label: String,
    /// How far I am inside the current chapter. 1 = its last page is visible.
    pub chapter_fraction: f64,
    /// Seconds of real reading since the last report.
    pub seconds: i64,
    /// Chapters whose last page came on the screen by reading, since the last report.
    pub ended: Vec<End>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct End { pub href: String, pub label: String, pub page: Option<i64> }

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Progress {
    pub place: String, pub fraction: f64, pub page: Option<i64>, pub pages: Option<i64>, pub chapter: Option<i64>, pub chapter_fraction: f64,
    pub status: String, pub opened: Option<i64>, pub changed: i64, pub seconds: i64, pub read: Vec<i64>,
}

pub fn content_of(db: &Connection, book_key: &str) -> Result<Option<i64>> {
    db.prepare_cached("SELECT id FROM contents WHERE book_key = ?").map_err(text)?.query_row([book_key], |r| r.get(0)).optional().map_err(text)
}

pub fn load(db: &Connection, content: i64) -> Result<Option<Progress>> {
    let row = db.prepare_cached("SELECT place, fraction, page, pages, chapter, chapter_fraction, status, opened, changed, seconds FROM progress WHERE content = ?").map_err(text)?
        .query_row([content], |r| Ok(Progress { place: r.get(0)?, fraction: r.get(1)?, page: r.get(2)?, pages: r.get(3)?, chapter: r.get(4)?, chapter_fraction: r.get(5)?, status: r.get(6)?, opened: r.get(7)?, changed: r.get(8)?, seconds: r.get(9)?, read: vec![] })).optional().map_err(text)?;
    let Some(mut p) = row else { return Ok(None) };
    p.read = db.prepare_cached("SELECT chapter FROM chapter_reads WHERE content = ? AND read = 1 ORDER BY chapter").map_err(text)?.query_map([content], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    Ok(Some(p))
}

/// Which entry of the chapter list the reader is in.
pub fn find_chapter(list: &[Chapter], at: &Position, is_pages: bool) -> Option<usize> {
    if list.is_empty() { return None }
    if is_pages {
        let page = at.page?;
        return list.iter().rposition(|c| c.place.parse::<i64>().is_ok_and(|p| p <= page));
    }
    let clean = |s: &str| percent_encoding::percent_decode_str(s).decode_utf8_lossy().trim_start_matches('/').to_string();
    let href = clean(&at.href);
    if href.is_empty() { return None }
    let file = |s: &str| s.split('#').next().unwrap_or("").to_string();
    let places: Vec<String> = list.iter().map(|c| clean(&c.place)).collect();
    // The reader may give the path from the book's root or from its main folder.
    let ends = |long: &str, short: &str| long == short || long.ends_with(&format!("/{short}")) || short.ends_with(&format!("/{long}"));
    if let Some(i) = places.iter().position(|p| ends(p, &href)) { return Some(i) }
    let same_file: Vec<usize> = (0..places.len()).filter(|i| ends(&file(&places[*i]), &file(&href))).collect();
    let label = fold(&at.label);
    same_file.iter().find(|i| !label.is_empty() && fold(&list[**i].title) == label).or(same_file.first()).copied()
}

/// Saves the reading position. Called every few seconds, and when a book is closed.
pub fn save(db: &mut Connection, content: i64, at: &Position) -> Result<Progress> {
    let list = crate::store::chapters(db, content)?;
    let format: String = db.query_row("SELECT format FROM contents WHERE id = ?", [content], |r| r.get(0)).map_err(text)?;
    let before = load(db, content)?.unwrap_or_default();
    let chapter = find_chapter(&list, at, matches!(format.as_str(), "pdf" | "cbz" | "djvu" | "cbr")).map(|i| i as i64).or(before.chapter.filter(|_| at.href.is_empty() && at.page.is_none()));
    let fraction = at.fraction.clamp(0.0, 1.0);
    let step = db.transaction().map_err(text)?;
    let time = now();
    let finished = fraction >= 0.995;
    step.prepare_cached("INSERT INTO progress (content, place, fraction, page, pages, chapter, chapter_fraction, status, opened, changed, seconds, finished) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'reading', ?8, ?8, ?9, CASE WHEN ?10 THEN ?8 END)
        ON CONFLICT (content) DO UPDATE SET place = ?2, fraction = ?3, page = ?4, pages = ?5, chapter = ?6, chapter_fraction = ?7, opened = ?8, changed = ?8, seconds = seconds + ?9,
        status = CASE WHEN ?10 THEN 'finished' WHEN status IN ('', 'reading', 'want') THEN 'reading' ELSE status END, finished = CASE WHEN ?10 THEN coalesce(finished, ?8) ELSE finished END").map_err(text)?
        .execute(params![content, at.place, fraction, at.page, at.pages, chapter, at.chapter_fraction.clamp(0.0, 1.0), time, at.seconds.clamp(0, 3600), finished]).map_err(text)?;
    crate::exchange::touch(&step, content, "place", time)?;
    let status: String = step.query_row("SELECT status FROM progress WHERE content = ?", [content], |r| r.get(0)).map_err(text)?;
    if status != before.status { crate::exchange::touch(&step, content, "status", time)? }
    let mut newly_read = 0;
    let pages = matches!(format.as_str(), "pdf" | "cbz" | "djvu" | "cbr");
    for end in at.ended.iter().take(2000) {
        let there = Position { href: end.href.clone(), label: end.label.clone(), page: end.page, ..Default::default() };
        let Some(c) = find_chapter(&list, &there, pages) else { continue };
        newly_read += step.prepare_cached("INSERT INTO chapter_reads VALUES (?, ?, 1, 0, ?) ON CONFLICT DO NOTHING").map_err(text)?.execute(params![content, c as i64, time]).map_err(text)?;
    }
    if let Some(c) = chapter {
        // Read = I arrived at the end by reading. A jump to the last page of another chapter does not count.
        let came_by_reading = before.chapter.is_none_or(|b| b == c || b + 1 == c);
        if at.chapter_fraction >= 0.999 && came_by_reading {
            newly_read += step.prepare_cached("INSERT INTO chapter_reads VALUES (?, ?, 1, 0, ?) ON CONFLICT DO NOTHING").map_err(text)?.execute(params![content, c, time]).map_err(text)?;
        }
        // Turning from one chapter to the next also finishes the first one.
        if before.chapter == Some(c - 1) && before.chapter_fraction >= 0.8 {
            newly_read += step.prepare_cached("INSERT INTO chapter_reads VALUES (?, ?, 1, 0, ?) ON CONFLICT DO NOTHING").map_err(text)?.execute(params![content, c - 1, time]).map_err(text)?;
        }
    }
    if at.seconds > 0 || newly_read > 0 {
        step.prepare_cached("INSERT INTO sessions VALUES (date('now', 'localtime'), ?1, ?2, ?3) ON CONFLICT DO UPDATE SET seconds = seconds + ?2, chapters = chapters + ?3").map_err(text)?.execute(params![content, at.seconds.clamp(0, 3600), newly_read as i64]).map_err(text)?;
    }
    step.commit().map_err(text)?;
    Ok(load(db, content)?.unwrap_or_default())
}

pub const STATUSES: &[&str] = &["", "want", "reading", "finished", "hold", "dropped"];

pub fn set_status(db: &Connection, content: i64, status: &str) -> Result<()> {
    if !STATUSES.contains(&status) { return Err("Unknown reading status".into()) }
    db.execute("INSERT INTO progress (content, status, changed, finished) VALUES (?1, ?2, ?3, CASE ?2 WHEN 'finished' THEN ?3 END) ON CONFLICT (content) DO UPDATE SET status = ?2, changed = ?3, finished = CASE ?2 WHEN 'finished' THEN coalesce(finished, ?3) END", params![content, status, now()]).map_err(text)?;
    crate::exchange::touch(db, content, "status", now())
}

/// Marks chapters read or unread by hand.
pub fn mark(db: &mut Connection, content: i64, chapters: &[i64], read: bool) -> Result<()> {
    let step = db.transaction().map_err(text)?;
    step.execute("INSERT OR IGNORE INTO progress (content, changed) VALUES (?, ?)", params![content, now()]).map_err(text)?;
    for c in chapters { step.prepare_cached("INSERT INTO chapter_reads VALUES (?1, ?2, ?3, 1, ?4) ON CONFLICT DO UPDATE SET read = ?3, by_hand = 1, at = ?4").map_err(text)?.execute(params![content, c, read, now()]).map_err(text)?; }
    step.commit().map_err(text)
}

/// For every chapter of `from`: the same chapter in `to`. By number first, then by title.
pub fn align(from: &[Chapter], to: &[Chapter]) -> Vec<Option<usize>> {
    use std::collections::HashMap;
    let (mut numbers, mut titles) = (HashMap::new(), HashMap::new());
    for (i, c) in to.iter().enumerate() {
        if c.kind == ChapterKind::Chapter { if let Some(n) = c.number { numbers.entry(n).or_insert(i); } }
        let title = fold(&c.title);
        if !title.is_empty() { titles.entry(title).or_insert(i); }
    }
    from.iter().map(|c| c.number.filter(|_| c.kind == ChapterKind::Chapter).and_then(|n| numbers.get(&n)).or_else(|| titles.get(&fold(&c.title))).copied()).collect()
}

/// Copies my place and the chapters I read to another version of the book. Never overwrites reading that is already there, unless asked.
pub fn copy(db: &Connection, from: i64, to: i64, overwrite: bool) -> Result<bool> {
    let Some(p) = load(db, from)? else { return Ok(false) };
    if !overwrite && load(db, to)?.is_some_and(|t| t.fraction > 0.0 || t.chapter.is_some()) { return Ok(false) }
    let (a, b) = (crate::store::chapters(db, from)?, crate::store::chapters(db, to)?);
    let map = align(&a, &b);
    let chapter = p.chapter.and_then(|c| map.get(c as usize).copied().flatten());
    let words = |list: &[Chapter], until: usize| list.iter().take(until).map(|c| c.words as f64).sum::<f64>();
    let total = words(&b, b.len());
    let fraction = match chapter { Some(c) if total > 0.0 => (words(&b, c) + b[c].words as f64 * p.chapter_fraction) / total, _ => p.fraction };
    // The old address does not fit another file. The reader opens the chapter instead.
    db.execute("INSERT INTO progress (content, place, fraction, chapter, chapter_fraction, status, opened, changed, seconds) VALUES (?1, '', ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ON CONFLICT (content) DO UPDATE SET place = '', fraction = ?2, chapter = ?3, chapter_fraction = ?4, status = ?5, opened = ?6, changed = ?7, seconds = max(seconds, ?8)",
        params![to, fraction.min(0.99), chapter.map(|c| c as i64), p.chapter_fraction, if p.status == "finished" && b.len() > a.len() { "reading" } else { &p.status }, p.opened, now(), p.seconds]).map_err(text)?;
    for field in ["place", "status"] { crate::exchange::touch(db, to, field, now())? }
    for c in &p.read {
        if let Some(n) = map.get(*c as usize).copied().flatten() { db.prepare_cached("INSERT OR IGNORE INTO chapter_reads VALUES (?, ?, 1, 0, ?)").map_err(text)?.execute(params![to, n as i64, now()]).map_err(text)?; }
    }
    Ok(true)
}

pub fn carry_over(db: &Connection, old: i64, new: i64) -> Result<()> { copy(db, old, new, false).map(|_| ()) }

#[derive(Debug, Default, Serialize)]
pub struct Statistics { pub days: Vec<(String, i64, i64)>, pub streak: i64, pub longest: i64, pub finished: i64, pub chapters: i64, pub seconds: i64, pub years: Vec<(String, i64, i64)>, pub top: Vec<(String, i64)> }

pub fn statistics(db: &Connection) -> Result<Statistics> {
    let rows = |sql: &str| -> Result<Vec<(String, i64, i64)>> { db.prepare(sql).map_err(text)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text) };
    let days = rows("SELECT day, sum(seconds), sum(chapters) FROM all_sessions GROUP BY day ORDER BY day")?;
    let numbers: Vec<i64> = days.iter().filter(|d| d.1 >= 60).map(|d| db.query_row("SELECT cast(julianday(?) AS INTEGER)", [&d.0], |r| r.get(0)).map_err(text)).collect::<Result<_>>()?;
    let today: i64 = db.query_row("SELECT cast(julianday(date('now', 'localtime')) AS INTEGER)", [], |r| r.get(0)).map_err(text)?;
    let (mut longest, mut run, mut last) = (0, 0, i64::MIN);
    for n in &numbers { run = if last != i64::MIN && *n == last + 1 { run + 1 } else { 1 }; last = *n; longest = longest.max(run) }
    let one = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).map_err(text);
    Ok(Statistics {
        // Reading yesterday keeps the streak alive until today is over.
        streak: if last != i64::MIN && last >= today - 1 { run } else { 0 }, longest, days,
        finished: one("SELECT count(*) FROM progress WHERE status = 'finished'")?,
        chapters: one("SELECT count(*) FROM chapter_reads WHERE read = 1")?,
        seconds: one("SELECT coalesce(sum(seconds), 0) FROM all_sessions")?,
        years: rows("SELECT y, sum(s), sum(f) FROM (SELECT substr(day, 1, 4) y, sum(seconds) s, 0 f FROM all_sessions GROUP BY 1 UNION ALL SELECT strftime('%Y', finished / 1000, 'unixepoch', 'localtime'), 0, count(*) FROM progress WHERE finished IS NOT NULL GROUP BY 1) GROUP BY y ORDER BY y")?,
        top: db.prepare("SELECT c.title, sum(s.seconds) FROM all_sessions s JOIN contents c ON c.id = s.content GROUP BY s.content ORDER BY 2 DESC LIMIT 10").map_err(text)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?,
    })
}
