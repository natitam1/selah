//! Dedicated Search Modal (hosted in `ModalHost` — closes immediately on outside click or `Esc`!):
//! - Never hijacks or replaces the main Bible reading canvas!
//! - Live suggestions while typing: direct reference jump, matching book chips, and
//!   sub-2ms offline FTS5 verse results.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use selah_core::parse_reference;

use crate::ui::modal_host::ModalHost;
use crate::ui::state::{AppState, clear_box, jump_to_ref, set_pointer};

pub fn open_search_modal(
    state: &Rc<RefCell<AppState>>,
    modal_host: &ModalHost,
    on_navigate: &Rc<dyn Fn()>,
) {
    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    root.set_margin_start(18);
    root.set_margin_end(18);
    root.set_margin_top(16);
    root.set_margin_bottom(16);

    let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let title = gtk4::Label::new(Some("Search Scripture"));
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
    root.append(&hdr_row);

    let entry = gtk4::SearchEntry::new();
    entry.set_placeholder_text(Some(
        "Search verses, books, or jump (e.g. John 3:16, shepherd)…",
    ));
    root.append(&entry);

    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let results_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    scroll.set_child(Some(&results_box));
    root.append(&scroll);

    let populate: Rc<dyn Fn(&str)> = {
        let state = Rc::clone(state);
        let results_box = results_box.clone();
        let mh = modal_host.clone();
        let on_navigate = Rc::clone(on_navigate);

        Rc::new(move |raw_q: &str| {
            clear_box(&results_box);
            let q = raw_q.trim();

            if q.is_empty() {
                let hdr = gtk4::Label::new(Some("Quick Jump Suggestions"));
                hdr.add_css_class("selah-sidebar-section");
                hdr.set_halign(gtk4::Align::Start);
                results_box.append(&hdr);

                let chips = gtk4::FlowBox::new();
                chips.set_selection_mode(gtk4::SelectionMode::None);
                chips.set_column_spacing(6);
                chips.set_row_spacing(6);
                for (label, usfm, ch) in [
                    ("Genesis 1", "GEN", 1),
                    ("Psalm 23", "PSA", 23),
                    ("Proverbs 3", "PRO", 3),
                    ("Isaiah 53", "ISA", 53),
                    ("John 3", "JHN", 3),
                    ("Romans 8", "ROM", 8),
                    ("Philippians 1", "PHP", 1),
                    ("Revelation 21", "REV", 21),
                ] {
                    let b = gtk4::Button::with_label(label);
                    b.add_css_class("selah-pill-btn");
                    set_pointer(&b);
                    let st = Rc::clone(&state);
                    let mh_c = mh.clone();
                    let nav = Rc::clone(&on_navigate);
                    b.connect_clicked(move |_| {
                        if jump_to_ref(&st, usfm, ch) {
                            mh_c.close();
                            nav();
                        }
                    });
                    chips.append(&b);
                }
                results_box.append(&chips);
                return;
            }

            // 1. Direct reference jump suggestion
            if let Ok(parsed) = parse_reference(q) {
                let jump = gtk4::Button::with_label(&format!("Open {}", parsed.display_label()));
                jump.add_css_class("selah-accent-btn");
                jump.set_halign(gtk4::Align::Start);
                set_pointer(&jump);
                let st = Rc::clone(&state);
                let mh_c = mh.clone();
                let nav = Rc::clone(&on_navigate);
                let usfm = parsed.book_usfm.clone();
                let ch = parsed.chapter;
                jump.connect_clicked(move |_| {
                    if jump_to_ref(&st, &usfm, ch) {
                        mh_c.close();
                        nav();
                    }
                });
                results_box.append(&jump);
            }

            // 2. Book autocomplete suggestions
            let ql = q.to_ascii_lowercase();
            let matching_books: Vec<_> = state
                .borrow()
                .books
                .iter()
                .filter(|b| {
                    b.name.to_ascii_lowercase().contains(&ql) || b.usfm.to_ascii_lowercase() == ql
                })
                .take(6)
                .cloned()
                .collect();

            if !matching_books.is_empty() {
                let row = gtk4::FlowBox::new();
                row.set_selection_mode(gtk4::SelectionMode::None);
                row.set_column_spacing(6);
                row.set_row_spacing(6);
                for b_info in matching_books {
                    let chip = gtk4::Button::with_label(&format!("{} 1", b_info.name));
                    chip.add_css_class("selah-pill-btn");
                    set_pointer(&chip);
                    let st = Rc::clone(&state);
                    let mh_c = mh.clone();
                    let nav = Rc::clone(&on_navigate);
                    let usfm = b_info.usfm.clone();
                    chip.connect_clicked(move |_| {
                        if jump_to_ref(&st, &usfm, 1) {
                            mh_c.close();
                            nav();
                        }
                    });
                    row.append(&chip);
                }
                results_box.append(&row);
            }

            // 3. Sub-2ms Offline FTS5 Verse Hits
            let hits = state.borrow().bible.search(q, None, 25).unwrap_or_default();
            if hits.is_empty() {
                let empty = gtk4::Label::new(Some("No matching verses found."));
                empty.add_css_class("selah-muted");
                empty.set_halign(gtk4::Align::Start);
                results_box.append(&empty);
            } else {
                for hit in hits {
                    let btn = gtk4::Button::new();
                    btn.add_css_class("selah-card");
                    set_pointer(&btn);

                    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
                    let r_lbl = gtk4::Label::new(Some(&format!(
                        "{} {}:{}",
                        hit.book_name, hit.chapter, hit.verse
                    )));
                    r_lbl.set_halign(gtk4::Align::Start);
                    let attrs = pango::AttrList::new();
                    attrs.insert(pango::AttrInt::new_weight(pango::Weight::Semibold));
                    r_lbl.set_attributes(Some(&attrs));

                    let t_lbl = gtk4::Label::new(Some(&hit.text));
                    t_lbl.add_css_class("selah-muted");
                    t_lbl.set_wrap(true);
                    t_lbl.set_halign(gtk4::Align::Start);
                    t_lbl.set_xalign(0.0);

                    vbox.append(&r_lbl);
                    vbox.append(&t_lbl);
                    btn.set_child(Some(&vbox));

                    let st = Rc::clone(&state);
                    let mh_c = mh.clone();
                    let nav = Rc::clone(&on_navigate);
                    let usfm = hit.usfm.split('.').next().unwrap_or("JHN").to_string();
                    let ch = hit.chapter;
                    btn.connect_clicked(move |_| {
                        if jump_to_ref(&st, &usfm, ch) {
                            mh_c.close();
                            nav();
                        }
                    });
                    results_box.append(&btn);
                }
            }
        })
    };

    populate("");
    {
        let pop = Rc::clone(&populate);
        entry.connect_search_changed(move |e| {
            pop(&e.text());
        });
    }
    {
        let st = Rc::clone(state);
        let mh = modal_host.clone();
        let nav = Rc::clone(on_navigate);
        entry.connect_activate(move |e| {
            let txt = e.text();
            if let Ok(parsed) = parse_reference(txt.trim())
                && jump_to_ref(&st, &parsed.book_usfm, parsed.chapter)
            {
                mh.close();
                nav();
            }
        });
    }

    modal_host.present(&root, 540, 470);
    let _ = entry.grab_focus();
}
