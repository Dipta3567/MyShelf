//! What we know about one book after reading it. The reader process prints this as JSON.

use crate::names::ChapterKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Health {
    #[default]
    Ok,
    Damaged,
    /// Copy protection (DRM). The app shows this and never tries to remove it.
    Protected,
    /// A PDF that asks for a password.
    Password,
    /// The reader crashed or took too long, twice.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chapter {
    pub number: Option<u32>,
    pub title: String,
    pub kind: ChapterKind,
    /// Words in this chapter. For PDF without text: 0.
    pub words: u32,
    /// EPUB: file inside the book, with #anchor. PDF: page number, from 1.
    pub place: String,
    /// Fingerprint of the text, to see if two copies have the same words. 0 = no text.
    pub mark: i64,
}

/// The words of one chapter (EPUB) or page (PDF), for the search inside books.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TextPart { pub title: String, pub place: String, pub text: String }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookInfo {
    pub format: String,
    pub health: Health,
    pub reason: String,
    pub title: String,
    pub authors: Vec<String>,
    pub series: String,
    pub series_index: Option<f64>,
    pub language: String,
    pub publisher: String,
    pub identifier: String,
    pub description: String,
    pub published: String,
    pub subjects: Vec<String>,
    /// Own columns that calibre wrote into the file, as "Name: value".
    #[serde(default)]
    pub columns: Vec<String>,
    /// Real pages for PDF and comics. None for EPUB, which has no fixed pages.
    pub pages: Option<u32>,
    pub words: u32,
    pub characters: u64,
    pub chapters: Vec<Chapter>,
    pub has_toc: bool,
    /// Chapters were found by looking at headings, not in a table of contents.
    pub detected: bool,
    pub images: u32,
    pub largest_image: Option<(u32, u32)>,
    pub has_audio: bool,
    pub has_video: bool,
    pub scanned: bool,
    /// False when the text is garbage (old Bangla fonts, scans).
    pub text_reliable: bool,
    /// Selected word-group hashes of the text, sorted. See `marks.rs`.
    pub marks: Vec<i64>,
    /// JPEG of the cover, large side at most 480. Written next to the database by the caller.
    #[serde(skip)]
    pub cover: Option<Vec<u8>>,
    pub cover_mark: Option<Vec<u8>>,
    pub has_cover: bool,
    /// Only filled when it was asked for.
    #[serde(skip)]
    pub parts: Vec<TextPart>,
}

impl Health {
    pub fn as_str(self) -> &'static str {
        match self { Health::Ok => "ok", Health::Damaged => "damaged", Health::Protected => "protected", Health::Password => "password", Health::Unreadable => "unreadable" }
    }
}

impl BookInfo {
    pub fn broken(format: &str, health: Health, reason: impl Into<String>) -> Self {
        BookInfo { format: format.into(), health, reason: reason.into(), ..Default::default() }
    }

    pub fn main_chapters(&self) -> impl Iterator<Item = &Chapter> {
        self.chapters.iter().filter(|c| c.kind == ChapterKind::Chapter)
    }
}
