//! Light mode: for a device with little memory or few processor cores. One reader for new books
//! and small caches here; the screen (src/myshelf/light.ts) leaves out movements.

use crate::{db::{self, text, Result}, engine::Engine};
use serde::Serialize;
use std::sync::atomic::Ordering::Relaxed;

#[derive(Serialize, Debug, PartialEq)]
pub struct Light {
    /// What I chose: "auto", "on" or "off".
    pub mode: String,
    pub on: bool,
    /// What "auto" means on this device.
    pub weak: bool,
}

/// A device that is sold with 4 GB reports a little less, one with 6 GB clearly more than 4.6.
fn is_weak(memory_mb: Option<u64>, cores: usize) -> bool { cores <= 2 || memory_mb.is_some_and(|m| m <= 4600) }

#[cfg(windows)]
fn memory_mb() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the structure is ours and says its own size, as the function demands.
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    Some(m.ullTotalPhys >> 20)
}
#[cfg(not(windows))]
fn memory_mb() -> Option<u64> { total_of(&std::fs::read_to_string("/proc/meminfo").ok()?) }

#[cfg(any(not(windows), test))]
fn total_of(meminfo: &str) -> Option<u64> { meminfo.lines().find_map(|l| l.strip_prefix("MemTotal:"))?.split_whitespace().next()?.parse::<u64>().ok().map(|kb| kb >> 10) }

fn cores() -> usize { std::thread::available_parallelism().map_or(2, |n| n.get()) }

pub fn state(engine: &Engine) -> Result<Light> {
    let mode = engine.read(|db| Ok(db::setting(db, "light")))?.filter(|m| m == "on" || m == "off").unwrap_or_else(|| "auto".into());
    let weak = is_weak(memory_mb(), cores());
    Ok(Light { on: mode == "on" || mode == "auto" && weak, mode, weak })
}

/// Sets how many books are read at the same time, and how much of the library stays in memory.
pub fn apply(engine: &Engine) -> Result<Light> {
    let light = state(engine)?;
    let wanted = engine.read(|db| Ok(db::setting(db, "readers")))?.and_then(|r| r.parse::<usize>().ok());
    let usual = if cfg!(target_os = "android") { 2 } else { (cores() / 2).clamp(1, 6) };
    engine.readers.store(if light.on { 1 } else { wanted.unwrap_or(usual).clamp(1, 16) }, Relaxed);
    let size = if light.on { -8_000 } else { db::CACHE };
    engine.read(|db| db.pragma_update(None, "cache_size", size).map_err(text))?;
    engine.write(|db| db.pragma_update(None, "cache_size", size).map_err(text))?;
    Ok(light)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weak_device_is_recognised() {
        assert!(is_weak(Some(3_950), 8), "4 GB, as Windows reports it");
        assert!(is_weak(Some(16_000), 2), "two cores");
        assert!(!is_weak(Some(5_600), 8), "a phone with 6 GB");
        assert!(!is_weak(None, 4), "nothing is known about the memory");
        assert_eq!(total_of("MemTotal:        3915776 kB\nMemFree: 1 kB\n"), Some(3824));
        assert!(memory_mb().is_some_and(|m| m > 500));
    }
}
