//! Finds versions of the same novel. Only books that share a clue are compared.
//!
//! "same":     grouped automatically.
//! "possible": shown for me to confirm.
//! "part":     chapters 1-100 and 101-200 of the same novel; a set, not copies.
//! Different text never counts against a match: it may be another translation.

use crate::db::{text, Result};
use crate::marks::{cover_similarity, shared_text};
use crate::names::{authors_compatible, similarity};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// All limits in one place. Checked with the 10,000 test books by `myshelf-tool matches`.
pub mod limits {
    /// Names at least this similar, with a matching author: the same book.
    pub const NAME_SAME: f64 = 0.90;
    /// Names this similar need a matching cover or author as well.
    pub const NAME_CLOSE: f64 = 0.72;
    pub const COVER_SAME: f64 = 0.92;
    pub const TEXT_SAME: f64 = 0.35;
    pub const TEXT_SOME: f64 = 0.12;
    /// A clue shared by more books than this says nothing ("the", a publisher's standard cover).
    pub const COMMON_CLUE: usize = 150;
}
use limits::*;

#[derive(Debug, Clone, Default)]
pub struct Side {
    pub id: i64,
    pub title_key: String,
    pub series_key: String,
    pub volume: Option<String>,
    pub author_key: String,
    pub identifier: String,
    pub copy_mark: bool,
    pub first: Option<u32>,
    pub last: Option<u32>,
    pub cover: Vec<u8>,
    pub marks: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Verdict { pub level: &'static str, pub score: f64, pub look: f64, pub reasons: Vec<String> }

pub fn judge(a: &Side, b: &Side) -> Option<Verdict> {
    if let (Some(x), Some(y)) = (&a.volume, &b.volume) { if x != y { return None } }
    let one_volume = a.volume.is_some() != b.volume.is_some();
    // "Novel" and "Novel Vol 2" are compared without the number, and then only as "possible".
    let name = if one_volume { similarity(&a.series_key, &b.series_key) } else { similarity(&a.title_key, &b.title_key) };
    let cover = cover_similarity(&a.cover, &b.cover);
    let words = shared_text(&a.marks, &b.marks);
    let known = !a.author_key.is_empty() && !b.author_key.is_empty();
    let author_same = known && authors_compatible(&a.author_key, &b.author_key);
    let author_differs = known && !author_same;
    let identifier = !a.identifier.is_empty() && a.identifier == b.identifier;

    let mut reasons = Vec::new();
    if name >= 1.0 { reasons.push("same name".to_string()) } else if name >= NAME_CLOSE { reasons.push(format!("similar name {:.0}%", name * 100.0)) }
    if author_same { reasons.push("same author".into()) } else if author_differs { reasons.push("different author".into()) }
    if cover >= COVER_SAME { reasons.push(format!("similar cover {:.0}%", cover * 100.0)) }
    if words >= TEXT_SOME { reasons.push(format!("{:.0}% of the text is shared", words * 100.0)) }
    if identifier { reasons.push("same book number".into()) }
    let look = if one_volume { 0.0 } else { name.min(cover) };
    let score = [name * if author_same { 1.0 } else { 0.8 }, words, cover * 0.7].into_iter().fold(0.0, f64::max);
    let verdict = |level| Some(Verdict { level, score, look, reasons });

    let text_proves = words >= TEXT_SAME;
    let split_set = match (a.first, a.last, b.first, b.last) { (Some(a1), Some(a2), Some(b1), Some(b2)) => a2 < b1 || b2 < a1, _ => false };
    if split_set && name >= NAME_SAME && !author_differs { return verdict("part") }
    if author_differs { return if text_proves || name >= 1.0 && cover >= COVER_SAME { verdict("possible") } else { None } }
    if text_proves { return verdict("same") }
    if one_volume { return if name >= NAME_SAME { verdict("possible") } else { None } }
    // "Title (1)" may also be volume 1. A name alone is not enough then.
    let name_counts = !(a.copy_mark || b.copy_mark) || cover >= COVER_SAME || author_same;
    let same = name_counts && (name >= NAME_SAME && author_same || name >= NAME_CLOSE && cover >= COVER_SAME && (author_same || name >= NAME_SAME))
        || identifier && name >= NAME_CLOSE;
    if same { return verdict("same") }
    if name >= NAME_SAME || name >= NAME_CLOSE && author_same || cover >= COVER_SAME || words >= TEXT_SOME || identifier { return verdict("possible") }
    None
}

fn clue(kind: &str, value: impl std::hash::Hash) -> i64 {
    use std::hash::Hasher;
    // SipHash with fixed keys: the same in every run of this version, and rebuilt with the clues.
    #[allow(deprecated)]
    let mut h = std::hash::SipHasher::new();
    kind.hash(&mut h);
    value.hash(&mut h);
    use std::hash::Hash;
    h.finish() as i64
}

/// What this book can be found by.
pub fn clues(s: &Side) -> Vec<i64> {
    let mut out = BTreeSet::new();
    let key = if s.series_key.is_empty() { &s.title_key } else { &s.series_key };
    if !key.is_empty() { out.insert(clue("name", key)); }
    let mut words: Vec<&str> = key.split(' ').filter(|w| w.chars().count() > 1 && !["of", "the", "and", "an", "in", "to"].contains(w)).collect();
    words.sort_unstable();
    words.dedup();
    words.truncate(8);
    for (i, w) in words.iter().enumerate() {
        out.insert(clue("word", w));
        for v in &words[i + 1..] { out.insert(clue("pair", (w, v))); }
        // One wrong letter must not hide a book: "Emerald" and "Emerlad" share author and other words.
        if !s.author_key.is_empty() { out.insert(clue("author word", (s.author_key.split(' ').next_back(), w))); }
    }
    if s.cover.len() > 8 { for i in 0..4 { out.insert(clue("cover", (i, &s.cover[i * 2..i * 2 + 2]))); } }
    for m in s.marks.iter().take(24) { out.insert(clue("text", m)); }
    if !s.identifier.is_empty() { out.insert(clue("number", &s.identifier)); }
    out.into_iter().collect()
}

pub fn side(db: &Connection, id: i64) -> Result<Side> {
    db.prepare_cached("SELECT id, title_key, series_key, volume, author_key, identifier, copy_mark, first_chapter, last_chapter, cover_mark, text_marks, series FROM contents WHERE id = ?").map_err(text)?
        .query_row([id], |r| {
            let marks: Option<Vec<u8>> = r.get(10)?;
            let volume: Option<String> = r.get(3)?;
            Ok(Side {
                id: r.get(0)?, title_key: r.get(1)?, series_key: r.get(2)?, volume, author_key: r.get(4)?, identifier: r.get(5)?,
                copy_mark: r.get::<_, Option<i64>>(6)?.is_some(), first: r.get(7)?, last: r.get(8)?, cover: r.get::<_, Option<Vec<u8>>>(9)?.unwrap_or_default(),
                marks: marks.unwrap_or_default().chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap_or_default())).collect(),
            })
        }).map_err(text)
}

/// Compares one new or corrected book with its candidates and updates its group.
pub fn place(db: &Connection, id: i64) -> Result<()> {
    let me = side(db, id)?;
    db.execute("DELETE FROM clues WHERE content = ?", [id]).map_err(text)?;
    db.execute("DELETE FROM matches WHERE (a = ?1 OR b = ?1) AND decision IS NULL", [id]).map_err(text)?;
    let mine = clues(&me);
    let mut candidates = BTreeSet::new();
    {
        let mut find = db.prepare_cached("SELECT content FROM clues WHERE clue = ? LIMIT ?").map_err(text)?;
        let mut add = db.prepare_cached("INSERT OR IGNORE INTO clues VALUES (?, ?)").map_err(text)?;
        let name = clue("name", if me.series_key.is_empty() { &me.title_key } else { &me.series_key });
        for c in &mine {
            let most = if *c == name { 2000 } else { COMMON_CLUE };
            let found: Vec<i64> = find.query_map(params![c, most as i64 + 1], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
            if found.len() <= most { candidates.extend(found) }
            add.execute(params![c, id]).map_err(text)?;
        }
    }
    candidates.remove(&id);
    let mut save = db.prepare_cached("INSERT INTO matches (a, b, level, score, look, reasons) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (a, b) DO UPDATE SET level = excluded.level, score = excluded.score, look = excluded.look, reasons = excluded.reasons").map_err(text)?;
    let mut near = vec![id];
    for other in candidates {
        if let Some(v) = judge(&me, &side(db, other)?) {
            save.execute(params![id.min(other), id.max(other), v.level, v.score, v.look, serde_json::to_string(&v.reasons).map_err(text)?]).map_err(text)?;
            if v.level == "same" { near.push(other) }
        }
    }
    drop(save);
    regroup(db, &near)
}

/// Builds the groups again, but only around the given books.
pub fn regroup(db: &Connection, around: &[i64]) -> Result<()> {
    let mut members: BTreeMap<i64, (Option<i64>, Option<String>)> = BTreeMap::new();
    let mut works = BTreeSet::new();
    for id in around {
        let Some((work, volume)) = db.prepare_cached("SELECT work, volume FROM contents WHERE id = ?").map_err(text)?
            .query_row([id], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get(1)?))).optional().map_err(text)? else { continue };
        members.insert(*id, (work, volume));
        works.extend(work);
    }
    for work in &works {
        let mut all = db.prepare_cached("SELECT id, volume FROM contents WHERE work = ?").map_err(text)?;
        for row in all.query_map([work], |r| Ok((r.get::<_, i64>(0)?, r.get(1)?))).map_err(text)? { let (id, volume) = row.map_err(text)?; members.insert(id, (Some(*work), volume)); }
    }
    let index: HashMap<i64, usize> = members.keys().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut edges = Vec::new();
    let mut apart: HashSet<(i64, i64)> = HashSet::new();
    let mut find = db.prepare_cached("SELECT b, level, score, decision FROM matches WHERE a = ?").map_err(text)?;
    for a in members.keys() {
        for row in find.query_map([a], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?, r.get::<_, Option<String>>(3)?))).map_err(text)? {
            let (b, level, score, decision) = row.map_err(text)?;
            if !index.contains_key(&b) { continue }
            match decision.as_deref() {
                Some("not") => { apart.insert((*a, b)); }
                Some(_) => edges.push((2.0, *a, b)),
                None if level == "same" => edges.push((score, *a, b)),
                None => {}
            }
        }
    }
    drop(find);
    edges.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)));
    // Join the strongest pairs first. A join that would put two different volumes, or two books
    // that I separated, into one group is left out.
    let ids: Vec<i64> = members.keys().copied().collect();
    let mut group: Vec<usize> = (0..ids.len()).collect();
    let mut sets: Vec<Vec<usize>> = (0..ids.len()).map(|i| vec![i]).collect();
    for (strength, a, b) in edges {
        let (x, y) = (group[index[&a]], group[index[&b]]);
        if x == y { continue }
        let conflict = sets[x].iter().any(|i| sets[y].iter().any(|j| {
            let (p, q) = (ids[*i], ids[*j]);
            let volumes = strength < 2.0 && matches!((&members[&p].1, &members[&q].1), (Some(v), Some(w)) if v != w);
            volumes || apart.contains(&(p.min(q), p.max(q)))
        }));
        if conflict { continue }
        let moved = std::mem::take(&mut sets[y]);
        for i in &moved { group[*i] = x }
        sets[x].extend(moved);
    }
    let mut used = HashSet::new();
    sets.retain(|s| !s.is_empty());
    sets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for set in &sets {
        let mut votes: BTreeMap<i64, usize> = BTreeMap::new();
        for i in set { if let Some(w) = members[&ids[*i]].0 { if !used.contains(&w) { *votes.entry(w).or_default() += 1 } } }
        let work = match votes.into_iter().max_by_key(|(w, n)| (*n, std::cmp::Reverse(*w))) {
            Some((w, _)) => w,
            None => { db.prepare_cached("INSERT INTO works DEFAULT VALUES").map_err(text)?.execute([]).map_err(text)?; db.last_insert_rowid() }
        };
        used.insert(work);
        for i in set { if members[&ids[*i]].0 != Some(work) { db.prepare_cached("UPDATE contents SET work = ? WHERE id = ?").map_err(text)?.execute(params![work, ids[*i]]).map_err(text)?; } }
        choose_main(db, work)?;
    }
    for work in works.difference(&used.iter().copied().collect()) { db.execute("DELETE FROM works WHERE id = ?", [work]).map_err(text)?; }
    Ok(())
}

/// The most complete copy represents the group, unless I chose one.
pub fn choose_main(db: &Connection, work: i64) -> Result<()> {
    db.prepare_cached("UPDATE works SET main_content = (SELECT id FROM contents WHERE work = ?1 ORDER BY health = 'ok' DESC, chapters DESC, words DESC, pages DESC, size DESC, id LIMIT 1)
        WHERE id = ?1 AND (main_chosen = 0 OR main_content NOT IN (SELECT id FROM contents WHERE work = ?1))").map_err(text)?.execute([work]).map_err(text).map(|_| ())
}

/// My decision about two books: "same", "not", or None to let the app decide again. It is never overwritten.
pub fn decide(db: &Connection, a: i64, b: i64, decision: Option<&str>) -> Result<()> {
    if a == b || !matches!(decision, None | Some("same") | Some("not")) { return Err("This is not a valid choice".into()) }
    db.execute("INSERT INTO matches (a, b, level, score, reasons, decision) VALUES (?1, ?2, 'possible', 0, '[]', ?3) ON CONFLICT (a, b) DO UPDATE SET decision = ?3", params![a.min(b), a.max(b), decision]).map_err(text)?;
    crate::exchange::touch_pair(db, a, b, crate::db::now())?;
    regroup(db, &[a, b])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::{author_key, clean_title};

    fn book(title: &str, author: &str) -> Side {
        let name = clean_title(title);
        Side { title_key: name.key, series_key: name.series_key, volume: name.volume, author_key: author_key(author), copy_mark: name.copy_mark.is_some(), ..Default::default() }
    }
    fn level(a: &Side, b: &Side) -> Option<&'static str> { judge(a, b).map(|v| v.level) }

    #[test]
    fn rules_from_section_7_1() {
        let cover = |n: u8| { let mut c = vec![n; 8]; c.extend((0..48).map(|i| (i * 5) as u8 ^ n)); c };
        let mut a = book("Lord of the Mysteries", "Cuttlefish");
        assert_eq!(level(&a, &book("Lord_of_the_Mysteries c1-1200 (2)", "Cuttlefish")), Some("same"));
        assert_eq!(level(&a, &book("Lord of the Mysteries", "Someone Else")), None, "another author is another book");
        assert_eq!(level(&book("Novel Vol 1", "A B"), &book("Novel Vol 2", "A B")), None, "volumes are never copies");
        assert_eq!(level(&book("Novel", "A B"), &book("Novel Vol 2", "A B")), Some("possible"));
        assert_eq!(level(&a, &book("Lord of the Mysteries", "")), Some("possible"), "only the name");
        // Only the cover is the same.
        let mut other = book("Completely Different Words", "");
        (a.cover, other.cover) = (cover(9), cover(9));
        assert_eq!(level(&a, &other), Some("possible"));
        // Shared text joins books with unrelated names.
        (a.marks, other.marks) = ((0..100).collect(), (0..60).collect());
        assert_eq!(level(&a, &other), Some("same"));
        // Different text changes nothing: another translation.
        let mut translation = book("Lord of the Mysteries", "Cuttlefish");
        translation.marks = (1000..1100).collect();
        assert_eq!(level(&a, &translation), Some("same"));
        // Two parts of one set.
        let (mut p, mut q) = (book("Novel c1-100", "A B"), book("Novel c101-200", "A B"));
        (p.first, p.last, q.first, q.last) = (Some(1), Some(100), Some(101), Some(200));
        assert_eq!(level(&p, &q), Some("part"));
    }
}
