//! Selah v2 native GTK4 + libadwaita desktop shell:
//! - Crisp, consistent 44px topbar (uniform 30px height controls, zero oversized stadium pills)
//! - User-resizable `gtk4::Paned` horizontal split (drag divider to resize left sidebar freely)
//! - Right `gtk4::Stack` switching between Scripture Reader and Study Views (`Bookmarks`, `Highlights`, `Notes`, `History`)
//! - Root `ModalHost` overlay (every modal closes immediately on outside click OR `Esc`, zero white shadow boxes)
//! - 100% Instant Offline Reading ONLY (BSB + fully downloaded YouVersion Bibles — zero "Loading from YouVersion…" ever!)

pub mod appearance_popover;
pub mod audio_bar;
pub mod book_picker;
pub mod modal_host;
pub mod reader;
pub mod search_modal;
pub mod sidebar;
pub mod state;
pub mod study_pane;
pub mod versions_modal;

use std::cell::RefCell;
use std::rc::Rc;

use chrono::{Datelike, Utc};
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::{OfflineBible, StudyStore, parse_reference};
use selah_omarchy::{OmarchyTheme, spawn_live_watcher};
use selah_youversion::{
    ChapterDocument, SELAH_DOC_PREFIX, YouVersionClient, load_app_key, parse_youversion_html,
};

use appearance_popover::{build_appearance_popover, register_custom_fonts_on_widget};
use audio_bar::AudioPlayerBar;
use book_picker::build_book_picker_popover;
use modal_host::ModalHost;
use reader::render_document;
use search_modal::open_search_modal;
use sidebar::build_sidebar;
use state::{
    ActivePane, AppState, clear_box, jump_to_ref, offline_passage_to_doc, set_pointer, show_toast,
    step_chapter,
};
use study_pane::StudyPane;
use versions_modal::open_versions_modal;

/// Launches the native Wayland GTK4 + libadwaita desktop reader.
pub fn run_gui(initial_ref: Option<String>) -> anyhow::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let _guard = rt.enter();

    adw::init().map_err(|e| anyhow::anyhow!("failed to initialize GTK4/libadwaita: {e}"))?;

    let app = adw::Application::builder()
        .application_id("org.selah.Reader")
        .build();

    let init_ref = initial_ref;
    app.connect_activate(move |app| {
        build_main_window(app, init_ref.as_deref());
    });

    let empty_args: [&str; 0] = [];
    let _ = app.run_with_args(&empty_args);
    Ok(())
}

fn build_main_window(app: &adw::Application, initial_ref: Option<&str>) {
    let Ok(bible) = OfflineBible::open_default() else {
        return;
    };
    let Ok(study) = StudyStore::open_default() else {
        return;
    };
    let Ok(books) = bible.books() else {
        return;
    };
    let mut prefs = study.load_preferences().unwrap_or_default();
    let theme = OmarchyTheme::load_live();

    let start_ref_str = initial_ref.unwrap_or(&prefs.last_usfm);
    let parsed_start = parse_reference(start_ref_str).ok();
    let (start_book_idx, start_chapter) = parsed_start
        .and_then(|r| {
            books
                .iter()
                .position(|b| b.usfm == r.book_usfm)
                .map(|idx| (idx, r.chapter.clamp(1, books[idx].chapters)))
        })
        .unwrap_or((42, 3));

    // Only keep `yvp:<id>` active if its chapters are genuinely downloaded locally!
    let initial_abbrev = if let Some(yvp_str) = prefs.active_bible_id.strip_prefix("yvp:")
        && let Ok(bid) = yvp_str.parse::<u32>()
        && study.count_downloaded_chapters(bid).unwrap_or(0) >= 20
    {
        study
            .list_downloaded_versions()
            .ok()
            .and_then(|v| v.into_iter().find(|d| d.bible_id == bid))
            .map(|d| d.abbreviation)
            .unwrap_or_else(|| format!("YVP {bid}"))
    } else {
        prefs.active_bible_id = "local:BSB".to_string();
        let _ = study.save_preferences(&prefs);
        "BSB".to_string()
    };

    let initial_sidebar_width = prefs.sidebar_width;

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
        render_epoch: 0,
        active_abbrev: initial_abbrev.clone(),
        active_audio_bible_id: None,
        selected_verse: None,
        active_pane: ActivePane::Reader,
        verse_ranges: Vec::new(),
        current_doc: None,
    }));
    state.borrow().apply_css();

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Selah")
        .icon_name("selah")
        .default_width(1140)
        .default_height(780)
        .build();
    window.add_css_class("selah-window");

    // Register any user-uploaded custom `.ttf` / `.otf` fonts (`~/.local/share/fonts/selah/`) in-process!
    register_custom_fonts_on_widget(&window);

    // Root Window Overlay hosts the entire shell + our click-outside/Esc dismissible `ModalHost`
    let window_overlay = gtk4::Overlay::new();
    let modal_host = ModalHost::new();

    let root_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);

    // =========================================================================
    // TOPBAR: Consistent, compact 44px desktop header (uniform 30px controls)
    // =========================================================================
    let topbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    topbar.add_css_class("selah-topbar");

    let brand_icon = gtk4::Image::from_icon_name("selah");
    brand_icon.set_pixel_size(20);
    brand_icon.set_valign(gtk4::Align::Center);
    brand_icon.set_margin_end(2);

    let sidebar_btn = gtk4::Button::from_icon_name("sidebar-show-symbolic");
    sidebar_btn.add_css_class("selah-icon-btn");
    sidebar_btn.set_valign(gtk4::Align::Center);
    sidebar_btn.set_tooltip_text(Some("Toggle Sidebar (Ctrl+B)"));
    set_pointer(&sidebar_btn);

    let book_picker_btn = gtk4::MenuButton::builder()
        .label("John 3")
        .tooltip_text("Select Book & Chapter")
        .valign(gtk4::Align::Center)
        .build();
    book_picker_btn.add_css_class("selah-pill-btn");
    set_pointer(&book_picker_btn);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);

    let audio_btn = gtk4::Button::from_icon_name("audio-volume-high-symbolic");
    audio_btn.add_css_class("selah-icon-btn");
    audio_btn.set_valign(gtk4::Align::Center);
    audio_btn.set_tooltip_text(Some("Listen to Audio Bible"));
    set_pointer(&audio_btn);

    let search_btn = gtk4::Button::from_icon_name("system-search-symbolic");
    search_btn.add_css_class("selah-icon-btn");
    search_btn.set_valign(gtk4::Align::Center);
    search_btn.set_tooltip_text(Some("Search Scripture (/ or Ctrl+K)"));
    set_pointer(&search_btn);

    let appearance_btn = gtk4::MenuButton::builder()
        .label("Aa")
        .tooltip_text("Fonts, Text Size & Theme")
        .valign(gtk4::Align::Center)
        .build();
    appearance_btn.add_css_class("selah-icon-btn");
    set_pointer(&appearance_btn);

    let version_btn = gtk4::Button::new();
    version_btn.add_css_class("selah-pill-btn");
    version_btn.set_valign(gtk4::Align::Center);
    version_btn.set_tooltip_text(Some("Bible Versions & Downloads"));
    set_pointer(&version_btn);
    let version_btn_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
    let version_label = gtk4::Label::new(Some(&initial_abbrev));
    let version_caret = gtk4::Label::new(Some("▾"));
    version_caret.add_css_class("selah-muted");
    version_btn_box.append(&version_label);
    version_btn_box.append(&version_caret);
    version_btn.set_child(Some(&version_btn_box));

    let more_btn = gtk4::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text("More options")
        .valign(gtk4::Align::Center)
        .build();
    more_btn.add_css_class("selah-icon-btn");
    set_pointer(&more_btn);

    topbar.append(&brand_icon);
    topbar.append(&sidebar_btn);
    topbar.append(&book_picker_btn);
    topbar.append(&spacer);
    topbar.append(&audio_btn);
    topbar.append(&search_btn);
    topbar.append(&appearance_btn);
    topbar.append(&version_btn);
    topbar.append(&more_btn);

    // =========================================================================
    // MAIN BODY: User-Resizable `gtk4::Paned` (Left Sidebar | Right Stack)
    // =========================================================================
    let paned = gtk4::Paned::new(gtk4::Orientation::Horizontal);
    paned.set_vexpand(true);
    paned.set_hexpand(true);
    paned.set_position(i32::from(initial_sidebar_width));
    paned.set_resize_start_child(false);
    paned.set_shrink_start_child(false);
    paned.set_resize_end_child(true);
    paned.set_shrink_end_child(false);

    let right_stack = gtk4::Stack::new();
    right_stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    right_stack.set_transition_duration(120);
    right_stack.set_hexpand(true);
    right_stack.set_vexpand(true);

    let canvas_overlay = gtk4::Overlay::new();
    canvas_overlay.set_hexpand(true);
    canvas_overlay.set_vexpand(true);

    let reading_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .build();

    let reading_clamp = adw::Clamp::builder()
        .maximum_size(680)
        .tightening_threshold(560)
        .build();
    let reading_container = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    reading_container.set_margin_top(26);
    reading_container.set_margin_bottom(96);
    reading_container.set_margin_start(56);
    reading_container.set_margin_end(56);
    reading_clamp.set_child(Some(&reading_container));
    reading_scroll.set_child(Some(&reading_clamp));
    canvas_overlay.set_child(Some(&reading_scroll));

    // Floating Left & Right Chapter Arrows vertically centered on the reading canvas
    let prev_arrow = gtk4::Button::from_icon_name("go-previous-symbolic");
    prev_arrow.add_css_class("selah-nav-arrow");
    prev_arrow.set_halign(gtk4::Align::Start);
    prev_arrow.set_valign(gtk4::Align::Center);
    prev_arrow.set_margin_start(16);
    prev_arrow.set_tooltip_text(Some("Previous Chapter ([)"));
    set_pointer(&prev_arrow);
    canvas_overlay.add_overlay(&prev_arrow);

    let next_arrow = gtk4::Button::from_icon_name("go-next-symbolic");
    next_arrow.add_css_class("selah-nav-arrow");
    next_arrow.set_halign(gtk4::Align::End);
    next_arrow.set_valign(gtk4::Align::Center);
    next_arrow.set_margin_end(16);
    next_arrow.set_tooltip_text(Some("Next Chapter (])"));
    set_pointer(&next_arrow);
    canvas_overlay.add_overlay(&next_arrow);

    // Bottom Audio Player Bar overlay
    let audio_bar = AudioPlayerBar::new();
    canvas_overlay.add_overlay(&audio_bar.root);

    right_stack.add_named(&canvas_overlay, Some("reader"));

    // Right-Pane Study Views (Bookmarks, Highlights, Notes, History — replaces Bible in right pane!)
    let study_pane = StudyPane::new();
    right_stack.add_named(&study_pane.root, Some("study"));

    // Floating Toast Pill overlay on window_overlay so it's visible across both panes & modals
    let toast_label = gtk4::Label::new(None);
    toast_label.add_css_class("selah-toast");
    toast_label.set_halign(gtk4::Align::Center);
    toast_label.set_valign(gtk4::Align::End);
    toast_label.set_margin_bottom(72);
    toast_label.set_visible(false);

    // Late-bound callbacks for sidebar rebuild & main pane render
    let render_slot: state::CallbackSlot = Rc::new(RefCell::new(None));
    let sidebar_rebuild_slot: state::CallbackSlot = Rc::new(RefCell::new(None));

    let trigger_render: Rc<dyn Fn()> = {
        let slot = Rc::clone(&render_slot);
        let sb_slot = Rc::clone(&sidebar_rebuild_slot);
        Rc::new(move || {
            let f = slot.borrow().clone();
            if let Some(f) = f {
                f();
            }
            let sb = sb_slot.borrow().clone();
            if let Some(sb) = sb {
                sb();
            }
        })
    };

    let open_versions: Rc<dyn Fn()> = {
        let st = Rc::clone(&state);
        let mh = modal_host.clone();
        let toast = toast_label.clone();
        let trig = Rc::clone(&trigger_render);
        Rc::new(move || {
            open_versions_modal(&st, &mh, &toast, &trig);
        })
    };

    let sidebar = build_sidebar(&state, &trigger_render, &open_versions);
    *sidebar_rebuild_slot.borrow_mut() = Some(Rc::clone(&sidebar.rebuild));

    paned.set_start_child(Some(&sidebar.root));
    paned.set_end_child(Some(&right_stack));

    // Persist sidebar width smoothly when the user drags the `gtk4::Paned` handle
    {
        let st = Rc::clone(&state);
        paned.connect_position_notify(move |p| {
            let pos = p.position();
            if (185..=520).contains(&pos)
                && let Ok(mut g) = st.try_borrow_mut()
            {
                let new_w = pos as u16;
                if g.prefs.sidebar_width != new_w {
                    g.prefs.sidebar_width = new_w;
                    let _ = g.study.save_preferences(&g.prefs);
                }
            }
        });
    }

    root_box.append(&topbar);
    root_box.append(&paned);

    window_overlay.set_child(Some(&root_box));
    window_overlay.add_overlay(&modal_host.backdrop);
    window_overlay.add_overlay(&toast_label);
    window.set_content(Some(&window_overlay));

    // Attach Topbar Popovers
    let book_popover = build_book_picker_popover(&state, &trigger_render);
    book_picker_btn.set_popover(Some(&book_popover));

    let appearance_popover =
        build_appearance_popover(&state, &window, &toast_label, &trigger_render);
    appearance_btn.set_popover(Some(&appearance_popover));

    // Build `⋯` overflow menu popover (VOTD, Zen mode, Shortcuts)
    {
        let more_pop = gtk4::Popover::new();
        more_pop.set_has_arrow(true);
        more_pop.set_autohide(true);

        let more_box = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
        more_box.set_margin_start(6);
        more_box.set_margin_end(6);
        more_box.set_margin_top(6);
        more_box.set_margin_bottom(6);
        more_box.set_width_request(196);

        let votd_item = gtk4::Button::with_label("Verse of the Day");
        votd_item.add_css_class("selah-sidebar-row");
        set_pointer(&votd_item);
        {
            let st = Rc::clone(&state);
            let mh = modal_host.clone();
            let trig = Rc::clone(&trigger_render);
            let mp = more_pop.clone();
            votd_item.connect_clicked(move |_| {
                mp.popdown();
                show_votd_modal(&st, &mh, &trig);
            });
        }

        let zen_item = gtk4::Button::with_label("Zen Focus Mode (z)");
        zen_item.add_css_class("selah-sidebar-row");
        set_pointer(&zen_item);
        {
            let st = Rc::clone(&state);
            let sb_root = sidebar.root.clone();
            let mp = more_pop.clone();
            zen_item.connect_clicked(move |_| {
                mp.popdown();
                let mut g = st.borrow_mut();
                g.zen_mode = !g.zen_mode;
                sb_root.set_visible(!g.zen_mode && g.sidebar_visible);
            });
        }

        let keys_item = gtk4::Button::with_label("Keyboard Shortcuts (?)");
        keys_item.add_css_class("selah-sidebar-row");
        set_pointer(&keys_item);
        {
            let mh = modal_host.clone();
            let mp = more_pop.clone();
            keys_item.connect_clicked(move |_| {
                mp.popdown();
                show_shortcuts_modal(&mh);
            });
        }

        more_box.append(&votd_item);
        more_box.append(&zen_item);
        more_box.append(&keys_item);
        more_pop.set_child(Some(&more_box));
        more_btn.set_popover(Some(&more_pop));
    }

    // =========================================================================
    // MAIN PANE RENDERER (100% Instant Offline: StudyPane OR Offline Bible!)
    // =========================================================================
    let render_chapter: Rc<dyn Fn()> = {
        let state = Rc::clone(&state);
        let right_stack = right_stack.clone();
        let study_pane = study_pane;
        let reading_container = reading_container.clone();
        let book_picker_btn = book_picker_btn.clone();
        let version_label = version_label.clone();
        let reading_scroll = reading_scroll.clone();
        let window = window.clone();
        let modal_host = modal_host.clone();
        let toast_label = toast_label.clone();
        let trigger_render = Rc::clone(&trigger_render);
        let open_versions = Rc::clone(&open_versions);
        let audio_btn = audio_btn.clone();

        Rc::new(move || {
            let active_pane = state.borrow().active_pane;
            if let ActivePane::Study(kind) = active_pane {
                right_stack.set_visible_child_name("study");
                study_pane.render(&state, kind, &toast_label, &trigger_render);
                return;
            }
            right_stack.set_visible_child_name("reader");

            let (yvp_id_opt, book, chapter, active_abbrev) = {
                let mut st = state.borrow_mut();
                st.render_epoch = st.render_epoch.wrapping_add(1);
                st.persist_prefs();
                let Some(book) = st.current_book().cloned() else {
                    return;
                };
                let ch = st.current_chapter;
                let usfm = format!("{}.{ch}", book.usfm);
                let _ = st
                    .study
                    .record_history(&usfm, &format!("{} {ch}", book.name));
                (st.active_yvp_id(), book, ch, st.active_abbrev.clone())
            };

            book_picker_btn.set_label(&format!("{} {chapter}", book.name));
            version_label.set_text(&active_abbrev);
            window.set_title(Some(&format!("{} {chapter} — Selah", book.name)));

            let hl_prefix = format!("{}.{chapter}.", book.usfm);
            let highlights = state
                .borrow()
                .study
                .chapter_highlights(&hl_prefix)
                .unwrap_or_default();

            // 1. Locally Downloaded YouVersion Bible (0ms offline from SQLite — zero network!)
            if let Some(yvp_id) = yvp_id_opt {
                audio_btn.set_visible(true);
                let usfm_ref = format!("{}.{chapter}", book.usfm);

                let (cached_html_opt, copyright_str) = {
                    let st = state.borrow();
                    let html = st
                        .study
                        .get_downloaded_chapter(yvp_id, &usfm_ref)
                        .ok()
                        .flatten();
                    let copy = st
                        .study
                        .list_downloaded_versions()
                        .ok()
                        .and_then(|v| v.into_iter().find(|d| d.bible_id == yvp_id))
                        .map(|d| d.copyright)
                        .unwrap_or_else(|| format!("{active_abbrev} via YouVersion Platform"));
                    (html, copy)
                };

                if let Some(cached_raw) = cached_html_opt {
                    let doc = if let Some(json) = cached_raw.strip_prefix(SELAH_DOC_PREFIX) {
                        serde_json::from_str::<ChapterDocument>(json).unwrap_or_else(|_| {
                            parse_youversion_html(
                                &book.usfm,
                                &book.name,
                                chapter,
                                &active_abbrev,
                                &copyright_str,
                                &cached_raw,
                            )
                        })
                    } else {
                        parse_youversion_html(
                            &book.usfm,
                            &book.name,
                            chapter,
                            &active_abbrev,
                            &copyright_str,
                            &cached_raw,
                        )
                    };
                    render_document(
                        &state,
                        &reading_container,
                        &doc,
                        &highlights,
                        &modal_host,
                        &toast_label,
                        &trigger_render,
                    );
                    reading_scroll.vadjustment().set_value(0.0);
                    return;
                }

                // Chapter not in this downloaded edition (e.g. Old Testament book in a New Testament-only edition)
                clear_box(&reading_container);
                let notice_box = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
                notice_box.set_halign(gtk4::Align::Center);
                notice_box.set_margin_top(64);

                let msg = gtk4::Label::new(Some(&format!(
                    "{} {chapter} is not included in the downloaded {active_abbrev} edition.",
                    book.name
                )));
                msg.add_css_class("selah-muted");
                msg.set_wrap(true);
                notice_box.append(&msg);

                let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
                btn_row.set_halign(gtk4::Align::Center);

                let jump_nt = gtk4::Button::with_label("Open Matthew 1");
                jump_nt.add_css_class("selah-pill-btn");
                set_pointer(&jump_nt);
                {
                    let st = Rc::clone(&state);
                    let tr = Rc::clone(&trigger_render);
                    jump_nt.connect_clicked(move |_| {
                        if jump_to_ref(&st, "MAT", 1) {
                            tr();
                        }
                    });
                }

                let open_v_btn = gtk4::Button::with_label("Manage Downloaded Versions");
                open_v_btn.add_css_class("selah-accent-btn");
                set_pointer(&open_v_btn);
                {
                    let ov = Rc::clone(&open_versions);
                    open_v_btn.connect_clicked(move |_| ov());
                }

                btn_row.append(&jump_nt);
                btn_row.append(&open_v_btn);
                notice_box.append(&btn_row);
                reading_container.append(&notice_box);
                reading_scroll.vadjustment().set_value(0.0);
                return;
            }

            // 2. Default: Instant Bundled Offline BSB
            audio_btn.set_visible(false);
            let usfm_ref = format!("{}.{chapter}", book.usfm);
            let passage_res = state.borrow().bible.passage_str(&usfm_ref);
            if let Ok(passage) = passage_res {
                let doc = offline_passage_to_doc(&passage, &book, chapter);
                render_document(
                    &state,
                    &reading_container,
                    &doc,
                    &highlights,
                    &modal_host,
                    &toast_label,
                    &trigger_render,
                );
                reading_scroll.vadjustment().set_value(0.0);
            }
        })
    };

    *render_slot.borrow_mut() = Some(Rc::clone(&render_chapter));
    trigger_render();

    // =========================================================================
    // WIRE TOPBAR, FLOATING ARROWS, AUDIO, AND CAPTURE-PHASE ESCAPE + SHORTCUTS
    // =========================================================================
    {
        let st = Rc::clone(&state);
        let sb_root = sidebar.root.clone();
        sidebar_btn.connect_clicked(move |_| {
            let mut g = st.borrow_mut();
            g.zen_mode = false;
            g.sidebar_visible = !g.sidebar_visible;
            sb_root.set_visible(g.sidebar_visible);
        });
    }
    {
        let st = Rc::clone(&state);
        let trig = Rc::clone(&trigger_render);
        prev_arrow.connect_clicked(move |_| {
            step_chapter(&st, -1);
            trig();
        });
    }
    {
        let st = Rc::clone(&state);
        let trig = Rc::clone(&trigger_render);
        next_arrow.connect_clicked(move |_| {
            step_chapter(&st, 1);
            trig();
        });
    }
    {
        let ov = Rc::clone(&open_versions);
        version_btn.connect_clicked(move |_| ov());
    }
    {
        let st = Rc::clone(&state);
        let mh = modal_host.clone();
        let trig = Rc::clone(&trigger_render);
        search_btn.connect_clicked(move |_| {
            open_search_modal(&st, &mh, &trig);
        });
    }
    {
        let st = Rc::clone(&state);
        let audio = audio_bar;
        let toast = toast_label.clone();
        audio_btn.connect_clicked(move |_| {
            let (bid_opt, book_opt, ch) = {
                let g = st.borrow();
                (
                    g.active_yvp_id(),
                    g.current_book().cloned(),
                    g.current_chapter,
                )
            };
            if let (Some(bid), Some(book)) = (bid_opt, book_opt) {
                let label = format!("{} {ch}", book.name);
                audio.play_chapter(bid, book.usfm, ch, label, &toast);
            } else {
                show_toast(
                    &toast,
                    "Download a YouVersion translation with Audio (🔊) to listen",
                );
            }
        });
    }

    // 1. Capture-phase `Escape` controller so `Esc` ALWAYS dismisses any open modal immediately,
    // even when focus is inside a `SearchEntry` or `TextView`!
    let esc_ctrl = gtk4::EventControllerKey::new();
    esc_ctrl.set_propagation_phase(gtk4::PropagationPhase::Capture);
    {
        let mh = modal_host.clone();
        let st = Rc::clone(&state);
        let trig = Rc::clone(&trigger_render);
        esc_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                if mh.is_open() {
                    mh.close();
                    return glib::Propagation::Stop;
                }
                if st.borrow().active_pane != ActivePane::Reader {
                    st.borrow_mut().active_pane = ActivePane::Reader;
                    trig();
                    return glib::Propagation::Stop;
                }
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(esc_ctrl);

    // 2. Bubble-phase keyboard navigation shortcuts (ignored when a modal or text input is focused)
    let key_ctrl = gtk4::EventControllerKey::new();
    {
        let st = Rc::clone(&state);
        let trig = Rc::clone(&trigger_render);
        let sb_root = sidebar.root;
        let scroll = reading_scroll;
        let win_ref = window.clone();
        let mh = modal_host;

        key_ctrl.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);

            if ctrl {
                match key {
                    gdk::Key::k | gdk::Key::f => {
                        open_search_modal(&st, &mh, &trig);
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::b => {
                        let mut g = st.borrow_mut();
                        g.zen_mode = false;
                        g.sidebar_visible = !g.sidebar_visible;
                        sb_root.set_visible(g.sidebar_visible);
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::plus | gdk::Key::equal => {
                        {
                            let mut g = st.borrow_mut();
                            g.prefs.font_size = (g.prefs.font_size + 1).min(34);
                            g.apply_css();
                            g.persist_prefs();
                        }
                        trig();
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::minus => {
                        {
                            let mut g = st.borrow_mut();
                            g.prefs.font_size = g.prefs.font_size.saturating_sub(1).max(13);
                            g.apply_css();
                            g.persist_prefs();
                        }
                        trig();
                        return glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }

            if mh.is_open() {
                return glib::Propagation::Proceed;
            }

            match key {
                gdk::Key::slash | gdk::Key::g => {
                    open_search_modal(&st, &mh, &trig);
                    glib::Propagation::Stop
                }
                gdk::Key::bracketleft => {
                    step_chapter(&st, -1);
                    trig();
                    glib::Propagation::Stop
                }
                gdk::Key::bracketright => {
                    step_chapter(&st, 1);
                    trig();
                    glib::Propagation::Stop
                }
                gdk::Key::j => {
                    let adj = scroll.vadjustment();
                    adj.set_value((adj.value() + 90.0).min(adj.upper()));
                    glib::Propagation::Stop
                }
                gdk::Key::k => {
                    let adj = scroll.vadjustment();
                    adj.set_value((adj.value() - 90.0).max(0.0));
                    glib::Propagation::Stop
                }
                gdk::Key::z => {
                    let mut g = st.borrow_mut();
                    g.zen_mode = !g.zen_mode;
                    sb_root.set_visible(!g.zen_mode && g.sidebar_visible);
                    glib::Propagation::Stop
                }
                gdk::Key::question => {
                    show_shortcuts_modal(&mh);
                    glib::Propagation::Stop
                }
                gdk::Key::q => {
                    win_ref.close();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
    }
    window.add_controller(key_ctrl);

    // Live Omarchy theme & Hyprland socket2 hot-reload watcher
    let (theme_tx, mut theme_rx) = tokio::sync::mpsc::unbounded_channel::<OmarchyTheme>();
    spawn_live_watcher(theme_tx);
    {
        let st = Rc::clone(&state);
        glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
            let mut updated = false;
            while let Ok(new_theme) = theme_rx.try_recv() {
                let mut g = st.borrow_mut();
                if g.theme != new_theme {
                    g.theme = new_theme;
                    updated = true;
                }
            }
            if updated {
                st.borrow().apply_css();
            }
            glib::ControlFlow::Continue
        });
    }

    window.present();
}

struct VotdPayload {
    heading: String,
    body: String,
    parsed_ref: Option<(String, u16)>,
}

fn show_votd_modal(
    state: &Rc<RefCell<AppState>>,
    modal_host: &ModalHost,
    trigger_render: &Rc<dyn Fn()>,
) {
    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    vbox.set_margin_start(20);
    vbox.set_margin_end(20);
    vbox.set_margin_top(18);
    vbox.set_margin_bottom(18);

    let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let title = gtk4::Label::new(Some("Verse of the Day"));
    title.add_css_class("selah-section-title");
    title.set_halign(gtk4::Align::Start);
    title.set_hexpand(true);
    hdr_row.append(&title);

    let close_btn = gtk4::Button::from_icon_name("window-close-symbolic");
    close_btn.add_css_class("selah-icon-btn");
    set_pointer(&close_btn);
    {
        let mh = modal_host.clone();
        close_btn.connect_clicked(move |_| mh.close());
    }
    hdr_row.append(&close_btn);
    vbox.append(&hdr_row);

    let body_lbl = gtk4::Label::new(Some("Loading Verse of the Day…"));
    body_lbl.set_wrap(true);
    body_lbl.set_halign(gtk4::Align::Start);
    body_lbl.set_xalign(0.0);
    body_lbl.set_vexpand(true);
    vbox.append(&body_lbl);

    let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    btn_row.set_halign(gtk4::Align::End);

    let open_btn = gtk4::Button::with_label("Open Chapter");
    open_btn.add_css_class("selah-accent-btn");
    open_btn.set_sensitive(false);
    set_pointer(&open_btn);
    btn_row.append(&open_btn);
    vbox.append(&btn_row);

    modal_host.present(&vbox, 460, 260);

    let offline_fallback = state.borrow().bible.offline_votd().ok();
    let (tx, rx) = std::sync::mpsc::channel::<VotdPayload>();

    std::thread::spawn(move || {
        let day = Utc::now().ordinal().clamp(1, 366) as u16;
        let online_result: Option<VotdPayload> = (|| {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?;
            rt.block_on(async {
                let key = load_app_key().await?;
                let client = YouVersionClient::new(key).ok()?;
                let votd = client.get_votd(u32::from(day)).await.ok()?;
                let parsed = parse_reference(&votd.passage_id)
                    .ok()
                    .map(|r| (r.book_usfm, r.chapter));
                let passage = client.get_passage_text(3034, &votd.passage_id).await.ok()?;
                Some(VotdPayload {
                    heading: format!("Verse of the Day — {}", passage.reference),
                    body: passage.content.trim().to_string(),
                    parsed_ref: parsed,
                })
            })
        })();

        let payload = online_result.unwrap_or_else(|| match offline_fallback {
            Some(p) => {
                let first = p.passage.verses.first();
                let parsed = first.map(|v| (v.usfm.clone(), v.chapter));
                let text = first.map(|v| v.text.clone()).unwrap_or_default();
                VotdPayload {
                    heading: format!("Verse of the Day — {}", p.passage.reference),
                    body: text,
                    parsed_ref: parsed,
                }
            }
            None => VotdPayload {
                heading: "Verse of the Day".to_string(),
                body: "For God so loved the world… (John 3:16)".to_string(),
                parsed_ref: Some(("JHN".to_string(), 3)),
            },
        });
        let _ = tx.send(payload);
    });

    let target_ref: Rc<RefCell<Option<(String, u16)>>> = Rc::new(RefCell::new(None));
    let target_poll = Rc::clone(&target_ref);
    let open_btn_poll = open_btn.clone();

    glib::timeout_add_local(std::time::Duration::from_millis(45), move || {
        if let Ok(payload) = rx.try_recv() {
            title.set_text(&payload.heading);
            body_lbl.set_text(&payload.body);
            open_btn_poll.set_sensitive(payload.parsed_ref.is_some());
            *target_poll.borrow_mut() = payload.parsed_ref;
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });

    {
        let st = Rc::clone(state);
        let mh = modal_host.clone();
        let trig = Rc::clone(trigger_render);
        open_btn.connect_clicked(move |_| {
            let tgt = target_ref.borrow().clone();
            if let Some((usfm, ch)) = tgt
                && jump_to_ref(&st, &usfm, ch)
            {
                mh.close();
                trig();
            }
        });
    }
}

fn show_shortcuts_modal(modal_host: &ModalHost) {
    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    vbox.set_margin_start(20);
    vbox.set_margin_end(20);
    vbox.set_margin_top(18);
    vbox.set_margin_bottom(18);

    let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let title = gtk4::Label::new(Some("Keyboard Shortcuts"));
    title.add_css_class("selah-section-title");
    title.set_halign(gtk4::Align::Start);
    title.set_hexpand(true);
    hdr_row.append(&title);

    let close_btn = gtk4::Button::from_icon_name("window-close-symbolic");
    close_btn.add_css_class("selah-icon-btn");
    set_pointer(&close_btn);
    {
        let mh = modal_host.clone();
        close_btn.connect_clicked(move |_| mh.close());
    }
    hdr_row.append(&close_btn);
    vbox.append(&hdr_row);

    for (k, desc) in [
        ("Ctrl+K  or  /", "Open Search Scripture modal"),
        ("[   /   ]", "Previous / Next chapter"),
        ("j   /   k", "Smooth scroll down / up"),
        ("Ctrl+B", "Toggle left sidebar"),
        ("z", "Toggle distraction-free Zen mode"),
        ("Ctrl + / -", "Increase / Decrease Scripture text size"),
        ("Esc", "Close open modal or return to Bible"),
        ("q", "Quit Selah"),
    ] {
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        let kl = gtk4::Label::new(Some(k));
        kl.add_css_class("selah-badge");
        kl.set_halign(gtk4::Align::Start);
        let dl = gtk4::Label::new(Some(desc));
        dl.add_css_class("selah-muted");
        dl.set_halign(gtk4::Align::Start);
        dl.set_hexpand(true);
        row.append(&kl);
        row.append(&dl);
        vbox.append(&row);
    }

    modal_host.present(&vbox, 420, 320);
}
