//! Topbar Book & Chapter Picker popover (clicking the top-left book pill opens this!).
//! Features Old Testament / New Testament tabs, instant book filter, and 7-col chapter grid.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;

use crate::ui::state::{AppState, clear_box, jump_to_ref, set_pointer};

pub fn build_book_picker_popover(
    state: &Rc<RefCell<AppState>>,
    on_navigate: &Rc<dyn Fn()>,
) -> gtk4::Popover {
    let popover = gtk4::Popover::new();
    popover.set_has_arrow(true);
    popover.set_autohide(true);

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    root.set_margin_start(14);
    root.set_margin_end(14);
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    root.set_width_request(340);

    let search = gtk4::SearchEntry::new();
    search.set_placeholder_text(Some("Filter books…"));
    root.append(&search);

    let tab_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    tab_row.set_halign(gtk4::Align::Center);
    let ot_btn = gtk4::Button::with_label("Old Testament");
    let nt_btn = gtk4::Button::with_label("New Testament");
    set_pointer(&ot_btn);
    set_pointer(&nt_btn);
    tab_row.append(&ot_btn);
    tab_row.append(&nt_btn);
    root.append(&tab_row);

    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .min_content_height(280)
        .max_content_height(360)
        .build();
    let list_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    scroll.set_child(Some(&list_box));
    root.append(&scroll);

    popover.set_child(Some(&root));

    let active_testament: Rc<RefCell<&'static str>> = Rc::new(RefCell::new("NT"));
    let selected_book: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let rebuild_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));
    let rebuild: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let list_box = list_box.clone();
        let search = search.clone();
        let ot_btn = ot_btn.clone();
        let nt_btn = nt_btn.clone();
        let active_testament = Rc::clone(&active_testament);
        let selected_book = Rc::clone(&selected_book);
        let popover_ref = popover.clone();
        let on_navigate = Rc::clone(on_navigate);
        let rebuild_slot_in = Rc::clone(&rebuild_slot);

        Rc::new(move || {
            clear_box(&list_box);

            let t = *active_testament.borrow();
            ot_btn.remove_css_class("selah-accent-btn");
            ot_btn.remove_css_class("selah-pill-btn");
            nt_btn.remove_css_class("selah-accent-btn");
            nt_btn.remove_css_class("selah-pill-btn");
            if t == "OT" {
                ot_btn.add_css_class("selah-accent-btn");
                nt_btn.add_css_class("selah-pill-btn");
            } else {
                nt_btn.add_css_class("selah-accent-btn");
                ot_btn.add_css_class("selah-pill-btn");
            }

            let books = state.borrow().books.clone();
            let q = search.text().trim().to_ascii_lowercase();

            // If a book is chosen for chapter picking, show its chapter grid
            let sel_opt = selected_book.borrow().clone();
            if let Some(sel_usfm) = sel_opt
                && let Some(book) = books.iter().find(|b| b.usfm == sel_usfm)
            {
                let back = gtk4::Button::with_label(&format!("←  {}", book.name));
                back.add_css_class("selah-sidebar-row");
                set_pointer(&back);
                {
                    let sb = Rc::clone(&selected_book);
                    let rs = Rc::clone(&rebuild_slot_in);
                    back.connect_clicked(move |_| {
                        *sb.borrow_mut() = None;
                        let cb = rs.borrow().clone();
                        if let Some(cb) = cb {
                            cb();
                        }
                    });
                }
                list_box.append(&back);

                let grid = gtk4::FlowBox::new();
                grid.set_selection_mode(gtk4::SelectionMode::None);
                grid.set_min_children_per_line(6);
                grid.set_max_children_per_line(7);
                grid.set_column_spacing(4);
                grid.set_row_spacing(4);
                grid.set_margin_top(6);

                let cur_usfm = state
                    .borrow()
                    .current_book()
                    .map(|b| b.usfm.clone())
                    .unwrap_or_default();
                let cur_ch = state.borrow().current_chapter;

                for ch in 1..=book.chapters {
                    let c_btn = gtk4::Button::with_label(&ch.to_string());
                    c_btn.add_css_class("selah-ch-cell");
                    if cur_usfm == book.usfm && cur_ch == ch {
                        c_btn.add_css_class("selah-ch-cell-active");
                    }
                    set_pointer(&c_btn);
                    let st = Rc::clone(&state);
                    let pop = popover_ref.clone();
                    let nav = Rc::clone(&on_navigate);
                    let usfm = book.usfm.clone();
                    let sb = Rc::clone(&selected_book);
                    c_btn.connect_clicked(move |_| {
                        if jump_to_ref(&st, &usfm, ch) {
                            *sb.borrow_mut() = None;
                            pop.popdown();
                            nav();
                        }
                    });
                    grid.append(&c_btn);
                }
                list_box.append(&grid);
                return;
            }

            for book in books {
                if q.is_empty() && book.testament != t {
                    continue;
                }
                if !q.is_empty()
                    && !book.name.to_ascii_lowercase().contains(&q)
                    && !book.usfm.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                let btn = gtk4::Button::new();
                btn.add_css_class("selah-sidebar-row");
                set_pointer(&btn);
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
                let name = gtk4::Label::new(Some(&book.name));
                name.set_halign(gtk4::Align::Start);
                name.set_hexpand(true);
                let ch = gtk4::Label::new(Some(&format!("{} ch", book.chapters)));
                ch.add_css_class("selah-muted");
                row.append(&name);
                row.append(&ch);
                btn.set_child(Some(&row));

                let sb = Rc::clone(&selected_book);
                let usfm = book.usfm.clone();
                let rs = Rc::clone(&rebuild_slot_in);
                btn.connect_clicked(move |_| {
                    *sb.borrow_mut() = Some(usfm.clone());
                    if let Some(cb) = rs.borrow().as_ref() {
                        cb();
                    }
                });
                list_box.append(&btn);
            }
        })
    };

    *rebuild_slot.borrow_mut() = Some(Rc::clone(&rebuild));

    {
        let at = Rc::clone(&active_testament);
        let sb = Rc::clone(&selected_book);
        let r = Rc::clone(&rebuild);
        ot_btn.connect_clicked(move |_| {
            *at.borrow_mut() = "OT";
            *sb.borrow_mut() = None;
            r();
        });
    }
    {
        let at = Rc::clone(&active_testament);
        let sb = Rc::clone(&selected_book);
        let r = Rc::clone(&rebuild);
        nt_btn.connect_clicked(move |_| {
            *at.borrow_mut() = "NT";
            *sb.borrow_mut() = None;
            r();
        });
    }
    {
        let sb = Rc::clone(&selected_book);
        let r = Rc::clone(&rebuild);
        search.connect_search_changed(move |_| {
            *sb.borrow_mut() = None;
            r();
        });
    }
    {
        let st = Rc::clone(state);
        let at = Rc::clone(&active_testament);
        let sb = Rc::clone(&selected_book);
        let r = Rc::clone(&rebuild);
        popover.connect_show(move |_| {
            if let Some(b) = st.borrow().current_book() {
                *at.borrow_mut() = if b.testament == "OT" { "OT" } else { "NT" };
            }
            *sb.borrow_mut() = None;
            r();
        });
    }

    popover
}
