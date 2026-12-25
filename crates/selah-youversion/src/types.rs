//! Typed JSON response models matching YouVersion Platform API v1 schemas.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguagesPage {
    #[serde(default)]
    pub data: Vec<LanguageItem>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageItem {
    pub id: String,
    #[serde(default)]
    pub language: String,
    pub script: Option<String>,
    #[serde(default)]
    pub display_names: HashMap<String, String>,
    pub localized_name: Option<String>,
    pub text_direction: Option<String>,
    pub default_bible_id: Option<u32>,
}

impl LanguageItem {
    /// Returns the native name of the language (e.g. "አማርኛ", "Français", "English").
    #[must_use]
    pub fn native_name(&self) -> &str {
        self.localized_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                self.display_names
                    .get(&self.id)
                    .or_else(|| self.display_names.get(&self.language))
                    .map(String::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .or_else(|| self.english_name())
            .unwrap_or(&self.id)
    }

    /// Returns the English name of the language if available (e.g. "Amharic", "French").
    #[must_use]
    pub fn english_name(&self) -> Option<&str> {
        self.display_names
            .get("en")
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    #[must_use]
    pub fn is_rtl(&self) -> bool {
        self.text_direction
            .as_deref()
            .is_some_and(|d| d.eq_ignore_ascii_case("rtl"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiblesPage {
    #[serde(default)]
    pub data: Vec<BibleSummary>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleSummary {
    pub id: u32,
    #[serde(default)]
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
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.abbreviation)
    }

    #[must_use]
    pub fn display_abbrev(&self) -> &str {
        self.localized_abbreviation
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                let a = self.abbreviation.trim();
                (!a.is_empty()).then_some(a)
            })
            .unwrap_or_else(|| self.lang())
    }

    #[must_use]
    pub fn lang(&self) -> &str {
        self.language_tag.as_deref().unwrap_or("und")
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
    pub publisher_name: Option<String>,
    pub publisher_url: Option<String>,
    #[serde(default)]
    pub books: Vec<String>,
    pub youversion_deep_link: Option<String>,
}

impl BibleMetadata {
    /// Returns the best available attribution string per YouVersion Platform guidelines:
    /// `copyright` trimmed, falling back to `promotional_content`, then `publisher_name`.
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
            .or_else(|| {
                self.publisher_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
    }

    #[must_use]
    pub fn display_title(&self) -> &str {
        self.localized_title
            .as_deref()
            .or(self.title.as_deref())
            .unwrap_or(&self.abbreviation)
    }

    #[must_use]
    pub fn display_abbrev(&self) -> &str {
        self.localized_abbreviation
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.abbreviation)
    }

    /// Always returns a non-empty credit line suitable for displaying beneath Scripture.
    #[must_use]
    pub fn attribution_or_fallback(&self) -> String {
        if let Some(attr) = self.attribution() {
            attr.to_string()
        } else {
            format!(
                "{} ({}) via YouVersion Platform",
                self.display_title(),
                self.abbreviation
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleBooksResponse {
    #[serde(default)]
    pub data: Vec<BibleBook>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleBook {
    pub id: String,
    pub title: String,
    pub full_title: Option<String>,
    pub abbreviation: Option<String>,
    pub canon: Option<String>,
    #[serde(default)]
    pub chapters: Vec<BibleChapterRef>,
}

impl BibleBook {
    #[must_use]
    pub fn is_old_testament(&self) -> bool {
        self.canon
            .as_deref()
            .is_some_and(|c| c.eq_ignore_ascii_case("old_testament"))
    }

    #[must_use]
    pub fn chapter_count(&self) -> u16 {
        let numbered = self
            .chapters
            .iter()
            .filter(|c| c.id.parse::<u16>().is_ok())
            .count();
        (numbered.max(1)) as u16
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleChapterRef {
    pub id: String,
    pub passage_id: Option<String>,
    pub title: Option<String>,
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
    #[serde(default)]
    pub image_id: Option<String>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioBiblesPage {
    #[serde(default)]
    pub data: Vec<AudioBibleSummary>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioBibleSummary {
    pub id: String,
    pub stable_id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub dramatized: bool,
    #[serde(default)]
    pub has_timings: bool,
    pub copyright: Option<String>,
    #[serde(default)]
    pub bible_ids: Vec<u32>,
    pub language_tag: Option<String>,
    pub coverage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioChapterResponse {
    pub id: String,
    pub passage_id: Option<String>,
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub playback_sources: Vec<AudioPlaybackSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPlaybackSource {
    pub url: String,
    pub format: Option<String>,
}

/// Unified structured chapter model rendered identically for Offline BSB and YouVersion HTML.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterDocument {
    pub book_usfm: String,
    pub book_name: String,
    pub chapter: u16,
    pub translation_abbrev: String,
    pub copyright: String,
    pub blocks: Vec<ChapterBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChapterBlock {
    Heading(String),
    CrossRef(String),
    Paragraph(Vec<VerseSpan>),
    PoetryLine { indent: u8, spans: Vec<VerseSpan> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseSpan {
    pub verse: u16,
    pub text: String,
    pub red_letter: bool,
    pub show_number: bool,
}
