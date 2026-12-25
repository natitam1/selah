//! PC-native Versions & Languages Modal (`adw::Dialog`), inspired by YouVersion mobile's
//! Versions + Select a Language flow and translated for desktop:
//! - Never loads all 360+ versions at once: lazily fetches ONLY the active language.
//! - Downloaded section at top (Offline BSB + user-downloaded YouVersion versions with `⋮` menu).
//! - Language selector pill opens the 2-tab Language view (Suggested vs All, paginated).
//! - Audio speaker badge (`🔊`) shown on versions that have YouVersion Audio Bibles.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use chrono::Utc;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::DownloadedVersion;
use selah_youversion::{BibleSummary, LanguageItem, YouVersionClient, load_app_key};

use crate::ui::state::{AppState, clear_box, set_pointer, show_toast};

const SUGGESTED_LANGS: &[(&str, &str, &str)] = &[
    ("en", "English", "English"),
    ("am", "አማርኛ", "Amharic"),
    ("om", "Afaan Oromoo", "Oromo"),
    ("ti", "ትግርኛ", "Tigrinya"),
    ("es", "Español", "Spanish"),
    ("fr", "Français", "French"),
    ("de", "Deutsch", "German"),
    ("pt", "Português", "Portuguese"),
    ("ar", "العربية", "Arabic"),
    ("ko", "한국어", "Korean"),
    ("zh", "中文", "Chinese"),
    ("sw", "Kiswahili", "Swahili"),
];

pub fn open_versions_modal(
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    toast_label: &gtk4::Label,
    on_version_changed: &Rc<dyn Fn()>,
) {
    let dialog = adw::Dialog::builder()
        .title("Versions")
        .content_width(540)
        .content_height(620)
        .build();

    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::SlideLeftRight);
    stack.set_transition_duration(180);

    // =========================================================================
    // PAGE 1: VERSIONS (Downloaded + Selected Language Versions)
    // =========================================================================
    let versions_page = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    versions_page.set_margin_start(20);
    versions_page.set_margin_end(20);
    versions_page.set_margin_top(18);
    versions_page.set_margin_bottom(18);

    let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let hdr_title = gtk4::Label::new(Some("Versions"));
    hdr_title.add_css_class("selah-book-title");
    hdr_title.set_halign(gtk4::Align::Start);
    hdr_title.set_hexpand(true);
    hdr_row.append(&hdr_title);

    let close_btn = gtk4::Button::from_icon_name("window-close-symbolic");
    close_btn.add_css_class("selah-icon-btn");
    set_pointer(&close_btn);
    {
        let dlg = dialog.clone();
        close_btn.connect_clicked(move |_| {
            dlg.close();
        });
    }
    hdr_row.append(&close_btn);
    versions_page.append(&hdr_row);

    // Language selector pill (like mobile's "🌐 Language · English ▸")
    let active_lang = state.borrow().prefs.active_language.clone();
    let lang_pill_btn = gtk4::Button::new();
    lang_pill_btn.add_css_class("selah-pill-btn");
    set_pointer(&lang_pill_btn);
    let lang_pill_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    let globe = gtk4::Image::from_icon_name("preferences-desktop-locale-symbolic");
    globe.set_pixel_size(15);
    let lang_left = gtk4::Label::new(Some("Language"));
    lang_left.set_halign(gtk4::Align::Start);
    lang_left.set_hexpand(true);
    let lang_right = gtk4::Label::new(Some(&format!("{}  ▸", lang_display_label(&active_lang))));
    lang_right.add_css_class("selah-muted");
    lang_pill_box.append(&globe);
    lang_pill_box.append(&lang_left);
    lang_pill_box.append(&lang_right);
    lang_pill_btn.set_child(Some(&lang_pill_box));
    versions_page.append(&lang_pill_btn);

    let filter_entry = gtk4::SearchEntry::new();
    filter_entry.set_placeholder_text(Some("Filter versions in this language…"));
    versions_page.append(&filter_entry);

    let v_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let v_list = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    v_scroll.set_child(Some(&v_list));
    versions_page.append(&v_scroll);

    stack.add_named(&versions_page, Some("versions"));

    // =========================================================================
    // PAGE 2: SELECT A LANGUAGE (Suggested vs All, lazy paginated)
    // =========================================================================
    let lang_page = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    lang_page.set_margin_start(20);
    lang_page.set_margin_end(20);
    lang_page.set_margin_top(18);
    lang_page.set_margin_bottom(18);

    let l_hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let back_btn = gtk4::Button::from_icon_name("go-previous-symbolic");
    back_btn.add_css_class("selah-icon-btn");
    set_pointer(&back_btn);
    {
        let st_k = stack.clone();
        back_btn.connect_clicked(move |_| st_k.set_visible_child_name("versions"));
    }
    let l_title = gtk4::Label::new(Some("Select a Language"));
    l_title.add_css_class("selah-book-title");
    l_title.set_halign(gtk4::Align::Start);
    l_title.set_hexpand(true);
    l_hdr.append(&back_btn);
    l_hdr.append(&l_title);
    lang_page.append(&l_hdr);

    let lang_search = gtk4::SearchEntry::new();
    lang_search.set_placeholder_text(Some("Search languages…"));
    lang_page.append(&lang_search);

    let lang_tabs = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    lang_tabs.set_halign(gtk4::Align::Center);
    let tab_suggested = gtk4::Button::with_label("Suggested");
    let tab_all = gtk4::Button::with_label("All");
    tab_suggested.add_css_class("selah-accent-btn");
    tab_all.add_css_class("selah-pill-btn");
    set_pointer(&tab_suggested);
    set_pointer(&tab_all);
    lang_tabs.append(&tab_suggested);
    lang_tabs.append(&tab_all);
    lang_page.append(&lang_tabs);

    let l_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let l_list = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    l_scroll.set_child(Some(&l_list));
    lang_page.append(&l_scroll);

    stack.add_named(&lang_page, Some("languages"));
    stack.set_visible_child_name("versions");

    dialog.set_child(Some(&stack));

    // Shared modal state for lazy loading
    let loaded_versions: Rc<RefCell<Vec<BibleSummary>>> = Rc::new(RefCell::new(Vec::new()));
    let audio_bible_ids: Rc<RefCell<HashSet<u32>>> = Rc::new(RefCell::new(HashSet::new()));
    let all_langs_cache: Rc<RefCell<Vec<LanguageItem>>> = Rc::new(RefCell::new(Vec::new()));
    let all_langs_next: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let show_all_tab: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));

    // Helper to render the Versions list (Downloaded + Available in selected language)
    let render_versions_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));
    let render_versions: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let v_list = v_list.clone();
        let filter_entry = filter_entry.clone();
        let loaded_versions = Rc::clone(&loaded_versions);
        let audio_bible_ids = Rc::clone(&audio_bible_ids);
        let dialog = dialog.clone();
        let toast_label = toast_label.clone();
        let on_version_changed = Rc::clone(on_version_changed);
        let render_slot_in = Rc::clone(&render_versions_slot);

        Rc::new(move || {
            clear_box(&v_list);
            let q = filter_entry.text().trim().to_ascii_lowercase();
            let active_id = state.borrow().prefs.active_bible_id.clone();
            let active_lang = state.borrow().prefs.active_language.clone();
            let downloaded = state
                .borrow()
                .study
                .list_downloaded_versions()
                .unwrap_or_default();
            let downloaded_ids: HashSet<u32> = downloaded.iter().map(|d| d.bible_id).collect();
            let audio_set = audio_bible_ids.borrow().clone();

            // 1. Downloaded Section
            let dl_hdr = gtk4::Label::new(Some("Downloaded"));
            dl_hdr.add_css_class("selah-sidebar-section");
            dl_hdr.set_halign(gtk4::Align::Start);
            v_list.append(&dl_hdr);

            // Always show bundled Offline BSB
            if q.is_empty() || "bsb berean standard bible".contains(&q) {
                v_list.append(&build_version_row(
                    "BSB",
                    "Berean Standard Bible (Bundled Offline)",
                    false,
                    active_id == "local:BSB",
                    true,
                    {
                        let st = Rc::clone(&state);
                        let dlg = dialog.clone();
                        let cb = Rc::clone(&on_version_changed);
                        Rc::new(move || {
                            {
                                let mut g = st.borrow_mut();
                                g.prefs.active_bible_id = "local:BSB".to_string();
                                g.active_abbrev = "BSB".to_string();
                                g.active_audio_bible_id = None;
                                g.persist_prefs();
                            }
                            dlg.close();
                            cb();
                        })
                    },
                    None,
                    None,
                ));
            }

            for ver in &downloaded {
                if !q.is_empty()
                    && !ver.abbreviation.to_ascii_lowercase().contains(&q)
                    && !ver.title.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                let is_active = active_id == format!("yvp:{}", ver.bible_id);
                let bid = ver.bible_id;
                let abbrev = ver.abbreviation.clone();
                let remove_cb: Rc<dyn Fn()> = {
                    let st = Rc::clone(&state);
                    let rs = Rc::clone(&render_slot_in);
                    let toast = toast_label.clone();
                    Rc::new(move || {
                        let _ = st.borrow().study.remove_downloaded_version(bid);
                        show_toast(&toast, "Removed downloaded version");
                        if let Some(f) = rs.borrow().as_ref() {
                            f();
                        }
                    })
                };
                v_list.append(&build_version_row(
                    &ver.abbreviation,
                    &ver.title,
                    ver.has_audio || audio_set.contains(&ver.bible_id),
                    is_active,
                    true,
                    {
                        let st = Rc::clone(&state);
                        let dlg = dialog.clone();
                        let cb = Rc::clone(&on_version_changed);
                        Rc::new(move || {
                            {
                                let mut g = st.borrow_mut();
                                g.prefs.active_bible_id = format!("yvp:{bid}");
                                g.active_abbrev = abbrev.clone();
                                g.persist_prefs();
                            }
                            dlg.close();
                            cb();
                        })
                    },
                    None,
                    Some(remove_cb),
                ));
            }

            // 2. Language Versions Section (lazily loaded for active_lang only)
            let avail_hdr = gtk4::Label::new(Some(&format!(
                "{} Versions",
                lang_display_label(&active_lang)
            )));
            avail_hdr.add_css_class("selah-sidebar-section");
            avail_hdr.set_halign(gtk4::Align::Start);
            avail_hdr.set_margin_top(12);
            v_list.append(&avail_hdr);

            let items = loaded_versions.borrow().clone();
            if items.is_empty() {
                let empty = gtk4::Label::new(Some(
                    "No licensed YouVersion versions returned for this language yet. You can accept more free licenses at platform.youversion.com/platform/licenses.",
                ));
                empty.add_css_class("selah-muted");
                empty.set_wrap(true);
                empty.set_halign(gtk4::Align::Start);
                empty.set_xalign(0.0);
                v_list.append(&empty);
            } else {
                for b in items {
                    let abbrev = b.display_abbrev().to_string();
                    let title = b.display_title().to_string();
                    if !q.is_empty()
                        && !abbrev.to_ascii_lowercase().contains(&q)
                        && !title.to_ascii_lowercase().contains(&q)
                    {
                        continue;
                    }
                    let bid = b.id;
                    let has_audio = audio_set.contains(&bid);
                    let is_active = active_id == format!("yvp:{bid}");
                    let is_dl = downloaded_ids.contains(&bid);

                    let download_cb: Option<Rc<dyn Fn()>> = if is_dl {
                        None
                    } else {
                        let st = Rc::clone(&state);
                        let abbrev_c = abbrev.clone();
                        let title_c = title.clone();
                        let lang_c = active_lang.clone();
                        let rs = Rc::clone(&render_slot_in);
                        let toast = toast_label.clone();
                        Some(Rc::new(move || {
                            let _ = st
                                .borrow()
                                .study
                                .save_downloaded_version(&DownloadedVersion {
                                    bible_id: bid,
                                    abbreviation: abbrev_c.clone(),
                                    title: title_c.clone(),
                                    language_tag: lang_c.clone(),
                                    copyright: format!(
                                        "{title_c} ({abbrev_c}) via YouVersion Platform"
                                    ),
                                    has_audio,
                                    downloaded_at: Utc::now().timestamp(),
                                });
                            show_toast(&toast, &format!("Saved {abbrev_c} to Downloaded"));
                            if let Some(f) = rs.borrow().as_ref() {
                                f();
                            }
                        }))
                    };

                    v_list.append(&build_version_row(
                        &abbrev,
                        &title,
                        has_audio,
                        is_active,
                        is_dl,
                        {
                            let st = Rc::clone(&state);
                            let dlg = dialog.clone();
                            let cb = Rc::clone(&on_version_changed);
                            let abbrev_s = abbrev.clone();
                            Rc::new(move || {
                                {
                                    let mut g = st.borrow_mut();
                                    g.prefs.active_bible_id = format!("yvp:{bid}");
                                    g.active_abbrev = abbrev_s.clone();
                                    g.persist_prefs();
                                }
                                dlg.close();
                                cb();
                            })
                        },
                        download_cb,
                        None,
                    ));
                }
            }
        })
    };
    *render_versions_slot.borrow_mut() = Some(Rc::clone(&render_versions));

    // Lazy loader for a single language's versions + audio flags
    let fetch_lang_versions: Rc<dyn Fn(String)> = {
        let loaded_versions = Rc::clone(&loaded_versions);
        let audio_bible_ids = Rc::clone(&audio_bible_ids);
        let v_list = v_list.clone();
        let render_versions = Rc::clone(&render_versions);
        let lang_right = lang_right.clone();

        Rc::new(move |lang: String| {
            lang_right.set_text(&format!("{}  ▸", lang_display_label(&lang)));
            clear_box(&v_list);
            let loading = gtk4::Label::new(Some("Loading versions…"));
            loading.add_css_class("selah-muted");
            loading.set_halign(gtk4::Align::Start);
            v_list.append(&loading);

            let (tx, rx) =
                std::sync::mpsc::channel::<Result<(Vec<BibleSummary>, HashSet<u32>), String>>();
            std::thread::spawn(move || {
                let res = (|| -> Result<(Vec<BibleSummary>, HashSet<u32>), String> {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| e.to_string())?;
                    rt.block_on(async {
                        let key = load_app_key()
                            .await
                            .ok_or_else(|| "No YouVersion App Key active".to_string())?;
                        let client = YouVersionClient::new(key).map_err(|e| e.to_string())?;
                        let page = client
                            .list_bibles(&[lang.as_str()], None)
                            .await
                            .map_err(|e| e.to_string())?;
                        let mut audio_ids = HashSet::new();
                        if let Ok(audio_page) = client.list_audio_bibles(None, None).await {
                            for a in audio_page.data {
                                for bid in a.bible_ids {
                                    audio_ids.insert(bid);
                                }
                            }
                        }
                        Ok((page.data, audio_ids))
                    })
                })();
                let _ = tx.send(res);
            });

            let lv = Rc::clone(&loaded_versions);
            let ab = Rc::clone(&audio_bible_ids);
            let rv = Rc::clone(&render_versions);
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
                if let Ok(res) = rx.try_recv() {
                    if let Ok((items, audio_ids)) = res {
                        *lv.borrow_mut() = items;
                        *ab.borrow_mut() = audio_ids;
                    } else {
                        lv.borrow_mut().clear();
                    }
                    rv();
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
        })
    };

    // Language list renderer (Suggested vs All paginated)
    let render_langs_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));
    let load_more_langs: Rc<dyn Fn()> = {
        let all_langs_cache = Rc::clone(&all_langs_cache);
        let all_langs_next = Rc::clone(&all_langs_next);
        let render_langs_slot = Rc::clone(&render_langs_slot);

        Rc::new(move || {
            let tok = all_langs_next.borrow().clone();
            let (tx, rx) =
                std::sync::mpsc::channel::<Result<(Vec<LanguageItem>, Option<String>), String>>();
            std::thread::spawn(move || {
                let res = (|| -> Result<(Vec<LanguageItem>, Option<String>), String> {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| e.to_string())?;
                    rt.block_on(async {
                        let key = load_app_key()
                            .await
                            .ok_or_else(|| "No App Key".to_string())?;
                        let client = YouVersionClient::new(key).map_err(|e| e.to_string())?;
                        let page = client
                            .list_languages(None, tok.as_deref(), 50)
                            .await
                            .map_err(|e| e.to_string())?;
                        Ok((page.data, page.next_page_token))
                    })
                })();
                let _ = tx.send(res);
            });

            let cache = Rc::clone(&all_langs_cache);
            let next_ref = Rc::clone(&all_langs_next);
            let r_slot = Rc::clone(&render_langs_slot);
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
                if let Ok(res) = rx.try_recv() {
                    if let Ok((items, next)) = res {
                        cache.borrow_mut().extend(items);
                        *next_ref.borrow_mut() = next;
                    }
                    if let Some(f) = r_slot.borrow().as_ref() {
                        f();
                    }
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
        })
    };

    let render_langs: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let l_list = l_list.clone();
        let lang_search = lang_search.clone();
        let show_all_tab = Rc::clone(&show_all_tab);
        let all_langs_cache = Rc::clone(&all_langs_cache);
        let all_langs_next = Rc::clone(&all_langs_next);
        let stack = stack.clone();
        let fetch_lang_versions = Rc::clone(&fetch_lang_versions);
        let load_more_langs = Rc::clone(&load_more_langs);

        Rc::new(move || {
            clear_box(&l_list);
            let q = lang_search.text().trim().to_ascii_lowercase();
            let all_mode = *show_all_tab.borrow();

            let pick_lang = |code: String| {
                let st = Rc::clone(&state);
                let stk = stack.clone();
                let flv = Rc::clone(&fetch_lang_versions);
                move |_: &gtk4::Button| {
                    {
                        let mut g = st.borrow_mut();
                        g.prefs.active_language = code.clone();
                        g.persist_prefs();
                    }
                    stk.set_visible_child_name("versions");
                    flv(code.clone());
                }
            };

            if !all_mode {
                for (code, native, english) in SUGGESTED_LANGS {
                    if !q.is_empty()
                        && !native.to_ascii_lowercase().contains(&q)
                        && !english.to_ascii_lowercase().contains(&q)
                        && !code.to_ascii_lowercase().contains(&q)
                    {
                        continue;
                    }
                    let btn = language_row(native, Some(english));
                    btn.connect_clicked(pick_lang((*code).to_string()));
                    l_list.append(&btn);
                }
            } else {
                let items = all_langs_cache.borrow().clone();
                if items.is_empty() {
                    let loading = gtk4::Label::new(Some("Loading languages from YouVersion…"));
                    loading.add_css_class("selah-muted");
                    l_list.append(&loading);
                    return;
                }
                for item in items {
                    let native = item.native_name().to_string();
                    let english = item.english_name().map(str::to_string);
                    if !q.is_empty()
                        && !native.to_ascii_lowercase().contains(&q)
                        && !item.id.to_ascii_lowercase().contains(&q)
                        && !english
                            .as_deref()
                            .is_some_and(|e| e.to_ascii_lowercase().contains(&q))
                    {
                        continue;
                    }
                    let btn = language_row(&native, english.as_deref());
                    btn.connect_clicked(pick_lang(item.id.clone()));
                    l_list.append(&btn);
                }
                if all_langs_next.borrow().is_some() {
                    let more = gtk4::Button::with_label("Load more languages");
                    more.add_css_class("selah-pill-btn");
                    more.set_margin_top(8);
                    set_pointer(&more);
                    let lm = Rc::clone(&load_more_langs);
                    more.connect_clicked(move |_| lm());
                    l_list.append(&more);
                }
            }
        })
    };
    *render_langs_slot.borrow_mut() = Some(Rc::clone(&render_langs));

    {
        let st_k = stack.clone();
        let rl = Rc::clone(&render_langs);
        lang_pill_btn.connect_clicked(move |_| {
            rl();
            st_k.set_visible_child_name("languages");
        });
    }
    {
        let rv = Rc::clone(&render_versions);
        filter_entry.connect_search_changed(move |_| rv());
    }
    {
        let rl = Rc::clone(&render_langs);
        lang_search.connect_search_changed(move |_| rl());
    }
    {
        let sat = Rc::clone(&show_all_tab);
        let ts = tab_suggested.clone();
        let ta = tab_all.clone();
        let rl = Rc::clone(&render_langs);
        tab_suggested.connect_clicked(move |_| {
            *sat.borrow_mut() = false;
            ts.remove_css_class("selah-pill-btn");
            ts.add_css_class("selah-accent-btn");
            ta.remove_css_class("selah-accent-btn");
            ta.add_css_class("selah-pill-btn");
            rl();
        });
    }
    {
        let sat = Rc::clone(&show_all_tab);
        let ts = tab_suggested.clone();
        let ta = tab_all.clone();
        let cache = Rc::clone(&all_langs_cache);
        let lm = Rc::clone(&load_more_langs);
        let rl = Rc::clone(&render_langs);
        tab_all.connect_clicked(move |_| {
            *sat.borrow_mut() = true;
            ta.remove_css_class("selah-pill-btn");
            ta.add_css_class("selah-accent-btn");
            ts.remove_css_class("selah-accent-btn");
            ts.add_css_class("selah-pill-btn");
            if cache.borrow().is_empty() {
                lm();
            }
            rl();
        });
    }

    fetch_lang_versions(active_lang);
    dialog.present(Some(window));
}

#[allow(clippy::too_many_arguments)]
fn build_version_row(
    abbrev: &str,
    title: &str,
    has_audio: bool,
    is_active: bool,
    is_downloaded: bool,
    on_select: Rc<dyn Fn()>,
    on_download: Option<Rc<dyn Fn()>>,
    on_remove: Option<Rc<dyn Fn()>>,
) -> gtk4::Box {
    let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    container.add_css_class("selah-card");

    let select_btn = gtk4::Button::new();
    select_btn.add_css_class("selah-sidebar-row");
    select_btn.set_hexpand(true);
    set_pointer(&select_btn);

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let abbr_lbl = gtk4::Label::new(Some(abbrev));
    abbr_lbl.set_halign(gtk4::Align::Start);
    top.append(&abbr_lbl);

    if has_audio {
        let spk = gtk4::Image::from_icon_name("audio-volume-high-symbolic");
        spk.set_pixel_size(13);
        spk.set_tooltip_text(Some("Audio Bible available"));
        top.append(&spk);
    }
    if is_active {
        let badge = gtk4::Label::new(Some("Active"));
        badge.add_css_class("selah-badge");
        top.append(&badge);
    } else if is_downloaded {
        let badge = gtk4::Label::new(Some("Offline"));
        badge.add_css_class("selah-badge");
        top.append(&badge);
    }

    let title_lbl = gtk4::Label::new(Some(title));
    title_lbl.add_css_class("selah-muted");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    vbox.append(&top);
    vbox.append(&title_lbl);
    select_btn.set_child(Some(&vbox));
    select_btn.connect_clicked(move |_| on_select());
    container.append(&select_btn);

    if let Some(dl_cb) = on_download {
        let dl_btn = gtk4::Button::from_icon_name("folder-download-symbolic");
        dl_btn.add_css_class("selah-icon-btn");
        dl_btn.set_valign(gtk4::Align::Center);
        dl_btn.set_tooltip_text(Some("Save to Downloaded"));
        set_pointer(&dl_btn);
        dl_btn.connect_clicked(move |_| dl_cb());
        container.append(&dl_btn);
    }

    if let Some(rm_cb) = on_remove {
        let rm_btn = gtk4::Button::from_icon_name("user-trash-symbolic");
        rm_btn.add_css_class("selah-icon-btn");
        rm_btn.set_valign(gtk4::Align::Center);
        rm_btn.set_tooltip_text(Some("Remove from Downloaded"));
        set_pointer(&rm_btn);
        rm_btn.connect_clicked(move |_| rm_cb());
        container.append(&rm_btn);
    }

    container
}

fn language_row(native: &str, english: Option<&str>) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("selah-sidebar-row");
    set_pointer(&btn);

    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let left = gtk4::Label::new(Some(native));
    left.set_halign(gtk4::Align::Start);
    left.set_hexpand(true);
    row.append(&left);

    if let Some(en) = english
        && en != native
    {
        let right = gtk4::Label::new(Some(en));
        right.add_css_class("selah-muted");
        row.append(&right);
    }
    btn.set_child(Some(&row));
    btn
}

fn lang_display_label(code: &str) -> String {
    for (c, native, _) in SUGGESTED_LANGS {
        if c.eq_ignore_ascii_case(code) {
            return (*native).to_string();
        }
    }
    code.to_uppercase()
}
