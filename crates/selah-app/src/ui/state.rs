//! Shared application state and helpers for Selah v2 GTK4 UI.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use selah_core::{BookInfo, OfflineBible, Passage, ReadingPreferences, StudyStore};
use selah_omarchy::{OmarchyTheme, ThemeMode};
use selah_youversion::{ChapterBlock, ChapterDocument, VerseSpan};

pub type CallbackSlot = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyViewKind {
    Bookmarks,
    Highlights,
    Notes,
    History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePane {
    Reader,
    Study(StudyViewKind),
}

pub struct VerseRange {
    pub verse: u16,
    pub start_offset: i32,
    pub end_offset: i32,
}

pub struct AppState {
    pub bible: OfflineBible,
    pub study: StudyStore,
    pub books: Vec<BookInfo>,
    pub prefs: ReadingPreferences,
    pub theme: OmarchyTheme,
    pub current_book_idx: usize,
    pub current_chapter: u16,
    pub zen_mode: bool,
    pub sidebar_visible: bool,
    pub css_provider: gtk4::CssProvider,
    pub render_epoch: u64,
    pub active_abbrev: String,
    pub active_audio_bible_id: Option<String>,
    pub selected_verse: Option<u16>,
    pub active_pane: ActivePane,
    pub verse_ranges: Vec<VerseRange>,
    pub current_doc: Option<ChapterDocument>,
}

impl AppState {
    #[must_use]
    pub fn theme_mode(&self) -> ThemeMode {
        ThemeMode::parse(&self.prefs.theme_mode)
    }

    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.theme.effective_is_dark(self.theme_mode())
    }

    pub fn apply_css(&self) {
        let mode = self.theme_mode();
        let css = self
            .theme
            .to_gtk_css_styled(self.prefs.font_size, &self.prefs.font_family, mode);
        self.css_provider.load_from_string(&css);
        let style_mgr = adw::StyleManager::default();
        if self.theme.effective_is_dark(mode) {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
        } else {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceLight);
        }
    }

    #[must_use]
    pub fn current_book(&self) -> Option<&BookInfo> {
        self.books.get(self.current_book_idx)
    }

    #[must_use]
    pub fn current_chapter_usfm(&self) -> String {
        match self.current_book() {
            Some(b) => format!("{}.{}", b.usfm, self.current_chapter),
            None => "JHN.3".to_string(),
        }
    }

    #[must_use]
    pub fn active_yvp_id(&self) -> Option<u32> {
        self.prefs
            .active_bible_id
            .strip_prefix("yvp:")
            .and_then(|s| s.parse::<u32>().ok())
    }

    pub fn persist_prefs(&mut self) {
        self.prefs.last_usfm = self.current_chapter_usfm();
        let _ = self.study.save_preferences(&self.prefs);
    }
}

#[must_use]
pub fn pointer_cursor() -> Option<gdk::Cursor> {
    gdk::Cursor::from_name("pointer", None)
}

pub fn set_pointer(widget: &impl IsA<gtk4::Widget>) {
    if let Some(c) = pointer_cursor() {
        widget.set_cursor(Some(&c));
    }
}

pub fn clear_box(b: &gtk4::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

pub fn step_chapter(state: &Rc<RefCell<AppState>>, delta: i32) {
    let mut st = state.borrow_mut();
    let Some(book) = st.current_book().cloned() else {
        return;
    };
    if delta > 0 {
        if st.current_chapter < book.chapters {
            st.current_chapter += 1;
        } else if st.current_book_idx + 1 < st.books.len() {
            st.current_book_idx += 1;
            st.current_chapter = 1;
        }
    } else if delta < 0 {
        if st.current_chapter > 1 {
            st.current_chapter -= 1;
        } else if st.current_book_idx > 0 {
            st.current_book_idx -= 1;
            if let Some(prev_book) = st.current_book() {
                st.current_chapter = prev_book.chapters;
            }
        }
    }
    st.selected_verse = None;
    st.active_pane = ActivePane::Reader;
}

pub fn jump_to_ref(state: &Rc<RefCell<AppState>>, book_usfm: &str, chapter: u16) -> bool {
    let mut st = state.borrow_mut();
    if let Some(idx) = st.books.iter().position(|b| b.usfm == book_usfm) {
        let max_ch = st.books[idx].chapters;
        st.current_book_idx = idx;
        st.current_chapter = chapter.clamp(1, max_ch);
        st.selected_verse = None;
        st.active_pane = ActivePane::Reader;
        true
    } else {
        false
    }
}

/// Converts an offline SQLite BSB [`Passage`] into a unified [`ChapterDocument`]
/// grouped into calm, readable paragraphs (4–5 verses per paragraph for prose,
/// indented lines for Psalms/Proverbs/Song of Solomon).
#[must_use]
pub fn offline_passage_to_doc(passage: &Passage, book: &BookInfo, chapter: u16) -> ChapterDocument {
    let is_poetry = matches!(book.usfm.as_str(), "PSA" | "PRO" | "SNG" | "LAM");
    let mut blocks = Vec::new();

    if is_poetry {
        for v in &passage.verses {
            blocks.push(ChapterBlock::PoetryLine {
                indent: 1,
                spans: vec![VerseSpan {
                    verse: v.verse,
                    text: v.text.clone(),
                    red_letter: false,
                    show_number: true,
                }],
            });
        }
    } else {
        let mut current = Vec::new();
        for (idx, v) in passage.verses.iter().enumerate() {
            current.push(VerseSpan {
                verse: v.verse,
                text: v.text.clone(),
                red_letter: false,
                show_number: true,
            });
            let ends_sentence = v.text.ends_with('.')
                || v.text.ends_with('?')
                || v.text.ends_with('!')
                || v.text.ends_with('\u{201D}');
            if (current.len() >= 4 && ends_sentence)
                || current.len() >= 6
                || idx + 1 == passage.verses.len()
            {
                blocks.push(ChapterBlock::Paragraph(std::mem::take(&mut current)));
            }
        }
        if !current.is_empty() {
            blocks.push(ChapterBlock::Paragraph(current));
        }
    }

    ChapterDocument {
        book_usfm: book.usfm.clone(),
        book_name: book.name.clone(),
        chapter,
        translation_abbrev: passage.translation.clone(),
        copyright: passage.copyright.clone(),
        blocks,
    }
}

/// Shows a temporary pill toast message at the bottom of the reading overlay.
pub fn show_toast(toast_label: &gtk4::Label, message: &str) {
    toast_label.set_text(message);
    toast_label.set_visible(true);
    let lbl = toast_label.clone();
    let msg = message.to_string();
    glib::timeout_add_local_once(std::time::Duration::from_millis(1900), move || {
        if lbl.text() == msg {
            lbl.set_visible(false);
        }
    });
}
