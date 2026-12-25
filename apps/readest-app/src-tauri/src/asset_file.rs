//! Answers `asset:` addresses instead of Tauri's own handler, which is almost the same.
//!
//! Two differences, because the page of a book can ask for such an address too:
//! - A path to another computer (`\\computer\share`) is compared with the allowed folders before
//!   anything touches it. Tauri first asks the computer whether the file exists. That alone tells
//!   it that a book was opened, and Windows may send a proof of the password along.
//! - Nothing that is answered here can run a script or load something, also not as a page of its own.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use tauri::http::{header, Method, Request, Response, StatusCode};
use tauri::utils::mime_type::MimeType;
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

pub const SCHEME: &str = "asset";

/// The most bytes in one answer to a question for a part of a file. The web view asks for the rest.
const LARGEST_PART: u64 = 1000 * 1024;

/// A path that Windows would look for on another computer or in a device.
fn is_elsewhere(path: &str) -> bool {
    let mut letters = path.chars();
    matches!(
        (letters.next(), letters.next()),
        (Some('\\' | '/'), Some('\\' | '/'))
    )
}

/// True if the path may be read. Asks the disk only for paths of this computer, or for a shared
/// folder that I chose myself. `**/MyShelf/**` and similar rules never count for other computers.
pub fn may_read(scope: &tauri::scope::fs::Scope, path: &Path) -> bool {
    let text = path.to_string_lossy();
    if cfg!(windows) && is_elsewhere(&text) {
        let rules = scope.allowed_patterns();
        if !chosen_elsewhere(&text, rules.iter().map(|rule| rule.as_str())) {
            return false;
        }
    }
    scope.is_allowed(path)
}

fn chosen_elsewhere<'a>(path: &str, mut rules: impl Iterator<Item = &'a str>) -> bool {
    let options = glob::MatchOptions {
        case_sensitive: false,
        ..Default::default()
    };
    let plain = path.replace('/', "\\");
    rules.any(|rule| {
        is_elsewhere(rule)
            && glob::Pattern::new(&rule.replace('/', "\\"))
                .is_ok_and(|rule| rule.matches_with(&plain, options))
    })
}

pub fn handle<R: Runtime>(
    context: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = context.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let origin = request
            .headers()
            .get(header::ORIGIN)
            .and_then(|o| o.to_str().ok())
            .unwrap_or("null")
            .to_string();
        let path = percent_encoding::percent_decode(
            request.uri().path().as_bytes().get(1..).unwrap_or_default(),
        )
        .decode_utf8_lossy()
        .into_owned();
        let allowed = crate::range_file::is_safe_path(Path::new(&path))
            && may_read(&app.asset_protocol_scope(), Path::new(&path));
        let answer = if allowed {
            read(&path, &request)
        } else {
            log::warn!("asset: this path is not allowed: {path}");
            Err(StatusCode::FORBIDDEN)
        };
        let mut answer = answer.unwrap_or_else(|status| {
            let mut empty = Response::new(Vec::new());
            *empty.status_mut() = status;
            empty
        });
        let headers = answer.headers_mut();
        for (name, value) in [
            (
                header::CONTENT_SECURITY_POLICY,
                "sandbox; default-src 'none'; style-src 'unsafe-inline'; img-src data:",
            ),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ] {
            headers.insert(name, header::HeaderValue::from_static(value));
        }
        // The handler of Tauri names the window here. Only the app itself can send this origin.
        if is_app(&origin) {
            if let Ok(origin) = header::HeaderValue::from_str(&origin) {
                headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
            }
        }
        responder.respond(answer);
    });
}

fn is_app(origin: &str) -> bool {
    [
        "http://tauri.localhost",
        "https://tauri.localhost",
        "tauri://localhost",
    ]
    .contains(&origin)
        || (cfg!(debug_assertions) && origin.starts_with("http://localhost:"))
}

fn read(path: &str, request: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, StatusCode> {
    let failed = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => StatusCode::NOT_FOUND,
        std::io::ErrorKind::PermissionDenied => StatusCode::FORBIDDEN,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    let mut file = File::open(path).map_err(failed)?;
    let total = file.metadata().map_err(failed)?.len();
    let mut first = Vec::new();
    (&mut file)
        .take(8192)
        .read_to_end(&mut first)
        .map_err(failed)?;
    let answer = Response::builder()
        .header(header::CONTENT_TYPE, MimeType::parse(&first, path))
        .header(header::ACCEPT_RANGES, "bytes");
    let part = request
        .headers()
        .get(header::RANGE)
        .and_then(|r| r.to_str().ok());
    let answer = match part {
        Some(part) => match range(part, total) {
            Some((start, end)) => {
                let length = end + 1 - start;
                let mut data = Vec::with_capacity(length as usize);
                file.seek(SeekFrom::Start(start)).map_err(failed)?;
                file.take(length).read_to_end(&mut data).map_err(failed)?;
                answer
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "content-range")
                    .header(
                        header::CONTENT_RANGE,
                        format!("bytes {start}-{end}/{total}"),
                    )
                    .header(header::CONTENT_LENGTH, data.len())
                    .body(data)
            }
            None => answer
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{total}"))
                .body(Vec::new()),
        },
        None if request.method() == Method::HEAD => answer
            .header(header::CONTENT_LENGTH, total)
            .body(Vec::new()),
        None => {
            file.read_to_end(&mut first).map_err(failed)?;
            answer
                .header(header::CONTENT_LENGTH, first.len())
                .body(first)
        }
    };
    answer.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

/// "bytes=0-99", "bytes=100-" or "bytes=-50" as first and last byte. Of several parts, only the first.
fn range(header: &str, total: u64) -> Option<(u64, u64)> {
    let part = header
        .trim()
        .strip_prefix("bytes=")?
        .split(',')
        .next()?
        .trim();
    let (from, to) = part.split_once('-')?;
    let last = total.checked_sub(1)?;
    let (start, end) = if from.is_empty() {
        let count: u64 = to.parse().ok().filter(|n| *n > 0)?;
        (total.saturating_sub(count), last)
    } else {
        let start: u64 = from.parse().ok()?;
        let end = if to.is_empty() {
            last
        } else {
            to.parse::<u64>().ok()?.min(last)
        };
        (start, end)
    };
    (start <= end).then(|| (start, end.min(start + LARGEST_PART - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_to_another_computer_is_never_asked_without_my_choice() {
        for path in [
            r"\\evil.example\s\a.png",
            "//evil.example/s/a.png",
            r"\/evil\s\a",
            r"\\?\UNC\evil\s\a",
            r"\\.\pipe\x",
        ] {
            assert!(is_elsewhere(path), "{path}");
            assert!(
                !chosen_elsewhere(
                    path,
                    ["**/MyShelf/**/*", "**", r"C:\Books\**", r"\\nas\books\**"].into_iter()
                ),
                "{path}"
            );
        }
        assert!(!chosen_elsewhere(
            r"\\evil\MyShelf\a\b.png",
            ["**/MyShelf/**/*"].into_iter()
        ));
        for path in [r"C:\Books\a.epub", "/storage/emulated/0/a.epub", "a", ""] {
            assert!(!is_elsewhere(path), "{path}");
        }
    }

    #[test]
    fn a_shared_folder_that_i_chose_still_works() {
        let rules = [r"\\nas\books\**", r"\\[?]\UNC\nas\books\**"];
        assert!(chosen_elsewhere(
            r"\\nas\books\One\a.epub",
            rules.into_iter()
        ));
        assert!(chosen_elsewhere(
            r"\\NAS\Books\One\a.epub",
            rules.into_iter()
        ));
        assert!(chosen_elsewhere(
            r"\\?\UNC\nas\books\a.epub",
            rules.into_iter()
        ));
        assert!(!chosen_elsewhere(r"\\nas\other\a.epub", rules.into_iter()));
    }

    #[test]
    fn parts_of_a_file() {
        assert_eq!(range("bytes=0-99", 1000), Some((0, 99)));
        assert_eq!(range("bytes=100-", 1000), Some((100, 999)));
        assert_eq!(range("bytes=-50", 1000), Some((950, 999)));
        assert_eq!(range("bytes=-5000", 1000), Some((0, 999)));
        assert_eq!(range("bytes=0-", 10_000_000), Some((0, LARGEST_PART - 1)));
        for bad in [
            "bytes=1000-",
            "bytes=9-3",
            "bytes=-0",
            "bytes=x-",
            "0-9",
            "bytes=",
        ] {
            assert_eq!(range(bad, 1000), None, "{bad}");
        }
        assert_eq!(range("bytes=0-", 0), None);
    }
}
