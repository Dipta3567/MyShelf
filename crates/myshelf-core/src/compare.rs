//! Puts copies of a book side by side and decides which one is more complete (PROMPT.md 7.2).

use crate::db::{text, Result};
use crate::info::Chapter;
use crate::names::{fold, ChapterKind};
use crate::query::{files, Row};
use crate::store::chapters;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Serialize)]
pub struct Copy {
    #[serde(flatten)]
    pub row: Row,
    pub modified: i64, pub publisher: String, pub identifier: String, pub image_width: Option<i64>, pub image_height: Option<i64>, pub has_audio: bool, pub has_video: bool, pub has_toc: bool, pub detected: bool, pub text_reliable: bool, pub sha256: Option<String>,
    /// Number ranges that are missing between chapter 1 and the last chapter of any copy.
    pub missing: String,
    pub main: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cell { pub words: u32, /// Position in the copy's own chapter list.
    pub index: usize, /// "", "shorter" or "cut".
    pub note: &'static str }
#[derive(Debug, Clone, Serialize)]
pub struct Line { pub number: Option<u32>, pub title: String, pub cells: Vec<Option<Cell>> }

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Verdict {
    /// Index of the most complete copy. None: equal, or neither.
    pub best: Option<usize>,
    /// "chapters", "words", "pages", "equal", "neither" or "unclear".
    pub reason: &'static str,
    pub sentence: String,
    pub extras: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Comparison { pub copies: Vec<Copy>, pub lines: Vec<Line>, pub verdict: Verdict, pub reasons: Vec<(i64, i64, String, f64, Vec<String>, Option<String>)> }

/// What the decision needs to know about one copy.
#[derive(Debug, Clone, Default)]
pub struct Facts { pub healthy: bool, pub numbers: BTreeSet<u32>, pub chapters: usize, pub words: i64, pub reliable: bool, pub pdf: bool, pub pages: i64, pub pixels: i64, pub images: i64, pub cover: bool, pub toc: bool }

pub fn letter(i: usize) -> String { if i < 26 { ((b'A' + i as u8) as char).to_string() } else { format!("{}{}", letter(i / 26 - 1), letter(i % 26)) } }

fn thousands(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { out.push(',') } out.push(c) }
    out
}

pub fn number_ranges(numbers: impl IntoIterator<Item = u32>) -> String {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for n in numbers { match out.last_mut() { Some(l) if l.1 + 1 == n => l.1 = n, _ => out.push((n, n)) } }
    let more = out.len().saturating_sub(12);
    let mut s = out.iter().take(12).map(|(a, b)| if a == b { a.to_string() } else { format!("{a}–{b}") }).collect::<Vec<_>>().join(", ");
    if more > 0 { s.push_str(&format!(" and {more} more")) }
    s
}

pub fn decide(copies: &[Facts]) -> Verdict {
    let mut v = Verdict::default();
    if copies.len() < 2 { v.reason = "equal"; return v }
    let name = |i: usize| format!("Copy {}", letter(i));
    let plural = |n: usize| if n == 1 { "1 chapter".to_string() } else { format!("{} chapters", thousands(n as i64)) };
    // Chapters with numbers can be compared one by one. Otherwise only their count is known.
    let numbered = copies.iter().all(|c| !c.numbers.is_empty());
    let count = |c: &Facts| if numbered { c.numbers.len() } else { c.chapters };
    let known = copies.iter().all(|c| count(c) > 0);
    // The best candidate, and a healthy copy before a damaged one with the same content.
    let mut order: Vec<usize> = (0..copies.len()).collect();
    if known { order.sort_by_key(|i| (std::cmp::Reverse(count(&copies[*i])), !copies[*i].healthy)) }
    let top = order[0];
    if known {
        if numbered {
            let all: BTreeSet<u32> = copies.iter().flat_map(|c| c.numbers.iter().copied()).collect();
            if copies.iter().all(|c| c.numbers.len() < all.len()) {
                v.reason = "neither";
                let lacks: Vec<String> = copies.iter().enumerate().map(|(i, c)| format!("{} misses {}", name(i), number_ranges(all.difference(&c.numbers).copied()))).collect();
                v.sentence = format!("{} is complete: {}.", if copies.len() == 2 { "Neither copy" } else { "No copy" }, lacks.join("; "));
                return v;
            }
        }
        let most = count(&copies[top]);
        let tied: Vec<usize> = order.iter().copied().filter(|i| count(&copies[*i]) == most).collect();
        if tied.len() == 1 {
            let next = order[1];
            v.best = Some(top);
            v.reason = "chapters";
            v.sentence = format!("{} is the most complete: {} against {}.", name(top), plural(most), thousands(count(&copies[next]) as i64));
            if !copies[top].healthy { v.sentence.push_str(" But this file is damaged."); }
            v.extras = extras(copies, top);
            return v;
        }
        return among(copies, &tied, &format!("All chapters are in {}", list(&tied)), v);
    }
    among(copies, &order, "", v)
}

fn list(which: &[usize]) -> String { let names: Vec<String> = which.iter().map(|i| letter(*i)).collect(); if names.len() == 2 { format!("copies {} and {}", names[0], names[1]) } else { format!("copies {}", names.join(", ")) } }

/// Chapters are equal or unknown: healthy before damaged, then words, then pages.
fn among(copies: &[Facts], which: &[usize], start: &str, mut v: Verdict) -> Verdict {
    let healthy: Vec<usize> = which.iter().copied().filter(|i| copies[*i].healthy).collect();
    if !healthy.is_empty() && healthy.len() < which.len() {
        if healthy.len() == 1 {
            v.best = Some(healthy[0]);
            v.reason = "chapters";
            v.sentence = format!("Copy {} is the best choice: the other {} damaged.", letter(healthy[0]), if which.len() == 2 { "copy is" } else { "copies are" });
            v.extras = extras(copies, healthy[0]);
            return v;
        }
        return among(copies, &healthy, start, v);
    }
    let lead = if start.is_empty() { String::new() } else { format!("{start}. ") };
    let compare = |value: &dyn Fn(&Facts) -> i64| -> Option<(usize, i64, i64)> {
        let mut sorted = which.to_vec();
        sorted.sort_by_key(|i| std::cmp::Reverse(value(&copies[*i])));
        let (a, b) = (value(&copies[sorted[0]]), value(&copies[sorted[1]]));
        // Less than 2% difference counts as equal.
        (a > 0 && (a - b) as f64 >= a as f64 * 0.02).then_some((sorted[0], a, b))
    };
    let equal = |mut v: Verdict| { v.reason = "equal"; v.sentence = format!("{lead}Equally complete."); for i in which { for e in extras(copies, *i) { v.extras.push(e) } } v };
    if which.iter().all(|i| copies[*i].reliable && copies[*i].words > 0) {
        return match compare(&|c| c.words) {
            Some((i, a, b)) => { v.best = Some(i); v.reason = "words"; v.sentence = format!("{lead}Copy {} has more text: {} words against {}.", letter(i), thousands(a), thousands(b)); v.extras = extras(copies, i); v }
            None => equal(v),
        };
    }
    if which.iter().all(|i| copies[*i].pdf && copies[*i].pages > 0) {
        return match compare(&|c| c.pages) {
            Some((i, a, b)) => { v.best = Some(i); v.reason = "pages"; v.sentence = format!("{lead}Copy {} has more pages: {} against {}.", letter(i), thousands(a), thousands(b)); v.extras = extras(copies, i); v }
            None => equal(v),
        };
    }
    if !start.is_empty() { return equal(v) }
    v.reason = "unclear";
    v.sentence = "It is not clear which copy is more complete: no chapters were found, and the text cannot be counted in every copy.".into();
    v
}

/// Advantages that say nothing about completeness.
fn extras(copies: &[Facts], best: usize) -> Vec<String> {
    let mut out = Vec::new();
    for (i, c) in copies.iter().enumerate() {
        let others = || copies.iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, c)| c);
        if c.pixels > 0 && others().all(|o| c.pixels as f64 > o.pixels as f64 * 1.1) { out.push(format!("Copy {} has higher-quality images.", letter(i))) }
        else if c.images > 0 && others().all(|o| c.images > o.images) { out.push(format!("Copy {} has more images.", letter(i))) }
        if c.toc && others().all(|o| !o.toc) { out.push(format!("Only copy {} has a table of contents.", letter(i))) }
        if c.cover && others().all(|o| !o.cover) { out.push(format!("Only copy {} has a cover.", letter(i))) }
        if !c.healthy && i != best { out.push(format!("Copy {} is damaged.", letter(i))) }
    }
    out
}

/// One line per chapter: by number, then by title, then by equal text.
pub fn align(lists: &[Vec<Chapter>]) -> Vec<Line> {
    #[derive(PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
    enum Key { Number(u32), Title(String) }
    let mut lines: Vec<(Key, Line)> = Vec::new();
    let mut by_key: HashMap<Key, usize> = HashMap::new();
    let mut by_text: HashMap<i64, usize> = HashMap::new();
    for (copy, list) in lists.iter().enumerate() {
        let mut previous: Option<usize> = None;
        for (index, c) in list.iter().enumerate() {
            if c.kind != ChapterKind::Chapter { continue }
            let key = match c.number { Some(n) => Key::Number(n), None => Key::Title(fold(&c.title)) };
            let found = by_key.get(&key).copied().or_else(|| by_text.get(&c.mark).copied().filter(|l| c.mark != 0 && c.number.is_none() && lines[*l].1.cells[copy].is_none()));
            let at = found.unwrap_or_else(|| {
                lines.push((key.clone(), Line { number: c.number, title: String::new(), cells: vec![None; lists.len()] }));
                lines.len() - 1
            });
            by_key.entry(key).or_insert(at);
            if c.mark != 0 { by_text.entry(c.mark).or_insert(at); }
            let line = &mut lines[at].1;
            if line.title.is_empty() || line.title.chars().all(|c| !c.is_alphabetic()) { line.title = c.title.clone() }
            // A repeated chapter counts once. The longest one is compared.
            let longer = line.cells[copy].as_ref().is_none_or(|old| old.words < c.words);
            if longer { line.cells[copy] = Some(Cell { words: c.words, index, note: "" }) }
            previous = Some(at);
        }
        let _ = previous;
    }
    // Numbers in order; chapters without a number stay where the longest list has them.
    let longest = (0..lists.len()).max_by_key(|i| lists[*i].len()).unwrap_or(0);
    let mut place: BTreeMap<usize, (u32, usize)> = BTreeMap::new();
    let mut last = 0;
    let mut in_order: Vec<usize> = (0..lines.len()).collect();
    in_order.sort_by_key(|i| lines[*i].1.cells[longest].as_ref().map_or(usize::MAX, |c| c.index));
    for (n, i) in in_order.into_iter().enumerate() {
        if let Some(number) = lines[i].1.number { last = number; place.insert(i, (number, 0)); } else { place.insert(i, (last, n + 1)); }
    }
    let mut numbered: Vec<(usize, Line)> = lines.into_iter().map(|l| l.1).enumerate().collect();
    numbered.sort_by_key(|(i, _)| place[i]);
    let mut lines: Vec<Line> = numbered.into_iter().map(|l| l.1).collect();
    // Another translation may be 20% longer. Only a clear difference is reported.
    for line in &mut lines {
        let most = line.cells.iter().flatten().map(|c| c.words).max().unwrap_or(0);
        for (copy, cell) in line.cells.iter_mut().enumerate() {
            let Some(c) = cell else { continue };
            if most >= 40 && (c.words as f64) < most as f64 * 0.6 {
                let after = lists[copy].iter().skip(c.index + 1).any(|c| c.kind == ChapterKind::Chapter);
                c.note = if after { "shorter" } else { "cut" };
            }
        }
    }
    lines
}

/// Compares the given files. Two identical files get the same columns.
pub fn compare(db: &Connection, ids: &[i64]) -> Result<Comparison> {
    if ids.len() > 30 { return Err("Choose at most 30 copies to compare".into()) }
    let mut copies = Vec::new();
    let mut lists = Vec::new();
    for row in files(db, ids)? {
        let content = row.content.ok_or_else(|| format!("\"{}\" is still being read. Try again in a moment.", row.name))?;
        lists.push(chapters(db, content)?);
        let extra = db.query_row("SELECT f.modified, c.publisher, c.identifier, c.image_width, c.image_height, c.has_audio, c.has_video, c.has_toc, c.detected, c.text_reliable, c.sha256, w.main_content = c.id FROM files f JOIN contents c ON c.id = f.content LEFT JOIN works w ON w.id = c.work WHERE f.id = ?", [row.file], |r| Ok(Copy {
            row: row.clone(), modified: r.get(0)?, publisher: r.get(1)?, identifier: r.get(2)?, image_width: r.get(3)?, image_height: r.get(4)?, has_audio: r.get(5)?, has_video: r.get(6)?, has_toc: r.get(7)?, detected: r.get(8)?, text_reliable: r.get(9)?, sha256: r.get(10)?, missing: String::new(), main: r.get::<_, Option<bool>>(11)?.unwrap_or(false),
        })).optional().map_err(text)?;
        copies.extend(extra);
    }
    let facts: Vec<Facts> = copies.iter().zip(&lists).map(|(c, list)| {
        let main = || list.iter().filter(|c| c.kind == ChapterKind::Chapter);
        Facts {
            healthy: c.row.health == "ok", numbers: main().filter_map(|c| c.number).collect(), chapters: c.row.chapters as usize, words: c.row.words, reliable: c.text_reliable, pdf: c.row.format == "pdf",
            pages: c.row.pages.unwrap_or(0), pixels: c.image_width.unwrap_or(0) * c.image_height.unwrap_or(0), images: c.row.images, cover: c.row.has_cover, toc: c.has_toc,
        }
    }).collect();
    let last = facts.iter().filter_map(|f| f.numbers.last()).max().copied().unwrap_or(0);
    for (c, f) in copies.iter_mut().zip(&facts) { if !f.numbers.is_empty() { c.missing = number_ranges((1..=last.min(100_000)).filter(|n| !f.numbers.contains(n))) } }
    let contents: BTreeSet<i64> = copies.iter().filter_map(|c| c.row.content).collect();
    let mut reasons = Vec::new();
    for a in &contents { for b in contents.range(a + 1..) {
        let found = db.prepare_cached("SELECT level, score, reasons, decision FROM matches WHERE a = ? AND b = ?").map_err(text)?.query_row([a, b], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?, r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?))).optional().map_err(text)?;
        if let Some((level, score, why, decision)) = found { reasons.push((*a, *b, level, score, serde_json::from_str(&why).unwrap_or_default(), decision)) }
    } }
    Ok(Comparison { lines: align(&lists), verdict: decide(&facts), copies, reasons })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(numbers: impl IntoIterator<Item = u32>, words: i64) -> Facts { let numbers: BTreeSet<u32> = numbers.into_iter().collect(); Facts { healthy: true, chapters: numbers.len(), numbers, words, reliable: true, cover: true, toc: true, ..Default::default() } }

    #[test]
    fn r7_which_copy_is_more_complete() {
        let mut a = f(1..=500, 500_000);
        a.pixels = 4_000_000;
        let b = f(1..=1200, 1_200_000);
        let v = decide(&[a.clone(), b.clone()]);
        assert_eq!((v.best, v.reason), (Some(1), "chapters"));
        assert_eq!(v.sentence, "Copy B is the most complete: 1,200 chapters against 500.");
        assert_eq!(v.extras, ["Copy A has higher-quality images."]);

        // A high last number does not help when chapters in between are missing.
        let holes = f((1..=100).chain(1190..=1200), 100_000);
        assert_eq!(decide(&[holes, f(1..=300, 300_000)]).reason, "neither");
        // Neither copy is complete.
        let v = decide(&[f(1..=90, 1), f((1..=50).chain(60..=100), 1)]);
        assert_eq!(v.sentence, "Neither copy is complete: Copy A misses 91–100; Copy B misses 51–59.");
        // A damaged copy never wins against a healthy one with the same content.
        let mut damaged = b.clone();
        damaged.healthy = false;
        damaged.words += 500_000;
        assert_eq!(decide(&[damaged, b.clone()]).best, Some(1));
        // Under 2% is equal.
        let v = decide(&[b.clone(), f(1..=1200, 1_210_000)]);
        assert_eq!((v.best, v.reason), (None, "equal"));
        let v = decide(&[b, f(1..=1200, 1_300_000)]);
        assert_eq!((v.best, v.reason), (Some(1), "words"));
    }

    #[test]
    fn copies_without_chapters() {
        let scan = |pages| Facts { healthy: true, pdf: true, pages, ..Default::default() };
        assert_eq!(decide(&[scan(300), scan(200)]).sentence, "Copy A has more pages: 300 against 200.");
        // An estimated EPUB page is never compared with a PDF page.
        let v = decide(&[scan(300), Facts { healthy: true, reliable: true, words: 9, ..Default::default() }]);
        assert_eq!((v.best, v.reason), (None, "unclear"));
    }

    #[test]
    fn chapters_side_by_side() {
        let c = |number: Option<u32>, title: &str, words| Chapter { number, title: title.into(), kind: ChapterKind::Chapter, words, place: String::new(), mark: 0 };
        let lines = align(&[vec![c(Some(1), "Chapter 1", 1000), c(Some(2), "Chapter 2: Storm", 1000), c(None, "Interlude", 500), c(Some(3), "Chapter 3", 1000)], vec![c(Some(1), "1", 1100), c(Some(3), "Ch. 3", 300)]]);
        let titles: Vec<&str> = lines.iter().map(|l| l.title.as_str()).collect();
        assert_eq!(titles, ["Chapter 1", "Chapter 2: Storm", "Interlude", "Chapter 3"]);
        assert!(lines[1].cells[1].is_none());
        assert_eq!(lines[3].cells[1].as_ref().unwrap().note, "cut");
    }
}
