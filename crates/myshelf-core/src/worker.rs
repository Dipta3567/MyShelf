//! Reads books in separate processes. If a broken file makes one hang or crash, only that process ends.
//!
//! The app starts itself again with `--myshelf-reader`. That copy opens no window: it takes one
//! path per line and answers with one line of JSON. On Android the same code runs in a thread.

use crate::info::{BookInfo, Health};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::Duration;

pub const ARGUMENT: &str = "--myshelf-reader";
const MEDIA_ARGUMENT: &str = "--myshelf-media";
const CONVERT_ARGUMENT: &str = "--myshelf-convert";
#[cfg(windows)]
const MEMORY: usize = 1024 << 20;

#[derive(Serialize, Deserialize)]
struct Task { path: PathBuf, cover: PathBuf, seconds: u64, #[serde(default)] text: bool }

/// One line of JSON: the details of a book, or its text.
fn answer(task: &Task) -> String {
    if task.text { return serde_json::to_string(&crate::reader::read_text(&crate::disk::long(&task.path), Duration::from_secs(task.seconds))).unwrap_or_default() }
    serde_json::to_string(&read(task)).unwrap_or_default()
}

fn read(task: &Task) -> BookInfo {
    let mut info = crate::reader::read_book(&crate::disk::long(&task.path), Duration::from_secs(task.seconds));
    if let Some(jpeg) = info.cover.take() {
        info.has_cover = crate::marks::save_cover(&jpeg, &task.cover).is_ok();
    }
    info
}

/// Call this first in `main`. Returns true if this process was a reader and has finished.
pub fn run_if_asked() -> bool {
    let argument = std::env::args().nth(1);
    fn job<T: serde::de::DeserializeOwned>() -> Option<T> { let mut line = String::new(); std::io::stdin().read_line(&mut line).ok()?; serde_json::from_str(&line).ok() }
    if argument.as_deref() == Some(MEDIA_ARGUMENT) {
        if let Some(job) = job() { println!("{}", serde_json::to_string(&crate::pdf_media::run(&job)).unwrap_or_default()) }
        return true;
    }
    if argument.as_deref() == Some(CONVERT_ARGUMENT) {
        if let Some(job) = job() { println!("{}", serde_json::to_string(&copy_for_reader(&job)).unwrap_or_default()) }
        return true;
    }
    if argument.as_deref() != Some(ARGUMENT) { return false }
    let mut out = std::io::stdout();
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let Ok(task) = serde_json::from_str::<Task>(&line) else { break };
        let answer = answer(&task);
        if writeln!(out, "{answer}").and_then(|()| out.flush()).is_err() { break }
    }
    true
}

struct Running { child: Child, input: ChildStdin, answers: Receiver<String>, books: u32 }

/// One reader. Restarts its process when needed.
pub struct Reader { program: Option<PathBuf>, running: Option<Running>, limit: Duration }

impl Reader {
    /// `program`: the app or tool that understands `--myshelf-reader`. None reads in this process.
    pub fn new(program: Option<PathBuf>, limit: Duration) -> Self { Reader { program, running: None, limit } }

    fn start(program: &Path, argument: &str) -> std::io::Result<Running> {
        let mut command = Command::new(program);
        command.arg(argument).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window, and less important than the app itself.
            command.creation_flags(0x0800_0000 | 0x0000_4000);
        }
        let mut child = command.spawn()?;
        #[cfg(windows)]
        limit_memory(&child);
        let (input, output) = (child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
        let (send, answers) = channel();
        std::thread::spawn(move || for line in BufReader::new(output).lines().map_while(Result::ok) { if send.send(line).is_err() { break } });
        Ok(Running { child, input, answers, books: 0 })
    }

    /// Err means that the reader hung or crashed on this file.
    pub fn read(&mut self, path: &Path, cover: &Path) -> Result<BookInfo, String> {
        let task = Task { path: path.into(), cover: cover.into(), seconds: self.limit.as_secs() * 2 / 3, text: false };
        if self.program.is_none() { return std::panic::catch_unwind(|| read(&task)).map_err(|_| "The file stopped the reader".to_string()) }
        serde_json::from_str(&self.exchange(&task)?).map_err(|e| e.to_string())
    }

    /// The text of a book, for the search inside books.
    pub fn text(&mut self, path: &Path) -> Result<Vec<crate::info::TextPart>, String> {
        let task = Task { path: path.into(), cover: PathBuf::new(), seconds: self.limit.as_secs() * 2 / 3, text: true };
        serde_json::from_str(&self.exchange(&task)?).map_err(|e| e.to_string())
    }

    fn exchange(&mut self, task: &Task) -> Result<String, String> {
        let Some(program) = self.program.clone() else {
            return std::panic::catch_unwind(|| answer(task)).map_err(|_| "The file stopped the reader".to_string());
        };
        // A fresh process now and then, so that memory never grows for hours.
        if self.running.as_ref().is_some_and(|r| r.books >= 500) { self.stop() }
        if self.running.is_none() { self.running = Some(Self::start(&program, ARGUMENT).map_err(|e| format!("The reader cannot be started: {e}"))?) }
        let running = self.running.as_mut().expect("started above");
        running.books += 1;
        let line = serde_json::to_string(task).map_err(|e| e.to_string())?;
        let sent = writeln!(running.input, "{line}").and_then(|()| running.input.flush());
        let answer = if sent.is_ok() { running.answers.recv_timeout(self.limit) } else { Err(RecvTimeoutError::Disconnected) };
        match answer {
            Ok(json) => Ok(json),
            Err(RecvTimeoutError::Timeout) => { self.stop(); Err(format!("Reading took longer than {} seconds", self.limit.as_secs())) }
            Err(RecvTimeoutError::Disconnected) => { self.stop(); Err("The file stopped the reader".into()) }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut r) = self.running.take() { let _ = r.child.kill(); let _ = r.child.wait(); }
    }
}
/// Video and sound of a PDF, in a process of its own. The path and password go through the
/// input, because other programs can see a command line.
pub fn media(program: Option<&Path>, job: &crate::pdf_media::Job) -> crate::pdf_media::Answer {
    let Some(program) = program else { return crate::pdf_media::run(job) };
    once(program, MEDIA_ARGUMENT, job, 120, "This video or sound is damaged or too large").unwrap_or_else(|problem| crate::pdf_media::Answer { problem: Some(problem), ..Default::default() })
}

/// One job in a process of its own.
fn once<J: Serialize, A: serde::de::DeserializeOwned>(program: &Path, argument: &str, job: &J, seconds: u64, late: &str) -> Result<A, String> {
    let mut running = Reader::start(program, argument).map_err(|e| format!("The reader cannot be started: {e}"))?;
    let line = serde_json::to_string(job).map_err(|e| e.to_string())?;
    let answer = writeln!(running.input, "{line}").map_err(|e| e.to_string()).and_then(|()| running.answers.recv_timeout(Duration::from_secs(seconds)).map_err(|_| late.to_string()));
    let _ = running.child.kill();
    let _ = running.child.wait();
    serde_json::from_str(&answer?).map_err(|e| e.to_string())
}

#[derive(Serialize, Deserialize)]
struct Conversion { from: PathBuf, format: String, to: PathBuf }

fn copy_for_reader(job: &Conversion) -> Result<(), String> {
    let data = std::panic::catch_unwind(|| crate::convert::convert(&crate::disk::long(&job.from), &job.format)).map_err(|_| "The file is badly damaged".to_string())??;
    std::fs::write(crate::disk::long(&job.to), data).map_err(|e| format!("The copy for the reader could not be written: {e}"))
}

/// Makes the EPUB, PDF or CBZ that the reader shows instead of `from`.
pub fn convert(program: Option<&Path>, from: &Path, format: &str, to: &Path) -> Result<(), String> {
    let job = Conversion { from: from.into(), format: format.into(), to: to.into() };
    match program { Some(p) => once::<_, Result<(), String>>(p, CONVERT_ARGUMENT, &job, 300, "This book is damaged or too large")?, None => copy_for_reader(&job) }
}

impl Drop for Reader { fn drop(&mut self) { self.stop() } }

pub fn unreadable(path: &Path, reason: &str) -> BookInfo {
    BookInfo::broken(&path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default(), Health::Unreadable, reason)
}

/// The reader may use 1 GB. It also ends when the app ends, even after a crash.
#[cfg(windows)]
fn limit_memory(child: &Child) {
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::*;
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| {
        // SAFETY: the structure is filled completely and lives until the call returns. The job stays open as long as the app runs.
        unsafe {
            let Ok(job) = CreateJobObjectW(None, None) else { return 0 };
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            limits.ProcessMemoryLimit = MEMORY;
            let done = SetInformationJobObject(job, JobObjectExtendedLimitInformation, &limits as *const _ as _, size_of_val(&limits) as u32);
            if done.is_ok() { job.0 as usize } else { 0 }
        }
    });
    // SAFETY: both handles are valid: the job was created above, the child is alive.
    if job != 0 { unsafe { let _ = AssignProcessToJobObject(HANDLE(job as _), HANDLE(child.as_raw_handle() as _)); } }
}
