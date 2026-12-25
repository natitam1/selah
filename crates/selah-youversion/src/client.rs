//! Async HTTP client for the YouVersion Platform REST API v1 (`https://api.youversion.com/v1`).

use std::path::PathBuf;
use std::time::Duration;

use reqwest::header::{ACCEPT, AGE, CACHE_CONTROL, HeaderMap, HeaderValue, RETRY_AFTER};
use thiserror::Error;

use crate::cache::HttpTtlCache;
use crate::html_parser::parse_youversion_html;
use crate::types::{
    AudioBiblesPage, AudioChapterResponse, BibleBooksResponse, BibleMetadata, BibleSummary,
    BiblesPage, ChapterDocument, LanguagesPage, PassageResponse, SearchVersesResponse,
    VotdResponse,
};

pub const DEFAULT_BASE_URL: &str = "https://api.youversion.com";

#[derive(Debug, Error)]
pub enum YouVersionError {
    #[error("missing YouVersion Platform App Key (register at https://platform.youversion.com)")]
    MissingAppKey,
    #[error("authentication failed (HTTP {0}): verify X-YVP-App-Key and accepted Bible licenses")]
    Unauthorized(u16),
    #[error("rate limited by YouVersion API (retry after {retry_after_secs:?}s)")]
    RateLimited { retry_after_secs: Option<u64> },
    #[error("passage or resource not found (HTTP 404): {0}")]
    NotFound(String),
    #[error("YouVersion API returned HTTP {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("network request failed: {0}")]
    Network(#[from] reqwest::Error),
    #[error("failed to decode YouVersion JSON response: {0}")]
    Decode(#[from] serde_json::Error),
}

/// Async client for YouVersion Platform API v1 with rustls TLS and Cache-Control TTL caching.
#[derive(Debug, Clone)]
pub struct YouVersionClient {
    http: reqwest::Client,
    base_url: String,
    app_key: String,
    cache: Option<HttpTtlCache>,
}

impl YouVersionClient {
    /// Creates a new client targeting the production YouVersion API (`https://api.youversion.com`).
    pub fn new(app_key: impl Into<String>) -> Result<Self, YouVersionError> {
        let cache = HttpTtlCache::default_dir().map(HttpTtlCache::new);
        Self::with_base_url_and_cache(DEFAULT_BASE_URL, app_key, cache)
    }

    /// Creates a client with an explicit base URL and cache directory (used for tests).
    pub fn with_base_url_and_cache(
        base_url: impl Into<String>,
        app_key: impl Into<String>,
        cache: Option<HttpTtlCache>,
    ) -> Result<Self, YouVersionError> {
        let key = app_key.into().trim().to_string();
        if key.is_empty() {
            return Err(YouVersionError::MissingAppKey);
        }

        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .user_agent(concat!("selah/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(15))
            .build()?;

        Ok(Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            app_key: key,
            cache,
        })
    }

    /// Creates a client with a custom cache directory on disk.
    pub fn with_cache_dir(
        base_url: impl Into<String>,
        app_key: impl Into<String>,
        cache_dir: PathBuf,
    ) -> Result<Self, YouVersionError> {
        Self::with_base_url_and_cache(base_url, app_key, Some(HttpTtlCache::new(cache_dir)))
    }

    /// Lists languages that have available Bibles (lazy, paginated).
    /// Pass `country` (e.g. `Some("US")` or `Some("ET")`) for suggested regional languages.
    pub async fn list_languages(
        &self,
        country: Option<&str>,
        page_token: Option<&str>,
        page_size: u16,
    ) -> Result<LanguagesPage, YouVersionError> {
        let mut query = format!(
            "bibles_available=true&page_size={}",
            page_size.clamp(1, 100)
        );
        if let Some(c) = country
            && !c.trim().is_empty()
        {
            query.push_str("&country=");
            query.push_str(&urlencoding::encode(c.trim()));
        }
        if let Some(tok) = page_token {
            query.push_str("&page_token=");
            query.push_str(&urlencoding::encode(tok));
        }
        let url = format!("{}/v1/languages?{query}", self.base_url);
        self.get_json_or_empty(&url, || LanguagesPage {
            data: Vec::new(),
            next_page_token: None,
        })
        .await
    }

    /// Lists available Bible versions for the given language ranges (e.g. `&["en"]`).
    pub async fn list_bibles(
        &self,
        language_ranges: &[&str],
        page_token: Option<&str>,
    ) -> Result<BiblesPage, YouVersionError> {
        self.list_bibles_with_options(language_ranges, page_token, false)
            .await
    }

    /// Lists Bible versions with optional `all_available=true` discovery flag.
    /// Returns an empty page cleanly when the API responds with HTTP 204 No Content.
    pub async fn list_bibles_with_options(
        &self,
        language_ranges: &[&str],
        page_token: Option<&str>,
        all_available: bool,
    ) -> Result<BiblesPage, YouVersionError> {
        let langs = if language_ranges.is_empty() {
            vec!["en"]
        } else {
            language_ranges.to_vec()
        };
        let mut query = langs
            .iter()
            .map(|l| format!("language_ranges[]={}", urlencoding::encode(l)))
            .collect::<Vec<_>>()
            .join("&");
        query.push_str("&page_size=50");
        if all_available {
            query.push_str("&all_available=true");
        }
        if let Some(tok) = page_token {
            query.push_str("&page_token=");
            query.push_str(&urlencoding::encode(tok));
        }
        let url = format!("{}/v1/bibles?{query}", self.base_url);
        self.get_json_or_empty(&url, || BiblesPage {
            data: Vec::new(),
            next_page_token: None,
        })
        .await
    }

    /// Fetches all available Bibles across every language in one compact request using
    /// `page_size=*` and 3 fields (`id`, `localized_title`, `language_tag`), as required by
    /// YouVersion's API limit of at most 3 fields when `page_size=*`.
    pub async fn list_all_bibles(
        &self,
        all_available: bool,
    ) -> Result<Vec<BibleSummary>, YouVersionError> {
        let mut url = format!(
            "{}/v1/bibles?language_ranges%5B%5D=*&fields%5B%5D=id&fields%5B%5D=localized_title&fields%5B%5D=language_tag&page_size=*",
            self.base_url
        );
        if all_available {
            url.push_str("&all_available=true");
        }
        let mut page: BiblesPage = self.get_json(&url).await?;
        let mut items = std::mem::take(&mut page.data);
        items.sort_by(|a, b| {
            a.lang()
                .cmp(b.lang())
                .then_with(|| a.display_title().cmp(b.display_title()))
        });
        Ok(items)
    }

    /// Fetches metadata for a specific Bible version (including `copyright`, `promotional_content`,
    /// and `publisher_name`).
    pub async fn get_bible(&self, bible_id: u32) -> Result<BibleMetadata, YouVersionError> {
        let url = format!("{}/v1/bibles/{bible_id}", self.base_url);
        self.get_json(&url).await
    }

    /// Fetches the canonical book list and chapter counts for a specific Bible version.
    pub async fn get_bible_books(
        &self,
        bible_id: u32,
    ) -> Result<BibleBooksResponse, YouVersionError> {
        let url = format!("{}/v1/bibles/{bible_id}/books", self.base_url);
        self.get_json(&url).await
    }

    /// Fetches a Scripture passage in plain text format (`format=text`).
    /// `passage_usfm` must be a single-chapter USFM reference (e.g. `JHN.3`, `JHN.3.16-18`).
    pub async fn get_passage_text(
        &self,
        bible_id: u32,
        passage_usfm: &str,
    ) -> Result<PassageResponse, YouVersionError> {
        let encoded = urlencoding::encode(passage_usfm);
        let url = format!(
            "{}/v1/bibles/{bible_id}/passages/{encoded}?format=text",
            self.base_url
        );
        self.get_json(&url).await
    }

    /// Fetches a Scripture passage in structured HTML format (`format=html&include_headings=true`).
    pub async fn get_passage_html(
        &self,
        bible_id: u32,
        passage_usfm: &str,
    ) -> Result<PassageResponse, YouVersionError> {
        let encoded = urlencoding::encode(passage_usfm);
        let url = format!(
            "{}/v1/bibles/{bible_id}/passages/{encoded}?format=html&include_headings=true",
            self.base_url
        );
        self.get_json(&url).await
    }

    /// Fetches a full chapter as structured HTML + version metadata and parses it into a
    /// [`ChapterDocument`] ready for publication-grade rendering.
    pub async fn get_chapter_document(
        &self,
        bible_id: u32,
        book_usfm: &str,
        book_name: &str,
        chapter: u16,
    ) -> Result<ChapterDocument, YouVersionError> {
        let meta = self.get_bible(bible_id).await?;
        let usfm = format!("{book_usfm}.{chapter}");
        let resp = self.get_passage_html(bible_id, &usfm).await?;
        let credit = meta.attribution_or_fallback();
        Ok(parse_youversion_html(
            book_usfm,
            book_name,
            chapter,
            meta.display_abbrev(),
            &credit,
            &resp.content,
        ))
    }

    /// Lists available Audio Bibles, optionally filtered to a specific `bible_id`.
    pub async fn list_audio_bibles(
        &self,
        bible_id: Option<u32>,
        page_token: Option<&str>,
    ) -> Result<AudioBiblesPage, YouVersionError> {
        let mut query = String::from("page_size=50");
        if let Some(id) = bible_id {
            query.push_str(&format!("&bible_id={id}"));
        }
        if let Some(tok) = page_token {
            query.push_str("&page_token=");
            query.push_str(&urlencoding::encode(tok));
        }
        let url = format!("{}/v1/audio-bibles?{query}", self.base_url);
        self.get_json_or_empty(&url, || AudioBiblesPage {
            data: Vec::new(),
            next_page_token: None,
        })
        .await
    }

    /// Fetches playable audio stream sources for a chapter of an Audio Bible.
    pub async fn get_audio_chapter(
        &self,
        audio_bible_id: &str,
        book_usfm: &str,
        chapter: u16,
    ) -> Result<AudioChapterResponse, YouVersionError> {
        let aid = urlencoding::encode(audio_bible_id);
        let book = urlencoding::encode(book_usfm);
        let url = format!(
            "{}/v1/audio-bibles/{aid}/books/{book}/chapters/{chapter}",
            self.base_url
        );
        self.get_json(&url).await
    }

    /// Fetches the Verse of the Day USFM reference for a calendar day of the year (`1..=366`).
    pub async fn get_votd(&self, day_of_year: u32) -> Result<VotdResponse, YouVersionError> {
        let clamped = day_of_year.clamp(1, 366);
        let url = format!("{}/v1/verse-of-the-days/{clamped}", self.base_url);
        self.get_json(&url).await
    }

    /// Searches verses via YouVersion's search endpoint.
    pub async fn search_verses(
        &self,
        bible_id: u32,
        query: &str,
    ) -> Result<SearchVersesResponse, YouVersionError> {
        let encoded = urlencoding::encode(query);
        let url = format!(
            "{}/v1/search-verses?bible_id={bible_id}&query={encoded}",
            self.base_url
        );
        self.get_json(&url).await
    }

    async fn get_json<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
    ) -> Result<T, YouVersionError> {
        let body = self.get_body(url, false).await?;
        Ok(serde_json::from_str(&body)?)
    }

    async fn get_json_or_empty<T, F>(&self, url: &str, empty: F) -> Result<T, YouVersionError>
    where
        T: serde::de::DeserializeOwned,
        F: FnOnce() -> T,
    {
        let body = self.get_body(url, true).await?;
        if body.trim().is_empty() {
            return Ok(empty());
        }
        Ok(serde_json::from_str(&body)?)
    }

    async fn get_body(&self, url: &str, allow_204: bool) -> Result<String, YouVersionError> {
        if let Some(cache) = &self.cache
            && let Some(cached_body) = cache.get(url)
        {
            return Ok(cached_body);
        }

        let resp = self
            .http
            .get(url)
            .header("X-YVP-App-Key", &self.app_key)
            .send()
            .await?;

        let status = resp.status();
        let headers = resp.headers().clone();

        if allow_204 && status.as_u16() == 204 {
            return Ok(String::new());
        }
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(YouVersionError::Unauthorized(status.as_u16()));
        }
        if status.as_u16() == 404 {
            return Err(YouVersionError::NotFound(url.to_string()));
        }
        if status.as_u16() == 429 {
            let retry_after_secs = headers
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            return Err(YouVersionError::RateLimited { retry_after_secs });
        }

        let body = resp.text().await?;
        if !status.is_success() {
            return Err(YouVersionError::HttpStatus {
                status: status.as_u16(),
                body,
            });
        }

        if let Some(cache) = &self.cache {
            let cc = headers.get(CACHE_CONTROL).and_then(|v| v.to_str().ok());
            let age = headers
                .get(AGE)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<i64>().ok());
            cache.put_from_headers(url, &body, cc, age);
        }

        Ok(body)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn fetches_bible_metadata_passage_and_honors_cache_control() {
        let server = MockServer::start().await;
        let cache_dir = tempdir().expect("tempdir");

        Mock::given(method("GET"))
            .and(path("/v1/bibles/3034"))
            .and(header("X-YVP-App-Key", "test-key"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Cache-Control", "public, max-age=3600")
                    .set_body_json(serde_json::json!({
                        "id": 3034,
                        "abbreviation": "BSB",
                        "title": "Berean Standard Bible",
                        "copyright": null,
                        "promotional_content": null,
                        "publisher_name": "BSB Publishing, LLC",
                        "books": ["GEN", "JHN"]
                    })),
            )
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/v1/bibles/3034/passages/JHN.3.16"))
            .and(query_param("format", "text"))
            .and(header("X-YVP-App-Key", "test-key"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Cache-Control", "public, max-age=3600")
                    .set_body_json(serde_json::json!({
                        "id": "JHN.3.16",
                        "reference": "John 3:16",
                        "content": "For God so loved the world..."
                    })),
            )
            .expect(1)
            .mount(&server)
            .await;

        let client = YouVersionClient::with_cache_dir(
            server.uri(),
            "test-key",
            cache_dir.path().to_path_buf(),
        )
        .expect("client");

        let meta = client.get_bible(3034).await.expect("meta");
        assert_eq!(meta.abbreviation, "BSB");
        assert_eq!(meta.attribution(), Some("BSB Publishing, LLC"));

        let meta_cached = client.get_bible(3034).await.expect("cached meta");
        assert_eq!(meta_cached.id, 3034);

        let passage = client
            .get_passage_text(3034, "JHN.3.16")
            .await
            .expect("passage");
        assert_eq!(passage.reference, "John 3:16");
    }

    #[tokio::test]
    async fn handles_204_empty_language_and_lists_languages_and_audio() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v1/bibles"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/v1/languages"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [
                    {
                        "id": "am",
                        "language": "am",
                        "localized_name": "አማርኛ",
                        "display_names": { "en": "Amharic", "am": "አማርኛ" },
                        "text_direction": "ltr"
                    }
                ],
                "next_page_token": null
            })))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/v1/audio-bibles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": [
                    {
                        "id": "audio-12",
                        "stable_id": "MN9AMY5Kw",
                        "title": "ASV Audio",
                        "bible_ids": [12],
                        "language_tag": "en",
                        "coverage": "new_testament"
                    }
                ]
            })))
            .mount(&server)
            .await;

        let client =
            YouVersionClient::with_base_url_and_cache(server.uri(), "test-key", None).expect("cli");

        let empty = client.list_bibles(&["am"], None).await.expect("204 ok");
        assert!(empty.data.is_empty());

        let langs = client.list_languages(None, None, 20).await.expect("langs");
        assert_eq!(langs.data[0].native_name(), "አማርኛ");
        assert_eq!(langs.data[0].english_name(), Some("Amharic"));

        let audio = client
            .list_audio_bibles(Some(12), None)
            .await
            .expect("audio");
        assert_eq!(audio.data[0].bible_ids, vec![12]);
    }

    #[tokio::test]
    async fn handles_rate_limit_and_votd() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v1/verse-of-the-days/42"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "day": 42,
                "passage_id": "PSA.23.1",
                "image_id": null
            })))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/v1/bibles/111"))
            .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "30"))
            .mount(&server)
            .await;

        let client =
            YouVersionClient::with_base_url_and_cache(server.uri(), "test-key", None).expect("cli");

        let votd = client.get_votd(42).await.expect("votd");
        assert_eq!(votd.passage_id, "PSA.23.1");

        let err = client.get_bible(111).await.expect_err("rate limited");
        assert!(matches!(
            err,
            YouVersionError::RateLimited {
                retry_after_secs: Some(30)
            }
        ));
    }
}
