//! Connects MyShelf's library engine (crates/myshelf-core) with the app: starts it, passes the
//! screen's questions on, and makes sure that only folders and files I chose are used.

use myshelf_core::{
    api,
    disk::{self, RealDrives},
    engine::Engine,
    pdf_media, pdf_pictures, voices, watch, worker,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, OnceLock};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_fs::FsExt;

#[derive(Default)]
pub struct Library {
    engine: OnceLock<Result<Arc<Engine>, String>>,
}

/// Opens the library and starts the background work. The window does not wait for it.
pub fn start<R: Runtime>(app: &AppHandle<R>) {
    app.manage(Library::default());
    let app = app.clone();
    std::thread::spawn(move || {
        let opened = open(&app);
        if let Err(e) = &opened {
            log::error!("The library cannot be opened: {e}");
        }
        let engine = opened.as_ref().ok().cloned();
        let _ = app.state::<Library>().engine.set(opened);
        let tell = |_: &Engine| {
            let _ = app.emit("library-changed", ());
        };
        if let Some(engine) = engine {
            tell(&engine);
            watch::run(&engine, tell);
        } else {
            let _ = app.emit("library-changed", ());
        }
    });
}

/// The portable version keeps everything beside its program. The mark is the same as for the
/// screen (`nativeAppService.ts`): a settings.json in the program's folder.
fn data_folder<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    if cfg!(desktop) {
        let program = std::env::current_exe().map_err(|e| e.to_string())?;
        if let Some(folder) = program
            .parent()
            .filter(|f| f.join("settings.json").is_file())
        {
            return Ok(folder.to_path_buf());
        }
    }
    app.path().app_data_dir().map_err(|e| e.to_string())
}

/// Lends the library the PDF component of Android, for the covers of PDF files.
#[cfg(target_os = "android")]
fn lend_painter<R: Runtime>(app: &AppHandle<R>) {
    use base64::Engine as _;
    use tauri_plugin_native_bridge::{NativeBridgeExt, RenderPdfCoverRequest};
    let app = app.clone();
    myshelf_core::pdf_cover::paint_with(move |path| {
        let order = RenderPdfCoverRequest {
            file_path: path.to_str()?.into(),
            max_long_edge: 480,
        };
        match app.native_bridge().render_pdf_cover(order) {
            Ok(picture) => base64::engine::general_purpose::STANDARD
                .decode(picture.cover_base64)
                .ok(),
            Err(e) => {
                // A PDF with a password or a damaged one. The book is listed without a cover.
                log::info!("A PDF has no cover: {e}");
                None
            }
        }
    });
}

fn open<R: Runtime>(app: &AppHandle<R>) -> Result<Arc<Engine>, String> {
    #[cfg(target_os = "android")]
    lend_painter(app);
    let folder = data_folder(app)?.join("Library");
    // Copies of videos from the last time. Only this app writes here.
    let media = media_folder(app)?;
    if media.is_dir() {
        if let Err(e) = std::fs::remove_dir_all(&media) {
            log::warn!("Old copies of videos could not be removed: {e}");
        }
    }
    // On Windows every book is read in a separate process with limits, so that a broken file can
    // never take the app down. Android does not allow that; there the limits are inside.
    let program = if cfg!(desktop) {
        Some(std::env::current_exe().map_err(|e| e.to_string())?)
    } else {
        None
    };
    let (engine, message) = Engine::open(&folder, Box::new(RealDrives), program)?;
    // The screen shows the cover pictures. The database itself stays closed to it.
    app.asset_protocol_scope()
        .allow_directory(folder.join("covers"), true)
        .map_err(|e| e.to_string())?;
    if let Some(m) = message {
        log::warn!("{m}");
    }
    Ok(engine)
}

/// Ends the background work before the app closes.
pub fn stop<R: Runtime>(app: &AppHandle<R>) {
    if let Some(Ok(engine)) = app
        .try_state::<Library>()
        .and_then(|l| l.engine.get().cloned())
    {
        engine.stopping.store(true, Relaxed);
    }
}

fn allow_file<R: Runtime>(app: &AppHandle<R>, path: &Path) -> Result<(), String> {
    app.fs_scope().allow_file(path).map_err(|e| e.to_string())?;
    app.asset_protocol_scope()
        .allow_file(path)
        .map_err(|e| e.to_string())
}

/// True for what I chose in a dialog, or what the library opened. A path with ".." is refused: it
/// could look as if it were in a chosen folder and lead to another one.
fn was_chosen<R: Runtime>(app: &AppHandle<R>, path: &Path) -> bool {
    disk::is_direct(path) && app.fs_scope().is_allowed(path)
}

/// The one command for the library screen. See `Ask` in crates/myshelf-core/src/api.rs.
#[tauri::command]
pub async fn library<R: Runtime>(
    app: AppHandle<R>,
    ask: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let ask: api::Ask = serde_json::from_value(ask).map_err(|e| e.to_string())?;
    if let Some(path) = ask.chosen_path() {
        // The dialog adds what I choose to the allowed files. Anything else is refused.
        if !was_chosen(&app, Path::new(path)) {
            return Err(format!("{path} was not chosen in a dialog"));
        }
    }
    let opening = matches!(ask, api::Ask::Open { .. } | api::Ask::OpenKey { .. });
    let handle = app.clone();
    let answer = tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<Library>();
        // The first question may come before the library is open.
        for _ in 0..600 {
            if let Some(engine) = state.engine.get() {
                return api::answer(engine.as_ref().map_err(Clone::clone)?, ask);
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Err("The library is still being opened. Try again in a moment.".into())
    })
    .await
    .map_err(|e| e.to_string())??;
    if opening {
        if let Some(path) = answer["path"].as_str() {
            allow_file(&app, Path::new(path))?;
        }
    }
    Ok(answer)
}

/// Lists the video and sound in a PDF (`number` is None), or copies one of them into the app's own
/// folder so that it can be played. The PDF is only read.
#[tauri::command]
pub async fn pdf_media<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    password: String,
    number: Option<usize>,
) -> Result<pdf_media::Answer, String> {
    let path = PathBuf::from(path);
    if !was_chosen(&app, &path) {
        return Err("This book was not opened from the library".into());
    }
    let folder = media_folder(&app)?;
    let handle = app.clone();
    let answer = tauri::async_runtime::spawn_blocking(move || {
        let copy = match number {
            Some(n) => {
                std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos());
                Some((n, folder.join(format!("{now}-{n}"))))
            }
            None => None,
        };
        let program = if cfg!(desktop) {
            Some(std::env::current_exe().map_err(|e| e.to_string())?)
        } else {
            None
        };
        let job = pdf_media::Job {
            path,
            password,
            copy,
            pictures: None,
        };
        Ok::<_, String>(worker::media(program.as_deref(), &job))
    })
    .await
    .map_err(|e| e.to_string())??;
    if let Some(file) = &answer.file {
        allow_file(&handle, file)?;
    }
    Ok(answer)
}

/// Saves the pictures of one page into a folder that was chosen in the system's own window.
#[tauri::command]
pub async fn pdf_pictures<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    password: String,
    page: usize,
    folder: String,
    name: String,
) -> Result<pdf_media::Answer, String> {
    let (path, folder) = (PathBuf::from(path), PathBuf::from(folder));
    if !was_chosen(&app, &path) {
        return Err("This book was not opened from the library".into());
    }
    if !folder.is_dir() || !was_chosen(&app, &folder.join("picture.png")) {
        return Err("This folder was not chosen".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let program = if cfg!(desktop) {
            Some(std::env::current_exe().map_err(|e| e.to_string())?)
        } else {
            None
        };
        let order = pdf_pictures::Order { page, folder, name };
        let job = pdf_media::Job {
            path,
            password,
            copy: None,
            pictures: Some(order),
        };
        Ok(worker::media(program.as_deref(), &job))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn media_folder<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    Ok(data_folder(app)?.join("Library").join("media"))
}

/// The voices installed in Windows. Empty on other systems.
#[tauri::command]
pub async fn windows_voices() -> Result<Vec<voices::Voice>, String> {
    tauri::async_runtime::spawn_blocking(voices::installed)
        .await
        .map_err(|e| e.to_string())?
}

/// One spoken sentence: the time of every word, then the sound.
#[tauri::command]
pub async fn windows_speak(
    voice: String,
    text: String,
    pitch: f64,
) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || voices::speak(&voice, &text, pitch)?.packed())
        .await
        .map_err(|e| e.to_string())?
        .map(tauri::ipc::Response::new)
}
