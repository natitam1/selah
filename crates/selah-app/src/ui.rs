//! Native GTK4 + libadwaita Wayland GUI for `selah` with live Omarchy theme & Hyprland sync.

use std::cell::RefCell;
use std::rc::Rc;

use anyhow::Result;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::{
    BookInfo, HighlightColor, OfflineBible, Passage, ReadingPreferences, StudyStore,
    parse_reference,
};
use selah_omarchy::{OmarchyTheme, spawn_live_watcher};

const APP_ID: &str = "org.selah.Bible";

struct AppState {
    bible: OfflineBible,
    study: StudyStore,
    books: Vec<BookInfo>,
    prefs: ReadingPreferences,
    theme: OmarchyTheme,
    current_book_idx: usize,
    current_chapter: u16,
    zen_mode: bool,
    sidebar_visible: bool,
    css_provider: gtk4::CssProvider,
}

impl AppState {
    fn apply_css(&self) {
        let css = self.theme.to_gtk_css(self.prefs.font_size);
        self.css_provider.load_from_string(&css);
        let style_mgr = adw::StyleManager::default();
        if self.theme.is_light {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceLight);
        } else {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
        }
    }

    fn current_book(&self) -> Option<&BookInfo> {
        self.books.get(self.current_book_idx)
    }

    fn current_chapter_usfm(&self) -> String {
        match self.current_book() {
            Some(b) => format!("{}.{}", b.usfm, self.current_chapter),
            None => "JHN.3".to_string(),
        }
    }

    fn persist_prefs(&mut self) {
        self.prefs.last_usfm = self.current_chapter_usfm();
        let _ = self.study.save_preferences(&self.prefs);
    }
}

pub fn run_gui(initial_ref: Option<String>) -> Result<()> {
    glib::set_prgname(Some("selah"));
    glib::set_application_name("Selah");

    let app = adw::Application::builder().application_id(APP_ID).build();

    let initial_ref = Rc::new(initial_ref);
    app.connect_activate(move |app| {
        if let Err(err) = build_window(app, initial_ref.as_deref()) {
            tracing::error!("failed to build selah window: {err:#}");
        }
    });

    // Pass empty args so clap-parsed flags don't confuse GTK's option parser.
    let empty_args: Vec<String> = Vec::new();
    app.run_with_args(&empty_args);
    Ok(())
}

fn build_window(app: &adw::Application, initial_ref: Option<&str>) -> Result<()> {
    let bible = OfflineBible::open_default()?;
    let study = StudyStore::open_default()?;
    let books = bible.books()?;
    let prefs = study.load_preferences().unwrap_or_default();
    let theme = OmarchyTheme::load_live();

    let start_str = initial_ref.unwrap_or(&prefs.last_usfm);
    let parsed_start = parse_reference(start_str).ok();
    let (start_book_idx, start_chapter) = parsed_start
        .and_then(|r| {
            books
                .iter()
                .position(|b| b.usfm == r.book_usfm)
                .map(|idx| (idx, r.chapter.clamp(1, books[idx].chapters)))
        })
        .unwrap_or((42, 3)); // John 3 default

    let css_provider = gtk4::CssProvider::new();
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &css_provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let state = Rc::new(RefCell::new(AppState {
        bible,
        study,
        books,
        prefs,
        theme,
        current_book_idx: start_book_idx,
        current_chapter: start_chapter,
        zen_mode: false,
        sidebar_visible: true,
        css_provider,
    }));
    state.borrow().apply_css();

    // Main Window
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Selah")
        .icon_name("selah")
        .default_width(1060)
        .default_height(740)
        .build();

    let root_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);

    // Top Header Bar
    let topbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    topbar.add_css_class("selah-topbar");
    topbar.set_margin_start(10);
    topbar.set_margin_end(10);
    topbar.set_margin_top(6);
    topbar.set_margin_bottom(6);

    let sidebar_btn = gtk4::Button::from_icon_name("sidebar-show-symbolic");
    sidebar_btn.set_tooltip_text(Some("Toggle Sidebar (Ctrl+B)"));
    sidebar_btn.add_css_class("flat");

    let prev_btn = gtk4::Button::from_icon_name("go-previous-symbolic");
    prev_btn.set_tooltip_text(Some("Previous Chapter ([)"));
    prev_btn.add_css_class("flat");

    let jump_btn = gtk4::Button::with_label("John 3 ▾");
    jump_btn.add_css_class("selah-pill");
    jump_btn.set_tooltip_text(Some("Jump to Reference (Ctrl+K or g)"));

    let next_btn = gtk4::Button::from_icon_name("go-next-symbolic");
    next_btn.set_tooltip_text(Some("Next Chapter (])"));
    next_btn.add_css_class("flat");

    let spacer_left = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer_left.set_hexpand(true);

    let search_entry = gtk4::SearchEntry::new();
    search_entry.set_placeholder_text(Some("Search Scripture (/) or jump (John 3:16)…"));
    search_entry.set_width_chars(30);

    let spacer_right = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer_right.set_hexpand(true);

    let translation_label = gtk4::Label::new(Some("BSB"));
    translation_label.add_css_class("selah-pill");
    translation_label.set_tooltip_text(Some("Active Translation (Offline Public-Domain BSB)"));

    let font_down_btn = gtk4::Button::with_label("A-");
    font_down_btn.add_css_class("flat");
    font_down_btn.set_tooltip_text(Some("Smaller Text (Ctrl+-)"));

    let font_up_btn = gtk4::Button::with_label("A+");
    font_up_btn.add_css_class("flat");
    font_up_btn.set_tooltip_text(Some("Larger Text (Ctrl++)"));

    let layout_btn = gtk4::Button::with_label("¶");
    layout_btn.add_css_class("flat");
    layout_btn.set_tooltip_text(Some("Toggle Paragraph / Verse-per-line Mode"));

    let zen_btn = gtk4::Button::from_icon_name("view-fullscreen-symbolic");
    zen_btn.add_css_class("flat");
    zen_btn.set_tooltip_text(Some("Zen Focus Mode (z)"));

    let help_btn = gtk4::Button::with_label("?");
    help_btn.add_css_class("flat");
    help_btn.set_tooltip_text(Some("Keyboard Shortcuts (?)"));

    let brand_icon = gtk4::Image::from_icon_name("selah");
    brand_icon.set_pixel_size(22);
    brand_icon.set_tooltip_text(Some("Selah"));

    topbar.append(&brand_icon);
    topbar.append(&sidebar_btn);
    topbar.append(&prev_btn);
    topbar.append(&jump_btn);
    topbar.append(&next_btn);
    topbar.append(&spacer_left);
    topbar.append(&search_entry);
    topbar.append(&spacer_right);
    topbar.append(&translation_label);
    topbar.append(&font_down_btn);
    topbar.append(&font_up_btn);
    topbar.append(&layout_btn);
    topbar.append(&zen_btn);
    topbar.append(&help_btn);

    // Main Split Area: Left Sidebar + Right Scripture Canvas
    let body_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    body_box.set_vexpand(true);

    // Sidebar
    let sidebar_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    sidebar_box.add_css_class("selah-sidebar");
    sidebar_box.set_width_request(236);

    let sidebar_header = gtk4::Label::new(Some("BOOKS"));
    sidebar_header.add_css_class("selah-muted");
    sidebar_header.set_halign(gtk4::Align::Start);
    sidebar_header.set_margin_start(14);
    sidebar_header.set_margin_top(12);
    sidebar_header.set_margin_bottom(4);
    sidebar_box.append(&sidebar_header);

    let books_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let books_list = gtk4::ListBox::new();
    books_list.set_selection_mode(gtk4::SelectionMode::Single);

    for book in &state.borrow().books {
        let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        row_box.set_margin_start(10);
        row_box.set_margin_end(10);
        row_box.set_margin_top(5);
        row_box.set_margin_bottom(5);
        let lbl = gtk4::Label::new(Some(&book.name));
        lbl.set_halign(gtk4::Align::Start);
        lbl.set_hexpand(true);
        let ch_lbl = gtk4::Label::new(Some(&book.chapters.to_string()));
        ch_lbl.add_css_class("selah-muted");
        row_box.append(&lbl);
        row_box.append(&ch_lbl);
        books_list.append(&row_box);
    }
    books_scroll.set_child(Some(&books_list));
    sidebar_box.append(&books_scroll);

    // Right Canvas (Scripture + Search Results Stack)
    let content_stack = gtk4::Stack::new();
    content_stack.set_hexpand(true);
    content_stack.set_vexpand(true);

    let reading_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .build();

    let reading_clamp = adw::Clamp::builder()
        .maximum_size(720)
        .tightening_threshold(560)
        .build();
    let reading_container = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    reading_container.set_margin_top(36);
    reading_container.set_margin_bottom(64);
    reading_container.set_margin_start(28);
    reading_container.set_margin_end(28);
    reading_clamp.set_child(Some(&reading_container));
    reading_scroll.set_child(Some(&reading_clamp));

    let search_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .build();
    let search_clamp = adw::Clamp::builder().maximum_size(740).build();
    let search_results_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    search_results_box.set_margin_top(24);
    search_results_box.set_margin_bottom(48);
    search_results_box.set_margin_start(24);
    search_results_box.set_margin_end(24);
    search_clamp.set_child(Some(&search_results_box));
    search_scroll.set_child(Some(&search_clamp));

    content_stack.add_named(&reading_scroll, Some("reading"));
    content_stack.add_named(&search_scroll, Some("search"));
    content_stack.set_visible_child_name("reading");

    body_box.append(&sidebar_box);
    body_box.append(&content_stack);

    root_box.append(&topbar);
    root_box.append(&body_box);
    window.set_content(Some(&root_box));

    // Shared render helper
    let render_chapter: Rc<dyn Fn()> = {
        let state = Rc::clone(&state);
        let reading_container = reading_container.clone();
        let jump_btn = jump_btn.clone();
        let reading_scroll = reading_scroll.clone();
        let window = window.clone();

        Rc::new(move || {
            clear_box(&reading_container);

            let (passage, highlights, paragraph_mode, book_name, chapter, total_chapters, theme) = {
                let mut st = state.borrow_mut();
                st.persist_prefs();
                let Some(book) = st.current_book().cloned() else {
                    return;
                };
                let ch = st.current_chapter;
                let usfm_ref = format!("{}.{}", book.usfm, ch);
                let Ok(passage) = st.bible.passage_str(&usfm_ref) else {
                    return;
                };
                let hl = st
                    .study
                    .chapter_highlights(&format!("{}.{}.", book.usfm, ch))
                    .unwrap_or_default();
                (
                    passage,
                    hl,
                    st.prefs.paragraph_mode,
                    book.name,
                    ch,
                    book.chapters,
                    st.theme.clone(),
                )
            };

            jump_btn.set_label(&format!("{book_name} {chapter} ▾"));
            window.set_title(Some(&format!("{book_name} {chapter} — Selah")));

            // Chapter header
            let title_lbl = gtk4::Label::new(Some(&format!("{book_name} {chapter}")));
            title_lbl.add_css_class("selah-chapter-title");
            title_lbl.set_halign(gtk4::Align::Start);
            title_lbl.set_margin_bottom(8);
            reading_container.append(&title_lbl);

            // Chapter quick-strip pills if chapter count <= 50 or nearby window
            let ch_strip = gtk4::FlowBox::new();
            ch_strip.set_selection_mode(gtk4::SelectionMode::None);
            ch_strip.set_max_children_per_line(18);
            ch_strip.set_column_spacing(4);
            ch_strip.set_row_spacing(4);
            ch_strip.set_margin_bottom(14);
            let start_c = chapter.saturating_sub(6).max(1);
            let end_c = (start_c + 12).min(total_chapters);
            for c in start_c..=end_c {
                let b = gtk4::Button::with_label(&c.to_string());
                if c == chapter {
                    b.add_css_class("selah-accent-btn");
                } else {
                    b.add_css_class("flat");
                }
                let state_c = Rc::clone(&state);
                let container_c = reading_container.clone();
                let jump_c = jump_btn.clone();
                let scroll_c = reading_scroll.clone();
                let win_c = window.clone();
                b.connect_clicked(move |_| {
                    state_c.borrow_mut().current_chapter = c;
                    render_chapter_once(&state_c, &container_c, &jump_c, &scroll_c, &win_c);
                });
                ch_strip.append(&b);
            }
            reading_container.append(&ch_strip);

            // Render verses
            render_verses_into(
                &state,
                &reading_container,
                &passage,
                &highlights,
                paragraph_mode,
                &theme,
                &jump_btn,
                &reading_scroll,
                &window,
            );

            // Required attribution footer
            let attr = gtk4::Label::new(Some(&passage.copyright));
            attr.add_css_class("selah-muted");
            attr.set_wrap(true);
            attr.set_halign(gtk4::Align::Start);
            attr.set_margin_top(28);
            reading_container.append(&attr);

            // Scroll back to top of chapter
            reading_scroll.vadjustment().set_value(0.0);
        })
    };

    render_chapter();

    // Wire sidebar book selection
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        let content_stack = content_stack.clone();
        books_list.connect_row_activated(move |_, row| {
            let idx = row.index();
            if idx >= 0 {
                let mut st = state.borrow_mut();
                st.current_book_idx = idx as usize;
                st.current_chapter = 1;
            }
            content_stack.set_visible_child_name("reading");
            render();
        });
    }

    // Wire prev/next chapter
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        prev_btn.connect_clicked(move |_| {
            step_chapter(&state, -1);
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        next_btn.connect_clicked(move |_| {
            step_chapter(&state, 1);
            render();
        });
    }

    // Wire sidebar toggle
    {
        let state = Rc::clone(&state);
        let sidebar_box = sidebar_box.clone();
        sidebar_btn.connect_clicked(move |_| {
            let mut st = state.borrow_mut();
            st.sidebar_visible = !st.sidebar_visible;
            sidebar_box.set_visible(st.sidebar_visible);
        });
    }

    // Wire font size buttons
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        font_down_btn.connect_clicked(move |_| {
            {
                let mut st = state.borrow_mut();
                st.prefs.font_size = st.prefs.font_size.saturating_sub(2).max(12);
                st.apply_css();
                st.persist_prefs();
            }
            render();
        });
    }
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        font_up_btn.connect_clicked(move |_| {
            {
                let mut st = state.borrow_mut();
                st.prefs.font_size = (st.prefs.font_size + 2).min(34);
                st.apply_css();
                st.persist_prefs();
            }
            render();
        });
    }

    // Wire paragraph vs verse-per-line mode
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        layout_btn.connect_clicked(move |_| {
            {
                let mut st = state.borrow_mut();
                st.prefs.paragraph_mode = !st.prefs.paragraph_mode;
                st.persist_prefs();
            }
            render();
        });
    }

    // Wire Zen mode
    {
        let state = Rc::clone(&state);
        let sidebar_box = sidebar_box.clone();
        zen_btn.connect_clicked(move |_| {
            let mut st = state.borrow_mut();
            st.zen_mode = !st.zen_mode;
            sidebar_box.set_visible(!st.zen_mode && st.sidebar_visible);
        });
    }

    // Wire Shortcuts help dialog
    {
        let window = window.clone();
        help_btn.connect_clicked(move |_| {
            show_shortcuts_dialog(&window);
        });
    }

    // Wire Jump button -> focus search entry
    {
        let search_entry = search_entry.clone();
        jump_btn.connect_clicked(move |_| {
            search_entry.grab_focus();
        });
    }

    // Wire instant FTS5 search & reference jump
    {
        let state = Rc::clone(&state);
        let content_stack = content_stack.clone();
        let search_results_box = search_results_box.clone();
        let render = Rc::clone(&render_chapter);

        search_entry.connect_search_changed(move |entry| {
            let q = entry.text().trim().to_string();
            if q.is_empty() {
                content_stack.set_visible_child_name("reading");
                return;
            }
            clear_box(&search_results_box);

            // If query parses as a direct Scripture reference, offer a top 1-click jump card.
            if let Ok(parsed) = parse_reference(&q) {
                let btn =
                    gtk4::Button::with_label(&format!("Jump to {} →", parsed.display_label()));
                btn.add_css_class("selah-accent-btn");
                let st_j = Rc::clone(&state);
                let cs_j = content_stack.clone();
                let r_j = Rc::clone(&render);
                let entry_j = entry.clone();
                btn.connect_clicked(move |_| {
                    if jump_to_ref(&st_j, &parsed.book_usfm, parsed.chapter) {
                        entry_j.set_text("");
                        cs_j.set_visible_child_name("reading");
                        r_j();
                    }
                });
                search_results_box.append(&btn);
            }

            let hits = state
                .borrow()
                .bible
                .search(&q, None, 25)
                .unwrap_or_default();
            let count_lbl = gtk4::Label::new(Some(&format!("{} matches in BSB", hits.len())));
            count_lbl.add_css_class("selah-muted");
            count_lbl.set_halign(gtk4::Align::Start);
            search_results_box.append(&count_lbl);

            for hit in hits {
                let card = gtk4::Button::new();
                card.add_css_class("selah-card");
                let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
                let ref_lbl = gtk4::Label::new(Some(&format!(
                    "{} {}:{}",
                    hit.book_name, hit.chapter, hit.verse
                )));
                ref_lbl.set_halign(gtk4::Align::Start);
                ref_lbl.add_css_class("selah-muted");
                let txt_lbl = gtk4::Label::new(Some(&hit.text));
                txt_lbl.set_wrap(true);
                txt_lbl.set_halign(gtk4::Align::Start);
                txt_lbl.set_xalign(0.0);
                vbox.append(&ref_lbl);
                vbox.append(&txt_lbl);
                card.set_child(Some(&vbox));

                let st_h = Rc::clone(&state);
                let cs_h = content_stack.clone();
                let r_h = Rc::clone(&render);
                let entry_h = entry.clone();
                let usfm = hit.usfm.clone();
                let ch = hit.chapter;
                card.connect_clicked(move |_| {
                    if jump_to_ref(&st_h, &usfm, ch) {
                        entry_h.set_text("");
                        cs_h.set_visible_child_name("reading");
                        r_h();
                    }
                });
                search_results_box.append(&card);
            }

            content_stack.set_visible_child_name("search");
        });
    }

    // Pressing Enter in search entry jumps immediately if it's a valid reference
    {
        let state = Rc::clone(&state);
        let content_stack = content_stack.clone();
        let render = Rc::clone(&render_chapter);
        search_entry.connect_activate(move |entry| {
            let q = entry.text().trim().to_string();
            if let Ok(parsed) = parse_reference(&q)
                && jump_to_ref(&state, &parsed.book_usfm, parsed.chapter)
            {
                entry.set_text("");
                content_stack.set_visible_child_name("reading");
                render();
            }
        });
    }

    // Keyboard-first shortcuts (automatically yields single-key shortcuts when SearchEntry has focus!)
    let key_ctrl = gtk4::EventControllerKey::new();
    {
        let state = Rc::clone(&state);
        let render = Rc::clone(&render_chapter);
        let search_entry = search_entry.clone();
        let sidebar_box = sidebar_box.clone();
        let reading_scroll = reading_scroll.clone();
        let content_stack = content_stack.clone();
        let window_ref = window.clone();

        key_ctrl.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            let typing = search_entry.has_focus();

            if key == gdk::Key::Escape {
                if typing || content_stack.visible_child_name().as_deref() == Some("search") {
                    search_entry.set_text("");
                    content_stack.set_visible_child_name("reading");
                    reading_scroll.grab_focus();
                    return glib::Propagation::Stop;
                }
                return glib::Propagation::Proceed;
            }

            if ctrl {
                match key {
                    gdk::Key::k | gdk::Key::K => {
                        search_entry.grab_focus();
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::b | gdk::Key::B => {
                        let mut st = state.borrow_mut();
                        st.sidebar_visible = !st.sidebar_visible;
                        sidebar_box.set_visible(st.sidebar_visible);
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::q | gdk::Key::Q => {
                        window_ref.close();
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::plus | gdk::Key::equal => {
                        {
                            let mut st = state.borrow_mut();
                            st.prefs.font_size = (st.prefs.font_size + 2).min(34);
                            st.apply_css();
                            st.persist_prefs();
                        }
                        render();
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::minus => {
                        {
                            let mut st = state.borrow_mut();
                            st.prefs.font_size = st.prefs.font_size.saturating_sub(2).max(12);
                            st.apply_css();
                            st.persist_prefs();
                        }
                        render();
                        return glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }

            if typing {
                return glib::Propagation::Proceed;
            }

            match key {
                gdk::Key::slash | gdk::Key::g => {
                    search_entry.grab_focus();
                    glib::Propagation::Stop
                }
                gdk::Key::bracketleft => {
                    step_chapter(&state, -1);
                    render();
                    glib::Propagation::Stop
                }
                gdk::Key::bracketright => {
                    step_chapter(&state, 1);
                    render();
                    glib::Propagation::Stop
                }
                gdk::Key::j => {
                    let adj = reading_scroll.vadjustment();
                    adj.set_value((adj.value() + 90.0).min(adj.upper()));
                    glib::Propagation::Stop
                }
                gdk::Key::k => {
                    let adj = reading_scroll.vadjustment();
                    adj.set_value((adj.value() - 90.0).max(0.0));
                    glib::Propagation::Stop
                }
                gdk::Key::z => {
                    let mut st = state.borrow_mut();
                    st.zen_mode = !st.zen_mode;
                    sidebar_box.set_visible(!st.zen_mode && st.sidebar_visible);
                    glib::Propagation::Stop
                }
                gdk::Key::question => {
                    show_shortcuts_dialog(&window_ref);
                    glib::Propagation::Stop
                }
                gdk::Key::q => {
                    window_ref.close();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
    }
    window.add_controller(key_ctrl);

    // Live Omarchy theme & Hyprland rounding watcher (event-driven via background Tokio runtime)
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<OmarchyTheme>();
    std::thread::spawn(move || {
        if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            rt.block_on(async move {
                spawn_live_watcher(tx);
                std::future::pending::<()>().await;
            });
        }
    });

    {
        let state = Rc::clone(&state);
        glib::MainContext::default().spawn_local(async move {
            while let Some(new_theme) = rx.recv().await {
                let mut st = state.borrow_mut();
                if st.theme != new_theme {
                    st.theme = new_theme;
                    st.apply_css();
                }
            }
        });
    }

    window.present();
    Ok(())
}

fn render_chapter_once(
    state: &Rc<RefCell<AppState>>,
    reading_container: &gtk4::Box,
    jump_btn: &gtk4::Button,
    reading_scroll: &gtk4::ScrolledWindow,
    window: &adw::ApplicationWindow,
) {
    clear_box(reading_container);
    let (passage, highlights, paragraph_mode, book_name, chapter, theme) = {
        let mut st = state.borrow_mut();
        st.persist_prefs();
        let Some(book) = st.current_book().cloned() else {
            return;
        };
        let ch = st.current_chapter;
        let Ok(passage) = st.bible.passage_str(&format!("{}.{}", book.usfm, ch)) else {
            return;
        };
        let hl = st
            .study
            .chapter_highlights(&format!("{}.{}.", book.usfm, ch))
            .unwrap_or_default();
        (
            passage,
            hl,
            st.prefs.paragraph_mode,
            book.name,
            ch,
            st.theme.clone(),
        )
    };
    jump_btn.set_label(&format!("{book_name} {chapter} ▾"));
    window.set_title(Some(&format!("{book_name} {chapter} — Selah")));
    let title_lbl = gtk4::Label::new(Some(&format!("{book_name} {chapter}")));
    title_lbl.add_css_class("selah-chapter-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_margin_bottom(12);
    reading_container.append(&title_lbl);

    render_verses_into(
        state,
        reading_container,
        &passage,
        &highlights,
        paragraph_mode,
        &theme,
        jump_btn,
        reading_scroll,
        window,
    );

    let attr = gtk4::Label::new(Some(&passage.copyright));
    attr.add_css_class("selah-muted");
    attr.set_wrap(true);
    attr.set_halign(gtk4::Align::Start);
    attr.set_margin_top(28);
    reading_container.append(&attr);
    reading_scroll.vadjustment().set_value(0.0);
}

#[allow(clippy::too_many_arguments)]
fn render_verses_into(
    state: &Rc<RefCell<AppState>>,
    container: &gtk4::Box,
    passage: &Passage,
    highlights: &std::collections::HashMap<String, HighlightColor>,
    paragraph_mode: bool,
    theme: &OmarchyTheme,
    jump_btn: &gtk4::Button,
    reading_scroll: &gtk4::ScrolledWindow,
    window: &adw::ApplicationWindow,
) {
    if paragraph_mode {
        let mut markup = String::new();
        for v in &passage.verses {
            let escaped = glib::markup_escape_text(&v.text);
            markup.push_str(&format!(
                "<span size=\"smaller\" foreground=\"{}\"><sup>{}</sup></span> {} ",
                theme.dark_foreground, v.verse, escaped
            ));
        }
        let lbl = gtk4::Label::new(None);
        lbl.set_markup(&markup);
        lbl.add_css_class("selah-scripture");
        lbl.set_wrap(true);
        lbl.set_selectable(true);
        lbl.set_xalign(0.0);
        container.append(&lbl);
        return;
    }

    for v in &passage.verses {
        let verse_usfm = v.verse_usfm();
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        row.add_css_class("selah-verse-row");

        if let Some(color) = highlights.get(&verse_usfm) {
            row.add_css_class(&format!("selah-hl-{}", color.as_str()));
        }

        let num_lbl = gtk4::Label::new(Some(&v.verse.to_string()));
        num_lbl.add_css_class("selah-muted");
        num_lbl.set_valign(gtk4::Align::Start);
        num_lbl.set_width_chars(3);
        num_lbl.set_xalign(1.0);
        num_lbl.set_margin_top(3);

        let text_lbl = gtk4::Label::new(Some(&v.text));
        text_lbl.add_css_class("selah-scripture");
        text_lbl.set_wrap(true);
        text_lbl.set_selectable(true);
        text_lbl.set_hexpand(true);
        text_lbl.set_xalign(0.0);

        // Quiet inline highlight action button on each verse row
        let hl_btn = gtk4::MenuButton::builder()
            .icon_name("document-edit-symbolic")
            .tooltip_text("Highlight or Copy Verse")
            .build();
        hl_btn.add_css_class("flat");
        hl_btn.set_valign(gtk4::Align::Start);
        hl_btn.set_opacity(0.45);

        let pop_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        pop_box.set_margin_start(6);
        pop_box.set_margin_end(6);
        pop_box.set_margin_top(6);
        pop_box.set_margin_bottom(6);

        let popover = gtk4::Popover::new();
        for (label, color) in [
            ("Yellow", HighlightColor::Yellow),
            ("Green", HighlightColor::Green),
            ("Blue", HighlightColor::Blue),
            ("Rose", HighlightColor::Magenta),
            ("Amber", HighlightColor::Orange),
        ] {
            let b = gtk4::Button::with_label(label);
            b.add_css_class("flat");
            let st_h = Rc::clone(state);
            let usfm_h = verse_usfm.clone();
            let pop_h = popover.clone();
            let c_h = container.clone();
            let j_h = jump_btn.clone();
            let s_h = reading_scroll.clone();
            let w_h = window.clone();
            b.connect_clicked(move |_| {
                let _ = st_h
                    .borrow()
                    .study
                    .set_highlight(&usfm_h, "local:BSB", color);
                pop_h.popdown();
                render_chapter_once(&st_h, &c_h, &j_h, &s_h, &w_h);
            });
            pop_box.append(&b);
        }

        let clear_b = gtk4::Button::with_label("Clear");
        clear_b.add_css_class("flat");
        {
            let st_c = Rc::clone(state);
            let usfm_c = verse_usfm.clone();
            let pop_c = popover.clone();
            let c_c = container.clone();
            let j_c = jump_btn.clone();
            let s_c = reading_scroll.clone();
            let w_c = window.clone();
            clear_b.connect_clicked(move |_| {
                let _ = st_c.borrow().study.remove_highlight(&usfm_c);
                pop_c.popdown();
                render_chapter_once(&st_c, &c_c, &j_c, &s_c, &w_c);
            });
        }
        pop_box.append(&clear_b);

        let copy_b = gtk4::Button::with_label("Copy");
        copy_b.add_css_class("flat");
        {
            let citation = format!(
                "\"{}\" — {} {}:{} (BSB)",
                v.text, v.book_name, v.chapter, v.verse
            );
            let pop_cp = popover.clone();
            copy_b.connect_clicked(move |_| {
                if let Some(display) = gdk::Display::default() {
                    display.clipboard().set_text(&citation);
                }
                pop_cp.popdown();
            });
        }
        pop_box.append(&copy_b);

        popover.set_child(Some(&pop_box));
        hl_btn.set_popover(Some(&popover));

        row.append(&num_lbl);
        row.append(&text_lbl);
        row.append(&hl_btn);
        container.append(&row);
    }
}

fn step_chapter(state: &Rc<RefCell<AppState>>, delta: i32) {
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
}

fn jump_to_ref(state: &Rc<RefCell<AppState>>, book_usfm: &str, chapter: u16) -> bool {
    let mut st = state.borrow_mut();
    if let Some(idx) = st.books.iter().position(|b| b.usfm == book_usfm) {
        let max_ch = st.books[idx].chapters;
        st.current_book_idx = idx;
        st.current_chapter = chapter.clamp(1, max_ch);
        true
    } else {
        false
    }
}

fn clear_box(b: &gtk4::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

fn show_shortcuts_dialog(parent: &adw::ApplicationWindow) {
    let dialog = adw::AlertDialog::builder()
        .heading("Keyboard Shortcuts")
        .body(
            "Ctrl+K / g  —  Jump to Book & Chapter\n\
             /           —  Instant Full-Text Search (<2ms)\n\
             [  /  ]     —  Previous / Next Chapter\n\
             j  /  k     —  Scroll Down / Up\n\
             Ctrl+B      —  Toggle Sidebar\n\
             z           —  Distraction-Free Zen Mode\n\
             Ctrl++ / -  —  Adjust Reading Font Size\n\
             Esc         —  Return to Reading Canvas\n\
             q / Ctrl+Q  —  Quit Selah",
        )
        .build();
    dialog.add_response("close", "Close");
    dialog.set_default_response(Some("close"));
    dialog.present(Some(parent));
}
