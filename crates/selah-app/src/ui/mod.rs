//! Native GTK4 + libadwaita Wayland GUI for Selah v2:
//! - Minimal 5-control topbar (no double arrows, no inline search hijack)
//! - Rasmic-inspired collapsible Old/New Testament sidebar with inline chapter grids & Study views
//! - Pure white (#FFFFFF) / pure black (#000000) publication-grade reading canvas
//! - Floating vertically-centered left/right chapter arrows (`‹` / `›`)
//! - Dedicated Search modal, Versions & Languages modal, Aa Appearance & Custom Fonts popover,
//!   Audio Bible player bar, and cursor-anchored verse highlighting popover.

mod appearance_popover;
mod audio_bar;
mod book_picker;
mod reader;
mod search_modal;
mod sidebar;
mod state;
mod versions_modal;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use anyhow::Result;
use chrono::{Datelike, Local};
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::{OfflineBible, StudyStore, parse_reference};
use selah_omarchy::{OmarchyTheme, spawn_live_watcher};
use selah_youversion::{ChapterDocument, YouVersionClient, load_app_key, parse_youversion_html};

use crate::ui::appearance_popover::build_appearance_popover;
use crate::ui::audio_bar::AudioPlayerBar;
use crate::ui::book_picker::build_book_picker_popover;
use crate::ui::reader::render_document;
use crate::ui::search_modal::open_search_modal;
use crate::ui::sidebar::build_sidebar;
use crate::ui::state::{
    AppState, clear_box, jump_to_ref, offline_passage_to_doc, set_pointer, show_toast, step_chapter,
};
use crate::ui::versions_modal::open_versions_modal;

const APP_ID: &str = "org.selah.Bible";

type VotdPayload = (String, String, Option<(String, u16)>);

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

    let initial_abbrev = if let Some(yvp_str) = prefs.active_bible_id.strip_prefix("yvp:")
        && let Ok(bid) = yvp_str.parse::<u32>()
    {
        study
            .list_downloaded_versions()
            .ok()
            .and_then(|v| v.into_iter().find(|d| d.bible_id == bid))
            .map(|d| d.abbreviation)
            .unwrap_or_else(|| format!("YVP {bid}"))
    } else {
        "BSB".to_string()
    };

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
        selected_verses: BTreeSet::new(),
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

    let root_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);

    // =========================================================================
    // TOPBAR: Minimal 5-control desktop header (zero double-arrow clutter)
    // =========================================================================
    let topbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    topbar.add_css_class("selah-topbar");

    let brand_icon = gtk4::Image::from_icon_name("selah");
    brand_icon.set_pixel_size(22);

    let sidebar_btn = gtk4::Button::from_icon_name("sidebar-show-symbolic");
    sidebar_btn.add_css_class("selah-icon-btn");
    sidebar_btn.set_tooltip_text(Some("Toggle Sidebar (Ctrl+B)"));
    set_pointer(&sidebar_btn);

    // Book & Chapter picker MenuButton (clicking opens Old/New Testament + chapter grid!)
    let book_picker_btn = gtk4::MenuButton::builder()
        .label("John 3")
        .tooltip_text("Select Book & Chapter")
        .build();
    book_picker_btn.add_css_class("selah-pill-btn");
    set_pointer(&book_picker_btn);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);

    // Audio Bible button (plays current chapter audio when available)
    let audio_btn = gtk4::Button::from_icon_name("audio-volume-high-symbolic");
    audio_btn.add_css_class("selah-icon-btn");
    audio_btn.set_tooltip_text(Some("Listen to Audio Bible"));
    set_pointer(&audio_btn);

    // Search icon button (opens Search Modal — never hijacks reading canvas!)
    let search_btn = gtk4::Button::from_icon_name("system-search-symbolic");
    search_btn.add_css_class("selah-icon-btn");
    search_btn.set_tooltip_text(Some("Search Scripture (/ or Ctrl+K)"));
    set_pointer(&search_btn);

    // Aa Appearance & Custom Fonts MenuButton
    let appearance_btn = gtk4::MenuButton::builder()
        .label("Aa")
        .tooltip_text("Fonts, Text Size & Theme")
        .build();
    appearance_btn.add_css_class("selah-icon-btn");
    set_pointer(&appearance_btn);

    // Version Pill Button (like mobile's "🌐 NASV" pill — opens Versions & Languages modal!)
    let version_btn = gtk4::Button::new();
    version_btn.add_css_class("selah-pill-btn");
    version_btn.set_tooltip_text(Some("Switch Translation or Language"));
    set_pointer(&version_btn);
    let version_btn_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let version_globe = gtk4::Image::from_icon_name("preferences-desktop-locale-symbolic");
    version_globe.set_pixel_size(14);
    let version_label = gtk4::Label::new(Some(&initial_abbrev));
    version_btn_box.append(&version_globe);
    version_btn_box.append(&version_label);
    version_btn.set_child(Some(&version_btn_box));

    // Overflow `⋯` menu (Verse of the Day, Zen mode, Shortcuts)
    let more_btn = gtk4::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text("More options")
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
    // MAIN BODY: Rasmic Sidebar + Overlay Reading Canvas
    // =========================================================================
    let body_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    body_box.set_vexpand(true);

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
    reading_container.set_margin_top(28);
    reading_container.set_margin_bottom(96);
    reading_container.set_margin_start(56);
    reading_container.set_margin_end(56);
    reading_clamp.set_child(Some(&reading_container));
    reading_scroll.set_child(Some(&reading_clamp));
    canvas_overlay.set_child(Some(&reading_scroll));

    // Floating Left & Right Chapter Arrows vertically centered on the reading canvas!
    let prev_arrow = gtk4::Button::from_icon_name("go-previous-symbolic");
    prev_arrow.add_css_class("selah-nav-arrow");
    prev_arrow.set_halign(gtk4::Align::Start);
    prev_arrow.set_valign(gtk4::Align::Center);
    prev_arrow.set_margin_start(18);
    prev_arrow.set_tooltip_text(Some("Previous Chapter ([)"));
    set_pointer(&prev_arrow);
    canvas_overlay.add_overlay(&prev_arrow);

    let next_arrow = gtk4::Button::from_icon_name("go-next-symbolic");
    next_arrow.add_css_class("selah-nav-arrow");
    next_arrow.set_halign(gtk4::Align::End);
    next_arrow.set_valign(gtk4::Align::Center);
    next_arrow.set_margin_end(18);
    next_arrow.set_tooltip_text(Some("Next Chapter (])"));
    set_pointer(&next_arrow);
    canvas_overlay.add_overlay(&next_arrow);

    // Bottom Audio Player Bar overlay
    let audio_bar = AudioPlayerBar::new();
    canvas_overlay.add_overlay(&audio_bar.root);

    // Floating Toast Pill overlay ("Copied to clipboard", etc.)
    let toast_label = gtk4::Label::new(None);
    toast_label.add_css_class("selah-toast");
    toast_label.set_halign(gtk4::Align::Center);
    toast_label.set_valign(gtk4::Align::End);
    toast_label.set_margin_bottom(76);
    toast_label.set_visible(false);
    canvas_overlay.add_overlay(&toast_label);

    // Late-bound callbacks for sidebar rebuild & chapter render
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
        let win = window.clone();
        let toast = toast_label.clone();
        let trig = Rc::clone(&trigger_render);
        Rc::new(move || {
            open_versions_modal(&st, &win, &toast, &trig);
        })
    };

    let sidebar = build_sidebar(&state, &window, &trigger_render, &open_versions);
    *sidebar_rebuild_slot.borrow_mut() = Some(Rc::clone(&sidebar.rebuild));

    body_box.append(&sidebar.root);
    body_box.append(&canvas_overlay);

    root_box.append(&topbar);
    root_box.append(&body_box);
    window.set_content(Some(&root_box));

    // Attach Topbar Popovers
    let book_popover = build_book_picker_popover(&state, &trigger_render);
    book_picker_btn.set_popover(Some(&book_popover));

    let appearance_popover =
        build_appearance_popover(&state, &window, &toast_label, &trigger_render);
    appearance_btn.set_popover(Some(&appearance_popover));

    // Build `⋯` overflow menu popover (VOTD, Zen mode, Shortcuts)
    {
        let more_pop = gtk4::Popover::new();
        let more_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        more_box.set_margin_start(10);
        more_box.set_margin_end(10);
        more_box.set_margin_top(10);
        more_box.set_margin_bottom(10);
        more_box.set_width_request(210);

        let votd_item = gtk4::Button::with_label("Verse of the Day");
        votd_item.add_css_class("selah-sidebar-row");
        set_pointer(&votd_item);
        {
            let st = Rc::clone(&state);
            let win = window.clone();
            let trig = Rc::clone(&trigger_render);
            let mp = more_pop.clone();
            votd_item.connect_clicked(move |_| {
                mp.popdown();
                show_votd_dialog(&st, &win, &trig);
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
            let win = window.clone();
            let mp = more_pop.clone();
            keys_item.connect_clicked(move |_| {
                mp.popdown();
                show_shortcuts_dialog(&win);
            });
        }

        more_box.append(&votd_item);
        more_box.append(&zen_item);
        more_box.append(&keys_item);
        more_pop.set_child(Some(&more_box));
        more_btn.set_popover(Some(&more_pop));
    }

    // =========================================================================
    // MAIN CHAPTER RENDERER (Offline BSB + YouVersion HTML + Local Download Cache)
    // =========================================================================
    let render_chapter: Rc<dyn Fn()> = {
        let state = Rc::clone(&state);
        let reading_container = reading_container.clone();
        let book_picker_btn = book_picker_btn.clone();
        let version_label = version_label.clone();
        let reading_scroll = reading_scroll.clone();
        let window = window.clone();
        let toast_label = toast_label.clone();
        let trigger_render = Rc::clone(&trigger_render);
        let audio_btn = audio_btn.clone();

        Rc::new(move || {
            let (epoch, yvp_id_opt, book, chapter, active_abbrev) = {
                let mut st = state.borrow_mut();
                st.render_epoch = st.render_epoch.wrapping_add(1);
                let epoch = st.render_epoch;
                st.persist_prefs();
                let Some(book) = st.current_book().cloned() else {
                    return;
                };
                let ch = st.current_chapter;
                let usfm = format!("{}.{ch}", book.usfm);
                let _ = st
                    .study
                    .record_history(&usfm, &format!("{} {ch}", book.name));
                (
                    epoch,
                    st.active_yvp_id(),
                    book,
                    ch,
                    st.active_abbrev.clone(),
                )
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

            // Remote YouVersion translation (HTML parsed into structured ChapterDocument!)
            if let Some(yvp_id) = yvp_id_opt {
                audio_btn.set_visible(true);
                let usfm_ref = format!("{}.{chapter}", book.usfm);

                // Fast path: check locally downloaded chapter cache first!
                let cached_html_opt = state
                    .borrow()
                    .study
                    .get_downloaded_chapter(yvp_id, &usfm_ref)
                    .ok()
                    .flatten();
                if let Some(cached_html) = cached_html_opt {
                    let doc = parse_youversion_html(
                        &book.usfm,
                        &book.name,
                        chapter,
                        &active_abbrev,
                        &format!("{active_abbrev} via YouVersion Platform"),
                        &cached_html,
                    );
                    render_document(
                        &state,
                        &reading_container,
                        &doc,
                        &highlights,
                        &window,
                        &toast_label,
                        &trigger_render,
                    );
                    reading_scroll.vadjustment().set_value(0.0);
                    return;
                }

                clear_box(&reading_container);
                let loading = gtk4::Label::new(Some("Loading chapter from YouVersion…"));
                loading.add_css_class("selah-muted");
                loading.set_halign(gtk4::Align::Center);
                loading.set_margin_top(64);
                reading_container.append(&loading);
                reading_scroll.vadjustment().set_value(0.0);

                let (tx, rx) =
                    std::sync::mpsc::channel::<Result<(ChapterDocument, String), String>>();
                let book_usfm = book.usfm.clone();
                let book_name = book.name.clone();
                std::thread::spawn(move || {
                    let res = (|| -> Result<(ChapterDocument, String), String> {
                        let rt = tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build()
                            .map_err(|e| e.to_string())?;
                        rt.block_on(async {
                            let key = load_app_key()
                                .await
                                .ok_or_else(|| "No YouVersion App Key active".to_string())?;
                            let client = YouVersionClient::new(key).map_err(|e| e.to_string())?;
                            let meta = client.get_bible(yvp_id).await.map_err(|e| e.to_string())?;
                            let usfm = format!("{book_usfm}.{chapter}");
                            let resp = client
                                .get_passage_html(yvp_id, &usfm)
                                .await
                                .map_err(|e| e.to_string())?;
                            let credit = meta.attribution_or_fallback();
                            let doc = parse_youversion_html(
                                &book_usfm,
                                &book_name,
                                chapter,
                                meta.display_abbrev(),
                                &credit,
                                &resp.content,
                            );
                            Ok((doc, resp.content))
                        })
                    })();
                    let _ = tx.send(res);
                });

                let st_p = Rc::clone(&state);
                let container_p = reading_container.clone();
                let ver_lbl_p = version_label.clone();
                let win_p = window.clone();
                let toast_p = toast_label.clone();
                let trig_p = Rc::clone(&trigger_render);
                let hl_p = highlights.clone();
                let usfm_cache = usfm_ref.clone();

                glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
                    if let Ok(res) = rx.try_recv() {
                        if st_p.borrow().render_epoch != epoch {
                            return glib::ControlFlow::Break;
                        }
                        match res {
                            Ok((doc, raw_html)) => {
                                {
                                    let mut g = st_p.borrow_mut();
                                    g.active_abbrev = doc.translation_abbrev.clone();
                                    let _ = g.study.save_downloaded_chapter(
                                        yvp_id,
                                        &usfm_cache,
                                        &raw_html,
                                    );
                                }
                                ver_lbl_p.set_text(&doc.translation_abbrev);
                                render_document(
                                    &st_p,
                                    &container_p,
                                    &doc,
                                    &hl_p,
                                    &win_p,
                                    &toast_p,
                                    &trig_p,
                                );
                            }
                            Err(msg) => {
                                clear_box(&container_p);
                                let err_lbl = gtk4::Label::new(Some(&format!(
                                    "Could not load chapter from YouVersion: {msg}"
                                )));
                                err_lbl.add_css_class("selah-muted");
                                err_lbl.set_wrap(true);
                                err_lbl.set_margin_top(48);
                                container_p.append(&err_lbl);

                                let fb = gtk4::Button::with_label("Switch to Offline BSB");
                                fb.add_css_class("selah-accent-btn");
                                fb.set_halign(gtk4::Align::Center);
                                fb.set_margin_top(16);
                                set_pointer(&fb);
                                let st_f = Rc::clone(&st_p);
                                let tr_f = Rc::clone(&trig_p);
                                fb.connect_clicked(move |_| {
                                    {
                                        let mut g = st_f.borrow_mut();
                                        g.prefs.active_bible_id = "local:BSB".to_string();
                                        g.active_abbrev = "BSB".to_string();
                                        g.persist_prefs();
                                    }
                                    tr_f();
                                });
                                container_p.append(&fb);
                            }
                        }
                        glib::ControlFlow::Break
                    } else {
                        glib::ControlFlow::Continue
                    }
                });
                return;
            }

            // Default: instant Offline BSB rendered via the same publication-grade ChapterDocument!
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
                    &window,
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
    // WIRE TOPBAR, FLOATING ARROWS, AUDIO, AND KEYBOARD SHORTCUTS
    // =========================================================================
    {
        let st = Rc::clone(&state);
        let sb_root = sidebar.root.clone();
        sidebar_btn.connect_clicked(move |_| {
            let mut g = st.borrow_mut();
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
        let win = window.clone();
        let trig = Rc::clone(&trigger_render);
        search_btn.connect_clicked(move |_| {
            open_search_modal(&st, &win, &trig);
        });
    }
    {
        let st = Rc::clone(&state);
        let ab = audio_bar.clone();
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
            match (bid_opt, book_opt) {
                (Some(bid), Some(book)) => {
                    ab.play_chapter(bid, book.usfm, ch, format!("{} {ch}", book.name), &toast);
                }
                _ => {
                    show_toast(
                        &toast,
                        "Switch to a YouVersion translation with audio (e.g. ASV)",
                    );
                }
            }
        });
    }

    // Keyboard-first shortcuts
    let key_ctrl = gtk4::EventControllerKey::new();
    {
        let st = Rc::clone(&state);
        let trig = Rc::clone(&trigger_render);
        let sb_root = sidebar.root.clone();
        let scroll = reading_scroll.clone();
        let win_ref = window.clone();

        key_ctrl.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);

            if ctrl {
                match key {
                    gdk::Key::k | gdk::Key::K => {
                        open_search_modal(&st, &win_ref, &trig);
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::b | gdk::Key::B => {
                        let mut g = st.borrow_mut();
                        g.sidebar_visible = !g.sidebar_visible;
                        sb_root.set_visible(g.sidebar_visible);
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::q | gdk::Key::Q => {
                        win_ref.close();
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

            match key {
                gdk::Key::slash | gdk::Key::g => {
                    open_search_modal(&st, &win_ref, &trig);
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
                gdk::Key::Escape => {
                    if !st.borrow().selected_verses.is_empty() {
                        st.borrow_mut().selected_verses.clear();
                        trig();
                        return glib::Propagation::Stop;
                    }
                    glib::Propagation::Proceed
                }
                gdk::Key::question => {
                    show_shortcuts_dialog(&win_ref);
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

    // Event-driven Omarchy live theme watcher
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
        let st = Rc::clone(&state);
        glib::timeout_add_local(std::time::Duration::from_millis(200), move || {
            let mut updated = false;
            while let Ok(new_theme) = rx.try_recv() {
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
    Ok(())
}

fn show_votd_dialog(
    state: &Rc<RefCell<AppState>>,
    parent: &adw::ApplicationWindow,
    on_navigate: &Rc<dyn Fn()>,
) {
    let dialog = adw::AlertDialog::builder()
        .heading("Verse of the Day")
        .body("Loading today's Scripture…")
        .build();
    dialog.add_response("close", "Close");
    dialog.add_response("open", "Open Chapter");
    dialog.set_response_appearance("open", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("close"));
    dialog.present(Some(parent));

    let offline_fallback = state.borrow().bible.offline_votd().ok();
    let (tx, rx) = std::sync::mpsc::channel::<VotdPayload>();

    std::thread::spawn(move || {
        let live = (|| -> Option<VotdPayload> {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?;
            rt.block_on(async {
                let key = load_app_key().await?;
                let client = YouVersionClient::new(key).ok()?;
                let yv = client.get_votd(Local::now().ordinal()).await.ok()?;
                let bible = OfflineBible::open_default().ok()?;
                let passage = bible.passage_str(&yv.passage_id).ok()?;
                let text = passage
                    .verses
                    .iter()
                    .map(|v| format!("{} {}", v.verse, v.text))
                    .collect::<Vec<_>>()
                    .join(" ");
                let body = format!("{text}\n\n— {}", passage.copyright);
                let parsed = parse_reference(&yv.passage_id)
                    .ok()
                    .map(|p| (p.book_usfm, p.chapter));
                Some((
                    format!(
                        "Verse of the Day — {} ({})",
                        passage.reference, passage.translation
                    ),
                    body,
                    parsed,
                ))
            })
        })();

        if let Some(res) = live {
            let _ = tx.send(res);
        } else if let Some(entry) = offline_fallback {
            let text = entry
                .passage
                .verses
                .iter()
                .map(|v| format!("{} {}", v.verse, v.text))
                .collect::<Vec<_>>()
                .join(" ");
            let body = format!("{text}\n\n— {}", entry.passage.copyright);
            let parsed = parse_reference(&entry.passage_usfm)
                .ok()
                .map(|p| (p.book_usfm, p.chapter));
            let _ = tx.send((
                format!(
                    "Verse of the Day — {} ({})",
                    entry.passage.reference, entry.passage.translation
                ),
                body,
                parsed,
            ));
        } else {
            let _ = tx.send((
                "Verse of the Day".to_string(),
                "Could not load today's Verse of the Day.".to_string(),
                None,
            ));
        }
    });

    let state_resp = Rc::clone(state);
    let nav_resp = Rc::clone(on_navigate);
    let target_ref: Rc<RefCell<Option<(String, u16)>>> = Rc::new(RefCell::new(None));
    let target_poll = Rc::clone(&target_ref);
    let dialog_poll = dialog.clone();

    glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
        if let Ok((heading, body, parsed)) = rx.try_recv() {
            dialog_poll.set_heading(Some(&heading));
            dialog_poll.set_body(&body);
            *target_poll.borrow_mut() = parsed;
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });

    dialog.connect_response(None, move |_, response| {
        if response == "open"
            && let Some((usfm, ch)) = target_ref.borrow().clone()
            && jump_to_ref(&state_resp, &usfm, ch)
        {
            nav_resp();
        }
    });
}

fn show_shortcuts_dialog(parent: &adw::ApplicationWindow) {
    let dialog = adw::AlertDialog::builder()
        .heading("Keyboard Shortcuts")
        .body(
            "Ctrl+K / /  —  Open Search & Jump Modal\n\
             [  /  ]     —  Previous / Next Chapter\n\
             j  /  k     —  Scroll Down / Up\n\
             Ctrl+B      —  Toggle Sidebar\n\
             z           —  Distraction-Free Zen Mode\n\
             Ctrl++ / -  —  Adjust Reading Font Size\n\
             Esc         —  Clear Verse Selection\n\
             ?           —  Show Keyboard Shortcuts\n\
             q / Ctrl+Q  —  Quit Selah",
        )
        .build();
    dialog.add_response("close", "Close");
    dialog.set_default_response(Some("close"));
    dialog.present(Some(parent));
}
