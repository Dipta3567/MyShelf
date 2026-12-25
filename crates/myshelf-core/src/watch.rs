//! Works in the background while the app is open: notices new and deleted files and drives that
//! come and go, makes the daily backup, and starts a scan when one is needed.

use crate::db::{self, text, Result};
use crate::engine::Engine;
use crate::scan;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Copying a book takes a moment, so the scan starts when the folder has been quiet for this long.
#[cfg(not(target_os = "android"))]
const QUIET: u64 = 2_500;

#[cfg(not(target_os = "android"))]
struct Watcher { inner: Option<notify::RecommendedWatcher>, places: Vec<std::path::PathBuf>, last: Arc<AtomicU64>, start: Instant }

#[cfg(not(target_os = "android"))]
impl Watcher {
    fn new() -> Self { Watcher { inner: None, places: Vec::new(), last: Arc::default(), start: Instant::now() } }

    /// Watches the folders on built-in drives. A watched portable drive could not be removed safely,
    /// so those are compared when they are connected and when the app starts.
    fn follow(&mut self, roots: &[scan::Root]) {
        use notify::{RecursiveMode, Watcher as _};
        let places: Vec<_> = roots.iter().filter(|r| r.state == "connected" && !r.removable).map(|r| r.path.clone()).collect();
        if places == self.places { return }
        let (last, start) = (self.last.clone(), self.start);
        self.inner = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            // Opening or reading a book is no change.
            if !matches!(event, Ok(notify::Event { kind: notify::EventKind::Access(_), .. })) { last.store(start.elapsed().as_millis().max(1) as u64, Relaxed) }
        }).ok();
        if let Some(w) = &mut self.inner {
            // A folder that cannot be watched is still compared at every start and with "Refresh".
            for p in &places { let _ = w.watch(p, RecursiveMode::Recursive); }
        }
        self.places = places;
    }

    fn quiet_again(&self) -> bool {
        let last = self.last.load(Relaxed);
        if last == 0 || (self.start.elapsed().as_millis() as u64) < last + QUIET { return false }
        self.last.compare_exchange(last, 0, Relaxed, Relaxed).is_ok()
    }
}

#[cfg(target_os = "android")]
struct Watcher;
#[cfg(target_os = "android")]
impl Watcher { fn new() -> Self { Watcher } fn follow(&mut self, _: &[scan::Root]) {} fn quiet_again(&self) -> bool { false } }

/// Runs until `engine.stopping` is set. `changed` is called when the screen should look again.
pub fn run(engine: &Arc<Engine>, changed: impl Fn(&Engine)) {
    let mut watcher = Watcher::new();
    let mut looked: Option<Instant> = None;
    let mut told = 0;
    if let Err(e) = housekeeping(engine) { engine.problem(&e) }
    while !engine.stopping.load(Relaxed) {
        if looked.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) {
            looked = Some(Instant::now());
            match drives(engine, &mut watcher) { Ok(true) => engine.wanted.store(true, Relaxed), Ok(false) => {} Err(e) => engine.problem(&e) }
        }
        if watcher.quiet_again() { engine.wanted.store(true, Relaxed) }
        if engine.wanted.swap(false, Relaxed) && !engine.stopping.load(Relaxed) {
            let worker = engine.clone();
            // The scan runs beside this loop, so progress reaches the screen.
            let scan = std::thread::spawn(move || worker.scan());
            while !scan.is_finished() { std::thread::sleep(Duration::from_millis(400)); told = tell(engine, told, &changed) }
            match scan.join() { Ok(Ok(_)) => {} Ok(Err(e)) => engine.problem(&e), Err(_) => engine.problem("The scan stopped because of an error in the app") }
            changed(engine);
            looked = None;
        }
        told = tell(engine, told, &changed);
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn tell(engine: &Engine, told: u64, changed: &impl Fn(&Engine)) -> u64 {
    let now = engine.version.load(Relaxed);
    if now != told { changed(engine) }
    now
}

/// True if a drive came or went.
fn drives(engine: &Engine, watcher: &mut Watcher) -> Result<bool> {
    let roots = engine.read(scan::roots)?;
    // Built-in drives do not come and go. Nothing is asked from Windows without a reason.
    let changed = if roots.iter().any(|r| r.removable || r.state != "connected") { scan::find_drives_quietly(engine)? } else { false };
    watcher.follow(&if changed { engine.read(scan::roots)? } else { roots });
    Ok(changed)
}

fn housekeeping(engine: &Engine) -> Result<()> {
    engine.read(|db| db::daily_backup(db, &engine.folder))?;
    // Books I took out of the list more than 90 days ago. Their files are not touched.
    engine.write(|db| {
        let old = db::now() - 90 * 86_400_000;
        db.execute("DELETE FROM search WHERE rowid IN (SELECT id FROM files WHERE removed < ?)", [old]).map_err(text)?;
        db.execute("DELETE FROM files WHERE removed < ? AND state = 'deleted'", [old]).map_err(text).map(|_| ())
    })
}
