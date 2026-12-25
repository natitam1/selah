//! Rasmic-inspired Resizable PC Sidebar:
//! - Study: Bookmarks, Highlights, Notes, History (replaces the right pane with StudyPane — zero modals!)
//! - Library: Translations (live downloaded count, opens Versions & Languages modal)
//! - Books: Collapsible Old Testament (39) and New Testament (27) accordions with compact inline chapter grid
//!   that wraps smoothly as the user drags the `gtk4::Paned` divider.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;

use crate::ui::state::{ActivePane, AppState, StudyViewKind, clear_box, jump_to_ref, set_pointer};

#[derive(Clone)]
pub struct SidebarHandles {
    pub root: gtk4::Box,
    pub rebuild: Rc<dyn Fn()>,
}

pub fn build_sidebar(
    state: &Rc<RefCell<AppState>>,
    on_navigate: &Rc<dyn Fn()>,
    on_open_versions: &Rc<dyn Fn()>,
) -> SidebarHandles {
    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    root.add_css_class("selah-sidebar");
    // Compact minimum width so the user can freely drag the `gtk4::Paned` divider narrower or wider!
    root.set_size_request(185, -1);

    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
    content.set_margin_start(10);
    content.set_margin_end(10);
    content.set_margin_top(10);
    content.set_margin_bottom(18);
    scroll.set_child(Some(&content));
    root.append(&scroll);

    let ot_expanded = Rc::new(RefCell::new(false));
    let nt_expanded = Rc::new(RefCell::new(true));
    let expanded_book_usfm: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let rebuild_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));
    let rebuild: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let content = content.clone();
        let on_navigate = Rc::clone(on_navigate);
        let on_open_versions = Rc::clone(on_open_versions);
        let ot_expanded = Rc::clone(&ot_expanded);
        let nt_expanded = Rc::clone(&nt_expanded);
        let expanded_book_usfm = Rc::clone(&expanded_book_usfm);
        let rebuild_slot_inner = Rc::clone(&rebuild_slot);

        Rc::new(move || {
            clear_box(&content);

            let (books, cur_usfm, cur_chapter, active_pane, dl_count) = {
                let st = state.borrow();
                let usfm = st
                    .current_book()
                    .map(|b| b.usfm.clone())
                    .unwrap_or_default();
                let dl = st
                    .study
                    .list_downloaded_versions()
                    .map(|v| {
                        v.into_iter()
                            .filter(|ver| {
                                st.study
                                    .count_downloaded_chapters(ver.bible_id)
                                    .unwrap_or(0)
                                    > 0
                            })
                            .count()
                    })
                    .unwrap_or(0);
                (
                    st.books.clone(),
                    usfm,
                    st.current_chapter,
                    st.active_pane,
                    dl + 1,
                )
            };

            // --- Study Section (opens in Right Main Pane, replacing Bible reader!) ---
            content.append(&section_label("Study"));

            for (icon, label, kind) in [
                (
                    "bookmark-new-symbolic",
                    "Bookmarks",
                    StudyViewKind::Bookmarks,
                ),
                (
                    "document-edit-symbolic",
                    "Highlights",
                    StudyViewKind::Highlights,
                ),
                (
                    "accessories-text-editor-symbolic",
                    "Notes",
                    StudyViewKind::Notes,
                ),
                (
                    "document-open-recent-symbolic",
                    "History",
                    StudyViewKind::History,
                ),
            ] {
                let is_active = active_pane == ActivePane::Study(kind);
                let btn = sidebar_icon_row(icon, label, None, is_active);
                let st = Rc::clone(&state);
                let nav = Rc::clone(&on_navigate);
                btn.connect_clicked(move |_| {
                    {
                        let mut g = st.borrow_mut();
                        if g.active_pane == ActivePane::Study(kind) {
                            g.active_pane = ActivePane::Reader;
                        } else {
                            g.active_pane = ActivePane::Study(kind);
                        }
                    }
                    nav();
                });
                content.append(&btn);
            }

            // --- Library Section ---
            let lib_lbl = section_label("Library");
            lib_lbl.set_margin_top(12);
            content.append(&lib_lbl);

            let trans_btn = sidebar_icon_row(
                "emblem-documents-symbolic",
                "Translations",
                Some(&dl_count.to_string()),
                false,
            );
            {
                let open_v = Rc::clone(&on_open_versions);
                trans_btn.connect_clicked(move |_| open_v());
            }
            content.append(&trans_btn);

            // --- Books Section (Old Testament / New Testament Collapsible Accordions) ---
            let books_lbl = section_label("Books");
            books_lbl.set_margin_top(12);
            content.append(&books_lbl);

            for (testament_code, testament_title, count_str, flag) in [
                ("OT", "Old Testament", "39", &ot_expanded),
                ("NT", "New Testament", "27", &nt_expanded),
            ] {
                let is_open = *flag.borrow();
                let arrow = if is_open { "▾" } else { "▸" };
                let trailing = format!("{count_str}  {arrow}");
                let hdr_btn = sidebar_icon_row(
                    "accessories-dictionary-symbolic",
                    testament_title,
                    Some(&trailing),
                    false,
                );
                {
                    let f = Rc::clone(flag);
                    let r_slot = Rc::clone(&rebuild_slot_inner);
                    hdr_btn.connect_clicked(move |_| {
                        let next = !*f.borrow();
                        *f.borrow_mut() = next;
                        let cb = r_slot.borrow().clone();
                        if let Some(cb) = cb {
                            cb();
                        }
                    });
                }
                content.append(&hdr_btn);

                if is_open {
                    for book in books.iter().filter(|b| b.testament == testament_code) {
                        let is_active_book =
                            active_pane == ActivePane::Reader && book.usfm == cur_usfm;
                        let is_expanded_book =
                            expanded_book_usfm.borrow().as_deref() == Some(book.usfm.as_str());

                        let b_btn = gtk4::Button::new();
                        b_btn.add_css_class("selah-sidebar-row");
                        if is_active_book {
                            b_btn.add_css_class("selah-sidebar-row-active");
                        }
                        b_btn.set_margin_start(10);
                        set_pointer(&b_btn);

                        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
                        let name_lbl = gtk4::Label::new(Some(&book.name));
                        name_lbl.set_halign(gtk4::Align::Start);
                        name_lbl.set_hexpand(true);
                        name_lbl.set_ellipsize(pango::EllipsizeMode::End);
                        let ch_lbl = gtk4::Label::new(Some(&book.chapters.to_string()));
                        ch_lbl.add_css_class("selah-muted");
                        row.append(&name_lbl);
                        row.append(&ch_lbl);
                        b_btn.set_child(Some(&row));

                        {
                            let exp = Rc::clone(&expanded_book_usfm);
                            let usfm = book.usfm.clone();
                            let r_slot = Rc::clone(&rebuild_slot_inner);
                            b_btn.connect_clicked(move |_| {
                                let same = exp.borrow().as_deref() == Some(usfm.as_str());
                                *exp.borrow_mut() = if same { None } else { Some(usfm.clone()) };
                                let cb = r_slot.borrow().clone();
                                if let Some(cb) = cb {
                                    cb();
                                }
                            });
                        }
                        content.append(&b_btn);

                        // Responsive inline chapter number grid (`min_children_per_line(4)` prevents inflating sidebar!)
                        if is_expanded_book {
                            let grid = gtk4::FlowBox::new();
                            grid.set_selection_mode(gtk4::SelectionMode::None);
                            grid.set_homogeneous(true);
                            grid.set_min_children_per_line(4);
                            grid.set_max_children_per_line(7);
                            grid.set_column_spacing(2);
                            grid.set_row_spacing(2);
                            grid.set_margin_start(10);
                            grid.set_margin_end(2);
                            grid.set_margin_top(4);
                            grid.set_margin_bottom(6);

                            for ch in 1..=book.chapters {
                                let c_btn = gtk4::Button::with_label(&ch.to_string());
                                c_btn.add_css_class("selah-ch-cell");
                                if is_active_book && ch == cur_chapter {
                                    c_btn.add_css_class("selah-ch-cell-active");
                                }
                                set_pointer(&c_btn);
                                let st = Rc::clone(&state);
                                let nav = Rc::clone(&on_navigate);
                                let usfm = book.usfm.clone();
                                c_btn.connect_clicked(move |_| {
                                    if jump_to_ref(&st, &usfm, ch) {
                                        nav();
                                    }
                                });
                                grid.append(&c_btn);
                            }
                            content.append(&grid);
                        }
                    }
                }
            }
        })
    };

    *rebuild_slot.borrow_mut() = Some(Rc::clone(&rebuild));
    rebuild();

    SidebarHandles { root, rebuild }
}

fn section_label(text: &str) -> gtk4::Label {
    let lbl = gtk4::Label::new(Some(text));
    lbl.add_css_class("selah-sidebar-section");
    lbl.set_halign(gtk4::Align::Start);
    lbl.set_margin_start(8);
    lbl.set_margin_bottom(2);
    lbl
}

fn sidebar_icon_row(
    icon_name: &str,
    label: &str,
    trailing: Option<&str>,
    is_active: bool,
) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("selah-sidebar-row");
    if is_active {
        btn.add_css_class("selah-sidebar-row-active");
    }
    set_pointer(&btn);

    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(14);
    let lbl = gtk4::Label::new(Some(label));
    lbl.set_halign(gtk4::Align::Start);
    lbl.set_hexpand(true);
    lbl.set_ellipsize(pango::EllipsizeMode::End);
    row.append(&icon);
    row.append(&lbl);

    if let Some(t) = trailing {
        let tr = gtk4::Label::new(Some(t));
        tr.add_css_class("selah-muted");
        row.append(&tr);
    }

    btn.set_child(Some(&row));
    btn
}
