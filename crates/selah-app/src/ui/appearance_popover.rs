//! Unified `Aa` Appearance, Typography & Custom Font Upload Popover:
//! - Theme mode: Pure Light (#FFFFFF / #000000), Pure Dark (#0E0F12), or Omarchy live theme
//! - Font size stepper (A- / px / A+)
//! - Line spacing (Compact / Normal / Relaxed)
//! - Layout (Paragraph vs Verse-per-line)
//! - Curated fonts + Custom `.ttf` / `.otf` font upload via native FileDialog into `~/.local/share/fonts/selah/`

use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;

use crate::ui::state::{AppState, clear_box, set_pointer, show_toast};

const BUILTIN_FONTS: &[&str] = &[
    "Literata",
    "Noto Serif",
    "Georgia",
    "Instrument Sans",
    "Inter",
    "Noto Serif Ethiopic",
];

pub fn build_appearance_popover(
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) -> gtk4::Popover {
    let popover = gtk4::Popover::new();
    popover.set_has_arrow(true);

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    root.set_margin_start(16);
    root.set_margin_end(16);
    root.set_margin_top(14);
    root.set_margin_bottom(14);
    root.set_width_request(310);

    // 1. Theme Mode
    let theme_lbl = gtk4::Label::new(Some("Theme"));
    theme_lbl.add_css_class("selah-sidebar-section");
    theme_lbl.set_halign(gtk4::Align::Start);
    root.append(&theme_lbl);

    let theme_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    for (id, label) in [
        ("pure_light", "Light"),
        ("pure_dark", "Dark"),
        ("omarchy", "Omarchy"),
    ] {
        let btn = gtk4::Button::with_label(label);
        btn.add_css_class("selah-pill-btn");
        btn.set_hexpand(true);
        set_pointer(&btn);
        let st = Rc::clone(state);
        let rerender = Rc::clone(on_rerender);
        btn.connect_clicked(move |_| {
            {
                let mut g = st.borrow_mut();
                g.prefs.theme_mode = id.to_string();
                g.apply_css();
                g.persist_prefs();
            }
            rerender();
        });
        theme_row.append(&btn);
    }
    root.append(&theme_row);

    // 2. Font Size Stepper
    let size_lbl = gtk4::Label::new(Some("Text Size"));
    size_lbl.add_css_class("selah-sidebar-section");
    size_lbl.set_halign(gtk4::Align::Start);
    root.append(&size_lbl);

    let size_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let dec_btn = gtk4::Button::with_label("A-");
    dec_btn.add_css_class("selah-pill-btn");
    dec_btn.set_hexpand(true);
    set_pointer(&dec_btn);

    let cur_size_lbl = gtk4::Label::new(Some(&format!("{}px", state.borrow().prefs.font_size)));
    cur_size_lbl.add_css_class("selah-muted");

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

    // 3. Layout & Line Spacing
    let layout_lbl = gtk4::Label::new(Some("Reading Layout"));
    layout_lbl.add_css_class("selah-sidebar-section");
    layout_lbl.set_halign(gtk4::Align::Start);
    root.append(&layout_lbl);

    let layout_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    for (is_para, label) in [(true, "Paragraphs"), (false, "Verse per line")] {
        let btn = gtk4::Button::with_label(label);
        btn.add_css_class("selah-pill-btn");
        btn.set_hexpand(true);
        set_pointer(&btn);
        let st = Rc::clone(state);
        let rerender = Rc::clone(on_rerender);
        btn.connect_clicked(move |_| {
            {
                let mut g = st.borrow_mut();
                g.prefs.paragraph_mode = is_para;
                g.persist_prefs();
            }
            rerender();
        });
        layout_row.append(&btn);
    }
    root.append(&layout_row);

    // 4. Font Family + Upload Custom Font (.ttf / .otf)
    let font_lbl = gtk4::Label::new(Some("Font Family"));
    font_lbl.add_css_class("selah-sidebar-section");
    font_lbl.set_halign(gtk4::Align::Start);
    root.append(&font_lbl);

    let fonts_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    root.append(&fonts_box);

    let rebuild_fonts: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let fonts_box = fonts_box.clone();
        let rerender = Rc::clone(on_rerender);

        Rc::new(move || {
            clear_box(&fonts_box);
            let active = state.borrow().prefs.font_family.clone();
            let mut families: Vec<String> =
                BUILTIN_FONTS.iter().map(|s| (*s).to_string()).collect();
            for custom in list_custom_font_families() {
                if !families.iter().any(|f| f.eq_ignore_ascii_case(&custom)) {
                    families.push(custom);
                }
            }
            for fam in families {
                let btn = gtk4::Button::new();
                btn.add_css_class("selah-sidebar-row");
                if fam.eq_ignore_ascii_case(&active) {
                    btn.add_css_class("selah-sidebar-row-active");
                }
                set_pointer(&btn);
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
                let l = gtk4::Label::new(Some(&fam));
                l.set_halign(gtk4::Align::Start);
                l.set_hexpand(true);
                row.append(&l);
                if fam.eq_ignore_ascii_case(&active) {
                    let chk = gtk4::Label::new(Some("✓"));
                    row.append(&chk);
                }
                btn.set_child(Some(&row));

                let st = Rc::clone(&state);
                let r = Rc::clone(&rerender);
                let f_name = fam.clone();
                btn.connect_clicked(move |_| {
                    {
                        let mut g = st.borrow_mut();
                        g.prefs.font_family = f_name.clone();
                        g.apply_css();
                        g.persist_prefs();
                    }
                    r();
                });
                fonts_box.append(&btn);
            }
        })
    };

    let upload_btn = gtk4::Button::with_label("Upload Custom Font (.ttf / .otf)…");
    upload_btn.add_css_class("selah-pill-btn");
    set_pointer(&upload_btn);
    {
        let state = Rc::clone(state);
        let window = window.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        let rf = Rc::clone(&rebuild_fonts);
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
            let t = toast.clone();
            let r = Rc::clone(&rerender);
            let rf_c = Rc::clone(&rf);
            fd.open(Some(&window), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res
                    && let Some(src_path) = file.path()
                {
                    match install_custom_font(&src_path) {
                        Ok(family) => {
                            {
                                let mut g = st.borrow_mut();
                                g.prefs.font_family = family.clone();
                                g.apply_css();
                                g.persist_prefs();
                            }
                            rf_c();
                            r();
                            show_toast(&t, &format!("Installed font: {family}"));
                        }
                        Err(e) => {
                            show_toast(&t, &format!("Font install failed: {e}"));
                        }
                    }
                }
            });
        });
    }
    root.append(&upload_btn);

    {
        let rf = Rc::clone(&rebuild_fonts);
        let st = Rc::clone(state);
        let sz_lbl = cur_size_lbl.clone();
        popover.connect_show(move |_| {
            sz_lbl.set_text(&format!("{}px", st.borrow().prefs.font_size));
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

fn install_custom_font(src: &std::path::Path) -> Result<String, String> {
    let dir = custom_fonts_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file_name = src
        .file_name()
        .ok_or_else(|| "invalid font filename".to_string())?;
    let dst = dir.join(file_name);
    std::fs::copy(src, &dst).map_err(|e| e.to_string())?;
    let _ = Command::new("fc-cache").arg("-f").status();

    let family = query_font_family(&dst).unwrap_or_else(|| {
        dst.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Custom Font")
            .to_string()
    });
    Ok(family)
}

fn query_font_family(path: &std::path::Path) -> Option<String> {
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
        if let Some(fam) = query_font_family(&path) {
            out.push(fam);
        }
    }
    out
}
