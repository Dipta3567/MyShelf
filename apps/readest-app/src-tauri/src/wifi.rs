//! The four commands of the Wi-Fi sync screen. The connection itself is in
//! crates/myshelf-core/src/wifi.rs; what is sent is put together in src/myshelf/sync/exchange.ts.

use myshelf_core::wifi;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

type Answer = Result<Vec<u8>, String>;

#[derive(Default)]
pub struct Wifi {
    host: Mutex<Option<wifi::Host>>,
    /// The message of the other device, until the screen fetches it.
    request: Mutex<Option<String>>,
    answer: Mutex<Option<Sender<Answer>>>,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(serde::Serialize)]
pub struct Link {
    addresses: Vec<String>,
    code: String,
}

/// Starts to wait for the other device. Nothing listens before this, or after `wifi_close`.
#[tauri::command]
pub async fn wifi_open<R: Runtime>(app: AppHandle<R>) -> Result<Link, String> {
    let handle = app.clone();
    let answer = move |message| {
        let message = String::from_utf8(message).map_err(|_| "The data is damaged")?;
        let state = handle.state::<Wifi>();
        let (send, wait) = channel();
        *lock(&state.request) = Some(message);
        *lock(&state.answer) = Some(send);
        handle.emit("wifi-request", ()).map_err(|e| e.to_string())?;
        // The screen merges both libraries and calls `wifi_answer`.
        wait.recv_timeout(Duration::from_secs(170))
            .map_err(|_| "The other device closed its sync screen")?
    };
    // Tests of the real program stay inside this computer. It can only make the reach smaller.
    let host = if std::env::var_os("MYSHELF_SYNC_ONLY_HERE").is_some() {
        wifi::Host::open_on("127.0.0.1", answer)?
    } else {
        wifi::Host::open(answer)?
    };
    let link = Link {
        addresses: host.addresses.clone(),
        code: host.code.clone(),
    };
    *lock(&app.state::<Wifi>().host) = Some(host);
    Ok(link)
}

#[tauri::command]
pub fn wifi_request(state: State<'_, Wifi>) -> Result<String, String> {
    lock(&state.request)
        .take()
        .ok_or_else(|| "There is no request".into())
}

#[tauri::command]
pub fn wifi_answer(state: State<'_, Wifi>, good: bool, data: String) -> Result<(), String> {
    let waiting = lock(&state.answer).take().ok_or("Nobody waits")?;
    let answer = if good {
        Ok(data.into_bytes())
    } else {
        Err(data)
    };
    waiting
        .send(answer)
        .map_err(|_| "The other device is gone".into())
}

#[tauri::command]
pub fn wifi_close(state: State<'_, Wifi>) {
    *lock(&state.host) = None;
    *lock(&state.request) = None;
    // Without its sender, the waiting connection ends at once.
    *lock(&state.answer) = None;
}

/// Connects to the device that shows the code, and returns what it knows.
#[tauri::command]
pub async fn wifi_call(
    addresses: Vec<String>,
    code: String,
    data: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let answer = wifi::call(&addresses, &code, data.as_bytes())?;
        String::from_utf8(answer).map_err(|_| "The data is damaged".into())
    })
    .await
    .map_err(|e| e.to_string())?
}
