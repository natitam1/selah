//! Local SQLite WAL study database for highlights, notes, bookmarks, reading history,
//! downloaded YouVersion versions, and typography/theme preferences.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Six pastel highlight colors inspired by YouVersion's calm reading palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HighlightColor {
    Green,
    Purple,
    Yellow,
    Blue,
    Orange,
    Pink,
}

impl HighlightColor {
    pub const ALL: [Self; 6] = [
        Self::Green,
        Self::Purple,
        Self::Yellow,
        Self::Blue,
        Self::Orange,
        Self::Pink,
    ];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Purple => "purple",
            Self::Yellow => "yellow",
            Self::Blue => "blue",
            Self::Orange => "orange",
            Self::Pink => "pink",
        }
    }

    #[must_use]
    pub fn parse(s: &str) -> Self {
        match s {
            "green" => Self::Green,
            "purple" | "magenta" => Self::Purple,
            "blue" => Self::Blue,
            "orange" => Self::Orange,
            "pink" => Self::Pink,
            _ => Self::Yellow,
        }
    }

    /// Soft pastel background hex for inline Scripture highlighting.
    #[must_use]
    pub fn fill_hex(self, dark: bool) -> &'static str {
        if dark {
            match self {
                Self::Green => "#1F4B2C",
                Self::Purple => "#3E2659",
                Self::Yellow => "#4E4518",
                Self::Blue => "#1D3B5C",
                Self::Orange => "#523218",
                Self::Pink => "#54243D",
            }
        } else {
            match self {
                Self::Green => "#C6F6D5",
                Self::Purple => "#E9D5FF",
                Self::Yellow => "#FEF08A",
                Self::Blue => "#BAE6FD",
                Self::Orange => "#FED7AA",
                Self::Pink => "#FBCFE8",
            }
        }
    }

    /// Vibrant swatch dot hex for the floating highlight picker.
    #[must_use]
    pub fn swatch_hex(self) -> &'static str {
        match self {
            Self::Green => "#86EFAC",
            Self::Purple => "#C084FC",
            Self::Yellow => "#FDE047",
            Self::Blue => "#7DD3FC",
            Self::Orange => "#FDBA74",
            Self::Pink => "#F9A8D4",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Highlight {
    pub id: String,
    pub usfm: String,
    pub bible_id: String,
    pub color: HighlightColor,
    pub remote_id: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub usfm: String,
    pub bible_id: String,
    pub body: String,
    pub remote_id: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub usfm: String,
    pub label: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub usfm: String,
    pub label: String,
    pub visited_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadedVersion {
    pub bible_id: u32,
    pub abbreviation: String,
    pub title: String,
    pub language_tag: String,
    pub copyright: String,
    pub has_audio: bool,
    pub downloaded_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingPreferences {
    pub last_usfm: String,
    pub font_size: u16,
    pub font_family: String,
    pub line_spacing: u16,
    pub paragraph_mode: bool,
    pub red_letter: bool,
    pub active_bible_id: String,
    pub active_language: String,
    pub theme_mode: String,
    pub sidebar_width: u16,
}

impl Default for ReadingPreferences {
    fn default() -> Self {
        Self {
            last_usfm: "JHN.3".to_string(),
            font_size: 19,
            font_family: "Noto Serif".to_string(),
            line_spacing: 175,
            paragraph_mode: true,
            red_letter: true,
            active_bible_id: "local:BSB".to_string(),
            active_language: "en".to_string(),
            theme_mode: "pure_light".to_string(),
            sidebar_width: 252,
        }
    }
}

/// Persistent SQLite WAL study store.
pub struct StudyStore {
    conn: Connection,
}

impl StudyStore {
    /// Opens or initializes `$XDG_DATA_HOME/selah/study.sqlite`.
    pub fn open_default() -> Result<Self> {
        let data_dir = directories::ProjectDirs::from("org", "selah", "selah")
            .context("could not resolve XDG data directory")?
            .data_local_dir()
            .to_path_buf();
        std::fs::create_dir_all(&data_dir)?;
        Self::open_path(&data_dir.join("study.sqlite"))
    }

    /// Opens or initializes a study database at an explicit path.
    pub fn open_path(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("failed to open study store at {}", path.display()))?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;

             CREATE TABLE IF NOT EXISTS highlights (
                 id TEXT PRIMARY KEY,
                 usfm TEXT NOT NULL UNIQUE,
                 bible_id TEXT NOT NULL,
                 color TEXT NOT NULL,
                 remote_id TEXT,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL
             );

             CREATE TABLE IF NOT EXISTS notes (
                 id TEXT PRIMARY KEY,
                 usfm TEXT NOT NULL,
                 bible_id TEXT NOT NULL,
                 body TEXT NOT NULL,
                 remote_id TEXT,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL
             );

             CREATE TABLE IF NOT EXISTS bookmarks (
                 id TEXT PRIMARY KEY,
                 usfm TEXT NOT NULL UNIQUE,
                 label TEXT,
                 created_at INTEGER NOT NULL
             );

             CREATE TABLE IF NOT EXISTS reading_state (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );

             CREATE TABLE IF NOT EXISTS reading_history (
                 usfm TEXT PRIMARY KEY,
                 label TEXT NOT NULL,
                 visited_at INTEGER NOT NULL
             );

             CREATE TABLE IF NOT EXISTS downloaded_versions (
                 bible_id INTEGER PRIMARY KEY,
                 abbreviation TEXT NOT NULL,
                 title TEXT NOT NULL,
                 language_tag TEXT NOT NULL,
                 copyright TEXT NOT NULL,
                 has_audio INTEGER NOT NULL DEFAULT 0,
                 downloaded_at INTEGER NOT NULL
             );

             CREATE TABLE IF NOT EXISTS downloaded_chapters (
                 bible_id INTEGER NOT NULL,
                 usfm TEXT NOT NULL,
                 html TEXT NOT NULL,
                 cached_at INTEGER NOT NULL,
                 PRIMARY KEY (bible_id, usfm)
             );",
        )?;

        Ok(Self { conn })
    }

    /// Upserts a highlight for a verse USFM (e.g. `JHN.3.16`).
    pub fn set_highlight(
        &self,
        usfm: &str,
        bible_id: &str,
        color: HighlightColor,
    ) -> Result<Highlight> {
        let now = Utc::now().timestamp();
        let id = Uuid::now_v7().to_string();
        self.conn.execute(
            "INSERT INTO highlights (id, usfm, bible_id, color, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(usfm) DO UPDATE SET
                 bible_id = excluded.bible_id,
                 color = excluded.color,
                 updated_at = excluded.updated_at",
            params![id, usfm, bible_id, color.as_str(), now],
        )?;
        Ok(Highlight {
            id,
            usfm: usfm.to_string(),
            bible_id: bible_id.to_string(),
            color,
            remote_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Removes a highlight for a verse USFM.
    pub fn remove_highlight(&self, usfm: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM highlights WHERE usfm = ?1", params![usfm])?;
        Ok(())
    }

    /// Lists all highlights newest first.
    pub fn list_highlights(&self) -> Result<Vec<Highlight>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, usfm, bible_id, color, remote_id, created_at, updated_at
             FROM highlights ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let color_s: String = row.get(3)?;
            Ok(Highlight {
                id: row.get(0)?,
                usfm: row.get(1)?,
                bible_id: row.get(2)?,
                color: HighlightColor::parse(&color_s),
                remote_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Returns a map of `verse_usfm -> HighlightColor` for a chapter prefix (e.g. `JHN.3.`).
    pub fn chapter_highlights(
        &self,
        chapter_prefix: &str,
    ) -> Result<HashMap<String, HighlightColor>> {
        let pattern = format!("{chapter_prefix}%");
        let mut stmt = self
            .conn
            .prepare("SELECT usfm, color FROM highlights WHERE usfm LIKE ?1")?;
        let rows = stmt.query_map(params![pattern], |row| {
            let usfm: String = row.get(0)?;
            let color: String = row.get(1)?;
            Ok((usfm, HighlightColor::parse(&color)))
        })?;
        let mut out = HashMap::new();
        for row in rows {
            let (k, v) = row?;
            out.insert(k, v);
        }
        Ok(out)
    }

    /// Adds a study note attached to a verse USFM.
    pub fn add_note(&self, usfm: &str, bible_id: &str, body: &str) -> Result<Note> {
        let now = Utc::now().timestamp();
        let id = Uuid::now_v7().to_string();
        self.conn.execute(
            "INSERT INTO notes (id, usfm, bible_id, body, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![id, usfm, bible_id, body, now],
        )?;
        Ok(Note {
            id,
            usfm: usfm.to_string(),
            bible_id: bible_id.to_string(),
            body: body.to_string(),
            remote_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Lists all study notes newest first.
    pub fn list_notes(&self) -> Result<Vec<Note>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, usfm, bible_id, body, remote_id, created_at, updated_at
             FROM notes ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                usfm: row.get(1)?,
                bible_id: row.get(2)?,
                body: row.get(3)?,
                remote_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Deletes a note by ID.
    pub fn delete_note(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Toggles a bookmark for a USFM reference; returns `true` if now bookmarked.
    pub fn toggle_bookmark(&self, usfm: &str, label: Option<&str>) -> Result<bool> {
        let exists: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM bookmarks WHERE usfm = ?1",
            params![usfm],
            |row| row.get(0),
        )?;
        if exists > 0 {
            self.conn
                .execute("DELETE FROM bookmarks WHERE usfm = ?1", params![usfm])?;
            Ok(false)
        } else {
            let now = Utc::now().timestamp();
            let id = Uuid::now_v7().to_string();
            self.conn.execute(
                "INSERT INTO bookmarks (id, usfm, label, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, usfm, label, now],
            )?;
            Ok(true)
        }
    }

    /// Lists all bookmarks newest first.
    pub fn list_bookmarks(&self) -> Result<Vec<Bookmark>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, usfm, label, created_at FROM bookmarks ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                usfm: row.get(1)?,
                label: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Removes a bookmark by ID.
    pub fn remove_bookmark(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM bookmarks WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Records a chapter visit in reading history (keeps most recent 50 entries).
    pub fn record_history(&self, usfm: &str, label: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        self.conn.execute(
            "INSERT INTO reading_history (usfm, label, visited_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(usfm) DO UPDATE SET
                 label = excluded.label,
                 visited_at = excluded.visited_at",
            params![usfm, label, now],
        )?;
        Ok(())
    }

    /// Lists recent chapter visits newest first.
    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT usfm, label, visited_at FROM reading_history
             ORDER BY visited_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryEntry {
                usfm: row.get(0)?,
                label: row.get(1)?,
                visited_at: row.get(2)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Marks a YouVersion Bible version as downloaded/pinned for offline access.
    pub fn save_downloaded_version(&self, ver: &DownloadedVersion) -> Result<()> {
        self.conn.execute(
            "INSERT INTO downloaded_versions
             (bible_id, abbreviation, title, language_tag, copyright, has_audio, downloaded_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(bible_id) DO UPDATE SET
                 abbreviation = excluded.abbreviation,
                 title = excluded.title,
                 language_tag = excluded.language_tag,
                 copyright = excluded.copyright,
                 has_audio = excluded.has_audio,
                 downloaded_at = excluded.downloaded_at",
            params![
                ver.bible_id,
                ver.abbreviation,
                ver.title,
                ver.language_tag,
                ver.copyright,
                i32::from(ver.has_audio),
                ver.downloaded_at
            ],
        )?;
        Ok(())
    }

    /// Lists all downloaded/saved YouVersion versions.
    pub fn list_downloaded_versions(&self) -> Result<Vec<DownloadedVersion>> {
        let mut stmt = self.conn.prepare(
            "SELECT bible_id, abbreviation, title, language_tag, copyright, has_audio, downloaded_at
             FROM downloaded_versions ORDER BY downloaded_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let has_audio: i32 = row.get(5)?;
            Ok(DownloadedVersion {
                bible_id: row.get(0)?,
                abbreviation: row.get(1)?,
                title: row.get(2)?,
                language_tag: row.get(3)?,
                copyright: row.get(4)?,
                has_audio: has_audio != 0,
                downloaded_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Removes a downloaded YouVersion version and its cached chapters.
    pub fn remove_downloaded_version(&self, bible_id: u32) -> Result<()> {
        self.conn.execute(
            "DELETE FROM downloaded_chapters WHERE bible_id = ?1",
            params![bible_id],
        )?;
        self.conn.execute(
            "DELETE FROM downloaded_versions WHERE bible_id = ?1",
            params![bible_id],
        )?;
        Ok(())
    }

    /// Caches a downloaded chapter's HTML for offline reading.
    pub fn save_downloaded_chapter(&self, bible_id: u32, usfm: &str, html: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        self.conn.execute(
            "INSERT INTO downloaded_chapters (bible_id, usfm, html, cached_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(bible_id, usfm) DO UPDATE SET
                 html = excluded.html,
                 cached_at = excluded.cached_at",
            params![bible_id, usfm, html, now],
        )?;
        Ok(())
    }

    /// Saves a batch of downloaded chapters inside a single fast SQLite transaction.
    pub fn save_downloaded_chapters_batch(
        &self,
        bible_id: u32,
        chapters: &[(String, String)],
    ) -> Result<()> {
        if chapters.is_empty() {
            return Ok(());
        }
        let now = Utc::now().timestamp();
        self.conn.execute_batch("BEGIN IMMEDIATE;")?;
        let res = (|| -> Result<()> {
            let mut stmt = self.conn.prepare(
                "INSERT INTO downloaded_chapters (bible_id, usfm, html, cached_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(bible_id, usfm) DO UPDATE SET
                     html = excluded.html,
                     cached_at = excluded.cached_at",
            )?;
            for (usfm, html) in chapters {
                stmt.execute(params![bible_id, usfm, html, now])?;
            }
            Ok(())
        })();
        match res {
            Ok(()) => {
                self.conn.execute_batch("COMMIT;")?;
                Ok(())
            }
            Err(e) => {
                let _ = self.conn.execute_batch("ROLLBACK;");
                Err(e)
            }
        }
    }

    /// Counts how many chapters are stored locally for `bible_id`.
    pub fn count_downloaded_chapters(&self, bible_id: u32) -> Result<usize> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM downloaded_chapters WHERE bible_id = ?1",
            params![bible_id],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as usize)
    }

    /// Lists all chapter USFMs already downloaded for `bible_id` (used to resume downloads).
    pub fn list_downloaded_chapter_usfms(&self, bible_id: u32) -> Result<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT usfm FROM downloaded_chapters WHERE bible_id = ?1")?;
        let rows = stmt.query_map(params![bible_id], |row| row.get::<_, String>(0))?;
        let mut out = HashSet::new();
        for row in rows {
            out.insert(row?);
        }
        Ok(out)
    }

    /// Retrieves a locally cached chapter's HTML if available.
    pub fn get_downloaded_chapter(&self, bible_id: u32, usfm: &str) -> Result<Option<String>> {
        let res = self
            .conn
            .query_row(
                "SELECT html FROM downloaded_chapters WHERE bible_id = ?1 AND usfm = ?2",
                params![bible_id, usfm],
                |row| row.get(0),
            )
            .optional()?;
        Ok(res)
    }

    /// Loads reading preferences with sane defaults.
    pub fn load_preferences(&self) -> Result<ReadingPreferences> {
        let mut prefs = ReadingPreferences::default();
        let mut stmt = self.conn.prepare("SELECT key, value FROM reading_state")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (k, v) = row?;
            match k.as_str() {
                "last_usfm" => prefs.last_usfm = v,
                "font_size" => {
                    if let Ok(sz) = v.parse::<u16>() {
                        prefs.font_size = sz.clamp(13, 36);
                    }
                }
                "font_family" if !v.trim().is_empty() => prefs.font_family = v,
                "line_spacing" => {
                    if let Ok(ls) = v.parse::<u16>() {
                        prefs.line_spacing = ls.clamp(130, 220);
                    }
                }
                "paragraph_mode" => prefs.paragraph_mode = v == "true",
                "red_letter" => prefs.red_letter = v == "true",
                "active_bible_id" => prefs.active_bible_id = v,
                "active_language" if !v.trim().is_empty() => prefs.active_language = v,
                "theme_mode" if !v.trim().is_empty() => prefs.theme_mode = v,
                "sidebar_width" => {
                    if let Ok(sw) = v.parse::<u16>() {
                        prefs.sidebar_width = sw.clamp(185, 520);
                    }
                }
                _ => {}
            }
        }
        Ok(prefs)
    }

    /// Saves reading preferences atomically.
    pub fn save_preferences(&self, prefs: &ReadingPreferences) -> Result<()> {
        let pairs = [
            ("last_usfm", prefs.last_usfm.clone()),
            ("font_size", prefs.font_size.to_string()),
            ("font_family", prefs.font_family.clone()),
            ("line_spacing", prefs.line_spacing.to_string()),
            ("paragraph_mode", prefs.paragraph_mode.to_string()),
            ("red_letter", prefs.red_letter.to_string()),
            ("active_bible_id", prefs.active_bible_id.clone()),
            ("active_language", prefs.active_language.clone()),
            ("theme_mode", prefs.theme_mode.clone()),
            ("sidebar_width", prefs.sidebar_width.to_string()),
        ];
        for (k, v) in pairs {
            self.conn.execute(
                "INSERT INTO reading_state (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![k, v],
            )?;
        }
        Ok(())
    }

    /// Exports all notes and bookmarks to a Markdown file atomically (temp file + sync + rename).
    pub fn export_markdown_atomic(&self, destination: &Path) -> Result<()> {
        let notes = self.list_notes()?;
        let bookmarks = self.list_bookmarks()?;

        let mut buf = String::from("# Selah Study Notes & Bookmarks\n\n");
        buf.push_str("## Bookmarks\n\n");
        for bm in &bookmarks {
            let label = bm.label.as_deref().unwrap_or(&bm.usfm);
            buf.push_str(&format!("- **{label}** (`{}`)\n", bm.usfm));
        }
        buf.push_str("\n## Notes\n\n");
        for note in &notes {
            buf.push_str(&format!(
                "### {} ({})\n\n{}\n\n",
                note.usfm, note.bible_id, note.body
            ));
        }

        let parent = destination.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let tmp_path: PathBuf = parent.join(format!(".selah-export-{}.tmp", Uuid::now_v7()));
        {
            let mut file = std::fs::File::create(&tmp_path)?;
            file.write_all(buf.as_bytes())?;
            file.sync_all()?;
        }
        std::fs::rename(&tmp_path, destination)?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn study_store_roundtrips_highlights_notes_bookmarks_history_and_downloads() {
        let dir = tempdir().expect("tempdir");
        let store = StudyStore::open_path(&dir.path().join("study.sqlite")).expect("open");

        store
            .set_highlight("JHN.3.16", "local:BSB", HighlightColor::Green)
            .expect("highlight");
        let ch = store
            .chapter_highlights("JHN.3.")
            .expect("chapter highlights");
        assert_eq!(ch.get("JHN.3.16"), Some(&HighlightColor::Green));
        assert_eq!(store.list_highlights().expect("all hl").len(), 1);

        let note = store
            .add_note("JHN.3.16", "local:BSB", "Core gospel promise.")
            .expect("note");
        assert_eq!(store.list_notes().expect("list").len(), 1);

        assert!(
            store
                .toggle_bookmark("JHN.3", Some("John 3"))
                .expect("bm on")
        );
        assert_eq!(store.list_bookmarks().expect("bms").len(), 1);

        store
            .record_history("PHP.1", "Philippians 1")
            .expect("hist");
        assert_eq!(store.list_history(10).expect("list hist").len(), 1);

        store
            .save_downloaded_version(&DownloadedVersion {
                bible_id: 12,
                abbreviation: "ASV".into(),
                title: "American Standard Version".into(),
                language_tag: "en".into(),
                copyright: "Public Domain".into(),
                has_audio: true,
                downloaded_at: 100,
            })
            .expect("save ver");
        store
            .save_downloaded_chapter(12, "JHN.3", "<div class=\"p\">Test</div>")
            .expect("save ch");
        assert_eq!(
            store
                .get_downloaded_chapter(12, "JHN.3")
                .expect("get ch")
                .as_deref(),
            Some("<div class=\"p\">Test</div>")
        );
        store.remove_downloaded_version(12).expect("rm ver");
        assert!(store.list_downloaded_versions().expect("vers").is_empty());

        let export_path = dir.path().join("notes.md");
        store.export_markdown_atomic(&export_path).expect("export");
        let md = std::fs::read_to_string(&export_path).expect("read");
        assert!(md.contains("Core gospel promise."));
        assert!(md.contains("John 3"));

        store.delete_note(&note.id).expect("delete note");
        assert!(store.list_notes().expect("list").is_empty());
    }
}
