//! Runs the library: compares folders with the database, reads new books with several readers,
//! and tells the screen what changed.

use crate::db::{self, now, text, Result};
use crate::disk::{self, Drives};
use crate::fulltext;
use crate::info::BookInfo;
use crate::scan::{self, Limits, Summary};
use crate::store::{self, Identity};
use crate::worker::{unreadable, Reader};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Status { pub stage: String, pub done: usize, pub total: usize, pub paused: bool, pub message: String }

pub struct Engine {
    pub folder: PathBuf,
    writer: Mutex<Connection>,
    screen: Mutex<Connection>,
    drives: Box<dyn Drives>,
    pub(crate) program: Option<PathBuf>,
    busy: Mutex<()>,
    again: AtomicBool,
    pub paused: AtomicBool,
    pub stopping: AtomicBool,
    /// The background thread compares the folders again as soon as this is set.
    pub wanted: AtomicBool,
    /// Something I must know, for example that a backup had to be used. Shown until I close it.
    message: Mutex<Option<String>>,
    /// Readers at the same time. Lower while I read, or on battery.
    pub readers: AtomicUsize,
    /// Grows with every change, so the screen knows when to ask again.
    pub version: AtomicU64,
    status: Mutex<Status>,
    first: Mutex<VecDeque<i64>>,
    pub time_limit: Duration,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

struct TextJob { content: i64, mark: String, path: PathBuf, file: i64, tries: i64 }

/// `again`: the book is known, and only its details are read once more.
struct Job { file: i64, path: PathBuf, name: String, size: i64, stale: bool, again: Option<i64> }
enum Answer { Known { content: i64, sha256: Option<String>, fingerprint: String }, New { who: Identity, info: Box<BookInfo>, cover: PathBuf }, Again { content: i64, info: Box<BookInfo>, cover: PathBuf }, Failed(String), Gone }

impl Engine {
    pub fn open(folder: &Path, drives: Box<dyn Drives>, program: Option<PathBuf>) -> Result<(Arc<Engine>, Option<String>)> {
        let opened = db::open(folder)?;
        crate::exchange::device(&opened.db)?;
        // Files that were open when the app died get one more try.
        opened.db.execute("UPDATE files SET tries = tries + 1, reading = 0 WHERE reading = 1", []).map_err(text)?;
        let screen = db::open_reader(folder)?;
        let engine = Engine {
            folder: folder.into(), writer: Mutex::new(opened.db), screen: Mutex::new(screen), drives, program, busy: Mutex::new(()), again: AtomicBool::new(false), paused: AtomicBool::new(false), stopping: AtomicBool::new(false), wanted: AtomicBool::new(true), message: Mutex::new(opened.message.clone()),
            readers: AtomicUsize::new(1), version: AtomicU64::new(1), status: Mutex::default(), first: Mutex::default(), time_limit: Duration::from_secs(90),
        };
        crate::light::apply(&engine)?;
        Ok((Arc::new(engine), opened.message))
    }

    pub fn message(&self) -> Option<String> { lock(&self.message).clone() }
    pub fn message_seen(&self) { *lock(&self.message) = None }

    /// For reading only. Never waits for a scan.
    pub fn read<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> { f(&lock(&self.screen)) }
    pub fn write<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let result = f(&mut lock(&self.writer));
        self.version.fetch_add(1, Relaxed);
        result
    }
    pub fn status(&self) -> Status { let mut s = lock(&self.status).clone(); s.paused = self.paused.load(Relaxed); s }
    /// Shown in the status line until the next scan.
    pub fn problem(&self, message: &str) { lock(&self.status).message = message.into(); self.version.fetch_add(1, Relaxed); }
    fn report(&self, stage: &str, done: usize, total: usize) { let mut s = lock(&self.status); s.stage = stage.into(); s.done = done; s.total = total; }
    /// The book I look at now is read before all others.
    pub fn hurry(&self, files: &[i64]) { let mut f = lock(&self.first); for id in files.iter().rev() { f.retain(|x| x != id); f.push_front(*id) } f.truncate(200) }

    pub fn add_root(&self, path: &Path, exclude: &[String]) -> Result<i64> { self.write(|db| scan::add_root(db, self.drives.as_ref(), path, exclude)) }
    /// Unpacks books from a ZIP file and returns their numbers in the library.
    pub fn unpack(&self, file: i64, numbers: &[usize]) -> Result<Vec<i64>> {
        let (zip, _) = self.read(|db| scan::locate(db, file))?.ok_or("This file is not in the library")?;
        let target = self.folder.join(crate::archive::FOLDER);
        let made = crate::archive::unpack(&zip, numbers, &target)?;
        let mine = disk::plain(&std::fs::canonicalize(&target).map_err(text)?).replace('\\', "/");
        let find = |db: &Connection| -> Result<Option<scan::Root>> { Ok(scan::roots(db)?.into_iter().find(|r| r.path.to_string_lossy().replace('\\', "/") == mine)) };
        if self.read(find)?.is_none() { self.add_root(&target, &[])?; }
        self.write(|db| {
            // None: a folder around it is in the library already.
            let roots = match find(db)? { Some(r) => vec![r], None => scan::roots(db)?.into_iter().filter(|r| mine.starts_with(&*r.path.to_string_lossy().replace('\\', "/"))).collect() };
            for root in &roots { scan::compare(db, root, &Limits { min_size: 0, ..self.limits(db) })?; }
            Ok(())
        })?;
        // A bundle also knows my groups and places. For books that are not read yet, they wait.
        // The ZIP can come from anybody, so it says nothing about other books, and nothing about
        // books that I have already. My own devices exchange that with the Wi-Fi sync.
        if let Some(mut facts) = crate::archive::facts(&zip)? {
            let new: std::collections::HashSet<String> = made.iter().filter_map(|p| disk::reader_key(&disk::long(p)).ok()).collect();
            facts.sessions.clear();
            facts.shelves.clear();
            self.write(|db| {
                facts.books.retain(|key, _| new.contains(key) && matches!(crate::progress::content_of(db, key), Ok(None)));
                // These two would change groups that my own books are in.
                for book in facts.books.values_mut() { book.facts.retain(|fact, _| fact != "main" && !fact.starts_with("match:")); }
                crate::exchange::import(db, &facts).map(|_| ())
            })?;
        }
        self.wanted.store(true, Relaxed);
        self.read(|db| made.iter().map(|p| crate::api::find_path(db, p)?.ok_or_else(|| "The unpacked book was not found".to_string())).collect())
    }

    /// One new file with copies of these books and what I know about them, for another device of mine.
    pub fn bundle(&self, files: &[i64], folder: &Path, name: &str) -> Result<PathBuf> {
        let name = format!("{}.zip", name.trim());
        crate::files::valid_name(&name)?;
        let (books, facts) = self.read(|db| {
            let (mut books, mut keys) = (Vec::new(), std::collections::HashSet::new());
            for file in files {
                let Some((path, _)) = scan::locate(db, *file)? else { return Err("This file is not in the library".into()) };
                let key: Option<String> = db.query_row("SELECT c.book_key FROM files f JOIN contents c ON c.id = f.content WHERE f.id = ?", [file], |r| r.get(0)).optional().map_err(text)?;
                // Two identical files: one copy is enough here.
                if key.is_none_or(|k| keys.insert(k)) { books.push(path) }
            }
            let mut facts = crate::exchange::export(db)?;
            facts.books.retain(|key, _| keys.contains(key));
            facts.sessions.clear();
            facts.shelves.clear();
            Ok((books, facts))
        })?;
        if books.is_empty() { return Err("Choose at least one book".into()) }
        let to = folder.join(name);
        crate::archive::bundle(&books, &facts, &to)?;
        Ok(to)
    }

    pub fn find_drives(&self) -> Result<bool> { self.write(|db| scan::find_drives(db, self.drives.as_ref())) }

    fn limits(&self, db: &Connection) -> Limits {
        let mut limits = Limits::default();
        if let Some(list) = db::setting(db, "formats").and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok()).filter(|v| !v.is_empty()) { limits.formats = list }
        limits.min_size = db::setting(db, "min_kb").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) * 1024;
        limits
    }

    /// Compares all folders, then reads what is new. Only one scan runs; a second call makes it run once more.
    pub fn scan(&self) -> Result<Vec<Summary>> {
        self.again.store(true, Relaxed);
        let mut all = Vec::new();
        while self.again.load(Relaxed) && !self.stopping.load(Relaxed) {
            let Ok(_guard) = self.busy.try_lock() else { return Ok(all) };
            self.again.store(false, Relaxed);
            let result = self.scan_once(&mut all);
            self.report("", 0, 0);
            result?;
        }
        Ok(all)
    }

    fn scan_once(&self, all: &mut Vec<Summary>) -> Result<()> {
        self.report("files", 0, 0);
        self.find_drives()?;
        let mut problems = Vec::new();
        for root in self.read(scan::roots)?.into_iter().filter(|r| r.state == "connected") {
            match self.write(|db| { let limits = self.limits(db); scan::compare(db, &root, &limits) }) { Ok(s) => all.push(s), Err(e) => problems.push(e) }
        }
        lock(&self.status).message = problems.join("\n");
        self.mark_files()?;
        self.read_books()?;
        self.make_covers()?;
        self.read_texts()
    }

    fn wait(&self) -> bool {
        while self.paused.load(Relaxed) && !self.stopping.load(Relaxed) { std::thread::sleep(Duration::from_millis(200)) }
        !self.stopping.load(Relaxed)
    }

    fn jobs(&self, which: &str) -> Result<VecDeque<Job>> {
        self.read(|db| {
            let sql = format!("SELECT f.id, r.path || '/' || f.path, f.name, f.size, f.stale, (SELECT c.id FROM contents c WHERE c.id = f.content AND c.again = 1 AND f.stale = 0) FROM files f JOIN roots r ON r.id = f.root WHERE {which} AND f.state = 'present' AND f.online_only = 0 AND r.state = 'connected' ORDER BY f.id");
            let mut find = db.prepare(&sql).map_err(text)?;
            let list = find.query_map([], |r| Ok(Job { file: r.get(0)?, path: r.get::<_, String>(1)?.into(), name: r.get(2)?, size: r.get(3)?, stale: r.get(4)?, again: r.get(5)? })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
            list
        })
    }

    /// Quick fingerprints for all files, before the slow part. A file that is moved later can then be recognised.
    fn mark_files(&self) -> Result<()> {
        let jobs = self.jobs("f.fingerprint IS NULL")?;
        let total = jobs.len();
        if total == 0 { return Ok(()) }
        let (queue, done) = (Mutex::new(jobs), AtomicUsize::new(0));
        let (send, receive) = sync_channel::<(i64, String)>(256);
        std::thread::scope(|scope| {
            for _ in 0..self.readers.load(Relaxed).max(1) {
                let (send, queue) = (send.clone(), &queue);
                scope.spawn(move || while self.wait() {
                    let Some(job) = lock(queue).pop_front() else { break };
                    // Unreadable now: the reading stage finds out why.
                    if let Ok(mark) = disk::fingerprint(&disk::long(&job.path)) { if send.send((job.file, mark)).is_err() { break } }
                });
            }
            drop(send);
            let mut batch = Vec::new();
            loop {
                let next = receive.recv();
                let end = next.is_err();
                batch.extend(next.ok());
                if batch.len() >= 200 || end && !batch.is_empty() {
                    let n = done.fetch_add(batch.len(), Relaxed) + batch.len();
                    self.write(|db| {
                        let step = db.transaction().map_err(text)?;
                        for (file, mark) in batch.drain(..) { step.prepare_cached("UPDATE files SET fingerprint = ? WHERE id = ?").map_err(text)?.execute(params![mark, file]).map_err(text)?; }
                        step.commit().map_err(text)
                    })?;
                    self.report("fingerprints", n, total);
                }
                if end { return Ok(()) }
            }
        })
    }

    fn read_books(&self) -> Result<()> {
        let mut jobs = self.jobs("(f.content IS NULL OR f.stale = 1) AND f.tries < 2")?;
        // One file of each book is enough. New files come first.
        jobs.extend(self.jobs("f.tries < 2 AND f.stale = 0 AND f.id IN (SELECT min(x.id) FROM files x JOIN contents c ON c.id = x.content WHERE c.again = 1 AND x.state = 'present' AND x.online_only = 0 GROUP BY c.id)")?);
        let total = jobs.len();
        let wait_place = self.folder.join("covers").join("waiting");
        std::fs::create_dir_all(&wait_place).map_err(text)?;
        if total > 0 {
            let queue = Mutex::new(jobs);
            let (send, receive) = sync_channel::<(Job, Answer)>(32);
            let count = self.readers.load(Relaxed).max(1);
            std::thread::scope(|scope| -> Result<()> {
                for number in 0..count {
                    let (send, queue, wait_place) = (send.clone(), &queue, &wait_place);
                    scope.spawn(move || {
                        let mut reader = Reader::new(self.program.clone(), self.time_limit);
                        let mut turn = 0u64;
                        while self.wait() {
                            // Fewer readers were asked for: the later ones rest.
                            if number >= self.readers.load(Relaxed).max(1) { std::thread::sleep(Duration::from_millis(300)); if lock(queue).is_empty() { break } continue }
                            let Some(job) = self.next(queue) else { break };
                            turn += 1;
                            let answer = self.examine(&job, &mut reader, &wait_place.join(format!("{number}-{turn}")));
                            if send.send((job, answer)).is_err() { break }
                        }
                    });
                }
                drop(send);
                let (mut batch, mut done) = (Vec::new(), 0);
                loop {
                    let next = receive.recv_timeout(Duration::from_millis(400));
                    let end = matches!(next, Err(std::sync::mpsc::RecvTimeoutError::Disconnected));
                    let quiet = next.is_err();
                    batch.extend(next.ok());
                    if batch.len() >= 40 || quiet && !batch.is_empty() {
                        done += batch.len();
                        let saved = self.save(std::mem::take(&mut batch));
                        if saved.is_err() { self.stopping.store(true, Relaxed); while receive.recv().is_ok() {} self.stopping.store(false, Relaxed); return saved }
                        self.report("books", done, total);
                    }
                    if end { return Ok(()) }
                }
            })?;
        }
        // Files that stopped the reader twice are shown as "could not be read" and left alone.
        let hopeless = self.jobs("(f.content IS NULL OR f.stale = 1) AND f.tries >= 2")?;
        for job in hopeless { self.write(|db| give_up(db, &job))? }
        Ok(())
    }

    /// Moves a cover that a reader prepared to its place.
    fn keep_cover(&self, from: &Path, content: i64) -> Result<()> {
        for (end, small) in [(".jpg", false), ("-s.jpg", true)] {
            let target = cover_file(&self.folder, content, small);
            if let Some(p) = target.parent() { std::fs::create_dir_all(p).map_err(text)? }
            std::fs::rename(format!("{}{end}", from.display()), target).map_err(|e| format!("A cover cannot be saved: {e}"))?;
        }
        Ok(())
    }

    fn write_own_cover(&self, content: i64, jpeg: &[u8]) -> Result<()> {
        let target = own_cover_file(&self.folder, content);
        if let Some(p) = target.parent() { std::fs::create_dir_all(p).map_err(text)? }
        crate::marks::save_cover(jpeg, &target).map_err(|e| format!("The cover cannot be saved: {e}"))
    }

    /// My own picture as the cover of a book, or its own cover again. The book file is not changed.
    pub fn set_cover(&self, content: i64, picture: Option<&[u8]>) -> Result<()> {
        let jpeg = match picture { Some(bytes) => Some(crate::marks::read_cover(bytes).ok_or("This picture cannot be used as a cover")?.0), None => None };
        if let Some(jpeg) = &jpeg { self.write_own_cover(content, jpeg)? }
        self.write(|db| match &jpeg {
            Some(jpeg) => db.execute("INSERT INTO own_covers VALUES (?1, ?2, ?3) ON CONFLICT DO UPDATE SET jpeg = ?2, at = ?3", params![content, jpeg, now()]),
            None => db.execute("DELETE FROM own_covers WHERE content = ?", [content]),
        }.map_err(text).map(|_| ()))
    }

    /// Only after a backup was restored: the covers belong to the numbers of the old database.
    fn make_covers(&self) -> Result<()> {
        if self.read(|db| Ok(db::setting(db, db::COVERS_AGAIN)))?.is_none() { return Ok(()) }
        let own: Vec<(i64, Vec<u8>)> = self.read(|db| db.prepare("SELECT content, jpeg FROM own_covers").map_err(text)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text))?;
        for (content, jpeg) in own { self.write_own_cover(content, &jpeg)? }
        let jobs = self.read(|db| {
            let mut find = db.prepare("SELECT c.id, min(r.path || '/' || f.path) FROM contents c JOIN files f ON f.content = c.id JOIN roots r ON r.id = f.root WHERE c.has_cover = 1 AND f.stale = 0 AND f.online_only = 0 AND f.state = 'present' AND r.state = 'connected' GROUP BY c.id").map_err(text)?;
            let list = find.query_map([], |r| Ok((r.get::<_, i64>(0)?, PathBuf::from(r.get::<_, String>(1)?)))).map_err(text)?.collect::<rusqlite::Result<Vec<_>>>().map_err(text);
            list
        })?;
        let place = self.folder.join("covers").join("waiting");
        std::fs::create_dir_all(&place).map_err(text)?;
        let place = place.join("again");
        let mut reader = Reader::new(self.program.clone(), self.time_limit);
        for (done, (content, path)) in jobs.iter().enumerate() {
            // Not finished: the next scan goes on here.
            if !self.wait() { return Ok(()) }
            self.report("covers", done, jobs.len());
            if cover_file(&self.folder, *content, true).exists() { continue }
            // A book that stops the reader keeps the coloured panel with its title.
            if reader.read(path, &place).is_ok_and(|info| info.has_cover) { self.keep_cover(&place, *content)? }
            self.version.fetch_add(1, Relaxed);
        }
        self.write(|db| db.execute("DELETE FROM settings WHERE key = ?", [db::COVERS_AGAIN]).map_err(text).map(|_| ()))
    }

    /// The text of all books, if I switched on the search inside books. It is the last and slowest
    /// stage. It can stop at any time and continues where it was.
    fn read_texts(&self) -> Result<()> {
        if self.read(|db| Ok(db::setting(db, "text_search")))?.as_deref() != Some("on") { return Ok(()) }
        let wanted: Vec<TextJob> = self.read(|db| {
            let mut find = db.prepare("SELECT c.id, c.fingerprint, r.path || '/' || f.path, f.id, f.tries FROM contents c JOIN files f ON f.content = c.id JOIN roots r ON r.id = f.root WHERE c.format NOT IN ('mobi', 'azw', 'azw3', 'cbz', 'cbr', 'zip') AND c.words > 0 AND f.state = 'present' AND f.online_only = 0 AND r.state = 'connected' GROUP BY c.id").map_err(text)?;
            let list = find.query_map([], |r| Ok(TextJob { content: r.get(0)?, mark: r.get(1)?, path: r.get::<_, String>(2)?.into(), file: r.get(3)?, tries: r.get(4)? })).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
            list
        })?;
        // Books on a drive that is not connected now keep their text.
        let all: std::collections::HashMap<i64, String> = self.read(|db| {
            let mut find = db.prepare("SELECT id, fingerprint FROM contents WHERE id IN (SELECT content FROM files WHERE state = 'present')").map_err(text)?;
            let list = find.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
            list
        })?;
        let mut texts = fulltext::open(&self.folder)?;
        let missing: std::collections::HashSet<i64> = fulltext::missing(&mut texts, &all)?.into_iter().collect();
        let (first, later): (VecDeque<_>, VecDeque<_>) = wanted.into_iter().filter(|w| missing.contains(&w.content)).partition(|w| w.tries == 0);
        let total = first.len() + later.len();
        self.read_these_texts(&mut texts, first, self.readers.load(Relaxed), 0, total)?;
        // The app was stopped while it read one of these. One after the other shows which one it is.
        self.read_these_texts(&mut texts, later, 1, total, total)
    }

    fn read_these_texts(&self, texts: &mut Connection, jobs: VecDeque<TextJob>, readers: usize, before: usize, total: usize) -> Result<()> {
        if jobs.is_empty() { return Ok(()) }
        let queue = Mutex::new(jobs);
        let (send, receive) = sync_channel::<(i64, String, Vec<crate::info::TextPart>)>(8);
        std::thread::scope(|scope| {
            for _ in 0..readers.max(1) {
                let (send, queue) = (send.clone(), &queue);
                scope.spawn(move || {
                    let mut reader = Reader::new(self.program.clone(), self.time_limit);
                    while self.wait() && self.text_wanted() {
                        let Some(TextJob { content, mark, path, file, tries }) = lock(queue).pop_front() else { break };
                        // A book whose text cannot be read counts as done, or it would be tried forever.
                        let mut parts = Vec::new();
                        if tries < 2 {
                            // If the whole app stops here, its next start counts one more try (see `open`).
                            if lock(&self.writer).execute("UPDATE files SET reading = 1 WHERE id = ?", [file]).is_err() { break }
                            parts = reader.text(&path).unwrap_or_default();
                            if lock(&self.writer).execute("UPDATE files SET reading = 0, tries = 0 WHERE id = ?", [file]).is_err() { break }
                        }
                        if parts.is_empty() && !disk::long(&path).exists() { continue }
                        if send.send((content, mark, parts)).is_err() { break }
                    }
                });
            }
            drop(send);
            let (mut batch, mut done) = (Vec::new(), before);
            loop {
                let next = receive.recv();
                let end = next.is_err();
                batch.extend(next.ok());
                if batch.len() >= 20 || end && !batch.is_empty() {
                    done += batch.len();
                    let step = texts.transaction().map_err(text)?;
                    for (content, mark, parts) in batch.drain(..) { fulltext::add(&step, content, &mark, &parts)? }
                    step.commit().map_err(text)?;
                    self.report("texts", done, total);
                }
                if end { return Ok(()) }
            }
        })
    }

    fn text_wanted(&self) -> bool { self.read(|db| Ok(db::setting(db, "text_search"))).ok().flatten().as_deref() == Some("on") }

    pub fn text_status(&self) -> Result<serde_json::Value> {
        let (total, letters): (i64, i64) = self.read(|db| db.query_row("SELECT count(*), coalesce(sum(characters), 0) FROM contents WHERE format NOT IN ('mobi', 'azw', 'azw3', 'cbz', 'cbr', 'zip') AND words > 0 AND id IN (SELECT content FROM files WHERE state = 'present')", [], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text))?;
        Ok(serde_json::json!({ "on": self.text_wanted(), "done": fulltext::count(&self.folder), "total": total, "size": fulltext::size(&self.folder), "expected": letters }))
    }

    /// Off also deletes the index. It holds nothing but copies of text.
    pub fn text_switch(&self, on: bool) -> Result<()> {
        self.write(|db| db::set_setting(db, "text_search", if on { "on" } else { "off" }))?;
        if on { self.wanted.store(true, Relaxed); return Ok(()) }
        // The readers notice the switch after their current book.
        let guard = (0..200).find_map(|_| self.busy.try_lock().ok().or_else(|| { std::thread::sleep(Duration::from_millis(100)); None }));
        if guard.is_none() { return Err("The library is busy. Try again in a moment.".into()) }
        fulltext::remove(&self.folder)
    }

    fn next(&self, queue: &Mutex<VecDeque<Job>>) -> Option<Job> {
        let mut queue = lock(queue);
        while let Some(id) = lock(&self.first).pop_front() { if let Some(at) = queue.iter().position(|j| j.file == id) { return queue.remove(at) } }
        queue.pop_front()
    }

    /// Runs in a reader thread. Nothing is written to the library here, except the note "being read".
    fn examine(&self, job: &Job, reader: &mut Reader, cover: &Path) -> Answer {
        let path = disk::long(&job.path);
        let fingerprint = match disk::fingerprint(&path) {
            Ok(f) => f,
            Err(_) if !path.exists() => return Answer::Gone,
            Err(e) => return Answer::Failed(format!("The file cannot be opened: {e}")),
        };
        if let Some(content) = job.again {
            if let Err(e) = lock(&self.writer).execute("UPDATE files SET reading = 1 WHERE id = ?", [job.file]) { return Answer::Failed(e.to_string()) }
            return match reader.read(&job.path, cover) {
                Ok(info) => Answer::Again { content, info: Box::new(info), cover: cover.into() },
                Err(_) if !path.exists() => Answer::Gone,
                Err(e) => Answer::Failed(e),
            };
        }
        // The same bytes as a book I already know?
        let twins: Result<Vec<(i64, Option<String>)>> = self.read(|db| {
            let mut find = db.prepare_cached("SELECT id, sha256 FROM contents WHERE fingerprint = ?").map_err(text)?;
            let list = find.query_map([&fingerprint], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
            list
        });
        let mut sha256 = None;
        for (content, known) in twins.unwrap_or_default() {
            let Ok(mine) = disk::full_hash(&path) else { return Answer::Failed("The file cannot be read completely".into()) };
            let theirs = known.or_else(|| self.hash_of(content, job.file));
            // If the other copy is not available any more, the fingerprint has to be enough.
            if theirs.as_ref().is_none_or(|t| *t == mine) { return Answer::Known { content, sha256: Some(mine), fingerprint } }
            sha256 = Some(mine);
        }
        if let Err(e) = lock(&self.writer).execute("UPDATE files SET reading = 1 WHERE id = ?", [job.file]) { return Answer::Failed(e.to_string()) }
        match (reader.read(&job.path, cover), disk::reader_key(&path)) {
            (Ok(info), Ok(reader_key)) => Answer::New { who: Identity { fingerprint, sha256, reader_key, size: job.size as u64 }, info: Box::new(info), cover: cover.into() },
            _ if !path.exists() => Answer::Gone,
            (Err(e), _) => Answer::Failed(e),
            (_, Err(e)) => Answer::Failed(e.to_string()),
        }
    }

    fn hash_of(&self, content: i64, except: i64) -> Option<String> {
        let paths: Vec<String> = self.read(|db| {
            let mut find = db.prepare_cached("SELECT r.path || '/' || f.path FROM files f JOIN roots r ON r.id = f.root WHERE f.content = ? AND f.id <> ? AND f.state = 'present' AND f.stale = 0 AND r.state = 'connected'").map_err(text)?;
            let list = find.query_map([content, except], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
            list
        }).unwrap_or_default();
        paths.iter().find_map(|p| disk::full_hash(&disk::long(Path::new(p))).ok())
    }

    fn save(&self, batch: Vec<(Job, Answer)>) -> Result<()> {
        self.write(|db| {
            let step = db.transaction().map_err(text)?;
            for (job, answer) in batch {
                match answer {
                    Answer::Known { content, sha256, fingerprint } => {
                        step.execute("UPDATE contents SET sha256 = coalesce(sha256, ?) WHERE id = ?", params![sha256, content]).map_err(text)?;
                        store::attach(&step, job.file, content, &fingerprint)?;
                    }
                    Answer::New { who, info, cover } => {
                        // Two copies read at the same moment: the second one finds the first here.
                        let twin: Option<i64> = step.prepare_cached("SELECT id FROM contents WHERE fingerprint = ? AND read_at > ?").map_err(text)?.query_row(params![who.fingerprint, now() - 3_600_000], |r| r.get(0)).optional().map_err(text)?;
                        let known = match twin { Some(id) => { let other = file_of(&step, id, job.file)?; match (other.and_then(|p| disk::full_hash(&disk::long(&p)).ok()), disk::full_hash(&disk::long(&job.path)).ok()) { (Some(a), Some(b)) if a == b => Some((id, a)), _ => None } } None => None };
                        if let Some((id, hash)) = known {
                            step.execute("UPDATE contents SET sha256 = ? WHERE id = ?", params![hash, id]).map_err(text)?;
                            store::attach(&step, job.file, id, &who.fingerprint)?;
                            for end in [".jpg", "-s.jpg"] { let _ = std::fs::remove_file(format!("{}{end}", cover.display())); }
                            continue;
                        }
                        let id = store::save(&step, &who, &info, &job.name)?;
                        store::attach(&step, job.file, id, &who.fingerprint)?;
                        if info.has_cover {
                            self.keep_cover(&cover, id)?;
                        }
                    }
                    Answer::Again { content, info, cover } => {
                        store::write_details(&step, content, &info, &job.name)?;
                        step.execute("UPDATE contents SET again = 0 WHERE id = ?", [content]).map_err(text)?;
                        step.execute("UPDATE files SET reading = 0 WHERE id = ?", [job.file]).map_err(text)?;
                        if info.has_cover { self.keep_cover(&cover, content)? }
                    }
                    // What the older version found out is better than nothing.
                    Answer::Failed(_) if job.again.is_some() => {
                        step.execute("UPDATE contents SET again = 0 WHERE id = ?", [job.again]).map_err(text)?;
                        step.execute("UPDATE files SET reading = 0 WHERE id = ?", [job.file]).map_err(text)?;
                    }
                    Answer::Failed(reason) => { step.execute("UPDATE files SET reading = 0, tries = tries + 1, problem = ? WHERE id = ?", params![reason, job.file]).map_err(text)?; }
                    Answer::Gone => { step.execute("UPDATE files SET reading = 0 WHERE id = ?", [job.file]).map_err(text)?; }
                }
            }
            step.commit().map_err(text)
        })
    }
}

fn file_of(db: &Connection, content: i64, except: i64) -> Result<Option<PathBuf>> {
    db.query_row("SELECT r.path || '/' || f.path FROM files f JOIN roots r ON r.id = f.root WHERE f.content = ? AND f.id <> ? AND f.state = 'present' LIMIT 1", [content, except], |r| r.get::<_, String>(0)).optional().map_err(text).map(|p| p.map(PathBuf::from))
}

fn give_up(db: &mut Connection, job: &Job) -> Result<()> {
    let reason: String = db.query_row("SELECT problem FROM files WHERE id = ?", [job.file], |r| r.get(0)).map_err(text)?;
    let reason = if reason.is_empty() { "This file stopped the app twice".to_string() } else { reason };
    if job.stale { return db.execute("UPDATE files SET stale = 0, problem = ? WHERE id = ?", params![reason, job.file]).map_err(text).map(|_| ()) }
    let step = db.transaction().map_err(text)?;
    let own = format!("unreadable-{}-{}", job.file, now());
    let who = Identity { fingerprint: own.clone(), sha256: None, reader_key: own.clone(), size: job.size as u64 };
    let id = store::save(&step, &who, &unreadable(&job.path, &reason), &job.name)?;
    step.execute("UPDATE files SET content = ?, problem = ?, reading = 0 WHERE id = ?", params![id, reason, job.file]).map_err(text)?;
    store::index(&step, id)?;
    step.commit().map_err(text)
}

/// Tries a problem file again.
pub fn retry(db: &Connection, file: i64) -> Result<()> {
    db.execute("UPDATE files SET tries = 0, problem = '', stale = content IS NOT NULL WHERE id = ?", [file]).map_err(text).map(|_| ())
}

/// My own picture has its own name, so the cover from the book stays.
pub fn own_cover_file(folder: &Path, content: i64) -> PathBuf {
    folder.join("covers").join(format!("{:02x}", content & 0xff)).join(format!("{content}-own.jpg"))
}

pub fn cover_file(folder: &Path, content: i64, small: bool) -> PathBuf {
    folder.join("covers").join(format!("{:02x}", content & 0xff)).join(format!("{content}{}.jpg", if small { "-s" } else { "" }))
}
