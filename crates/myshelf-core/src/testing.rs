//! Shared by all tests: a fresh folder inside `testdata`, and nowhere else.
use std::path::PathBuf;

pub fn testdata() -> PathBuf {
    let place = std::path::absolute(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../testdata")).expect("the project folder");
    assert!(place.ends_with(r"reading\testdata") && place.is_dir(), "tests may only run inside testdata, not in {}", place.display());
    place
}

/// Empties and returns `testdata/engine/<name>`.
pub fn folder(name: &str) -> PathBuf {
    assert!(!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "a simple name, please");
    let place = testdata().join("engine").join(name);
    if place.exists() { std::fs::remove_dir_all(&place).expect("the old test folder can be removed") }
    std::fs::create_dir_all(&place).expect("a new test folder");
    place
}
