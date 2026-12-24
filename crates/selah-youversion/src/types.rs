//! Typed JSON response models matching YouVersion Platform API v1 schemas.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiblesPage {
    pub data: Vec<BibleSummary>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleSummary {
    pub id: u32,
    pub abbreviation: String,
    pub localized_abbreviation: Option<String>,
    pub title: Option<String>,
    pub localized_title: Option<String>,
    pub language_tag: Option<String>,
}

impl BibleSummary {
    #[must_use]
    pub fn display_title(&self) -> &str {
        self.localized_title
            .as_deref()
            .or(self.title.as_deref())
            .unwrap_or(&self.abbreviation)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleMetadata {
    pub id: u32,
    pub abbreviation: String,
    pub localized_abbreviation: Option<String>,
    pub title: Option<String>,
    pub localized_title: Option<String>,
    pub language_tag: Option<String>,
    pub copyright: Option<String>,
    pub promotional_content: Option<String>,
    pub publisher_url: Option<String>,
    #[serde(default)]
    pub books: Vec<String>,
    pub youversion_deep_link: Option<String>,
}

impl BibleMetadata {
    /// Returns the required attribution string per YouVersion Platform guidelines:
    /// `copyright` trimmed, falling back to `promotional_content` trimmed.
    #[must_use]
    pub fn attribution(&self) -> Option<&str> {
        self.copyright
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                self.promotional_content
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassageResponse {
    pub id: String,
    pub content: String,
    pub reference: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VotdResponse {
    pub day: u32,
    pub passage_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchVersesResponse {
    #[serde(default)]
    pub data: Vec<SearchVerseHit>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchVerseHit {
    pub id: Option<String>,
    pub reference: Option<String>,
    pub text: Option<String>,
}
