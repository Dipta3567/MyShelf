//! The only place that touches book files. Every function here is called after I pressed a button
//! for exactly this action and confirmed it. Nothing is ever overwritten.

use crate::db::{now, text, Result};
use crate::disk;
use crate::scan::{self, Root};
use rusqlite::{params, Connection};
use std::path::{Component, Path, PathBuf};

/// The file as it is on the disk now, if it may be changed at all.
fn editable(db: &Connection, file: i64) -> Result<(PathBuf, Root)> {
    let (path, root) = scan::locate(db, file)?.ok_or("This file is not in the library")?;
    if root.state != "connected" { return Err("The drive of this file is not connected".into()) }
    if root.read_only { return Err(format!("The folder {} is read-only in MyShelf. Turn that off in the folder settings first.", root.path.display())) }
    let known: (i64, String) = db.query_row("SELECT size, state FROM files WHERE id = ?", [file], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?;
    let meta = std::fs::symlink_metadata(disk::long(&path)).map_err(|e| format!("The file cannot be found: {e}"))?;
    if !meta.is_file() || known.1 != "present" { return Err("The file is not at its place any more".into()) }
    // Another program may have put a different book under the same name.
    if meta.len() as i64 != known.0 { return Err("The file has changed since it was read. Refresh the library first.".into()) }
    inside(&root.path, &path)?;
    Ok((path, root))
}

/// Links and ".." are resolved first, so nothing outside the chosen folder can be reached.
fn inside(root: &Path, path: &Path) -> Result<()> {
    let real = |p: &Path| std::fs::canonicalize(disk::long(p)).map_err(|e| format!("{} cannot be checked: {e}", p.display()));
    let (root, parent) = (real(root)?, real(path.parent().ok_or("This is not a file")?)?);
    if parent.starts_with(&root) { Ok(()) } else { Err("This place is outside of the chosen folder".into()) }
}

pub fn valid_name(name: &str) -> Result<()> {
    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if name.trim().is_empty() || name.starts_with('.') || name.len() > 240 || reserved || name.ends_with(['.', ' ']) || name.chars().any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c)) { return Err(format!("\"{name}\" cannot be used as a file name")) }
    Ok(())
}

/// Rust's own `rename` replaces a file that has the new name already. Another program could create
/// one just after I looked, so Windows itself is told to refuse that.
#[cfg(windows)]
fn move_without_replacing(from: &Path, to: &Path) -> std::io::Result<()> {
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let (from, to) = (windows_core::HSTRING::from(from), windows_core::HSTRING::from(to));
    // SAFETY: both names live until the call returns.
    unsafe { MoveFileExW(&from, &to, MOVEFILE_WRITE_THROUGH) }.map_err(std::io::Error::from)
}
/// Android's shared storage has no such order. There the look a moment before has to be enough.
#[cfg(not(windows))]
fn move_without_replacing(from: &Path, to: &Path) -> std::io::Result<()> { std::fs::rename(from, to) }

fn move_to(db: &mut Connection, file: i64, from: &Path, to: &Path, root: &Root) -> Result<()> {
    let target = disk::long(to);
    // Only a different spelling of the same file ("a.epub", "A.epub") may exist already.
    let same = to.to_string_lossy().to_lowercase() == from.to_string_lossy().to_lowercase();
    if target.exists() && !same { return Err(format!("There is already a file with this name: {}", to.display())) }
    let path = to.strip_prefix(&root.path).map_err(text)?.to_string_lossy().replace('\\', "/");
    let name = to.file_name().ok_or("no name")?.to_string_lossy().into_owned();
    let folder = path.strip_suffix(&name).unwrap_or("").trim_end_matches('/').to_string();
    let old: String = db.query_row("SELECT path FROM files WHERE id = ?", [file], |r| r.get(0)).map_err(text)?;
    let step = db.transaction().map_err(text)?;
    step.execute("DELETE FROM files WHERE root = ? AND path = ? AND id <> ? AND state = 'deleted'", params![root.id, path, file]).map_err(text)?;
    step.execute("UPDATE files SET path = ?, folder = ?, name = ? WHERE id = ?", params![path, folder, name, file]).map_err(text)?;
    scan::log(&step, now(), "moved", Some(file), Some(root.id), &path, &old, &serde_json::json!({ "by_me": true }))?;
    let content: Option<i64> = step.query_row("SELECT content FROM files WHERE id = ?", [file], |r| r.get(0)).map_err(text)?;
    if let Some(c) = content { crate::store::index(&step, c)? }
    // The file is moved last. If that fails, the database stays as it was.
    move_without_replacing(&disk::long(from), &target).map_err(|e| format!("The file could not be moved: {e}"))?;
    step.commit().map_err(text)
}

pub fn rename(db: &mut Connection, file: i64, new_name: &str) -> Result<()> {
    let (path, root) = editable(db, file)?;
    let old_end = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    let name = if new_name.to_lowercase().ends_with(&format!(".{}", old_end.to_lowercase())) { new_name.trim().to_string() } else { format!("{}.{old_end}", new_name.trim()) };
    valid_name(&name)?;
    let target = path.with_file_name(&name);
    move_to(db, file, &path, &target, &root)
}

/// Moves the file into another folder of the same chosen folder. `folder` is relative, "" is the top.
pub fn move_into(db: &mut Connection, file: i64, folder: &str) -> Result<()> {
    let (path, root) = editable(db, file)?;
    let relative = Path::new(folder);
    if relative.components().any(|c| !matches!(c, Component::Normal(_))) { return Err("This folder cannot be used".into()) }
    for part in relative.components() { valid_name(&part.as_os_str().to_string_lossy())? }
    let target_folder = root.path.join(relative);
    std::fs::create_dir_all(disk::long(&target_folder)).map_err(|e| format!("The folder cannot be created: {e}"))?;
    let target = target_folder.join(path.file_name().ok_or("no name")?);
    inside(&root.path, &target)?;
    move_to(db, file, &path, &target, &root)
}

/// Copies a book to any folder. The original is only read.
pub fn copy_to(db: &Connection, file: i64, folder: &Path) -> Result<PathBuf> {
    let (path, _) = scan::locate(db, file)?.ok_or("This file is not in the library")?;
    let target = folder.join(path.file_name().ok_or("no name")?);
    let mut from = std::fs::File::open(disk::long(&path)).map_err(|e| format!("The file cannot be opened: {e}"))?;
    let mut to = std::fs::File::create_new(disk::long(&target)).map_err(|e| format!("{} cannot be created: {e}", target.display()))?;
    if let Err(e) = std::io::copy(&mut from, &mut to).and_then(|_| to.sync_all()) {
        drop(to);
        // Only the unfinished copy that was created two lines above.
        let _ = std::fs::remove_file(disk::long(&target));
        return Err(format!("The copy could not be finished: {e}"));
    }
    Ok(target)
}

/// Moves a book to the Recycle Bin. `trash` is the app's own bin, used on Android.
pub fn recycle(db: &mut Connection, file: i64, trash: &Path) -> Result<()> {
    let (path, root) = editable(db, file)?;
    let place = send_away(&path, trash)?;
    if disk::long(&path).exists() { return Err("The file could not be moved to the Recycle Bin. It is still at its place.".into()) }
    let relative: String = db.query_row("SELECT path FROM files WHERE id = ?", [file], |r| r.get(0)).map_err(text)?;
    db.execute("UPDATE files SET state = 'deleted', deleted = ? WHERE id = ?", params![now(), file]).map_err(text)?;
    scan::log(db, now(), "recycled", Some(file), Some(root.id), &relative, "", &serde_json::json!({ "by_me": true, "trash": place }))
}

#[cfg(not(windows))]
fn send_away(path: &Path, trash: &Path) -> Result<Option<String>> {
    std::fs::create_dir_all(trash).map_err(text)?;
    let target = trash.join(format!("{}-{}", now(), path.file_name().ok_or("no name")?.to_string_lossy()));
    if std::fs::rename(path, &target).is_err() {
        // Another storage: copy completely, compare, and only then remove the original.
        std::fs::copy(path, &target).map_err(|e| format!("The file could not be moved to the trash: {e}"))?;
        if disk::full_hash(path).map_err(text)? != disk::full_hash(&target).map_err(text)? { return Err("The copy in the trash is not correct. The file was not deleted.".into()) }
        std::fs::remove_file(path).map_err(|e| format!("The file could not be removed: {e}"))?;
    }
    Ok(Some(target.to_string_lossy().into_owned()))
}

#[cfg(windows)]
fn send_away(path: &Path, _trash: &Path) -> Result<Option<String>> {
    let path = disk::plain(&std::path::absolute(path).map_err(text)?);
    // Windows' file operations need their own thread type (STA).
    std::thread::spawn(move || shell::recycle(&path)).join().map_err(|_| "Windows stopped the operation".to_string())??;
    Ok(None)
}

#[cfg(windows)]
#[allow(non_snake_case)]
mod shell {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Arc;
    use windows::Win32::Foundation::E_ABORT;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::*;
    use windows_core::{implement, Ref, Result, HRESULT, HSTRING, PCWSTR};

    /// Windows deletes for good when a drive has no Recycle Bin or a file is too large for it.
    /// This object is asked before the deletion and stops it in that case.
    #[implement(IFileOperationProgressSink)]
    struct OnlyBin { refused: Arc<AtomicBool> }

    impl IFileOperationProgressSink_Impl for OnlyBin_Impl {
        fn StartOperations(&self) -> Result<()> { Ok(()) }
        fn FinishOperations(&self, _: HRESULT) -> Result<()> { Ok(()) }
        fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
        fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
        fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
        fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
        fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
        fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
        fn PreDeleteItem(&self, flags: u32, _: Ref<IShellItem>) -> Result<()> {
            if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 != 0 { return Ok(()) }
            self.refused.store(true, Relaxed);
            Err(E_ABORT.into())
        }
        fn PostDeleteItem(&self, _: u32, _: Ref<IShellItem>, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
        fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
        fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
        fn UpdateProgress(&self, _: u32, _: u32) -> Result<()> { Ok(()) }
        fn ResetTimer(&self) -> Result<()> { Ok(()) }
        fn PauseTimer(&self) -> Result<()> { Ok(()) }
        fn ResumeTimer(&self) -> Result<()> { Ok(()) }
    }

    pub fn recycle(path: &str) -> std::result::Result<(), String> {
        let refused = Arc::new(AtomicBool::new(false));
        let flags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_RECYCLEONDELETE | FOFX_EARLYFAILURE;
        // SAFETY: COM is started for this new thread and closed after all objects are gone.
        let result = unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().map_err(|e| e.message())?;
            let run = || -> Result<bool> {
                let operation: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
                operation.SetOperationFlags(flags)?;
                let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
                let sink: IFileOperationProgressSink = OnlyBin { refused: refused.clone() }.into();
                operation.DeleteItem(&item, &sink)?;
                operation.PerformOperations()?;
                Ok(operation.GetAnyOperationsAborted()?.as_bool())
            };
            let result = run();
            CoUninitialize();
            result
        };
        if refused.load(Relaxed) { return Err("This drive has no Recycle Bin, or the file is too large for it. The file was not deleted.".into()) }
        match result { Ok(false) => Ok(()), Ok(true) => Err("The file was not deleted".into()), Err(e) => Err(format!("The file was not deleted: {}", e.message())) }
    }
}

/// Takes a book out of the list. The file itself is not touched. Notes and progress are kept for 90 days.
pub fn remove_from_library(db: &Connection, file: i64) -> Result<()> { db.execute("UPDATE files SET removed = ? WHERE id = ?", params![now(), file]).map_err(text).map(|_| ()) }
pub fn put_back(db: &Connection, file: i64) -> Result<()> { db.execute("UPDATE files SET removed = NULL WHERE id = ?", [file]).map_err(text).map(|_| ()) }

/// "Locate file": I show where a missing book is now. It has to be the same book.
pub fn relocate(db: &mut Connection, file: i64, new_path: &Path) -> Result<()> {
    let print = disk::fingerprint(&disk::long(new_path)).map_err(|e| format!("The file cannot be opened: {e}"))?;
    let old: Option<String> = db.query_row("SELECT fingerprint FROM files WHERE id = ?", [file], |r| r.get(0)).map_err(text)?;
    if old.is_some_and(|o| o != print) { return Err("This is a different file. Add its folder to the library instead.".into()) }
    let full = disk::plain(&std::fs::canonicalize(new_path).map_err(text)?).replace('\\', "/");
    let root = scan::roots(db)?.into_iter().find(|r| full.to_lowercase().starts_with(&format!("{}/", r.path.to_string_lossy().replace('\\', "/").to_lowercase()))).ok_or("This file is outside of your chosen folders. Add its folder first.")?;
    let path = full[root.path.to_string_lossy().len() + 1..].to_string();
    let name = path.rsplit('/').next().unwrap_or(&path).to_string();
    let folder = path.strip_suffix(&name).unwrap_or("").trim_end_matches('/').to_string();
    let step = db.transaction().map_err(text)?;
    // If a scan has already found it as a new file, both rows become one.
    step.execute("DELETE FROM files WHERE root = ? AND path = ? AND id <> ?", params![root.id, path, file]).map_err(text)?;
    step.execute("UPDATE files SET root = ?, path = ?, folder = ?, name = ?, state = 'present', deleted = NULL, removed = NULL WHERE id = ?", params![root.id, path, folder, name, file]).map_err(text)?;
    scan::log(&step, now(), "returned", Some(file), Some(root.id), &path, "", &serde_json::json!({ "by_me": true }))?;
    step.commit().map_err(text)
}

/// Stops watching a folder. Its books leave the list; the files stay where they are.
pub fn remove_root(db: &mut Connection, root: i64) -> Result<()> {
    let step = db.transaction().map_err(text)?;
    step.execute("DELETE FROM search WHERE rowid IN (SELECT id FROM files WHERE root = ?)", [root]).map_err(text)?;
    step.execute("UPDATE changes SET file = NULL WHERE root = ?", [root]).map_err(text)?;
    step.execute("DELETE FROM files WHERE root = ?", [root]).map_err(text)?;
    step.execute("DELETE FROM roots WHERE id = ?", [root]).map_err(text)?;
    step.commit().map_err(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_never_replaces_a_file() {
        let folder = crate::testing::folder("no-replace");
        let (a, b) = (folder.join("a.epub"), folder.join("b.epub"));
        std::fs::write(&a, "mine").unwrap();
        std::fs::write(&b, "another book").unwrap();
        assert!(move_without_replacing(&disk::long(&a), &disk::long(&b)).is_err());
        assert_eq!((std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap()), (b"mine".to_vec(), b"another book".to_vec()));
        // Only capital letters change: that is the same file.
        move_without_replacing(&disk::long(&a), &disk::long(&folder.join("A.EPUB"))).unwrap();
        move_without_replacing(&disk::long(&folder.join("A.EPUB")), &disk::long(&folder.join("c.epub"))).unwrap();
        assert_eq!(std::fs::read(folder.join("c.epub")).unwrap(), b"mine");
    }

    #[test]
    fn file_names() {
        for good in ["Novel 1.epub", "ঝড়ের রাতে.pdf", "a.b.c.epub"] { assert!(valid_name(good).is_ok(), "{good}") }
        for bad in ["", " ", "..", "a/b.epub", r"..\x.epub", "con.epub", "LPT1.pdf", "a:b.epub", "a?.pdf", "x.", "a\n.pdf"] { assert!(valid_name(bad).is_err(), "{bad}") }
    }
}
