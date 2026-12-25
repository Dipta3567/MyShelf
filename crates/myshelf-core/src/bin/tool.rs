//! A small command-line program for tests:
//!   myshelf-tool read <file>...              details of single files, one JSON per line
//!   myshelf-tool check <folder> <manifest>   compares the reader with the generator's answer key
//!   myshelf-tool scan <data> <folder>...     builds a library in <data>
//!   myshelf-tool regroup <data>             finds the groups again, without book numbers (a harder test)
//!   myshelf-tool speed <data>               measures what the library screen asks for
//!   myshelf-tool wait <received>           waits for a Wi-Fi sync on this computer, saves the message and sends it back
//!   myshelf-tool call <address> <code> <message> <received>   the other side of a Wi-Fi sync
//!   myshelf-tool text <data> <words>...     makes the text index and measures searches in it
//!   myshelf-tool matches <data> <manifest>   compares the groups with the answer key
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn main() {
    if myshelf_core::worker::run_if_asked() { return }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("read") => for file in &args[1..] {
            let started = Instant::now();
            let info = myshelf_core::reader::read_book(Path::new(file), Duration::from_secs(60));
            eprintln!("{} ms", started.elapsed().as_millis());
            println!("{}", serde_json::to_string(&info).expect("plain data"));
        },
        Some("check") if args.len() >= 3 => check(&args[1], &args[2], args.get(3).and_then(|n| n.parse().ok()).unwrap_or(usize::MAX)),
        Some("text") if args.len() >= 3 => search_text(&args[1], &args[2..]),
        Some("wait") if args.len() == 2 => wait(args[1].clone()),
        Some("call") if args.len() == 5 => {
            let message = std::fs::read(&args[3]).expect("message");
            match myshelf_core::wifi::call(&[args[1].clone()], &args[2], &message) {
                Ok(answer) => std::fs::write(&args[4], answer).expect("saved"),
                Err(e) => { eprintln!("{e}"); std::process::exit(1) }
            }
        }
        Some("scan") if args.len() >= 3 => scan(&args[1], &args[2..]),
        Some("regroup") if args.len() == 2 => regroup(&args[1]),
        Some("speed") if args.len() == 2 => speed(&args[1]),
        Some("matches") if args.len() == 3 => matches(&args[1], &args[2]),
        _ => { eprintln!("usage: myshelf-tool read <file>... | check <folder> <manifest> [count] | scan <data> <folder>... | matches <data> <manifest>"); std::process::exit(2) }
    }
}

fn search_text(data: &str, queries: &[String]) {
    use myshelf_core::fulltext::{search, How};
    let (engine, _) = myshelf_core::engine::Engine::open(Path::new(data), Box::new(myshelf_core::disk::RealDrives), std::env::current_exe().ok()).expect("the library opens");
    engine.text_switch(true).expect("switched on");
    let started = Instant::now();
    engine.scan().expect("the scan works");
    println!("{:.1} s, {}", started.elapsed().as_secs_f64(), engine.text_status().expect("status"));
    let all: Vec<i64> = engine.read(|db| Ok(db.prepare("SELECT id FROM contents").expect("query").query_map([], |r| r.get(0)).expect("rows").map(|r| r.expect("row")).collect())).expect("contents");
    for q in queries { for how in [How::Words, How::Contains, How::Near, How::Fuzzy, How::Pattern] {
        let started = Instant::now();
        match search(Path::new(data), q, how, &all) {
            Ok(r) => println!("{:6} ms  {how:?} {q:?}: {} books{}", started.elapsed().as_millis(), r.books.len(), if r.stopped { ", stopped" } else { "" }),
            Err(e) => println!("          {how:?} {q:?}: {e}"),
        }
    } }
}

/// Only on 127.0.0.1, so that Windows never asks about its firewall.
fn wait(received: String) {
    let (done, wait) = std::sync::mpsc::channel();
    let host = myshelf_core::wifi::Host::open_on("127.0.0.1", move |message| {
        std::fs::write(&received, &message).map_err(|e| e.to_string())?;
        done.send(()).map_err(|e| e.to_string())?;
        Ok(message)
    }).expect("waiting");
    println!("{} {}", host.addresses[0], host.code);
    if wait.recv_timeout(Duration::from_secs(90)).is_err() { std::process::exit(1) }
    std::thread::sleep(Duration::from_secs(2));
}

fn check(folder: &str, manifest: &str, count: usize) {
    let text = std::fs::read_to_string(manifest).expect("manifest");
    let books: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON");
    let books = &books[..books.len().min(count)];
    let (next, wrong, started) = (AtomicUsize::new(0), Mutex::new(Vec::new()), Instant::now());
    std::thread::scope(|scope| for _ in 0..6 {
        scope.spawn(|| while let Some(b) = books.get(next.fetch_add(1, Ordering::Relaxed)) {
            let path = b["path"].as_str().unwrap_or_default();
            let info = myshelf_core::reader::read_book(&Path::new(folder).join(path), Duration::from_secs(60));
            let mut bad = Vec::new();
            if b["damaged"] == true {
                if info.health == myshelf_core::info::Health::Ok { bad.push("damage not noticed".to_string()) }
            } else {
                let expected: Vec<u64> = b["chapters"].as_array().map(|a| a.iter().filter_map(|v| v.as_u64()).collect()).unwrap_or_default();
                let found: Vec<u64> = info.main_chapters().filter_map(|c| c.number.map(u64::from)).collect();
                if found != expected { bad.push(format!("chapters {} instead of {}", found.len(), expected.len())) }
                if info.title != b["title"].as_str().unwrap_or_default() { bad.push(format!("title {:?}", info.title)) }
                if info.authors != [b["author"].as_str().unwrap_or_default()] { bad.push(format!("author {:?}", info.authors)) }
                if info.has_toc != b["toc"].as_bool().unwrap_or_default() { bad.push("table of contents".into()) }
                if info.words == 0 || !info.text_reliable { bad.push("no text".into()) }
                if !info.has_cover { bad.push("no cover".into()) }
            }
            if !bad.is_empty() { wrong.lock().unwrap().push(format!("{path}: {} {:?} {}", bad.join(", "), info.health, info.reason)) }
        });
    });
    let wrong = wrong.into_inner().unwrap();
    println!("{} files in {:.1} s, {} wrong", books.len(), started.elapsed().as_secs_f64(), wrong.len());
    for w in wrong.iter().take(12) { println!("  {w}") }
}

fn scan(data: &str, folders: &[String]) {
    let (engine, message) = myshelf_core::engine::Engine::open(Path::new(data), Box::new(myshelf_core::disk::RealDrives), std::env::current_exe().ok()).expect("the library opens");
    if let Some(m) = message { println!("{m}") }
    for f in folders { if let Err(e) = engine.add_root(Path::new(f), &[]) { println!("{f}: {e}") } }
    let started = Instant::now();
    std::thread::scope(|scope| {
        let work = scope.spawn(|| engine.scan());
        let mut stage = String::new();
        while !work.is_finished() {
            std::thread::sleep(Duration::from_millis(100));
            let s = engine.status();
            if s.stage != stage { println!("{:6.1} s  {} ({})", started.elapsed().as_secs_f64(), s.stage, s.total); stage = s.stage }
        }
        for s in work.join().expect("no crash").expect("the scan works") { println!("{s:?}") }
    });
    println!("{:6.1} s  finished", started.elapsed().as_secs_f64());
}

/// How many pairs that belong together were found, and how many groupings are wrong.
fn matches(data: &str, manifest: &str) {
    use std::collections::{HashMap, HashSet};
    let books: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(manifest).expect("manifest")).expect("JSON");
    let truth: HashMap<&str, &serde_json::Value> = books.iter().map(|b| (b["path"].as_str().unwrap_or_default(), b)).collect();
    let db = myshelf_core::db::open_reader(Path::new(data)).expect("library");
    let mut find = db.prepare("SELECT f.path, c.id, c.work FROM files f JOIN contents c ON c.id = f.content").expect("query");
    let rows: Vec<(String, i64, i64)> = find.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).expect("rows").map(|r| r.expect("row")).collect();
    let mut find = db.prepare("SELECT a, b FROM matches WHERE level IN ('possible', 'part')").expect("query");
    let possible: HashSet<(i64, i64)> = find.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).expect("rows").map(|r| r.expect("row")).collect();
    let (mut by_novel, mut by_work): (HashMap<String, Vec<usize>>, HashMap<i64, Vec<usize>>) = Default::default();
    for (i, r) in rows.iter().enumerate() {
        let Some(b) = truth.get(r.0.as_str()) else { continue };
        if b["damaged"] == true { continue }
        by_novel.entry(b["novel"].to_string()).or_default().push(i);
        by_work.entry(r.2).or_default().push(i);
    }
    let (mut together, mut offered, mut missed) = (0, 0, HashMap::<String, Vec<String>>::new());
    for list in by_novel.values() { for (n, i) in list.iter().enumerate() { for j in &list[n + 1..] {
        let (a, b) = (&rows[*i], &rows[*j]);
        if a.2 == b.2 { together += 1 } else if possible.contains(&(a.1.min(b.1), a.1.max(b.1))) { offered += 1 } else {
            missed.entry(format!("{} / {}", truth[a.0.as_str()]["kind"], truth[b.0.as_str()]["kind"])).or_default().push(format!("{} | {}", a.0, b.0));
        }
    } } }
    let mut wrong = Vec::new();
    for list in by_work.values() { for (n, i) in list.iter().enumerate() { for j in &list[n + 1..] {
        let (a, b) = (&rows[*i].0, &rows[*j].0);
        if truth[a.as_str()]["novel"] != truth[b.as_str()]["novel"] { wrong.push(format!("{a} | {b}")) }
    } } }
    let count: usize = missed.values().map(Vec::len).sum();
    println!("{} files, {} groups, {} real novels", rows.len(), by_work.len(), by_novel.len());
    println!("pairs that belong together: {together} grouped, {offered} offered as possible, {count} missed");
    println!("pairs grouped by mistake: {}", wrong.len());
    for w in wrong.iter().take(10) { println!("  WRONG {w}") }
    for (kind, list) in &missed { println!("  missed {} x {kind}: {}", list.len(), list[0]) }
}

fn regroup(data: &str) {
    let mut db = myshelf_core::db::open(Path::new(data)).expect("library").db;
    let started = Instant::now();
    let step = db.transaction().expect("transaction");
    step.execute_batch("DELETE FROM matches; DELETE FROM clues; UPDATE contents SET work = NULL, identifier = ''; DELETE FROM works;").expect("cleared");
    let ids: Vec<i64> = step.prepare("SELECT id FROM contents ORDER BY id").expect("query").query_map([], |r| r.get(0)).expect("rows").map(|r| r.expect("row")).collect();
    for id in &ids { myshelf_core::matching::place(&step, *id).expect("placed") }
    step.commit().expect("saved");
    println!("{} contents grouped again in {:.1} s", ids.len(), started.elapsed().as_secs_f64());
}

fn speed(data: &str) {
    use myshelf_core::query::{self, View};
    let db = myshelf_core::db::open_reader(Path::new(data)).expect("library");
    let mut slowest: (u128, String) = (0, String::new());
    let mut measure = |name: String, f: &dyn Fn() -> i64| {
        let mut times: Vec<u128> = (0..3).map(|_| { let t = Instant::now(); f(); t.elapsed().as_millis() }).collect();
        times.sort();
        println!("{:5} ms  {name} ({})", times[1], f());
        if times[1] > slowest.0 { slowest = (times[1], name) }
    };
    measure("tabs".into(), &|| query::tabs(&db).expect("tabs").all);
    for (name, view, offset) in [("first page", View::default(), 0), ("last page", View::default(), 9900), ("by size", View { sort: vec!["-size".into()], ..Default::default() }, 5000), ("one card per book", View { stack: true, ..Default::default() }, 0), ("search", View { search: "dragon author:a".into(), ..Default::default() }, 0), ("pattern", View { search: "/[0-9]+$/".into(), ..Default::default() }, 0)] {
        measure(name.into(), &|| query::rows(&db, &view, offset, 100).expect("rows").total);
    }
    for g in query::GROUPINGS { let view = View { groups: vec![g.to_string()], strict: 0.8, ..Default::default() }; measure(format!("groups: {g}"), &|| query::groups(&db, &view, 0, 60).expect("groups").total); }
    println!("slowest: {} ms, {}", slowest.0, slowest.1);
}
