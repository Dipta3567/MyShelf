//! MyShelf's library engine. It knows nothing about the screen: the app calls it, and
//! `myshelf-tool` calls it for tests.

pub mod api;
pub mod archive;
pub mod changes;
pub mod compare;
pub mod convert;
pub mod db;
pub mod disk;
pub mod engine;
pub mod epub;
pub mod exchange;
pub mod files;
pub mod fulltext;
pub mod html;
pub mod info;
pub mod light;
pub mod marks;
pub mod names;
pub mod pdf_book;
pub mod pdf_cover;
pub mod pdf_media;
pub mod pdf_pictures;
pub mod reader;
pub mod matching;
pub mod progress;
pub mod query;
pub mod scan;
pub mod store;
#[cfg(test)]
mod library_tests;
#[cfg(test)]
mod testing;
pub mod voices;
pub mod watch;
pub mod wifi;
pub mod worker;
