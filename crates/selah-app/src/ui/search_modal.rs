//! Dedicated Search Modal (`adw::Dialog`, opened by Search icon, `Ctrl+K`, or `/`):
//! - Never hijacks or replaces the main Bible reading canvas!
//! - Live suggestions while typing: direct reference jump, matching book chips, and
//!   sub-2ms offline FTS5 verse results.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::parse_reference;

use crate::ui::state::{AppState, clear_box, jump_to_ref, set_pointer};

pub fn open_search_modal(
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    on_navigate: &Rc<dyn Fn()>,
) {
    let dialog = adw::Dialog::builder()
        .title("Search Scripture")
        .content_width(580)
        .content_height(520)
        .build();

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    root.set_margin_start(18);
    root.set_margin_end(18);
    root.set_margin_top(16);
    root.set_margin_bottom(16);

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

    dialog.set_child(Some(&root));

    let populate: Rc<dyn Fn(&str)> = {
        let state = Rc::clone(state);
        let results_box = results_box.clone();
        let dialog = dialog.clone();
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
                    let dlg = dialog.clone();
                    let nav = Rc::clone(&on_navigate);
                    b.connect_clicked(move |_| {
                        if jump_to_ref(&st, usfm, ch) {
                            dlg.close();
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
                let dlg = dialog.clone();
                let nav = Rc::clone(&on_navigate);
                let usfm = parsed.book_usfm.clone();
                let ch = parsed.chapter;
                jump.connect_clicked(move |_| {
                    if jump_to_ref(&st, &usfm, ch) {
                        dlg.close();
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
                .filter(|b| b.name.to_ascii_lowercase().contains(&ql))
                .take(5)
                .cloned()
                .collect();
            if !matching_books.is_empty() {
                let chips = gtk4::FlowBox::new();
                chips.set_selection_mode(gtk4::SelectionMode::None);
                chips.set_column_spacing(6);
                chips.set_row_spacing(6);
                for b in matching_books {
                    let chip = gtk4::Button::with_label(&format!("{} 1", b.name));
                    chip.add_css_class("selah-pill-btn");
                    set_pointer(&chip);
                    let st = Rc::clone(&state);
                    let dlg = dialog.clone();
                    let nav = Rc::clone(&on_navigate);
                    let usfm = b.usfm.clone();
                    chip.connect_clicked(move |_| {
                        if jump_to_ref(&st, &usfm, 1) {
                            dlg.close();
                            nav();
                        }
                    });
                    chips.append(&chip);
                }
                results_box.append(&chips);
            }

            // 3. Instant FTS5 verse hits
            let hits = state.borrow().bible.search(q, None, 25).unwrap_or_default();
            let count_lbl = gtk4::Label::new(Some(&format!("{} verses found in BSB", hits.len())));
            count_lbl.add_css_class("selah-muted");
            count_lbl.set_halign(gtk4::Align::Start);
            results_box.append(&count_lbl);

            for hit in hits {
                let card = gtk4::Button::new();
                card.add_css_class("selah-card");
                set_pointer(&card);

                let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
                let ref_lbl = gtk4::Label::new(Some(&format!(
                    "{} {}:{}",
                    hit.book_name, hit.chapter, hit.verse
                )));
                ref_lbl.set_halign(gtk4::Align::Start);
                ref_lbl.add_css_class("selah-sidebar-section");
                let txt_lbl = gtk4::Label::new(Some(&hit.text));
                txt_lbl.set_wrap(true);
                txt_lbl.set_halign(gtk4::Align::Start);
                txt_lbl.set_xalign(0.0);
                vbox.append(&ref_lbl);
                vbox.append(&txt_lbl);
                card.set_child(Some(&vbox));

                let st = Rc::clone(&state);
                let dlg = dialog.clone();
                let nav = Rc::clone(&on_navigate);
                let usfm = hit.usfm.clone();
                let ch = hit.chapter;
                card.connect_clicked(move |_| {
                    if jump_to_ref(&st, &usfm, ch) {
                        dlg.close();
                        nav();
                    }
                });
                results_box.append(&card);
            }
        })
    };

    {
        let pop = Rc::clone(&populate);
        entry.connect_search_changed(move |e| pop(&e.text()));
    }
    {
        let st = Rc::clone(state);
        let dlg = dialog.clone();
        let nav = Rc::clone(on_navigate);
        entry.connect_activate(move |e| {
            let q = e.text().trim().to_string();
            if let Ok(parsed) = parse_reference(&q)
                && jump_to_ref(&st, &parsed.book_usfm, parsed.chapter)
            {
                dlg.close();
                nav();
            }
        });
    }

    populate("");
    dialog.present(Some(window));
    entry.grab_focus();
}
