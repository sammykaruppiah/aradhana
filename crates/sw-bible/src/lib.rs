//! # sw-bible
//!
//! Everything Aradhana knows about the Bible, without touching the disk:
//!
//! - [`books`]: the books, their names, abbreviations and file-format codes.
//! - [`local_names`]: the book names in the languages of India.
//! - [`reference`]: parsing references typed by an operator ("jn 3:16-18").
//! - [`spoken`]: finding references in what a preacher says.
//! - [`import`]: reading Bibles from OSIS, Zefania, OpenSong, USX and USFM.
//!
//! Types that cross into the UI derive [`ts_rs::TS`] and are generated into
//! `packages/protocol/src/generated/bible.ts`.

pub mod books;
pub mod import;
pub mod local_names;
pub mod reference;
pub mod spoken;

pub use books::{Book, BookId};
pub use reference::{Passage, VersePoint, VerseRange};
