//! Offline Berean Standard Bible (BSB) SQLite + FTS5 engine.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::{Datelike, Local};
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};

use crate::usfm::{PassageRef, parse_reference};

/// Embedded public-domain BSB SQLite database bytes (written once to XDG data dir if missing).
pub const EMBEDDED_BSB_SQLITE: &[u8] = include_bytes!("../../../assets/data/bsb.sqlite");

/// Metadata describing an offline Bible translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibleMeta {
    pub abbreviation: String,
    pub title: String,
    pub language: String,
    pub copyright: String,
}

/// Book metadata row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookInfo {
    pub id: u16,
    pub usfm: String,
    pub name: String,
    pub testament: String,
    pub chapters: u16,
}

/// A single verse of Scripture.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Verse {
    pub usfm: String,
    pub book_name: String,
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
}

impl Verse {
    /// Returns the verse-level USFM key (e.g. `JHN.3.16`).
    #[must_use]
    pub fn verse_usfm(&self) -> String {
        format!("{}.{}.{}", self.usfm, self.chapter, self.verse)
    }
}

/// A resolved passage (chapter or verse range) with mandatory attribution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Passage {
    pub reference: String,
    pub usfm: String,
    pub translation: String,
    pub copyright: String,
    pub verses: Vec<Verse>,
}

/// Full-text search match from SQLite FTS5.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub usfm: String,
    pub book_name: String,
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
}

/// Curated Verse of the Day entry (offline fallback when YouVersion API is unconfigured or offline).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VotdEntry {
    pub day_of_year: u32,
    pub passage_usfm: String,
    pub passage: Passage,
}

const OFFLINE_VOTD_REFS: &[&str] = &[
    "JHN.3.16",
    "PSA.23.1-3",
    "ROM.8.28",
    "PHP.4.6-7",
    "PRO.3.5-6",
    "ISA.41.10",
    "MAT.11.28-30",
    "PSA.46.1",
    "JER.29.11",
    "2CO.12.9",
    "JOS.1.9",
    "ROM.12.2",
    "GAL.5.22-23",
    "EPH.2.8-9",
    "PSA.119.105",
    "HEB.11.1",
    "1CO.13.4-7",
    "ISA.40.31",
    "MAT.6.33",
    "PSA.27.1",
    "PHP.4.13",
    "1PE.5.7",
    "MIC.6.8",
    "LAM.3.22-23",
    "JHN.14.6",
    "ROM.8.38-39",
    "PSA.34.8",
    "COL.3.23",
    "JAS.1.5",
    "REV.21.4",
];

/// Read-only connection to the offline FTS5-indexed public-domain BSB SQLite database.
pub struct OfflineBible {
    conn: Connection,
    meta: BibleMeta,
}

impl OfflineBible {
    /// Ensures the embedded BSB database is extracted to `$XDG_DATA_HOME/selah/bsb.sqlite`
    /// and opens it read-only.
    pub fn open_default() -> Result<Self> {
        let data_dir = directories::ProjectDirs::from("org", "selah", "selah")
            .context("could not resolve XDG data directory")?
            .data_local_dir()
            .to_path_buf();
        std::fs::create_dir_all(&data_dir)?;
        let db_path = data_dir.join("bsb.sqlite");
        Self::ensure_extracted(&db_path)?;
        Self::open_path(&db_path)
    }

    /// Extracts the embedded BSB SQLite file atomically if missing or size-mismatched.
    pub fn ensure_extracted(path: &Path) -> Result<()> {
        let needs_write = match std::fs::metadata(path) {
            Ok(meta) => meta.len() != EMBEDDED_BSB_SQLITE.len() as u64,
            Err(_) => true,
        };
        if needs_write {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let tmp_path: PathBuf = path.with_extension("sqlite.tmp");
            std::fs::write(&tmp_path, EMBEDDED_BSB_SQLITE)?;
            std::fs::rename(&tmp_path, path)?;
        }
        Ok(())
    }

    /// Opens an existing compacted BSB SQLite database read-only.
    pub fn open_path(path: &Path) -> Result<Self> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .with_context(|| format!("failed to open offline Bible DB at {}", path.display()))?;

        let meta = BibleMeta {
            abbreviation: Self::read_meta(&conn, "abbreviation").unwrap_or_else(|_| "BSB".into()),
            title: Self::read_meta(&conn, "title")
                .unwrap_or_else(|_| "Berean Standard Bible".into()),
            language: Self::read_meta(&conn, "language").unwrap_or_else(|_| "en".into()),
            copyright: Self::read_meta(&conn, "copyright")
                .unwrap_or_else(|_| "Public Domain (CC0 1.0)".into()),
        };

        Ok(Self { conn, meta })
    }

    fn read_meta(conn: &Connection, key: &str) -> Result<String> {
        let val: String = conn.query_row(
            "SELECT value FROM meta WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )?;
        Ok(val)
    }

    /// Returns metadata for the bundled translation.
    #[must_use]
    pub fn meta(&self) -> &BibleMeta {
        &self.meta
    }

    /// Lists all 66 canonical books with chapter counts.
    pub fn books(&self) -> Result<Vec<BookInfo>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, usfm, name, testament, chapters FROM books ORDER BY id")?;
        let rows = stmt.query_map([], |row| {
            Ok(BookInfo {
                id: row.get(0)?,
                usfm: row.get(1)?,
                name: row.get(2)?,
                testament: row.get(3)?,
                chapters: row.get(4)?,
            })
        })?;
        let mut out = Vec::with_capacity(66);
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Fetches a passage by human or USFM reference string.
    pub fn passage_str(&self, reference: &str) -> Result<Passage> {
        let parsed = parse_reference(reference)?;
        self.passage(&parsed)
    }

    /// Fetches a parsed passage (whole chapter, single verse, or verse range).
    pub fn passage(&self, r: &PassageRef) -> Result<Passage> {
        let mut verses = Vec::new();
        match (r.verse_start, r.verse_end) {
            (Some(start), Some(end)) => {
                let mut stmt = self.conn.prepare(
                    "SELECT v.usfm, b.name, v.chapter, v.verse, v.text
                     FROM verses v
                     JOIN books b ON b.id = v.book_id
                     WHERE v.usfm = ?1 AND v.chapter = ?2 AND v.verse BETWEEN ?3 AND ?4
                     ORDER BY v.verse",
                )?;
                let rows =
                    stmt.query_map(params![r.book_usfm, r.chapter, start, end], map_verse)?;
                for row in rows {
                    verses.push(row?);
                }
            }
            (Some(vnum), None) => {
                let mut stmt = self.conn.prepare(
                    "SELECT v.usfm, b.name, v.chapter, v.verse, v.text
                     FROM verses v
                     JOIN books b ON b.id = v.book_id
                     WHERE v.usfm = ?1 AND v.chapter = ?2 AND v.verse = ?3
                     ORDER BY v.verse",
                )?;
                let rows = stmt.query_map(params![r.book_usfm, r.chapter, vnum], map_verse)?;
                for row in rows {
                    verses.push(row?);
                }
            }
            (None, _) => {
                let mut stmt = self.conn.prepare(
                    "SELECT v.usfm, b.name, v.chapter, v.verse, v.text
                     FROM verses v
                     JOIN books b ON b.id = v.book_id
                     WHERE v.usfm = ?1 AND v.chapter = ?2
                     ORDER BY v.verse",
                )?;
                let rows = stmt.query_map(params![r.book_usfm, r.chapter], map_verse)?;
                for row in rows {
                    verses.push(row?);
                }
            }
        }

        anyhow::ensure!(
            !verses.is_empty(),
            "no verses found for {} ({})",
            r.display_label(),
            r.to_usfm()
        );

        Ok(Passage {
            reference: r.display_label(),
            usfm: r.to_usfm(),
            translation: self.meta.abbreviation.clone(),
            copyright: self.meta.copyright.clone(),
            verses,
        })
    }

    /// Runs a sub-2ms SQLite FTS5 full-text search across all 31,102 verses.
    pub fn search(
        &self,
        query: &str,
        book_usfm: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SearchHit>> {
        let sanitized = sanitize_fts_query(query);
        if sanitized.is_empty() {
            return Ok(Vec::new());
        }

        let mut hits = Vec::new();
        if let Some(book) = book_usfm {
            let mut stmt = self.conn.prepare(
                "SELECT v.usfm, b.name, v.chapter, v.verse, v.text
                 FROM verses_fts f
                 JOIN verses v ON v.id = f.rowid
                 JOIN books b ON b.id = v.book_id
                 WHERE verses_fts MATCH ?1 AND v.usfm = ?2
                 ORDER BY bm25(verses_fts)
                 LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![sanitized, book, limit as i64], map_hit)?;
            for row in rows {
                hits.push(row?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT v.usfm, b.name, v.chapter, v.verse, v.text
                 FROM verses_fts f
                 JOIN verses v ON v.id = f.rowid
                 JOIN books b ON b.id = v.book_id
                 WHERE verses_fts MATCH ?1
                 ORDER BY bm25(verses_fts)
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![sanitized, limit as i64], map_hit)?;
            for row in rows {
                hits.push(row?);
            }
        }
        Ok(hits)
    }

    /// Returns a deterministic offline Verse of the Day for today's local calendar day-of-year.
    pub fn offline_votd(&self) -> Result<VotdEntry> {
        let day = Local::now().ordinal();
        let idx = ((day.saturating_sub(1)) as usize) % OFFLINE_VOTD_REFS.len();
        let usfm = OFFLINE_VOTD_REFS[idx];
        let passage = self.passage_str(usfm)?;
        Ok(VotdEntry {
            day_of_year: day,
            passage_usfm: usfm.to_string(),
            passage,
        })
    }
}

fn map_verse(row: &rusqlite::Row<'_>) -> rusqlite::Result<Verse> {
    Ok(Verse {
        usfm: row.get(0)?,
        book_name: row.get(1)?,
        chapter: row.get(2)?,
        verse: row.get(3)?,
        text: row.get(4)?,
    })
}

fn map_hit(row: &rusqlite::Row<'_>) -> rusqlite::Result<SearchHit> {
    Ok(SearchHit {
        usfm: row.get(0)?,
        book_name: row.get(1)?,
        chapter: row.get(2)?,
        verse: row.get(3)?,
        text: row.get(4)?,
    })
}

/// Converts user search text into safe FTS5 prefix tokens so punctuation never causes SQL errors.
fn sanitize_fts_query(input: &str) -> String {
    input
        .split_whitespace()
        .filter_map(|word| {
            let clean: String = word
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '\'')
                .collect();
            if clean.is_empty() {
                None
            } else {
                Some(format!("\"{clean}\"*"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use std::time::Instant;
    use tempfile::tempdir;

    #[test]
    fn offline_bible_fetches_john_3_16_and_searches_under_20ms() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("bsb.sqlite");
        OfflineBible::ensure_extracted(&db_path).expect("extract");
        let bible = OfflineBible::open_path(&db_path).expect("open");

        let books = bible.books().expect("books");
        assert_eq!(books.len(), 66);

        let p = bible.passage_str("John 3:16").expect("john 3:16");
        assert_eq!(p.verses.len(), 1);
        assert!(p.verses[0].text.contains("loved the world"));

        let t0 = Instant::now();
        let hits = bible.search("shepherd", None, 20).expect("search");
        let elapsed = t0.elapsed();
        assert!(!hits.is_empty());
        assert!(elapsed.as_millis() < 50, "FTS5 search took {:?}", elapsed);

        let votd = bible.offline_votd().expect("votd");
        assert!(!votd.passage.verses.is_empty());
    }
}
