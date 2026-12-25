//! Official YouVersion Platform REST API v1 client with strict Cache-Control compliance,
//! structured HTML passage parsing, Audio Bibles, and Linux Secret Service (oo7) key storage.

pub mod ao_lab;
pub mod cache;
pub mod client;
pub mod html_parser;
pub mod keyring;
pub mod types;

pub use ao_lab::{
    AO_BASE_URL, AoLicense, AoTranslation, SELAH_DOC_PREFIX, ao_stable_id, download_ao_complete,
    fetch_ao_catalog, parse_ao_chapter_content,
};

pub use client::{DEFAULT_BASE_URL, YouVersionClient, YouVersionError};
pub use html_parser::parse_youversion_html;
pub use keyring::{
    AppKeySource, bundled_app_key, delete_app_key, load_app_key, load_app_key_with_source,
    save_app_key,
};
pub use types::{
    AudioBibleSummary, AudioBiblesPage, AudioChapterResponse, AudioPlaybackSource, BibleBook,
    BibleBooksResponse, BibleChapterRef, BibleMetadata, BibleSummary, BiblesPage, ChapterBlock,
    ChapterDocument, LanguageItem, LanguagesPage, PassageResponse, SearchVerseHit,
    SearchVersesResponse, VerseSpan, VotdResponse,
};
