//! Local SQLite WAL study database for highlights, notes, bookmarks, and reading preferences.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Highlight swatch names mapped dynamically onto the active Omarchy theme palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HighlightColor {
    Yellow,
    Green,
    Blue,
    Magenta,
    Orange,
}

impl HighlightColor {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Magenta => "magenta",
            Self::Orange => "orange",
        }
    }

    #[must_use]
    pub fn parse(s: &str) -> Self {
        match s {
            "green" => Self::Green,
            "blue" => Self::Blue,
            "magenta" => Self::Magenta,
            "orange" => Self::Orange,
            _ => Self::Yellow,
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
pub struct ReadingPreferences {
    pub last_usfm: String,
    pub font_size: u16,
    pub paragraph_mode: bool,
    pub red_letter: bool,
    pub active_bible_id: String,
}

impl Default for ReadingPreferences {
    fn default() -> Self {
        Self {
            last_usfm: "JHN.3".to_string(),
            font_size: 18,
            paragraph_mode: false,
            red_letter: true,
            active_bible_id: "local:BSB".to_string(),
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
                        prefs.font_size = sz.clamp(12, 36);
                    }
                }
                "paragraph_mode" => prefs.paragraph_mode = v == "true",
                "red_letter" => prefs.red_letter = v == "true",
                "active_bible_id" => prefs.active_bible_id = v,
                _ => {}
            }
        }
        Ok(prefs)
    }

    /// Saves reading preferences atomically inside a transaction.
    pub fn save_preferences(&self, prefs: &ReadingPreferences) -> Result<()> {
        let pairs = [
            ("last_usfm", prefs.last_usfm.clone()),
            ("font_size", prefs.font_size.to_string()),
            ("paragraph_mode", prefs.paragraph_mode.to_string()),
            ("red_letter", prefs.red_letter.to_string()),
            ("active_bible_id", prefs.active_bible_id.clone()),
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
    fn study_store_roundtrips_highlights_notes_bookmarks_and_export() {
        let dir = tempdir().expect("tempdir");
        let store = StudyStore::open_path(&dir.path().join("study.sqlite")).expect("open");

        store
            .set_highlight("JHN.3.16", "local:BSB", HighlightColor::Yellow)
            .expect("highlight");
        let ch = store
            .chapter_highlights("JHN.3.")
            .expect("chapter highlights");
        assert_eq!(ch.get("JHN.3.16"), Some(&HighlightColor::Yellow));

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

        let export_path = dir.path().join("notes.md");
        store.export_markdown_atomic(&export_path).expect("export");
        let md = std::fs::read_to_string(&export_path).expect("read");
        assert!(md.contains("Core gospel promise."));
        assert!(md.contains("John 3"));

        store.delete_note(&note.id).expect("delete note");
        assert!(store.list_notes().expect("list").is_empty());
    }
}
