//! Official YouVersion Platform REST API v1 client with strict Cache-Control compliance
//! and Linux Secret Service (oo7) key storage.

pub mod cache;
pub mod client;
pub mod keyring;
pub mod types;

pub use client::{DEFAULT_BASE_URL, YouVersionClient, YouVersionError};
pub use keyring::{delete_app_key, load_app_key, save_app_key};
pub use types::{
    BibleMetadata, BibleSummary, BiblesPage, PassageResponse, SearchVerseHit, SearchVersesResponse,
    VotdResponse,
};
