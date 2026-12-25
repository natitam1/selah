//! Free Use Bible API (AO Lab — `https://bible.helloao.org`) client & parser.
//! Provides 1,540+ free, non-commercial/public-domain/CC Bible translations across
//! 1,170+ languages (including Amharic, Oromo, Arabic, English, Spanish, Swahili)
//! with zero API key required and single-request full-Bible offline downloads.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::{ChapterBlock, ChapterDocument, VerseSpan};

pub const AO_BASE_URL: &str = "https://bible.helloao.org";

/// Prefix stored in SQLite `downloaded_chapters.html` for pre-parsed JSON [`ChapterDocument`]s.
pub const SELAH_DOC_PREFIX: &str = "__selah_doc__:";

/// Deterministic non-colliding `u32` ID space for AO Lab translations (`>= 1_000_000`).
#[must_use]
pub fn ao_stable_id(ao_id: &str) -> u32 {
    let mut hash: u32 = 2_166_136_261;
    for b in ao_id.as_bytes() {
        hash ^= u32::from(*b);
        hash = hash.wrapping_mul(16_777_619);
    }
    1_000_000 + (hash % 2_000_000_000)
}

#[derive(Debug, Clone, Deserialize)]
struct AoCatalogResponse {
    #[serde(default)]
    translations: Vec<AoTranslation>,
}

/// Metadata for a single translation from `/api/available_translations.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AoTranslation {
    pub id: String,
    pub name: String,
    #[serde(rename = "shortName", default)]
    pub short_name: Option<String>,
    #[serde(rename = "englishName", default)]
    pub english_name: Option<String>,
    #[serde(default)]
    pub language: String,
    #[serde(rename = "languageName", default)]
    pub language_name: Option<String>,
    #[serde(rename = "languageEnglishName", default)]
    pub language_english_name: Option<String>,
    #[serde(rename = "textDirection", default)]
    pub text_direction: Option<String>,
    #[serde(rename = "completeTranslationApiLink", default)]
    pub complete_translation_api_link: Option<String>,
    #[serde(rename = "numberOfBooks", default)]
    pub number_of_books: Option<u32>,
    #[serde(rename = "totalNumberOfChapters", default)]
    pub total_number_of_chapters: Option<u32>,
    #[serde(rename = "licenseUrl", default)]
    pub license_url: Option<String>,
    #[serde(default)]
    pub license: Option<AoLicense>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AoLicense {
    #[serde(rename = "publicDomain", default)]
    pub public_domain: bool,
    #[serde(rename = "commercialUse", default)]
    pub commercial_use: Option<String>,
}

impl AoTranslation {
    #[must_use]
    pub fn display_abbrev(&self) -> &str {
        self.short_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.id)
    }

    #[must_use]
    pub fn display_title(&self) -> &str {
        self.english_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.name)
    }

    #[must_use]
    pub fn display_language(&self) -> &str {
        self.language_name
            .as_deref()
            .or(self.language_english_name.as_deref())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.language)
    }

    #[must_use]
    pub fn credit_line(&self) -> String {
        let kind = if self.license.as_ref().is_some_and(|l| l.public_domain) {
            "Public Domain"
        } else {
            "Free Use License"
        };
        format!(
            "{} ({}) — {kind} via Free Use Bible API (bible.helloao.org)",
            self.display_title(),
            self.display_abbrev()
        )
    }

    /// Returns true if this translation matches a Selah language code (2-letter or 3-letter ISO).
    #[must_use]
    pub fn matches_lang(&self, code: &str) -> bool {
        let c = code.trim().to_ascii_lowercase();
        let l = self.language.to_ascii_lowercase();
        if l == c {
            return true;
        }
        match c.as_str() {
            "en" => l == "eng",
            "am" => l == "amh",
            "om" => matches!(l.as_str(), "orm" | "gaz" | "gax" | "hae"),
            "ti" => l == "tir",
            "es" => l == "spa",
            "fr" => l == "fra",
            "de" => l == "deu",
            "pt" => l == "por",
            "ar" => matches!(l.as_str(), "ara" | "arb" | "arz" | "aeb"),
            "ko" => l == "kor",
            "zh" => matches!(l.as_str(), "zho" | "cmn" | "yue"),
            "sw" => matches!(l.as_str(), "swa" | "swh"),
            _ => false,
        }
    }
}

#[derive(Debug, Deserialize)]
struct AoCompleteResponse {
    #[serde(default)]
    books: Vec<AoCompleteBook>,
}

#[derive(Debug, Deserialize)]
struct AoCompleteBook {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    chapters: Vec<AoCompleteChapterEntry>,
}

#[derive(Debug, Deserialize)]
struct AoCompleteChapterEntry {
    chapter: AoChapterBody,
}

#[derive(Debug, Deserialize)]
struct AoChapterBody {
    number: u16,
    #[serde(default)]
    content: Vec<Value>,
}

/// Fetches the full AO Lab catalog of 1,540+ free Bible translations.
pub async fn fetch_ao_catalog() -> Result<Vec<AoTranslation>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("{AO_BASE_URL}/api/available_translations.json");
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("AO Lab catalog HTTP {}", resp.status()));
    }
    let catalog: AoCatalogResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(catalog.translations)
}

/// Downloads an ENTIRE Bible translation from AO Lab in a single HTTP request and converts
/// every chapter into a serialized [`ChapterDocument`] ready for instant offline reading.
pub async fn download_ao_complete(
    translation: &AoTranslation,
) -> Result<Vec<(String, String)>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;
    let link = translation
        .complete_translation_api_link
        .clone()
        .unwrap_or_else(|| format!("/api/{}/complete.json", translation.id));
    let url = if link.starts_with("http") {
        link
    } else {
        format!("{AO_BASE_URL}{link}")
    };

    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!(
            "Failed downloading {} (HTTP {})",
            translation.display_abbrev(),
            resp.status()
        ));
    }

    let complete: AoCompleteResponse = resp.json().await.map_err(|e| e.to_string())?;
    let abbrev = translation.display_abbrev();
    let credit = translation.credit_line();

    let mut out = Vec::new();
    for book in complete.books {
        let book_name = if book.name.trim().is_empty() {
            book.id.clone()
        } else {
            book.name.clone()
        };
        for entry in book.chapters {
            let doc = parse_ao_chapter_content(
                &book.id,
                &book_name,
                entry.chapter.number,
                abbrev,
                &credit,
                &entry.chapter.content,
            );
            let usfm = format!("{}.{}", book.id, entry.chapter.number);
            if let Ok(json) = serde_json::to_string(&doc) {
                out.push((usfm, format!("{SELAH_DOC_PREFIX}{json}")));
            }
        }
    }

    if out.is_empty() {
        return Err("No chapters found in downloaded Bible".to_string());
    }
    Ok(out)
}

/// Converts AO Lab `chapter.content` JSON items into a structured [`ChapterDocument`].
#[must_use]
pub fn parse_ao_chapter_content(
    book_usfm: &str,
    book_name: &str,
    chapter: u16,
    abbrev: &str,
    copyright: &str,
    items: &[Value],
) -> ChapterDocument {
    let mut blocks: Vec<ChapterBlock> = Vec::new();
    let mut cur_para: Vec<VerseSpan> = Vec::new();

    let flush_para = |para: &mut Vec<VerseSpan>, blocks: &mut Vec<ChapterBlock>| {
        if !para.is_empty() {
            blocks.push(ChapterBlock::Paragraph(std::mem::take(para)));
        }
    };

    for item in items {
        let item_type = item.get("type").and_then(Value::as_str).unwrap_or("");
        match item_type {
            "heading" | "hebrew_subtitle" => {
                flush_para(&mut cur_para, &mut blocks);
                if let Some(arr) = item.get("content").and_then(Value::as_array) {
                    let text = arr
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                        .trim()
                        .to_string();
                    if !text.is_empty() {
                        blocks.push(ChapterBlock::Heading(text));
                    }
                }
            }
            "line_break" => {
                flush_para(&mut cur_para, &mut blocks);
            }
            "verse" => {
                let vnum = item.get("number").and_then(Value::as_u64).unwrap_or(0) as u16;
                let Some(arr) = item.get("content").and_then(Value::as_array) else {
                    continue;
                };
                let mut first_span = true;
                for part in arr {
                    if let Some(s) = part.as_str() {
                        let cleaned = s.trim();
                        if !cleaned.is_empty() {
                            cur_para.push(VerseSpan {
                                verse: vnum,
                                text: cleaned.to_string(),
                                red_letter: false,
                                show_number: first_span,
                            });
                            first_span = false;
                        }
                    } else if let Some(obj) = part.as_object() {
                        if obj.contains_key("noteId") {
                            continue;
                        }
                        if obj.contains_key("lineBreak") {
                            flush_para(&mut cur_para, &mut blocks);
                            continue;
                        }
                        if let Some(txt) = obj.get("text").and_then(Value::as_str) {
                            let cleaned = txt.trim();
                            if cleaned.is_empty() {
                                continue;
                            }
                            let red = obj
                                .get("wordsOfJesus")
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            let poem = obj.get("poem").and_then(Value::as_u64).unwrap_or(0) as u8;
                            if poem > 0 {
                                flush_para(&mut cur_para, &mut blocks);
                                blocks.push(ChapterBlock::PoetryLine {
                                    indent: poem.min(2),
                                    spans: vec![VerseSpan {
                                        verse: vnum,
                                        text: cleaned.to_string(),
                                        red_letter: red,
                                        show_number: first_span,
                                    }],
                                });
                            } else {
                                cur_para.push(VerseSpan {
                                    verse: vnum,
                                    text: cleaned.to_string(),
                                    red_letter: red,
                                    show_number: first_span,
                                });
                            }
                            first_span = false;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    flush_para(&mut cur_para, &mut blocks);

    ChapterDocument {
        book_usfm: book_usfm.to_string(),
        book_name: book_name.to_string(),
        chapter,
        translation_abbrev: abbrev.to_string(),
        copyright: copyright.to_string(),
        blocks,
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_ao_lab_chapter_with_headings_red_letter_and_skips_footnotes() {
        let items: Vec<Value> = serde_json::from_str(
            r#"[
                {"type":"heading","content":["Jesus and Nicodemus"]},
                {"type":"line_break","paragraph":"p"},
                {"type":"verse","number":3,"content":[
                    "Jesus replied,",
                    {"text":"“Truly, truly, I tell you.”","wordsOfJesus":true},
                    {"noteId":13}
                ]}
            ]"#,
        )
        .expect("json");
        let doc = parse_ao_chapter_content("JHN", "John", 3, "BSB", "Public Domain", &items);
        assert_eq!(doc.blocks.len(), 2);
        assert!(matches!(
            &doc.blocks[0],
            ChapterBlock::Heading(h) if h == "Jesus and Nicodemus"
        ));
        if let ChapterBlock::Paragraph(spans) = &doc.blocks[1] {
            assert_eq!(spans.len(), 2);
            assert!(spans[0].show_number);
            assert!(!spans[1].show_number);
            assert!(spans[1].red_letter);
        } else {
            assert_eq!(doc.blocks.len(), 999);
        }
    }

    #[test]
    fn matches_iso2_and_iso3_language_codes() {
        let amh = AoTranslation {
            id: "amh_amh".into(),
            name: "Amharic Bible (1962)".into(),
            short_name: Some("AMH".into()),
            english_name: Some("Amharic Bible (1962)".into()),
            language: "amh".into(),
            language_name: Some("አማርኛ".into()),
            language_english_name: Some("Amharic".into()),
            text_direction: Some("ltr".into()),
            complete_translation_api_link: None,
            number_of_books: Some(66),
            total_number_of_chapters: Some(1189),
            license_url: None,
            license: None,
        };
        assert!(amh.matches_lang("am"));
        assert!(amh.matches_lang("amh"));
        assert!(!amh.matches_lang("en"));
        assert!(ao_stable_id("amh_amh") >= 1_000_000);
    }
}
