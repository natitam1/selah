//! Headless CLI & agent-drivable interface for `selah` (runs with no display required).

use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::{Datelike, Local};
use clap::{Parser, Subcommand};
use selah_core::{OfflineBible, StudyStore, parse_reference};
use selah_youversion::{
    YouVersionClient, delete_app_key, load_app_key, load_app_key_with_source, save_app_key,
};

const BUNDLED_SKILL: &str = include_str!("../../../.agents/skills/selah-cli/SKILL.md");

#[derive(Debug, Parser)]
#[command(
    name = "selah",
    version,
    about = "A blazing-fast, distraction-free, native Rust Bible app for Omarchy Linux"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Launch the native GTK4 Wayland window, optionally opening a specific Scripture reference.
    Open {
        /// Optional reference (e.g. "John 3", "PSA.23", "Rom 8:28").
        reference: Option<String>,
    },
    /// Look up a Scripture passage without opening a window.
    Passage {
        /// Human or USFM reference (e.g. "John 3:16-18" or "PSA.23").
        reference: String,
        /// Optional YouVersion numeric Bible ID (e.g. 3034 for BSB, 12 for ASV). Uses offline BSB if omitted.
        #[arg(long)]
        yvp_id: Option<u32>,
        /// Output structured JSON for scripts and AI agents.
        #[arg(long)]
        json: bool,
    },
    /// List available YouVersion Bible translations across all languages.
    Translations {
        /// Optional BCP-47 language code filter (e.g. "en", "es", "fr", "am").
        #[arg(long)]
        lang: Option<String>,
        /// Optional case-insensitive title or abbreviation filter.
        #[arg(long)]
        query: Option<String>,
        /// Include all available versions regardless of current license state.
        #[arg(long)]
        all: bool,
        /// Output structured JSON.
        #[arg(long)]
        json: bool,
    },
    /// Instant full-text search across the offline BSB FTS5 index (<2ms).
    Search {
        /// Search query string.
        query: String,
        /// Optional book filter (USFM code or name, e.g. "JHN" or "Psalms").
        #[arg(long)]
        book: Option<String>,
        /// Maximum number of matches to return.
        #[arg(long, default_value_t = 15)]
        limit: usize,
        /// Output structured JSON.
        #[arg(long)]
        json: bool,
    },
    /// Show today's Verse of the Day (uses YouVersion API when available, otherwise offline calendar).
    Votd {
        /// Optional YouVersion numeric Bible ID to fetch the VOTD text in.
        #[arg(long)]
        yvp_id: Option<u32>,
        /// Output structured JSON.
        #[arg(long)]
        json: bool,
    },
    /// List all 66 canonical books in the offline Bible.
    Books {
        /// Output structured JSON.
        #[arg(long)]
        json: bool,
    },
    /// Manage the optional YouVersion Platform App Key override stored in Linux Secret Service.
    Key {
        #[command(subcommand)]
        action: KeyAction,
    },
    /// Export local study notes and bookmarks to Markdown atomically.
    Export {
        /// Destination Markdown file path.
        path: PathBuf,
    },
    /// Install the bundled `selah-cli` agent skill into `~/.agents/skills/selah-cli/`.
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },
}

#[derive(Debug, Subcommand)]
pub enum KeyAction {
    /// Store your YouVersion Platform App Key override in the OS keyring.
    Set { app_key: String },
    /// Check whether a YouVersion Platform App Key is active and show its source.
    Status,
    /// Remove the stored YouVersion Platform App Key override from the OS keyring.
    Clear,
}

#[derive(Debug, Subcommand)]
pub enum SkillAction {
    /// Install the bundled `selah-cli` SKILL.md for local coding agents.
    Install,
}

pub async fn run_headless(cmd: Command) -> Result<()> {
    match cmd {
        Command::Open { .. } => Ok(()),
        Command::Passage {
            reference,
            yvp_id,
            json,
        } => {
            if let Some(bible_id) = yvp_id {
                let key = load_app_key().await.context(
                    "no YouVersion App Key configured; run `selah key set <KEY>` or set YVP_APP_KEY",
                )?;
                let client = YouVersionClient::new(key)?;
                let parsed = parse_reference(&reference)?;
                let meta = client.get_bible(bible_id).await?;
                let passage = client.get_passage_text(bible_id, &parsed.to_usfm()).await?;
                let attribution = meta.attribution_or_fallback();
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "source": "youversion",
                            "bible_id": bible_id,
                            "translation": meta.abbreviation,
                            "title": meta.display_title(),
                            "language": meta.language_tag,
                            "reference": passage.reference,
                            "usfm": passage.id,
                            "content": passage.content,
                            "copyright": attribution,
                        }))?
                    );
                } else {
                    println!("{} ({})\n", passage.reference, meta.abbreviation);
                    println!("{}\n", passage.content.trim());
                    println!("— {attribution}");
                }
            } else {
                let bible = OfflineBible::open_default()?;
                let passage = bible.passage_str(&reference)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&passage)?);
                } else {
                    println!("{} ({})\n", passage.reference, passage.translation);
                    for v in &passage.verses {
                        println!("{} {}", v.verse, v.text);
                    }
                    println!("\n— {}", passage.copyright);
                }
            }
            Ok(())
        }
        Command::Translations {
            lang,
            query,
            all,
            json,
        } => {
            let key = load_app_key().await.context(
                "no YouVersion App Key configured; run `selah key set <KEY>` or set YVP_APP_KEY",
            )?;
            let client = YouVersionClient::new(key)?;
            let mut items = client.list_all_bibles(all).await?;

            if let Some(lang_filter) = lang.as_deref() {
                let lf = lang_filter.trim().to_ascii_lowercase();
                items.retain(|b| b.lang().to_ascii_lowercase().starts_with(&lf));
            }
            if let Some(q) = query.as_deref() {
                let ql = q.trim().to_ascii_lowercase();
                items.retain(|b| {
                    b.display_title().to_ascii_lowercase().contains(&ql)
                        || b.abbreviation.to_ascii_lowercase().contains(&ql)
                        || b.lang().to_ascii_lowercase().contains(&ql)
                });
            }

            if json {
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else if items.is_empty() {
                println!("No YouVersion translations matched your filter.");
            } else {
                for b in &items {
                    println!(
                        "{:>5}  {:<10} {:<8} {}",
                        b.id,
                        b.display_abbrev(),
                        b.lang(),
                        b.display_title()
                    );
                }
                println!("\n{} translation(s) available.", items.len());
            }
            Ok(())
        }
        Command::Search {
            query,
            book,
            limit,
            json,
        } => {
            let bible = OfflineBible::open_default()?;
            let book_usfm = book
                .as_deref()
                .and_then(|b| selah_core::usfm::find_book(b).map(|c| c.usfm));
            let hits = bible.search(&query, book_usfm, limit)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&hits)?);
            } else if hits.is_empty() {
                println!("No verses matched \"{query}\".");
            } else {
                for hit in hits {
                    println!(
                        "{} {}:{} — {}",
                        hit.book_name, hit.chapter, hit.verse, hit.text
                    );
                }
            }
            Ok(())
        }
        Command::Votd { yvp_id, json } => {
            let bible = OfflineBible::open_default()?;
            let key_opt = load_app_key().await;

            // If a specific YouVersion Bible ID was requested, fetch text from YouVersion directly.
            if let (Some(bible_id), Some(key)) = (yvp_id, key_opt.as_deref()) {
                let client = YouVersionClient::new(key)?;
                let yv = client.get_votd(Local::now().ordinal()).await?;
                let meta = client.get_bible(bible_id).await?;
                let passage = client.get_passage_text(bible_id, &yv.passage_id).await?;
                let attribution = meta.attribution_or_fallback();
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "source": "youversion",
                            "day_of_year": yv.day,
                            "passage_usfm": yv.passage_id,
                            "bible_id": bible_id,
                            "translation": meta.abbreviation,
                            "reference": passage.reference,
                            "content": passage.content,
                            "copyright": attribution,
                        }))?
                    );
                } else {
                    println!(
                        "Verse of the Day (Day {}) — {} ({})\n",
                        yv.day, passage.reference, meta.abbreviation
                    );
                    println!("{}\n", passage.content.trim());
                    println!("— {attribution}");
                }
                return Ok(());
            }

            // Otherwise prefer live YouVersion VOTD reference rendered in instant offline BSB.
            let entry = if let Some(key) = key_opt
                && let Ok(client) = YouVersionClient::new(key)
                && let Ok(yv) = client.get_votd(Local::now().ordinal()).await
                && let Ok(passage) = bible.passage_str(&yv.passage_id)
            {
                selah_core::VotdEntry {
                    day_of_year: yv.day,
                    passage_usfm: yv.passage_id,
                    passage,
                }
            } else {
                bible.offline_votd()?
            };

            if json {
                println!("{}", serde_json::to_string_pretty(&entry)?);
            } else {
                println!(
                    "Verse of the Day (Day {}) — {} ({})\n",
                    entry.day_of_year, entry.passage.reference, entry.passage.translation
                );
                for v in &entry.passage.verses {
                    println!("{} {}", v.verse, v.text);
                }
                println!("\n— {}", entry.passage.copyright);
            }
            Ok(())
        }
        Command::Books { json } => {
            let bible = OfflineBible::open_default()?;
            let books = bible.books()?;
            if json {
                println!("{}", serde_json::to_string_pretty(&books)?);
            } else {
                for b in books {
                    println!(
                        "{:>2}. {:<4} {:<20} ({} ch, {})",
                        b.id, b.usfm, b.name, b.chapters, b.testament
                    );
                }
            }
            Ok(())
        }
        Command::Key { action } => match action {
            KeyAction::Set { app_key } => {
                save_app_key(&app_key).await?;
                println!("Saved YouVersion Platform App Key securely in Linux Secret Service.");
                Ok(())
            }
            KeyAction::Status => {
                match load_app_key_with_source().await {
                    Some((_, src)) => {
                        println!("YouVersion Platform App Key: active ({}).", src.label());
                    }
                    None => {
                        println!("YouVersion Platform App Key: not configured (using offline BSB).")
                    }
                }
                Ok(())
            }
            KeyAction::Clear => {
                delete_app_key().await?;
                println!("Removed YouVersion Platform App Key override from Linux Secret Service.");
                Ok(())
            }
        },
        Command::Export { path } => {
            let store = StudyStore::open_default()?;
            store.export_markdown_atomic(&path)?;
            println!("Exported study notes & bookmarks to {}", path.display());
            Ok(())
        }
        Command::Skill { action } => match action {
            SkillAction::Install => {
                let home = std::env::var("HOME").context("HOME not set")?;
                let dst_dir = PathBuf::from(home).join(".agents/skills/selah-cli");
                std::fs::create_dir_all(&dst_dir)?;
                let dst_file = dst_dir.join("SKILL.md");
                std::fs::write(&dst_file, BUNDLED_SKILL)?;
                println!("Installed selah-cli agent skill to {}", dst_file.display());
                Ok(())
            }
        },
    }
}
