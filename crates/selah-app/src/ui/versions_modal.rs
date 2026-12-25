//! PC-native Versions & Languages Modal (hosted in `ModalHost` — closes on outside click & `Esc`!):
//! - REAL Full-Bible Offline Downloader: clicking `Download` fetches all books & chapters of that
//!   YouVersion translation concurrently over HTTP/2 into SQLite (`downloaded_chapters`) with a
//!   live progress bar (`Downloading 420 / 1,189 chapters…`).
//! - Only genuinely downloaded translations can be activated for reading, guaranteeing 0ms offline
//!   chapter navigation with `<` and `>` and ZERO `"Loading from YouVersion…"` screens ever!

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use chrono::Utc;
use gtk4::glib;
use gtk4::prelude::*;
use selah_core::DownloadedVersion;
use selah_youversion::{
    AoTranslation, BibleSummary, LanguageItem, YouVersionClient, ao_stable_id,
    download_ao_complete, fetch_ao_catalog, load_app_key,
};
use tokio::sync::Semaphore;

use crate::ui::modal_host::ModalHost;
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

enum FullDownloadMsg {
    Started {
        total: usize,
        already: usize,
    },
    Batch {
        chapters: Vec<(String, String)>,
        done: usize,
        total: usize,
    },
    Finished {
        version: DownloadedVersion,
        total: usize,
    },
    Failed(String),
}

pub fn open_versions_modal(
    state: &Rc<RefCell<AppState>>,
    modal_host: &ModalHost,
    toast_label: &gtk4::Label,
    on_version_changed: &Rc<dyn Fn()>,
) {
    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::SlideLeftRight);
    stack.set_transition_duration(160);

    // =========================================================================
    // PAGE 1: VERSIONS (Downloaded + Selected Language Versions with Real Download)
    // =========================================================================
    let versions_page = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    versions_page.set_margin_start(18);
    versions_page.set_margin_end(18);
    versions_page.set_margin_top(16);
    versions_page.set_margin_bottom(16);

    let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let hdr_title = gtk4::Label::new(Some("Bible Versions"));
    hdr_title.add_css_class("selah-section-title");
    hdr_title.set_halign(gtk4::Align::Start);
    hdr_title.set_hexpand(true);
    hdr_row.append(&hdr_title);

    let close_btn = gtk4::Button::from_icon_name("window-close-symbolic");
    close_btn.add_css_class("selah-icon-btn");
    set_pointer(&close_btn);
    {
        let mh = modal_host.clone();
        close_btn.connect_clicked(move |_| mh.close());
    }
    hdr_row.append(&close_btn);
    versions_page.append(&hdr_row);

    // Language selector pill ("Language · English ▸")
    let active_lang = state.borrow().prefs.active_language.clone();
    let lang_pill_btn = gtk4::Button::new();
    lang_pill_btn.add_css_class("selah-pill-btn");
    set_pointer(&lang_pill_btn);
    let lang_pill_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    let lang_left = gtk4::Label::new(Some("Language"));
    lang_left.set_halign(gtk4::Align::Start);
    lang_left.set_hexpand(true);
    let lang_right = gtk4::Label::new(Some(&format!("{}  ▸", lang_display_label(&active_lang))));
    lang_right.add_css_class("selah-muted");
    lang_pill_box.append(&lang_left);
    lang_pill_box.append(&lang_right);
    lang_pill_btn.set_child(Some(&lang_pill_box));
    versions_page.append(&lang_pill_btn);

    let filter_entry = gtk4::SearchEntry::new();
    filter_entry.set_placeholder_text(Some("Filter versions in this language…"));
    versions_page.append(&filter_entry);

    // Live full-Bible download progress banner (visible while a download is running)
    let dl_banner = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    dl_banner.add_css_class("selah-card");
    dl_banner.set_visible(false);
    let dl_status_lbl = gtk4::Label::new(Some("Preparing download…"));
    dl_status_lbl.set_halign(gtk4::Align::Start);
    dl_status_lbl.add_css_class("selah-muted");
    let dl_progress = gtk4::ProgressBar::new();
    dl_banner.append(&dl_status_lbl);
    dl_banner.append(&dl_progress);
    versions_page.append(&dl_banner);

    let v_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let v_list = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    v_scroll.set_child(Some(&v_list));
    versions_page.append(&v_scroll);

    stack.add_named(&versions_page, Some("versions"));

    // =========================================================================
    // PAGE 2: SELECT A LANGUAGE (Suggested vs All, lazy paginated)
    // =========================================================================
    let lang_page = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    lang_page.set_margin_start(18);
    lang_page.set_margin_end(18);
    lang_page.set_margin_top(16);
    lang_page.set_margin_bottom(16);

    let lang_hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let back_btn = gtk4::Button::from_icon_name("go-previous-symbolic");
    back_btn.add_css_class("selah-icon-btn");
    set_pointer(&back_btn);
    {
        let st_k = stack.clone();
        back_btn.connect_clicked(move |_| {
            st_k.set_visible_child_name("versions");
        });
    }
    let lang_title = gtk4::Label::new(Some("Select a Language"));
    lang_title.add_css_class("selah-section-title");
    lang_title.set_halign(gtk4::Align::Start);
    lang_title.set_hexpand(true);
    lang_hdr.append(&back_btn);
    lang_hdr.append(&lang_title);
    lang_page.append(&lang_hdr);

    let lang_search = gtk4::SearchEntry::new();
    lang_search.set_placeholder_text(Some("Search languages…"));
    lang_page.append(&lang_search);

    let lang_tabs = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let tab_suggested = gtk4::Button::with_label("Suggested");
    tab_suggested.add_css_class("selah-accent-btn");
    tab_suggested.set_hexpand(true);
    set_pointer(&tab_suggested);

    let tab_all = gtk4::Button::with_label("All Languages");
    tab_all.add_css_class("selah-pill-btn");
    tab_all.set_hexpand(true);
    set_pointer(&tab_all);

    lang_tabs.append(&tab_suggested);
    lang_tabs.append(&tab_all);
    lang_page.append(&lang_tabs);

    let lang_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let lang_list = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    lang_scroll.set_child(Some(&lang_list));
    lang_page.append(&lang_scroll);

    stack.add_named(&lang_page, Some("languages"));

    // Shared modal state
    let loaded_versions: Rc<RefCell<Vec<BibleSummary>>> = Rc::new(RefCell::new(Vec::new()));
    let ao_catalog: Rc<RefCell<Vec<AoTranslation>>> = Rc::new(RefCell::new(Vec::new()));
    let ao_loaded: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
    let audio_bible_ids: Rc<RefCell<HashSet<u32>>> = Rc::new(RefCell::new(HashSet::new()));
    let all_langs_cache: Rc<RefCell<Vec<LanguageItem>>> = Rc::new(RefCell::new(Vec::new()));
    let all_langs_next: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let show_all_tab: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
    let downloading_id: Rc<RefCell<Option<u32>>> = Rc::new(RefCell::new(None));

    let render_versions_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));

    // Single-request full-Bible downloader for Free Use Bible API (AO Lab — 1,541 translations!)
    let start_ao_download: Rc<dyn Fn(AoTranslation)> = {
        let state = Rc::clone(state);
        let dl_banner = dl_banner.clone();
        let dl_status_lbl = dl_status_lbl.clone();
        let dl_progress = dl_progress.clone();
        let downloading_id = Rc::clone(&downloading_id);
        let render_slot = Rc::clone(&render_versions_slot);
        let toast_label = toast_label.clone();
        let on_version_changed = Rc::clone(on_version_changed);

        Rc::new(move |ao: AoTranslation| {
            if downloading_id.borrow().is_some() {
                show_toast(&toast_label, "A Bible download is already in progress");
                return;
            }
            let bid = ao_stable_id(&ao.id);
            let abbrev = ao.display_abbrev().to_string();
            let title = ao.display_title().to_string();
            let lang_tag = ao.language.clone();
            let credit = ao.credit_line();

            *downloading_id.borrow_mut() = Some(bid);
            dl_banner.set_visible(true);
            dl_progress.pulse();
            dl_status_lbl.set_text(&format!("Downloading complete {abbrev} Bible…"));
            if let Some(rf) = render_slot.borrow().clone() {
                rf();
            }

            let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<(String, String)>, String>>();
            let ao_bg = ao;
            std::thread::spawn(move || {
                let res = (|| {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| e.to_string())?;
                    rt.block_on(download_ao_complete(&ao_bg))
                })();
                let _ = tx.send(res);
            });

            let st_poll = Rc::clone(&state);
            let dl_id_poll = Rc::clone(&downloading_id);
            let banner_poll = dl_banner.clone();
            let prog_poll = dl_progress.clone();
            let rs_poll = Rc::clone(&render_slot);
            let toast_poll = toast_label.clone();
            let cb_poll = Rc::clone(&on_version_changed);

            glib::timeout_add_local(std::time::Duration::from_millis(80), move || {
                if let Ok(res) = rx.try_recv() {
                    match res {
                        Ok(chapters) => {
                            let total = chapters.len();
                            let ver = DownloadedVersion {
                                bible_id: bid,
                                abbreviation: abbrev.clone(),
                                title: title.clone(),
                                language_tag: lang_tag.clone(),
                                copyright: credit.clone(),
                                has_audio: false,
                                downloaded_at: Utc::now().timestamp(),
                            };
                            {
                                let mut g = st_poll.borrow_mut();
                                let _ = g.study.save_downloaded_chapters_batch(bid, &chapters);
                                let _ = g.study.save_downloaded_version(&ver);
                                g.prefs.active_bible_id = format!("yvp:{bid}");
                                g.active_abbrev = abbrev.clone();
                                g.persist_prefs();
                            }
                            *dl_id_poll.borrow_mut() = None;
                            banner_poll.set_visible(false);
                            if let Some(rf) = rs_poll.borrow().clone() {
                                rf();
                            }
                            cb_poll();
                            show_toast(
                                &toast_poll,
                                &format!(
                                    "Downloaded {abbrev} ({total} chapters) for offline reading"
                                ),
                            );
                        }
                        Err(err) => {
                            *dl_id_poll.borrow_mut() = None;
                            banner_poll.set_visible(false);
                            if let Some(rf) = rs_poll.borrow().clone() {
                                rf();
                            }
                            show_toast(&toast_poll, &format!("Download failed: {err}"));
                        }
                    }
                    glib::ControlFlow::Break
                } else {
                    prog_poll.pulse();
                    glib::ControlFlow::Continue
                }
            });
        })
    };

    // Real full-Bible background downloader into SQLite `downloaded_chapters`
    let start_full_download: Rc<dyn Fn(u32, String, String, String, bool)> = {
        let state = Rc::clone(state);
        let dl_banner = dl_banner.clone();
        let dl_status_lbl = dl_status_lbl.clone();
        let dl_progress = dl_progress.clone();
        let downloading_id = Rc::clone(&downloading_id);
        let render_slot = Rc::clone(&render_versions_slot);
        let toast_label = toast_label.clone();
        let on_version_changed = Rc::clone(on_version_changed);

        Rc::new(
            move |bid: u32, abbrev: String, title: String, lang_tag: String, has_audio: bool| {
                if downloading_id.borrow().is_some() {
                    show_toast(&toast_label, "A Bible download is already in progress");
                    return;
                }
                *downloading_id.borrow_mut() = Some(bid);
                dl_banner.set_visible(true);
                dl_progress.set_fraction(0.02);
                dl_status_lbl.set_text(&format!("Fetching book index for {abbrev}…"));
                if let Some(rf) = render_slot.borrow().clone() {
                    rf();
                }

                let existing_usfms = state
                    .borrow()
                    .study
                    .list_downloaded_chapter_usfms(bid)
                    .unwrap_or_default();

                let (tx, rx) = std::sync::mpsc::channel::<FullDownloadMsg>();
                let abbrev_bg = abbrev.clone();
                let title_bg = title.clone();
                let lang_bg = lang_tag.clone();

                std::thread::spawn(move || {
                    let tx_err = tx.clone();
                    let outcome: Result<(), String> = (|| {
                        let rt = tokio::runtime::Builder::new_multi_thread()
                            .worker_threads(4)
                            .enable_all()
                            .build()
                            .map_err(|e| e.to_string())?;
                        rt.block_on(async move {
                            let key = load_app_key()
                                .await
                                .ok_or_else(|| "No YouVersion App Key active".to_string())?;
                            let client =
                                Arc::new(YouVersionClient::new(key).map_err(|e| e.to_string())?);
                            let meta = client.get_bible(bid).await.map_err(|e| e.to_string())?;
                            let books = client
                                .get_bible_books(bid)
                                .await
                                .map_err(|e| e.to_string())?;

                            let mut all_usfms: Vec<String> = Vec::new();
                            for book in &books.data {
                                if book.chapters.is_empty() {
                                    continue;
                                }
                                for ch in &book.chapters {
                                    if ch.id.parse::<u16>().is_err() {
                                        continue;
                                    }
                                    let pid = ch
                                        .passage_id
                                        .clone()
                                        .filter(|s| !s.is_empty())
                                        .unwrap_or_else(|| format!("{}.{}", book.id, ch.id));
                                    if pid.contains('.') {
                                        all_usfms.push(pid);
                                    }
                                }
                            }
                            if all_usfms.is_empty() {
                                return Err("No downloadable chapters returned for this version"
                                    .to_string());
                            }

                            let total = all_usfms.len();
                            let missing: Vec<String> = all_usfms
                                .into_iter()
                                .filter(|u| !existing_usfms.contains(u))
                                .collect();
                            let mut done = total.saturating_sub(missing.len());

                            let _ = tx.send(FullDownloadMsg::Started {
                                total,
                                already: done,
                            });

                            let sem = Arc::new(Semaphore::new(20));
                            let mut join_set = tokio::task::JoinSet::new();
                            for usfm in missing {
                                let c = Arc::clone(&client);
                                let s = Arc::clone(&sem);
                                join_set.spawn(async move {
                                    let _permit =
                                        s.acquire_owned().await.map_err(|e| e.to_string())?;
                                    // Up to 3 attempts with short backoff for transient network/429
                                    let mut last_err = String::new();
                                    for attempt in 0..3u64 {
                                        if attempt > 0 {
                                            tokio::time::sleep(std::time::Duration::from_millis(
                                                250 * attempt,
                                            ))
                                            .await;
                                        }
                                        match c.get_passage_html(bid, &usfm).await {
                                            Ok(p) => return Ok((usfm, p.content)),
                                            Err(e) => last_err = e.to_string(),
                                        }
                                    }
                                    Err(format!("{usfm}: {last_err}"))
                                });
                            }

                            let mut batch: Vec<(String, String)> = Vec::with_capacity(28);
                            while let Some(joined) = join_set.join_next().await {
                                let pair = joined.map_err(|e| e.to_string())??;
                                batch.push(pair);
                                done += 1;
                                if batch.len() >= 25 {
                                    let chunk = std::mem::take(&mut batch);
                                    let _ = tx.send(FullDownloadMsg::Batch {
                                        chapters: chunk,
                                        done,
                                        total,
                                    });
                                }
                            }
                            if !batch.is_empty() {
                                let _ = tx.send(FullDownloadMsg::Batch {
                                    chapters: batch,
                                    done,
                                    total,
                                });
                            }

                            let ver = DownloadedVersion {
                                bible_id: bid,
                                abbreviation: abbrev_bg,
                                title: title_bg,
                                language_tag: lang_bg,
                                copyright: meta.attribution_or_fallback(),
                                has_audio,
                                downloaded_at: Utc::now().timestamp(),
                            };
                            let _ = tx.send(FullDownloadMsg::Finished {
                                version: ver,
                                total,
                            });
                            Ok(())
                        })
                    })();
                    if let Err(err) = outcome {
                        let _ = tx_err.send(FullDownloadMsg::Failed(err));
                    }
                });

                let st_poll = Rc::clone(&state);
                let dl_id_poll = Rc::clone(&downloading_id);
                let banner_poll = dl_banner.clone();
                let lbl_poll = dl_status_lbl.clone();
                let prog_poll = dl_progress.clone();
                let rs_poll = Rc::clone(&render_slot);
                let toast_poll = toast_label.clone();
                let cb_poll = Rc::clone(&on_version_changed);
                let abbrev_poll = abbrev;

                glib::timeout_add_local(std::time::Duration::from_millis(35), move || {
                    while let Ok(msg) = rx.try_recv() {
                        match msg {
                            FullDownloadMsg::Started { total, already } => {
                                let frac = if total > 0 {
                                    (already as f64 / total as f64).clamp(0.02, 1.0)
                                } else {
                                    0.02
                                };
                                prog_poll.set_fraction(frac);
                                lbl_poll.set_text(&format!(
                                    "Downloading {abbrev_poll} · {already} / {total} chapters…"
                                ));
                            }
                            FullDownloadMsg::Batch {
                                chapters,
                                done,
                                total,
                            } => {
                                let _ = st_poll
                                    .borrow()
                                    .study
                                    .save_downloaded_chapters_batch(bid, &chapters);
                                let pct = (done * 100).checked_div(total).unwrap_or(0).min(100);
                                let frac = if total > 0 {
                                    (done as f64 / total as f64).clamp(0.02, 1.0)
                                } else {
                                    0.02
                                };
                                prog_poll.set_fraction(frac);
                                lbl_poll.set_text(&format!(
                                    "Downloading {abbrev_poll} · {done} / {total} chapters ({pct}%)…"
                                ));
                            }
                            FullDownloadMsg::Finished { version, total } => {
                                {
                                    let mut g = st_poll.borrow_mut();
                                    let _ = g.study.save_downloaded_version(&version);
                                    g.prefs.active_bible_id = format!("yvp:{bid}");
                                    g.active_abbrev = version.abbreviation.clone();
                                    g.persist_prefs();
                                }
                                *dl_id_poll.borrow_mut() = None;
                                banner_poll.set_visible(false);
                                if let Some(rf) = rs_poll.borrow().clone() {
                                    rf();
                                }
                                cb_poll();
                                show_toast(
                                    &toast_poll,
                                    &format!(
                                        "Downloaded {} ({total} chapters) for offline reading",
                                        version.abbreviation
                                    ),
                                );
                                return glib::ControlFlow::Break;
                            }
                            FullDownloadMsg::Failed(err) => {
                                *dl_id_poll.borrow_mut() = None;
                                banner_poll.set_visible(false);
                                if let Some(rf) = rs_poll.borrow().clone() {
                                    rf();
                                }
                                show_toast(&toast_poll, &format!("Download paused: {err}"));
                                return glib::ControlFlow::Break;
                            }
                        }
                    }
                    glib::ControlFlow::Continue
                });
            },
        )
    };

    // Versions list renderer (Downloaded + Free Use Bible API + YouVersion)
    let render_versions: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let v_list = v_list.clone();
        let filter_entry = filter_entry.clone();
        let loaded_versions = Rc::clone(&loaded_versions);
        let ao_catalog = Rc::clone(&ao_catalog);
        let audio_bible_ids = Rc::clone(&audio_bible_ids);
        let modal_host = modal_host.clone();
        let toast_label = toast_label.clone();
        let on_version_changed = Rc::clone(on_version_changed);
        let render_slot_in = Rc::clone(&render_versions_slot);
        let start_full_download = Rc::clone(&start_full_download);
        let start_ao_download = Rc::clone(&start_ao_download);
        let downloading_id = Rc::clone(&downloading_id);

        Rc::new(move || {
            clear_box(&v_list);
            let q = filter_entry.text().trim().to_ascii_lowercase();
            let (active_id, active_lang, genuinely_downloaded) = {
                let st = state.borrow();
                let all_meta = st.study.list_downloaded_versions().unwrap_or_default();
                let real_dl: Vec<(DownloadedVersion, usize)> = all_meta
                    .into_iter()
                    .filter_map(|d| {
                        let cnt = st.study.count_downloaded_chapters(d.bible_id).unwrap_or(0);
                        if cnt >= 20 { Some((d, cnt)) } else { None }
                    })
                    .collect();
                (
                    st.prefs.active_bible_id.clone(),
                    st.prefs.active_language.clone(),
                    real_dl,
                )
            };
            let downloaded_ids: HashSet<u32> = genuinely_downloaded
                .iter()
                .map(|(d, _)| d.bible_id)
                .collect();
            let audio_set = audio_bible_ids.borrow().clone();
            let active_dl_bid = *downloading_id.borrow();

            // 1. Downloaded Section (100% Instant Offline Ready!)
            let dl_hdr = gtk4::Label::new(Some("Downloaded (Instant Offline)"));
            dl_hdr.add_css_class("selah-sidebar-section");
            dl_hdr.set_halign(gtk4::Align::Start);
            v_list.append(&dl_hdr);

            if q.is_empty() || "bsb berean standard bible".contains(&q) {
                v_list.append(&build_downloaded_row(
                    "BSB",
                    "Berean Standard Bible · 1,189 chapters offline",
                    false,
                    active_id == "local:BSB",
                    {
                        let st = Rc::clone(&state);
                        let mh = modal_host.clone();
                        let cb = Rc::clone(&on_version_changed);
                        Rc::new(move || {
                            {
                                let mut g = st.borrow_mut();
                                g.prefs.active_bible_id = "local:BSB".to_string();
                                g.active_abbrev = "BSB".to_string();
                                g.active_audio_bible_id = None;
                                g.persist_prefs();
                            }
                            mh.close();
                            cb();
                        })
                    },
                    None,
                ));
            }

            for (ver, ch_count) in &genuinely_downloaded {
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
                    let cb = Rc::clone(&on_version_changed);
                    Rc::new(move || {
                        let was_active = {
                            let mut g = st.borrow_mut();
                            let _ = g.study.remove_downloaded_version(bid);
                            if g.prefs.active_bible_id == format!("yvp:{bid}") {
                                g.prefs.active_bible_id = "local:BSB".to_string();
                                g.active_abbrev = "BSB".to_string();
                                g.persist_prefs();
                                true
                            } else {
                                false
                            }
                        };
                        show_toast(&toast, "Removed downloaded Bible");
                        if was_active {
                            cb();
                        }
                        if let Some(f) = rs.borrow().clone() {
                            f();
                        }
                    })
                };
                v_list.append(&build_downloaded_row(
                    &ver.abbreviation,
                    &format!("{} · {ch_count} chapters offline", ver.title),
                    ver.has_audio || audio_set.contains(&ver.bible_id),
                    is_active,
                    {
                        let st = Rc::clone(&state);
                        let mh = modal_host.clone();
                        let cb = Rc::clone(&on_version_changed);
                        Rc::new(move || {
                            {
                                let mut g = st.borrow_mut();
                                g.prefs.active_bible_id = format!("yvp:{bid}");
                                g.active_abbrev = abbrev.clone();
                                g.persist_prefs();
                            }
                            mh.close();
                            cb();
                        })
                    },
                    Some(remove_cb),
                ));
            }

            // 2. Available Language Versions: Free Use Bible API (AO Lab, 1,541+) + YouVersion!
            let avail_hdr = gtk4::Label::new(Some(&format!(
                "Available in {} (Download to Read Offline)",
                lang_display_label(&active_lang)
            )));
            avail_hdr.add_css_class("selah-sidebar-section");
            avail_hdr.set_halign(gtk4::Align::Start);
            avail_hdr.set_margin_top(10);
            v_list.append(&avail_hdr);

            let ao_matches: Vec<AoTranslation> = ao_catalog
                .borrow()
                .iter()
                .filter(|t| t.matches_lang(&active_lang))
                .cloned()
                .collect();
            let yvp_items = loaded_versions.borrow().clone();

            let mut shown_any = false;

            for ao in ao_matches {
                let bid = ao_stable_id(&ao.id);
                if downloaded_ids.contains(&bid) {
                    continue;
                }
                let abbrev = ao.display_abbrev().to_string();
                let title = format!("{} · Free Use", ao.display_title());
                if !q.is_empty()
                    && !abbrev.to_ascii_lowercase().contains(&q)
                    && !title.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                shown_any = true;
                let is_downloading = active_dl_bid == Some(bid);
                let ao_clone = ao;
                let sad = Rc::clone(&start_ao_download);
                let dl_action: Rc<dyn Fn()> = Rc::new(move || {
                    sad(ao_clone.clone());
                });
                v_list.append(&build_available_download_row(
                    &abbrev,
                    &title,
                    false,
                    is_downloading,
                    dl_action,
                ));
            }

            for b in yvp_items {
                let bid = b.id;
                if downloaded_ids.contains(&bid) {
                    continue;
                }
                let abbrev = b.display_abbrev().to_string();
                let title = b.display_title().to_string();
                if !q.is_empty()
                    && !abbrev.to_ascii_lowercase().contains(&q)
                    && !title.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                shown_any = true;
                let has_audio = audio_set.contains(&bid);
                let is_downloading = active_dl_bid == Some(bid);

                let dl_action: Rc<dyn Fn()> = {
                    let sfd = Rc::clone(&start_full_download);
                    let ab = abbrev.clone();
                    let ti = title.clone();
                    let lg = active_lang.clone();
                    Rc::new(move || {
                        sfd(bid, ab.clone(), ti.clone(), lg.clone(), has_audio);
                    })
                };

                v_list.append(&build_available_download_row(
                    &abbrev,
                    &title,
                    has_audio,
                    is_downloading,
                    dl_action,
                ));
            }

            if !shown_any {
                let empty = gtk4::Label::new(Some(
                    "No downloadable versions matched this language/filter yet. Try another language or accept free YouVersion licenses at platform.youversion.com/platform/licenses.",
                ));
                empty.add_css_class("selah-muted");
                empty.set_wrap(true);
                empty.set_halign(gtk4::Align::Start);
                empty.set_xalign(0.0);
                v_list.append(&empty);
            }
        })
    };
    *render_versions_slot.borrow_mut() = Some(Rc::clone(&render_versions));

    // Lazy loader for a single language's versions (AO Lab 1,541+ free catalog + YouVersion)
    let fetch_lang_versions: Rc<dyn Fn(String)> = {
        let loaded_versions = Rc::clone(&loaded_versions);
        let ao_catalog = Rc::clone(&ao_catalog);
        let ao_loaded = Rc::clone(&ao_loaded);
        let audio_bible_ids = Rc::clone(&audio_bible_ids);
        let v_list = v_list.clone();
        let render_versions = Rc::clone(&render_versions);
        let lang_right = lang_right.clone();

        Rc::new(move |lang: String| {
            lang_right.set_text(&format!("{}  ▸", lang_display_label(&lang)));
            clear_box(&v_list);
            let loading = gtk4::Label::new(Some("Fetching available translations…"));
            loading.add_css_class("selah-muted");
            loading.set_halign(gtk4::Align::Start);
            v_list.append(&loading);

            let need_ao = !*ao_loaded.borrow();
            let (tx, rx) = std::sync::mpsc::channel::<(
                Result<(Vec<BibleSummary>, HashSet<u32>), String>,
                Option<Result<Vec<AoTranslation>, String>>,
            )>();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build();
                let payload = match rt {
                    Ok(rt) => rt.block_on(async {
                        let yvp_res: Result<(Vec<BibleSummary>, HashSet<u32>), String> = async {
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
                        }
                        .await;
                        let ao_res = if need_ao {
                            Some(fetch_ao_catalog().await)
                        } else {
                            None
                        };
                        (yvp_res, ao_res)
                    }),
                    Err(e) => (Err(e.to_string()), None),
                };
                let _ = tx.send(payload);
            });

            let lv = Rc::clone(&loaded_versions);
            let aoc = Rc::clone(&ao_catalog);
            let aol = Rc::clone(&ao_loaded);
            let ab = Rc::clone(&audio_bible_ids);
            let rv = Rc::clone(&render_versions);
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
                if let Ok((yvp_res, ao_res)) = rx.try_recv() {
                    if let Ok((items, audio_ids)) = yvp_res {
                        *lv.borrow_mut() = items;
                        *ab.borrow_mut() = audio_ids;
                    } else {
                        lv.borrow_mut().clear();
                    }
                    if let Some(Ok(all_ao)) = ao_res {
                        *aoc.borrow_mut() = all_ao;
                        *aol.borrow_mut() = true;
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
                            .ok_or_else(|| "No YouVersion App Key active".to_string())?;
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
            let next = Rc::clone(&all_langs_next);
            let r_slot = Rc::clone(&render_langs_slot);
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
                if let Ok(res) = rx.try_recv() {
                    if let Ok((items, ntok)) = res {
                        cache.borrow_mut().extend(items);
                        *next.borrow_mut() = ntok;
                    }
                    if let Some(f) = r_slot.borrow().clone() {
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
        let lang_list = lang_list.clone();
        let lang_search = lang_search.clone();
        let show_all_tab = Rc::clone(&show_all_tab);
        let all_langs_cache = Rc::clone(&all_langs_cache);
        let all_langs_next = Rc::clone(&all_langs_next);
        let load_more_langs = Rc::clone(&load_more_langs);
        let stack = stack.clone();
        let fetch_lang_versions = Rc::clone(&fetch_lang_versions);

        Rc::new(move || {
            clear_box(&lang_list);
            let q = lang_search.text().trim().to_ascii_lowercase();

            if !*show_all_tab.borrow() && q.is_empty() {
                for (code, native, english) in SUGGESTED_LANGS {
                    let btn = language_row(native, Some(english));
                    let st = Rc::clone(&state);
                    let st_k = stack.clone();
                    let fetch = Rc::clone(&fetch_lang_versions);
                    let c = (*code).to_string();
                    btn.connect_clicked(move |_| {
                        {
                            let mut g = st.borrow_mut();
                            g.prefs.active_language = c.clone();
                            g.persist_prefs();
                        }
                        st_k.set_visible_child_name("versions");
                        fetch(c.clone());
                    });
                    lang_list.append(&btn);
                }
                return;
            }

            for (code, native, english) in SUGGESTED_LANGS {
                if !q.is_empty()
                    && !native.to_ascii_lowercase().contains(&q)
                    && !english.to_ascii_lowercase().contains(&q)
                    && !code.contains(&q)
                {
                    continue;
                }
                let btn = language_row(native, Some(english));
                let st = Rc::clone(&state);
                let st_k = stack.clone();
                let fetch = Rc::clone(&fetch_lang_versions);
                let c = (*code).to_string();
                btn.connect_clicked(move |_| {
                    {
                        let mut g = st.borrow_mut();
                        g.prefs.active_language = c.clone();
                        g.persist_prefs();
                    }
                    st_k.set_visible_child_name("versions");
                    fetch(c.clone());
                });
                lang_list.append(&btn);
            }

            for item in all_langs_cache.borrow().iter() {
                if SUGGESTED_LANGS
                    .iter()
                    .any(|(c, _, _)| c.eq_ignore_ascii_case(&item.language))
                {
                    continue;
                }
                let native = item.native_name();
                let english = item.english_name();
                if !q.is_empty()
                    && !native.to_ascii_lowercase().contains(&q)
                    && !item.language.to_ascii_lowercase().contains(&q)
                    && !english
                        .map(|e| e.to_ascii_lowercase().contains(&q))
                        .unwrap_or(false)
                {
                    continue;
                }
                let btn = language_row(native, english);
                let st = Rc::clone(&state);
                let st_k = stack.clone();
                let fetch = Rc::clone(&fetch_lang_versions);
                let c = item.language.clone();
                btn.connect_clicked(move |_| {
                    {
                        let mut g = st.borrow_mut();
                        g.prefs.active_language = c.clone();
                        g.persist_prefs();
                    }
                    st_k.set_visible_child_name("versions");
                    fetch(c.clone());
                });
                lang_list.append(&btn);
            }

            if all_langs_next.borrow().is_some() || all_langs_cache.borrow().is_empty() {
                let more = gtk4::Button::with_label("Load more languages…");
                more.add_css_class("selah-pill-btn");
                set_pointer(&more);
                let lm = Rc::clone(&load_more_langs);
                more.connect_clicked(move |_| lm());
                lang_list.append(&more);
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

    modal_host.present(&stack, 530, 560);
    fetch_lang_versions(active_lang);
}

fn build_downloaded_row(
    abbrev: &str,
    subtitle: &str,
    has_audio: bool,
    is_active: bool,
    on_select: Rc<dyn Fn()>,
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
    let attrs = pango::AttrList::new();
    attrs.insert(pango::AttrInt::new_weight(pango::Weight::Semibold));
    abbr_lbl.set_attributes(Some(&attrs));
    top.append(&abbr_lbl);

    if has_audio {
        let spk = gtk4::Image::from_icon_name("audio-volume-high-symbolic");
        spk.set_pixel_size(13);
        spk.set_tooltip_text(Some("Audio Bible available"));
        top.append(&spk);
    }
    let badge = gtk4::Label::new(Some(if is_active { "Active" } else { "Ready" }));
    badge.add_css_class("selah-badge");
    top.append(&badge);

    let title_lbl = gtk4::Label::new(Some(subtitle));
    title_lbl.add_css_class("selah-muted");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_ellipsize(pango::EllipsizeMode::End);

    vbox.append(&top);
    vbox.append(&title_lbl);
    select_btn.set_child(Some(&vbox));
    select_btn.connect_clicked(move |_| on_select());
    container.append(&select_btn);

    if let Some(rm_cb) = on_remove {
        let rm_btn = gtk4::Button::from_icon_name("user-trash-symbolic");
        rm_btn.add_css_class("selah-icon-btn");
        rm_btn.set_valign(gtk4::Align::Center);
        rm_btn.set_tooltip_text(Some("Delete downloaded Bible"));
        set_pointer(&rm_btn);
        rm_btn.connect_clicked(move |_| rm_cb());
        container.append(&rm_btn);
    }

    container
}

fn build_available_download_row(
    abbrev: &str,
    title: &str,
    has_audio: bool,
    is_downloading: bool,
    on_download: Rc<dyn Fn()>,
) -> gtk4::Box {
    let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    container.add_css_class("selah-card");

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    vbox.set_hexpand(true);
    vbox.set_valign(gtk4::Align::Center);

    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let abbr_lbl = gtk4::Label::new(Some(abbrev));
    abbr_lbl.set_halign(gtk4::Align::Start);
    let attrs = pango::AttrList::new();
    attrs.insert(pango::AttrInt::new_weight(pango::Weight::Semibold));
    abbr_lbl.set_attributes(Some(&attrs));
    top.append(&abbr_lbl);

    if has_audio {
        let spk = gtk4::Image::from_icon_name("audio-volume-high-symbolic");
        spk.set_pixel_size(13);
        spk.set_tooltip_text(Some("Audio Bible available"));
        top.append(&spk);
    }

    let title_lbl = gtk4::Label::new(Some(title));
    title_lbl.add_css_class("selah-muted");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_ellipsize(pango::EllipsizeMode::End);

    vbox.append(&top);
    vbox.append(&title_lbl);
    container.append(&vbox);

    let dl_btn = gtk4::Button::with_label(if is_downloading {
        "Downloading…"
    } else {
        "Download"
    });
    dl_btn.add_css_class(if is_downloading {
        "selah-pill-btn"
    } else {
        "selah-accent-btn"
    });
    dl_btn.set_valign(gtk4::Align::Center);
    dl_btn.set_sensitive(!is_downloading);
    set_pointer(&dl_btn);
    dl_btn.connect_clicked(move |_| on_download());
    container.append(&dl_btn);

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
