//! Canonical 66-book table and flexible human/USFM Scripture reference parser.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Testament classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Testament {
    Old,
    New,
}

/// Metadata for a canonical Bible book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalBook {
    pub number: u8,
    pub usfm: &'static str,
    pub name: &'static str,
    pub testament: Testament,
    pub aliases: &'static [&'static str],
}

/// Parsed Scripture reference within a single chapter (per YouVersion API rules).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassageRef {
    pub book_usfm: String,
    pub book_name: String,
    pub chapter: u16,
    pub verse_start: Option<u16>,
    pub verse_end: Option<u16>,
}

impl PassageRef {
    /// Returns the USFM identifier accepted by YouVersion Platform API v1
    /// (e.g. `JHN.3`, `JHN.3.16`, `JHN.3.16-18`).
    #[must_use]
    pub fn to_usfm(&self) -> String {
        match (self.verse_start, self.verse_end) {
            (Some(s), Some(e)) if e > s => {
                format!("{}.{}.{}-{}", self.book_usfm, self.chapter, s, e)
            }
            (Some(s), _) => format!("{}.{}.{}", self.book_usfm, self.chapter, s),
            (None, _) => format!("{}.{}", self.book_usfm, self.chapter),
        }
    }

    /// Returns a clean human-readable label (e.g. `John 3:16-18` or `Psalm 23`).
    #[must_use]
    pub fn display_label(&self) -> String {
        match (self.verse_start, self.verse_end) {
            (Some(s), Some(e)) if e > s => {
                format!("{} {}:{}-{}", self.book_name, self.chapter, s, e)
            }
            (Some(s), _) => format!("{} {}:{}", self.book_name, self.chapter, s),
            (None, _) => format!("{} {}", self.book_name, self.chapter),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UsfmError {
    #[error("empty Scripture reference")]
    Empty,
    #[error("unknown Bible book: '{0}'")]
    UnknownBook(String),
    #[error("invalid chapter or verse number in '{0}'")]
    InvalidNumbers(String),
}

/// Complete 66-book Protestant canon in canonical order with USFM 3-letter codes and common aliases.
pub const CANONICAL_BOOKS: &[CanonicalBook] = &[
    CanonicalBook {
        number: 1,
        usfm: "GEN",
        name: "Genesis",
        testament: Testament::Old,
        aliases: &["gen", "ge", "gn"],
    },
    CanonicalBook {
        number: 2,
        usfm: "EXO",
        name: "Exodus",
        testament: Testament::Old,
        aliases: &["exo", "ex", "exod"],
    },
    CanonicalBook {
        number: 3,
        usfm: "LEV",
        name: "Leviticus",
        testament: Testament::Old,
        aliases: &["lev", "le", "lv"],
    },
    CanonicalBook {
        number: 4,
        usfm: "NUM",
        name: "Numbers",
        testament: Testament::Old,
        aliases: &["num", "nu", "nm", "nb"],
    },
    CanonicalBook {
        number: 5,
        usfm: "DEU",
        name: "Deuteronomy",
        testament: Testament::Old,
        aliases: &["deu", "deut", "dt"],
    },
    CanonicalBook {
        number: 6,
        usfm: "JOS",
        name: "Joshua",
        testament: Testament::Old,
        aliases: &["jos", "josh"],
    },
    CanonicalBook {
        number: 7,
        usfm: "JDG",
        name: "Judges",
        testament: Testament::Old,
        aliases: &["jdg", "judg", "jg"],
    },
    CanonicalBook {
        number: 8,
        usfm: "RUT",
        name: "Ruth",
        testament: Testament::Old,
        aliases: &["rut", "ru", "rth"],
    },
    CanonicalBook {
        number: 9,
        usfm: "1SA",
        name: "1 Samuel",
        testament: Testament::Old,
        aliases: &["1sa", "1sam", "1 sam", "i sam", "1samuel"],
    },
    CanonicalBook {
        number: 10,
        usfm: "2SA",
        name: "2 Samuel",
        testament: Testament::Old,
        aliases: &["2sa", "2sam", "2 sam", "ii sam", "2samuel"],
    },
    CanonicalBook {
        number: 11,
        usfm: "1KI",
        name: "1 Kings",
        testament: Testament::Old,
        aliases: &["1ki", "1kgs", "1 kgs", "1 kings", "1kings"],
    },
    CanonicalBook {
        number: 12,
        usfm: "2KI",
        name: "2 Kings",
        testament: Testament::Old,
        aliases: &["2ki", "2kgs", "2 kgs", "2 kings", "2kings"],
    },
    CanonicalBook {
        number: 13,
        usfm: "1CH",
        name: "1 Chronicles",
        testament: Testament::Old,
        aliases: &["1ch", "1chr", "1 chr", "1chron"],
    },
    CanonicalBook {
        number: 14,
        usfm: "2CH",
        name: "2 Chronicles",
        testament: Testament::Old,
        aliases: &["2ch", "2chr", "2 chr", "2chron"],
    },
    CanonicalBook {
        number: 15,
        usfm: "EZR",
        name: "Ezra",
        testament: Testament::Old,
        aliases: &["ezr", "ezra"],
    },
    CanonicalBook {
        number: 16,
        usfm: "NEH",
        name: "Nehemiah",
        testament: Testament::Old,
        aliases: &["neh", "ne"],
    },
    CanonicalBook {
        number: 17,
        usfm: "EST",
        name: "Esther",
        testament: Testament::Old,
        aliases: &["est", "esth", "es"],
    },
    CanonicalBook {
        number: 18,
        usfm: "JOB",
        name: "Job",
        testament: Testament::Old,
        aliases: &["job", "jb"],
    },
    CanonicalBook {
        number: 19,
        usfm: "PSA",
        name: "Psalms",
        testament: Testament::Old,
        aliases: &["psa", "ps", "psalm", "psalms", "pss"],
    },
    CanonicalBook {
        number: 20,
        usfm: "PRO",
        name: "Proverbs",
        testament: Testament::Old,
        aliases: &["pro", "prov", "pr", "prv"],
    },
    CanonicalBook {
        number: 21,
        usfm: "ECC",
        name: "Ecclesiastes",
        testament: Testament::Old,
        aliases: &["ecc", "eccl", "eccles", "ec", "qoh"],
    },
    CanonicalBook {
        number: 22,
        usfm: "SNG",
        name: "Song of Solomon",
        testament: Testament::Old,
        aliases: &["sng", "song", "sos", "canticles", "song of songs"],
    },
    CanonicalBook {
        number: 23,
        usfm: "ISA",
        name: "Isaiah",
        testament: Testament::Old,
        aliases: &["isa", "is"],
    },
    CanonicalBook {
        number: 24,
        usfm: "JER",
        name: "Jeremiah",
        testament: Testament::Old,
        aliases: &["jer", "je", "jr"],
    },
    CanonicalBook {
        number: 25,
        usfm: "LAM",
        name: "Lamentations",
        testament: Testament::Old,
        aliases: &["lam", "la"],
    },
    CanonicalBook {
        number: 26,
        usfm: "EZK",
        name: "Ezekiel",
        testament: Testament::Old,
        aliases: &["ezk", "ezek", "eze"],
    },
    CanonicalBook {
        number: 27,
        usfm: "DAN",
        name: "Daniel",
        testament: Testament::Old,
        aliases: &["dan", "da", "dn"],
    },
    CanonicalBook {
        number: 28,
        usfm: "HOS",
        name: "Hosea",
        testament: Testament::Old,
        aliases: &["hos", "ho"],
    },
    CanonicalBook {
        number: 29,
        usfm: "JOL",
        name: "Joel",
        testament: Testament::Old,
        aliases: &["jol", "joel", "jl"],
    },
    CanonicalBook {
        number: 30,
        usfm: "AMO",
        name: "Amos",
        testament: Testament::Old,
        aliases: &["amo", "amos", "am"],
    },
    CanonicalBook {
        number: 31,
        usfm: "OBA",
        name: "Obadiah",
        testament: Testament::Old,
        aliases: &["oba", "obad", "ob"],
    },
    CanonicalBook {
        number: 32,
        usfm: "JON",
        name: "Jonah",
        testament: Testament::Old,
        aliases: &["jon", "jonah", "jnh"],
    },
    CanonicalBook {
        number: 33,
        usfm: "MIC",
        name: "Micah",
        testament: Testament::Old,
        aliases: &["mic", "mc"],
    },
    CanonicalBook {
        number: 34,
        usfm: "NAM",
        name: "Nahum",
        testament: Testament::Old,
        aliases: &["nam", "nah", "na"],
    },
    CanonicalBook {
        number: 35,
        usfm: "HAB",
        name: "Habakkuk",
        testament: Testament::Old,
        aliases: &["hab", "hb"],
    },
    CanonicalBook {
        number: 36,
        usfm: "ZEP",
        name: "Zephaniah",
        testament: Testament::Old,
        aliases: &["zep", "zeph", "zp"],
    },
    CanonicalBook {
        number: 37,
        usfm: "HAG",
        name: "Haggai",
        testament: Testament::Old,
        aliases: &["hag", "hg"],
    },
    CanonicalBook {
        number: 38,
        usfm: "ZEC",
        name: "Zechariah",
        testament: Testament::Old,
        aliases: &["zec", "zech", "zc"],
    },
    CanonicalBook {
        number: 39,
        usfm: "MAL",
        name: "Malachi",
        testament: Testament::Old,
        aliases: &["mal", "ml"],
    },
    CanonicalBook {
        number: 40,
        usfm: "MAT",
        name: "Matthew",
        testament: Testament::New,
        aliases: &["mat", "matt", "mt"],
    },
    CanonicalBook {
        number: 41,
        usfm: "MRK",
        name: "Mark",
        testament: Testament::New,
        aliases: &["mrk", "mk", "mar", "mark"],
    },
    CanonicalBook {
        number: 42,
        usfm: "LUK",
        name: "Luke",
        testament: Testament::New,
        aliases: &["luk", "lk", "luke"],
    },
    CanonicalBook {
        number: 43,
        usfm: "JHN",
        name: "John",
        testament: Testament::New,
        aliases: &["jhn", "jn", "joh", "john"],
    },
    CanonicalBook {
        number: 44,
        usfm: "ACT",
        name: "Acts",
        testament: Testament::New,
        aliases: &["act", "acts", "ac"],
    },
    CanonicalBook {
        number: 45,
        usfm: "ROM",
        name: "Romans",
        testament: Testament::New,
        aliases: &["rom", "ro", "rm"],
    },
    CanonicalBook {
        number: 46,
        usfm: "1CO",
        name: "1 Corinthians",
        testament: Testament::New,
        aliases: &["1co", "1cor", "1 cor", "1corinthians"],
    },
    CanonicalBook {
        number: 47,
        usfm: "2CO",
        name: "2 Corinthians",
        testament: Testament::New,
        aliases: &["2co", "2cor", "2 cor", "2corinthians"],
    },
    CanonicalBook {
        number: 48,
        usfm: "GAL",
        name: "Galatians",
        testament: Testament::New,
        aliases: &["gal", "ga"],
    },
    CanonicalBook {
        number: 49,
        usfm: "EPH",
        name: "Ephesians",
        testament: Testament::New,
        aliases: &["eph", "ephes"],
    },
    CanonicalBook {
        number: 50,
        usfm: "PHP",
        name: "Philippians",
        testament: Testament::New,
        aliases: &["php", "phil", "pp"],
    },
    CanonicalBook {
        number: 51,
        usfm: "COL",
        name: "Colossians",
        testament: Testament::New,
        aliases: &["col", "co"],
    },
    CanonicalBook {
        number: 52,
        usfm: "1TH",
        name: "1 Thessalonians",
        testament: Testament::New,
        aliases: &["1th", "1thess", "1 thess", "1thes"],
    },
    CanonicalBook {
        number: 53,
        usfm: "2TH",
        name: "2 Thessalonians",
        testament: Testament::New,
        aliases: &["2th", "2thess", "2 thess", "2thes"],
    },
    CanonicalBook {
        number: 54,
        usfm: "1TI",
        name: "1 Timothy",
        testament: Testament::New,
        aliases: &["1ti", "1tim", "1 tim"],
    },
    CanonicalBook {
        number: 55,
        usfm: "2TI",
        name: "2 Timothy",
        testament: Testament::New,
        aliases: &["2ti", "2tim", "2 tim"],
    },
    CanonicalBook {
        number: 56,
        usfm: "TIT",
        name: "Titus",
        testament: Testament::New,
        aliases: &["tit", "ti"],
    },
    CanonicalBook {
        number: 57,
        usfm: "PHM",
        name: "Philemon",
        testament: Testament::New,
        aliases: &["phm", "phlm", "philem"],
    },
    CanonicalBook {
        number: 58,
        usfm: "HEB",
        name: "Hebrews",
        testament: Testament::New,
        aliases: &["heb", "he"],
    },
    CanonicalBook {
        number: 59,
        usfm: "JAS",
        name: "James",
        testament: Testament::New,
        aliases: &["jas", "jam", "jm"],
    },
    CanonicalBook {
        number: 60,
        usfm: "1PE",
        name: "1 Peter",
        testament: Testament::New,
        aliases: &["1pe", "1pet", "1 pet", "1pt"],
    },
    CanonicalBook {
        number: 61,
        usfm: "2PE",
        name: "2 Peter",
        testament: Testament::New,
        aliases: &["2pe", "2pet", "2 pet", "2pt"],
    },
    CanonicalBook {
        number: 62,
        usfm: "1JN",
        name: "1 John",
        testament: Testament::New,
        aliases: &["1jn", "1jhn", "1 jn", "1 john", "1john"],
    },
    CanonicalBook {
        number: 63,
        usfm: "2JN",
        name: "2 John",
        testament: Testament::New,
        aliases: &["2jn", "2jhn", "2 jn", "2 john", "2john"],
    },
    CanonicalBook {
        number: 64,
        usfm: "3JN",
        name: "3 John",
        testament: Testament::New,
        aliases: &["3jn", "3jhn", "3 jn", "3 john", "3john"],
    },
    CanonicalBook {
        number: 65,
        usfm: "JUD",
        name: "Jude",
        testament: Testament::New,
        aliases: &["jud", "jude", "jd"],
    },
    CanonicalBook {
        number: 66,
        usfm: "REV",
        name: "Revelation",
        testament: Testament::New,
        aliases: &["rev", "re", "rv", "apoc"],
    },
];

/// Looks up a canonical book by exact USFM code, exact alias, full name, or unambiguous prefix.
#[must_use]
pub fn find_book(query: &str) -> Option<&'static CanonicalBook> {
    let norm = normalize_book_token(query);
    if norm.is_empty() {
        return None;
    }

    // 1. Exact USFM or name match
    if let Some(book) = CANONICAL_BOOKS.iter().find(|b| {
        b.usfm.eq_ignore_ascii_case(&norm)
            || normalize_book_token(b.name) == norm
            || b.aliases.iter().any(|a| normalize_book_token(a) == norm)
    }) {
        return Some(book);
    }

    // 2. Prefix match on normalized book name
    CANONICAL_BOOKS
        .iter()
        .find(|b| normalize_book_token(b.name).starts_with(&norm))
}

fn normalize_book_token(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Parses either a USFM reference (`JHN.3.16-18`, `PSA.23`) or a human reference
/// (`John 3:16-18`, `1 cor 13:4`, `ps 23`, `rom 8`).
pub fn parse_reference(input: &str) -> Result<PassageRef, UsfmError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(UsfmError::Empty);
    }

    // Handle dotted USFM notation first: e.g. JHN.3.16-18 or PSA.23
    if trimmed.contains('.') && !trimmed.contains(' ') {
        let parts: Vec<&str> = trimmed.split('.').collect();
        let book =
            find_book(parts[0]).ok_or_else(|| UsfmError::UnknownBook(parts[0].to_string()))?;
        let chapter = parts
            .get(1)
            .and_then(|c| c.parse::<u16>().ok())
            .filter(|&c| c > 0)
            .ok_or_else(|| UsfmError::InvalidNumbers(trimmed.to_string()))?;

        let (verse_start, verse_end) = match parts.get(2) {
            None => (None, None),
            Some(v) => parse_verse_range(v, trimmed)?,
        };

        return Ok(PassageRef {
            book_usfm: book.usfm.to_string(),
            book_name: book.name.to_string(),
            chapter,
            verse_start,
            verse_end,
        });
    }

    // Human-readable notation: split book prefix from trailing chapter[:verse[-end]]
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    if tokens.is_empty() {
        return Err(UsfmError::Empty);
    }

    // Find the last token that starts with a digit (or two trailing numeric tokens like "John 3 16")
    let (book_part, num_part) = if tokens.len() >= 3
        && tokens[tokens.len() - 1]
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-')
        && tokens[tokens.len() - 2].chars().all(|c| c.is_ascii_digit())
    {
        let book_str = tokens[..tokens.len() - 2].join(" ");
        let num_str = format!("{}:{}", tokens[tokens.len() - 2], tokens[tokens.len() - 1]);
        (book_str, Some(num_str))
    } else if tokens.len() >= 2
        && tokens[tokens.len() - 1]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    {
        let book_str = tokens[..tokens.len() - 1].join(" ");
        let num_str = tokens[tokens.len() - 1].to_string();
        (book_str, Some(num_str))
    } else {
        (trimmed.to_string(), None)
    };

    let book = find_book(&book_part).ok_or(UsfmError::UnknownBook(book_part))?;

    let Some(nums) = num_part else {
        // Default to chapter 1 when only a book name is entered (great for Ctrl+K jump!)
        return Ok(PassageRef {
            book_usfm: book.usfm.to_string(),
            book_name: book.name.to_string(),
            chapter: 1,
            verse_start: None,
            verse_end: None,
        });
    };

    let (chapter_str, verse_part) = match nums.split_once(':') {
        Some((c, v)) => (c, Some(v)),
        None => (nums.as_str(), None),
    };

    let chapter = chapter_str
        .parse::<u16>()
        .ok()
        .filter(|&c| c > 0)
        .ok_or_else(|| UsfmError::InvalidNumbers(trimmed.to_string()))?;

    let (verse_start, verse_end) = match verse_part {
        None => (None, None),
        Some(v) => parse_verse_range(v, trimmed)?,
    };

    Ok(PassageRef {
        book_usfm: book.usfm.to_string(),
        book_name: book.name.to_string(),
        chapter,
        verse_start,
        verse_end,
    })
}

fn parse_verse_range(v: &str, original: &str) -> Result<(Option<u16>, Option<u16>), UsfmError> {
    if let Some((s, e)) = v.split_once('-') {
        let start = s
            .parse::<u16>()
            .ok()
            .filter(|&n| n > 0)
            .ok_or_else(|| UsfmError::InvalidNumbers(original.to_string()))?;
        let end = e
            .parse::<u16>()
            .ok()
            .filter(|&n| n >= start)
            .ok_or_else(|| UsfmError::InvalidNumbers(original.to_string()))?;
        Ok((Some(start), Some(end)))
    } else {
        let start = v
            .parse::<u16>()
            .ok()
            .filter(|&n| n > 0)
            .ok_or_else(|| UsfmError::InvalidNumbers(original.to_string()))?;
        Ok((Some(start), None))
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_human_and_usfm_references() {
        let r1 = parse_reference("John 3:16-18").expect("valid ref");
        assert_eq!(r1.to_usfm(), "JHN.3.16-18");
        assert_eq!(r1.display_label(), "John 3:16-18");

        let r2 = parse_reference("1 cor 13:4").expect("valid ref");
        assert_eq!(r2.to_usfm(), "1CO.13.4");

        let r3 = parse_reference("PSA.23").expect("valid usfm");
        assert_eq!(r3.book_name, "Psalms");
        assert_eq!(r3.chapter, 23);
        assert_eq!(r3.verse_start, None);

        let r4 = parse_reference("rom 8 28").expect("space separated");
        assert_eq!(r4.to_usfm(), "ROM.8.28");

        let r5 = parse_reference("Genesis").expect("book only");
        assert_eq!(r5.to_usfm(), "GEN.1");
    }

    #[test]
    fn rejects_invalid_references() {
        assert_eq!(parse_reference(""), Err(UsfmError::Empty));
        assert!(matches!(
            parse_reference("Narnia 1:1"),
            Err(UsfmError::UnknownBook(_))
        ));
        assert!(matches!(
            parse_reference("John 3:18-16"),
            Err(UsfmError::InvalidNumbers(_))
        ));
    }
}
