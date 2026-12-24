//! Core domain types, USFM reference parser, offline BSB FTS5 store, and SQLite study store.

pub mod bible;
pub mod study;
pub mod usfm;

pub use bible::{BibleMeta, BookInfo, OfflineBible, Passage, SearchHit, Verse, VotdEntry};
pub use study::{Bookmark, Highlight, HighlightColor, Note, ReadingPreferences, StudyStore};
pub use usfm::{CanonicalBook, PassageRef, UsfmError, parse_reference};
