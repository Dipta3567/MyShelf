//! Everything that asks the system about drives and files. Reading only, except `recycle`.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Volume {
    /// Stays the same when Windows gives the drive another letter.
    pub id: String,
    pub name: String,
    pub removable: bool,
    /// "E:\" on Windows.
    pub mount: PathBuf,
}

/// Where drives come from. Tests use pretend drives inside the test folder.
pub trait Drives: Send + Sync {
    fn volume_of(&self, path: &Path) -> Option<Volume>;
    fn connected(&self) -> Vec<Volume>;
}

pub struct RealDrives;

#[cfg(windows)]
impl Drives for RealDrives {
    fn volume_of(&self, path: &Path) -> Option<Volume> {
        use windows::core::HSTRING;
        use windows::Win32::Storage::FileSystem::GetVolumePathNameW;
        let mut buffer = [0u16; 512];
        // SAFETY: the buffer belongs to this function and its length is passed along.
        unsafe { GetVolumePathNameW(&HSTRING::from(plain(path).as_str()), &mut buffer) }.ok()?;
        volume_at(&until_zero(&buffer))
    }

    fn connected(&self) -> Vec<Volume> {
        // SAFETY: plain system calls without pointers.
        let letters = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
        (0..26).filter(|i| letters >> i & 1 == 1).filter_map(|i| volume_at(&format!("{}:\\", (b'A' + i as u8) as char))).collect()
    }
}

#[cfg(windows)]
fn until_zero(buffer: &[u16]) -> String { String::from_utf16_lossy(&buffer[..buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len())]) }

/// Reads only the drive's name and serial number, never its files.
#[cfg(windows)]
fn volume_at(mount: &str) -> Option<Volume> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeInformationW};
    let (mut name, mut serial) = ([0u16; 261], 0u32);
    // SAFETY: all buffers live until the call returns.
    unsafe { GetVolumeInformationW(&HSTRING::from(mount), Some(&mut name), Some(&mut serial), None, None, None) }.ok()?;
    // SAFETY: a plain system call with a text argument. 2 = removable.
    let removable = unsafe { GetDriveTypeW(&HSTRING::from(mount)) } == 2 || is_usb(mount);
    Some(Volume { id: format!("{serial:08x}"), name: until_zero(&name), removable, mount: mount.into() })
}

/// A portable SSD calls itself a fixed disk, but it is connected by USB.
#[cfg(windows)]
fn is_usb(mount: &str) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{CreateFileW, BusTypeUsb, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::Ioctl::{PropertyStandardQuery, StorageDeviceProperty, IOCTL_STORAGE_QUERY_PROPERTY, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY};
    use windows::Win32::System::IO::DeviceIoControl;
    let device = format!(r"\\.\{}", mount.trim_end_matches('\\'));
    // SAFETY: opened without read or write rights (0), only to ask how the drive is connected; the handle is closed below.
    unsafe {
        let Ok(handle) = CreateFileW(&HSTRING::from(device), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) else { return false };
        let query = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceProperty, QueryType: PropertyStandardQuery, ..Default::default() };
        let mut answer = [0u64; 128];
        let asked = DeviceIoControl(handle, IOCTL_STORAGE_QUERY_PROPERTY, Some(&query as *const _ as _), size_of_val(&query) as u32, Some(answer.as_mut_ptr() as _), size_of_val(&answer) as u32, None, None);
        let _ = CloseHandle(handle);
        asked.is_ok() && (*(answer.as_ptr() as *const STORAGE_DEVICE_DESCRIPTOR)).BusType == BusTypeUsb
    }
}

#[cfg(not(windows))]
impl Drives for RealDrives {
    fn volume_of(&self, path: &Path) -> Option<Volume> {
        // Android: /storage/emulated/0 is the phone, /storage/1234-ABCD a card or USB drive.
        let parts: Vec<String> = path.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        Some(match parts.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            ["/", "storage", id, ..] if id != "emulated" && id != "self" => Volume { id: id.into(), name: id.into(), removable: true, mount: Path::new("/storage").join(id) },
            _ => Volume { id: "internal".into(), name: String::new(), removable: false, mount: "/".into() },
        })
    }
    fn connected(&self) -> Vec<Volume> {
        let mut all = vec![Volume { id: "internal".into(), mount: "/".into(), ..Default::default() }];
        all.extend(std::fs::read_dir("/storage").into_iter().flatten().flatten().filter_map(|e| self.volume_of(&e.path())).filter(|v| v.removable));
        all
    }
}

/// Without the "\\?\" that Windows adds to long paths.
pub fn plain(path: &Path) -> String {
    let p = path.to_string_lossy();
    match p.strip_prefix(r"\\?\UNC\") { Some(rest) => format!(r"\\{rest}"), None => p.strip_prefix(r"\\?\").unwrap_or(&p).to_string() }
}

/// A path from the screen has to be complete and without "..". Otherwise it could look as if it
/// were in a chosen folder and lead to another one.
pub fn is_direct(path: &Path) -> bool {
    use std::path::Component::*;
    path.is_absolute() && path.components().all(|c| matches!(c, Prefix(_) | RootDir | Normal(_)))
        // Rust drops "." silently, so the text is looked at too.
        && !path.to_string_lossy().split(['/', '\\']).any(|part| part == "." || part == "..")
}

/// With the prefix `\\?\`, so that paths over 260 letters work everywhere.
pub fn long(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let full = std::path::absolute(path).unwrap_or_else(|_| path.into());
        let p = full.to_string_lossy();
        if p.starts_with(r"\\?\") { full } else if let Some(share) = p.strip_prefix(r"\\") { format!(r"\\?\UNC\{share}").into() } else { format!(r"\\?\{p}").into() }
    }
    #[cfg(not(windows))]
    path.into()
}

/// OneDrive and similar: the file is listed here, but its content is only on the internet.
pub fn online_only(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    { use std::os::windows::fs::MetadataExt; meta.file_attributes() & (0x1000 | 0x0004_0000 | 0x0040_0000) != 0 }
    #[cfg(not(windows))]
    { let _ = meta; false }
}

const BLOCK: u64 = 64 * 1024;

/// Size plus three blocks. Fast even for a 500 MB file on a slow drive.
pub fn fingerprint(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let mut hash = Sha256::new();
    hash.update(size.to_le_bytes());
    let starts = if size <= 3 * BLOCK { vec![(0, size)] } else { vec![(0, BLOCK), (size / 2 - BLOCK / 2, BLOCK), (size - BLOCK, BLOCK)] };
    let mut buffer = Vec::new();
    for (start, length) in starts {
        file.seek(SeekFrom::Start(start))?;
        buffer.clear();
        (&mut file).take(length).read_to_end(&mut buffer)?;
        hash.update(&buffer);
    }
    Ok(hex(&hash.finalize()[..16]))
}

/// The hash of every byte. Only this proves that two files are identical.
pub fn full_hash(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let (mut hash, mut buffer) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop { match file.read(&mut buffer)? { 0 => break, n => hash.update(&buffer[..n]) } }
    Ok(hex(&hash.finalize()))
}

/// The value by which Readest's reader knows a book (`partialMD5` in its code).
pub fn reader_key(path: &Path) -> std::io::Result<String> {
    use md5::Md5;
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let mut hash = Md5::new();
    let mut buffer = Vec::new();
    for start in [0u64, 1 << 10, 1 << 12, 1 << 14, 1 << 16, 1 << 18, 1 << 20, 1 << 22, 1 << 24, 1 << 26, 1 << 28, 1 << 30] {
        if start >= size { break }
        file.seek(SeekFrom::Start(start))?;
        buffer.clear();
        (&mut file).take(1024).read_to_end(&mut buffer)?;
        hash.update(&buffer);
    }
    Ok(hex(&hash.finalize()))
}

pub fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn only_direct_paths_are_taken_from_the_screen() {
        for good in [r"E:\Books", r"E:\Books\My..novel.epub", r"\\server\share\x.epub", "E:/Books/ঝড়ের রাতে.pdf"] { assert!(is_direct(Path::new(good)), "{good}") }
        for bad in [r"E:\Books\..\Windows\x.epub", "E:/Books/../x", r"E:\Books\.\x", r"Books\x.epub", r"\Books\x.epub", "E:x.epub", ""] { assert!(!is_direct(Path::new(bad)), "{bad}") }
    }

    #[test]
    fn fingerprints_see_every_block() {
        let folder = crate::testing::folder("fingerprints");
        let (a, b) = (folder.join("a.bin"), folder.join("b.bin"));
        let mut bytes = vec![7u8; 500_000];
        std::fs::write(&a, &bytes).unwrap();
        for place in [0, 250_000, 499_999] {
            bytes[place] = 8;
            std::fs::write(&b, &bytes).unwrap();
            assert_ne!(fingerprint(&a).unwrap(), fingerprint(&b).unwrap());
            bytes[place] = 7;
        }
        // Between the blocks only the full hash can tell.
        bytes[100_000] = 8;
        std::fs::write(&b, &bytes).unwrap();
        assert_eq!(fingerprint(&a).unwrap(), fingerprint(&b).unwrap());
        assert_ne!(full_hash(&a).unwrap(), full_hash(&b).unwrap());
    }
}
