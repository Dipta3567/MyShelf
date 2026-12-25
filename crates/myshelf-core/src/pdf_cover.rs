//! The first page of a PDF as a picture, drawn by Windows itself.
//! On Android the app lends its painter (`paint_with`), which asks Android's own PDF component.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;

/// Covers that are taking too long and are still being drawn somewhere.
static STUCK: AtomicUsize = AtomicUsize::new(0);

/// None: no cover. The PDF components of Windows and Android never return from some damaged PDFs, so
/// they get a thread of their own and 8 seconds. After three such files nobody asks them any more,
/// until one of them comes back or the program starts again.
pub fn first_page(path: &Path) -> Option<Vec<u8>> {
    if STUCK.load(SeqCst) >= 3 { return None }
    let (send, answer) = std::sync::mpsc::channel();
    let path = path.to_path_buf();
    STUCK.fetch_add(1, SeqCst);
    std::thread::Builder::new().name("pdf cover".into()).spawn(move || {
        let picture = std::panic::catch_unwind(|| draw(&path)).unwrap_or(None);
        STUCK.fetch_sub(1, SeqCst);
        // Nobody waits any more if it took too long.
        let _ = send.send(picture);
    }).map_err(|_| STUCK.fetch_sub(1, SeqCst)).ok()?;
    answer.recv_timeout(Duration::from_secs(8)).ok().flatten()
}

#[cfg(windows)]
fn draw(path: &Path) -> Option<Vec<u8>> {
    use windows::core::HSTRING;
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Storage::FileAccessMode;
    use windows::Storage::Streams::{DataReader, FileRandomAccessStream, InMemoryRandomAccessStream};
    // Windows wants a full path with backslashes, and without the "\\\\?\\" prefix.
    let full = std::path::absolute(path).ok()?.to_string_lossy().replace('/', "\\");
    let full = full.strip_prefix(r"\\?\").unwrap_or(&full).to_string();
    let picture = || -> windows::core::Result<Vec<u8>> {
        let source = FileRandomAccessStream::OpenAsync(&HSTRING::from(full.as_str()), FileAccessMode::Read)?.get()?;
        let document = PdfDocument::LoadFromStreamAsync(&source)?.get()?;
        let page = document.GetPage(0)?;
        let size = page.Size()?;
        let options = PdfPageRenderOptions::new()?;
        let scale = 480.0 / size.Width.max(size.Height).max(1.0);
        options.SetDestinationWidth((size.Width * scale).max(16.0) as u32)?;
        let output = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&output, &options)?.get()?;
        let length = output.Size()? as u32;
        let reader = DataReader::CreateDataReader(&output.GetInputStreamAt(0)?)?;
        reader.LoadAsync(length)?.get()?;
        let mut bytes = vec![0; length as usize];
        reader.ReadBytes(&mut bytes)?;
        Ok(bytes)
    };
    picture().ok()
}

#[cfg(not(windows))]
type Painter = Box<dyn Fn(&Path) -> Option<Vec<u8>> + Send + Sync>;
#[cfg(not(windows))]
static PAINTER: std::sync::OnceLock<Painter> = std::sync::OnceLock::new();

/// Must be called before the library opens. A second painter is ignored.
#[cfg(not(windows))]
pub fn paint_with(painter: impl Fn(&Path) -> Option<Vec<u8>> + Send + Sync + 'static) { let _ = PAINTER.set(Box::new(painter)); }

#[cfg(not(windows))]
fn draw(path: &Path) -> Option<Vec<u8>> { PAINTER.get()?(path) }
