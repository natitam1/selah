//! Unified `Aa` Appearance, Typography & Live In-Process Custom Font Upload Popover:
//! - Registers `~/.local/share/fonts/selah/*.{ttf,otf}` directly in-process via Pango 1.56+
//!   `FontMapExt::add_font_file` so custom fonts (e.g. `Benaiah.ttf`) render live without restart.
//! - Filters built-in candidate fonts against `font_map.list_families()` so every listed font is
//!   genuinely installed on this Omarchy machine and previews in its own typeface.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use pango::prelude::FontMapExt;

use crate::ui::state::{AppState, clear_box, set_pointer, show_toast};

const CANDIDATE_FONTS: &[&str] = &[
    "Noto Serif",
    "Liberation Serif",
    "Literata",
    "Noto Sans",
    "Adwaita Sans",
    "Liberation Sans",
    "iA Writer Quattro S",
    "iA Writer Duo S",
    "JetBrainsMono Nerd Font",
    "Liberation Mono",
    "Noto Serif Ethiopic",
];

/// Registers all user-uploaded `.ttf` / `.otf` fonts from `~/.local/share/fonts/selah/`
/// into the active in-process Pango `FontMap` at startup.
pub fn register_custom_fonts_on_widget(widget: &impl IsA<gtk4::Widget>) {
    let Some(font_map) = widget.pango_context().font_map() else {
        return;
    };
    let dir = custom_fonts_dir();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut added = false;
    for entry in entries.flatten() {
        let path = entry.path();
        if is_font_file(&path) && font_map.add_font_file(&path).is_ok() {
            added = true;
        }
    }
    if added {
        font_map.changed();
    }
}

fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"))
}

pub fn build_appearance_popover(
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) -> gtk4::Popover {
    let popover = gtk4::Popover::new();
    popover.set_has_arrow(true);
    popover.set_autohide(true);

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    root.set_margin_start(12);
    root.set_margin_end(12);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_width_request(296);

    // 1. Theme Mode
    let theme_lbl = gtk4::Label::new(Some("Theme"));
    theme_lbl.add_css_class("selah-sidebar-section");
    theme_lbl.set_halign(gtk4::Align::Start);
    root.append(&theme_lbl);

    let theme_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let mut theme_btns: Vec<(&'static str, gtk4::Button)> = Vec::new();
    for (id, label) in [
        ("pure_light", "Light"),
        ("pure_dark", "Dark"),
        ("omarchy", "Omarchy"),
    ] {
        let btn = gtk4::Button::with_label(label);
        btn.add_css_class("selah-pill-btn");
        btn.set_hexpand(true);
        set_pointer(&btn);
        theme_row.append(&btn);
        theme_btns.push((id, btn));
    }
    root.append(&theme_row);

    // 2. Text Size Stepper
    let size_lbl = gtk4::Label::new(Some("Text Size"));
    size_lbl.add_css_class("selah-sidebar-section");
    size_lbl.set_halign(gtk4::Align::Start);
    root.append(&size_lbl);

    let size_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let dec_btn = gtk4::Button::with_label("A−");
    dec_btn.add_css_class("selah-pill-btn");
    dec_btn.set_hexpand(true);
    set_pointer(&dec_btn);

    let cur_size_lbl = gtk4::Label::new(Some(&format!("{}px", state.borrow().prefs.font_size)));
    cur_size_lbl.add_css_class("selah-muted");
    cur_size_lbl.set_width_chars(5);

    let inc_btn = gtk4::Button::with_label("A+");
    inc_btn.add_css_class("selah-pill-btn");
    inc_btn.set_hexpand(true);
    set_pointer(&inc_btn);

    {
        let st = Rc::clone(state);
        let lbl = cur_size_lbl.clone();
        let rerender = Rc::clone(on_rerender);
        dec_btn.connect_clicked(move |_| {
            let sz = {
                let mut g = st.borrow_mut();
                g.prefs.font_size = g.prefs.font_size.saturating_sub(1).max(13);
                g.apply_css();
                g.persist_prefs();
                g.prefs.font_size
            };
            lbl.set_text(&format!("{sz}px"));
            rerender();
        });
    }
    {
        let st = Rc::clone(state);
        let lbl = cur_size_lbl.clone();
        let rerender = Rc::clone(on_rerender);
        inc_btn.connect_clicked(move |_| {
            let sz = {
                let mut g = st.borrow_mut();
                g.prefs.font_size = (g.prefs.font_size + 1).min(34);
                g.apply_css();
                g.persist_prefs();
                g.prefs.font_size
            };
            lbl.set_text(&format!("{sz}px"));
            rerender();
        });
    }
    size_row.append(&dec_btn);
    size_row.append(&cur_size_lbl);
    size_row.append(&inc_btn);
    root.append(&size_row);

    // 3. Reading Layout
    let layout_lbl = gtk4::Label::new(Some("Reading Layout"));
    layout_lbl.add_css_class("selah-sidebar-section");
    layout_lbl.set_halign(gtk4::Align::Start);
    root.append(&layout_lbl);

    let layout_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let mut layout_btns: Vec<(bool, gtk4::Button)> = Vec::new();
    for (is_para, label) in [(true, "Paragraphs"), (false, "Verse per line")] {
        let btn = gtk4::Button::with_label(label);
        btn.add_css_class("selah-pill-btn");
        btn.set_hexpand(true);
        set_pointer(&btn);
        layout_row.append(&btn);
        layout_btns.push((is_para, btn));
    }
    root.append(&layout_row);

    // 4. Font Family + Upload Custom Font (.ttf / .otf)
    let font_lbl = gtk4::Label::new(Some("Font Family"));
    font_lbl.add_css_class("selah-sidebar-section");
    font_lbl.set_halign(gtk4::Align::Start);
    root.append(&font_lbl);

    let fonts_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .min_content_height(175)
        .max_content_height(210)
        .build();
    let fonts_box = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
    fonts_scroll.set_child(Some(&fonts_box));
    root.append(&fonts_scroll);

    let theme_btns_rc = Rc::new(theme_btns);
    let layout_btns_rc = Rc::new(layout_btns);

    let refresh_ui_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));
    let refresh_ui: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let window = window.clone();
        let fonts_box = fonts_box.clone();
        let cur_size_lbl = cur_size_lbl.clone();
        let theme_btns = Rc::clone(&theme_btns_rc);
        let layout_btns = Rc::clone(&layout_btns_rc);
        let rerender = Rc::clone(on_rerender);
        let slot_in = Rc::clone(&refresh_ui_slot);

        Rc::new(move || {
            let (active_font, active_theme, is_para, sz) = {
                let st = state.borrow();
                (
                    st.prefs.font_family.clone(),
                    st.prefs.theme_mode.clone(),
                    st.prefs.paragraph_mode,
                    st.prefs.font_size,
                )
            };
            cur_size_lbl.set_text(&format!("{sz}px"));

            for (id, btn) in theme_btns.iter() {
                if *id == active_theme {
                    btn.remove_css_class("selah-pill-btn");
                    btn.add_css_class("selah-accent-btn");
                } else {
                    btn.remove_css_class("selah-accent-btn");
                    btn.add_css_class("selah-pill-btn");
                }
            }
            for (p, btn) in layout_btns.iter() {
                if *p == is_para {
                    btn.remove_css_class("selah-pill-btn");
                    btn.add_css_class("selah-accent-btn");
                } else {
                    btn.remove_css_class("selah-accent-btn");
                    btn.add_css_class("selah-pill-btn");
                }
            }

            clear_box(&fonts_box);

            // Query genuinely available Pango families in-process!
            let pango_families: HashSet<String> = window
                .pango_context()
                .font_map()
                .map(|fm| {
                    fm.list_families()
                        .into_iter()
                        .map(|f| f.name().to_string())
                        .collect()
                })
                .unwrap_or_default();

            let custom_fams = list_custom_font_families();
            let mut entries: Vec<(String, bool)> = Vec::new();
            for cf in &custom_fams {
                if !entries.iter().any(|(e, _)| e.eq_ignore_ascii_case(cf)) {
                    entries.push((cf.clone(), true));
                }
            }
            for cand in CANDIDATE_FONTS {
                let exists = pango_families
                    .iter()
                    .any(|pf| pf.eq_ignore_ascii_case(cand));
                if exists && !entries.iter().any(|(e, _)| e.eq_ignore_ascii_case(cand)) {
                    entries.push(((*cand).to_string(), false));
                }
            }

            for (fam, is_custom) in entries {
                let is_sel = fam.eq_ignore_ascii_case(&active_font);
                let btn = gtk4::Button::new();
                btn.add_css_class("selah-sidebar-row");
                if is_sel {
                    btn.add_css_class("selah-sidebar-row-active");
                }
                set_pointer(&btn);

                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
                let l = gtk4::Label::new(Some(&fam));
                l.set_halign(gtk4::Align::Start);
                l.set_hexpand(true);
                // Live typeface preview right on the button label!
                let attrs = pango::AttrList::new();
                let mut desc = pango::FontDescription::new();
                desc.set_family(&fam);
                attrs.insert(pango::AttrFontDesc::new(&desc));
                l.set_attributes(Some(&attrs));
                row.append(&l);

                if is_custom {
                    let badge = gtk4::Label::new(Some("Custom"));
                    badge.add_css_class("selah-badge");
                    row.append(&badge);
                }
                if is_sel {
                    let chk = gtk4::Label::new(Some("✓"));
                    row.append(&chk);
                }
                btn.set_child(Some(&row));

                let st = Rc::clone(&state);
                let r = Rc::clone(&rerender);
                let slot_c = Rc::clone(&slot_in);
                let f_name = fam.clone();
                btn.connect_clicked(move |_| {
                    {
                        let mut g = st.borrow_mut();
                        g.prefs.font_family = f_name.clone();
                        g.apply_css();
                        g.persist_prefs();
                    }
                    let rf = slot_c.borrow().clone();
                    if let Some(rf) = rf {
                        rf();
                    }
                    r();
                });
                fonts_box.append(&btn);
            }
        })
    };
    *refresh_ui_slot.borrow_mut() = Some(Rc::clone(&refresh_ui));

    // Wire Theme & Layout buttons now that `refresh_ui` exists
    for (id, btn) in theme_btns_rc.iter() {
        let id = *id;
        let st = Rc::clone(state);
        let rerender = Rc::clone(on_rerender);
        let rf = Rc::clone(&refresh_ui);
        btn.connect_clicked(move |_| {
            {
                let mut g = st.borrow_mut();
                g.prefs.theme_mode = id.to_string();
                g.apply_css();
                g.persist_prefs();
            }
            rf();
            rerender();
        });
    }
    for (is_para, btn) in layout_btns_rc.iter() {
        let is_para = *is_para;
        let st = Rc::clone(state);
        let rerender = Rc::clone(on_rerender);
        let rf = Rc::clone(&refresh_ui);
        btn.connect_clicked(move |_| {
            {
                let mut g = st.borrow_mut();
                g.prefs.paragraph_mode = is_para;
                g.persist_prefs();
            }
            rf();
            rerender();
        });
    }

    let upload_btn = gtk4::Button::with_label("Upload Custom Font (.ttf / .otf)…");
    upload_btn.add_css_class("selah-pill-btn");
    set_pointer(&upload_btn);
    {
        let state = Rc::clone(state);
        let window = window.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        let rf = Rc::clone(&refresh_ui);
        let pop = popover.clone();

        upload_btn.connect_clicked(move |_| {
            pop.popdown();
            let filter = gtk4::FileFilter::new();
            filter.set_name(Some("Font files (*.ttf, *.otf)"));
            filter.add_pattern("*.ttf");
            filter.add_pattern("*.otf");
            filter.add_pattern("*.TTF");
            filter.add_pattern("*.OTF");
            let filters = gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);

            let fd = gtk4::FileDialog::builder()
                .title("Choose Custom Font")
                .filters(&filters)
                .build();

            let st = Rc::clone(&state);
            let win_in = window.clone();
            let t = toast.clone();
            let r = Rc::clone(&rerender);
            let rf_c = Rc::clone(&rf);
            fd.open(Some(&window), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res
                    && let Some(src_path) = file.path()
                {
                    match install_and_register_custom_font(&src_path, &win_in) {
                        Ok(family) => {
                            {
                                let mut g = st.borrow_mut();
                                g.prefs.font_family = family.clone();
                                g.apply_css();
                                g.persist_prefs();
                            }
                            rf_c();
                            r();
                            show_toast(&t, &format!("Applied font: {family}"));
                        }
                        Err(e) => {
                            show_toast(&t, &format!("Font upload failed: {e}"));
                        }
                    }
                }
            });
        });
    }
    root.append(&upload_btn);

    {
        let rf = Rc::clone(&refresh_ui);
        popover.connect_show(move |_| {
            rf();
        });
    }

    popover.set_child(Some(&root));
    popover
}

fn custom_fonts_dir() -> PathBuf {
    let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
    home.join(".local/share/fonts/selah")
}

fn install_and_register_custom_font(
    src: &Path,
    window: &adw::ApplicationWindow,
) -> Result<String, String> {
    let dir = custom_fonts_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file_name = src
        .file_name()
        .ok_or_else(|| "invalid font filename".to_string())?;
    let dst = dir.join(file_name);
    if src != dst {
        std::fs::copy(src, &dst).map_err(|e| e.to_string())?;
    }
    let _ = Command::new("fc-cache").arg("-f").status();

    // Register immediately into the live Pango FontMap so it works with zero app restart!
    let mut detected_pango_family: Option<String> = None;
    if let Some(fm) = window.pango_context().font_map() {
        let before: HashSet<String> = fm
            .list_families()
            .into_iter()
            .map(|f| f.name().to_string())
            .collect();
        fm.add_font_file(&dst).map_err(|e| e.to_string())?;
        fm.changed();
        for fam in fm.list_families() {
            let name = fam.name().to_string();
            if !before.contains(&name) {
                detected_pango_family = Some(name);
                break;
            }
        }
    }

    let family = detected_pango_family
        .or_else(|| query_font_family(&dst))
        .unwrap_or_else(|| {
            dst.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Custom Font")
                .to_string()
        });
    Ok(family)
}

fn query_font_family(path: &Path) -> Option<String> {
    let out = Command::new("fc-query")
        .args(["--format=%{family}", &path.to_string_lossy()])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let raw = String::from_utf8(out.stdout).ok()?;
    raw.split(',')
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn list_custom_font_families() -> Vec<String> {
    let dir = custom_fonts_dir();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if is_font_file(&path)
            && let Some(fam) = query_font_family(&path)
            && !out.iter().any(|x: &String| x.eq_ignore_ascii_case(&fam))
        {
            out.push(fam);
        }
    }
    out
}
