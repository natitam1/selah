//! Rasmic-inspired PC Sidebar:
//! - Study: Bookmarks, Highlights, Notes, History (each opens a clean jumpable dialog)
//! - Library: Translations (live count, opens Versions & Languages modal)
//! - Books: Collapsible Old Testament (39) and New Testament (27) accordions,
//!   where clicking any book expands an inline 7-column chapter number grid.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::parse_reference;

use crate::ui::state::{AppState, clear_box, jump_to_ref, set_pointer};

#[derive(Clone)]
pub struct SidebarHandles {
    pub root: gtk4::Box,
    pub rebuild: Rc<dyn Fn()>,
}

pub fn build_sidebar(
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    on_navigate: &Rc<dyn Fn()>,
    on_open_versions: &Rc<dyn Fn()>,
) -> SidebarHandles {
    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    root.add_css_class("selah-sidebar");
    root.set_width_request(258);

    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    content.set_margin_start(12);
    content.set_margin_end(12);
    content.set_margin_top(12);
    content.set_margin_bottom(20);
    scroll.set_child(Some(&content));
    root.append(&scroll);

    let ot_expanded = Rc::new(RefCell::new(false));
    let nt_expanded = Rc::new(RefCell::new(true));
    let expanded_book_usfm: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let rebuild_slot: super::state::CallbackSlot = Rc::new(RefCell::new(None));
    let rebuild: Rc<dyn Fn()> = {
        let state = Rc::clone(state);
        let content = content.clone();
        let window = window.clone();
        let on_navigate = Rc::clone(on_navigate);
        let on_open_versions = Rc::clone(on_open_versions);
        let ot_expanded = Rc::clone(&ot_expanded);
        let nt_expanded = Rc::clone(&nt_expanded);
        let expanded_book_usfm = Rc::clone(&expanded_book_usfm);
        let rebuild_slot_inner = Rc::clone(&rebuild_slot);

        Rc::new(move || {
            clear_box(&content);

            let (books, cur_usfm, cur_chapter, dl_count) = {
                let st = state.borrow();
                let usfm = st
                    .current_book()
                    .map(|b| b.usfm.clone())
                    .unwrap_or_default();
                let dl = st
                    .study
                    .list_downloaded_versions()
                    .map(|v| v.len())
                    .unwrap_or(0);
                (st.books.clone(), usfm, st.current_chapter, dl + 1)
            };

            // --- Study Section ---
            content.append(&section_label("Study"));

            for (icon, label, kind) in [
                (
                    "bookmark-new-symbolic",
                    "Bookmarks",
                    StudyDialogKind::Bookmarks,
                ),
                (
                    "document-edit-symbolic",
                    "Highlights",
                    StudyDialogKind::Highlights,
                ),
                (
                    "accessories-text-editor-symbolic",
                    "Notes",
                    StudyDialogKind::Notes,
                ),
                (
                    "document-open-recent-symbolic",
                    "History",
                    StudyDialogKind::History,
                ),
            ] {
                let btn = sidebar_icon_row(icon, label, None);
                let st = Rc::clone(&state);
                let win = window.clone();
                let nav = Rc::clone(&on_navigate);
                btn.connect_clicked(move |_| {
                    open_study_dialog(&st, &win, kind, &nav);
                });
                content.append(&btn);
            }

            // --- Library Section ---
            let lib_lbl = section_label("Library");
            lib_lbl.set_margin_top(14);
            content.append(&lib_lbl);

            let trans_btn = sidebar_icon_row(
                "preferences-desktop-locale-symbolic",
                "Translations",
                Some(&dl_count.to_string()),
            );
            {
                let open_v = Rc::clone(&on_open_versions);
                trans_btn.connect_clicked(move |_| open_v());
            }
            content.append(&trans_btn);

            // --- Books Section (Old Testament / New Testament Collapsible Accordions) ---
            let books_lbl = section_label("Books");
            books_lbl.set_margin_top(14);
            content.append(&books_lbl);

            let ot_books: Vec<_> = books
                .iter()
                .filter(|b| b.testament == "OT")
                .cloned()
                .collect();
            let nt_books: Vec<_> = books
                .iter()
                .filter(|b| b.testament == "NT")
                .cloned()
                .collect();

            for (title, count, list, flag) in [
                ("Old Testament", ot_books.len(), ot_books, &ot_expanded),
                ("New Testament", nt_books.len(), nt_books, &nt_expanded),
            ] {
                let is_open = *flag.borrow();
                let arrow = if is_open { "▾" } else { "▸" };
                let header_btn = sidebar_icon_row(
                    "accessories-dictionary-symbolic",
                    title,
                    Some(&format!("{count}  {arrow}")),
                );
                {
                    let f = Rc::clone(flag);
                    let r_slot = Rc::clone(&rebuild_slot_inner);
                    header_btn.connect_clicked(move |_| {
                        let next = !*f.borrow();
                        *f.borrow_mut() = next;
                        if let Some(cb) = r_slot.borrow().as_ref() {
                            cb();
                        }
                    });
                }
                content.append(&header_btn);

                if is_open {
                    for book in list {
                        let is_active_book = book.usfm == cur_usfm;
                        let is_expanded_book =
                            expanded_book_usfm.borrow().as_deref() == Some(book.usfm.as_str());

                        let b_btn = gtk4::Button::new();
                        b_btn.add_css_class("selah-sidebar-row");
                        if is_active_book {
                            b_btn.add_css_class("selah-sidebar-row-active");
                        }
                        b_btn.set_margin_start(14);
                        set_pointer(&b_btn);

                        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
                        let name_lbl = gtk4::Label::new(Some(&book.name));
                        name_lbl.set_halign(gtk4::Align::Start);
                        name_lbl.set_hexpand(true);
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
                                if let Some(cb) = r_slot.borrow().as_ref() {
                                    cb();
                                }
                            });
                        }
                        content.append(&b_btn);

                        // Inline 7-column chapter number grid (Rasmic desktop UX)
                        if is_expanded_book {
                            let grid = gtk4::FlowBox::new();
                            grid.set_selection_mode(gtk4::SelectionMode::None);
                            grid.set_min_children_per_line(6);
                            grid.set_max_children_per_line(7);
                            grid.set_column_spacing(2);
                            grid.set_row_spacing(2);
                            grid.set_margin_start(16);
                            grid.set_margin_end(4);
                            grid.set_margin_top(4);
                            grid.set_margin_bottom(8);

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
    lbl.set_margin_start(10);
    lbl.set_margin_bottom(4);
    lbl
}

fn sidebar_icon_row(icon_name: &str, label: &str, trailing: Option<&str>) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("selah-sidebar-row");
    set_pointer(&btn);

    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(15);
    let lbl = gtk4::Label::new(Some(label));
    lbl.set_halign(gtk4::Align::Start);
    lbl.set_hexpand(true);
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

#[derive(Clone, Copy)]
enum StudyDialogKind {
    Bookmarks,
    Highlights,
    Notes,
    History,
}

fn open_study_dialog(
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    kind: StudyDialogKind,
    on_navigate: &Rc<dyn Fn()>,
) {
    let title = match kind {
        StudyDialogKind::Bookmarks => "Bookmarks",
        StudyDialogKind::Highlights => "Highlights",
        StudyDialogKind::Notes => "Study Notes",
        StudyDialogKind::History => "Reading History",
    };

    let dialog = adw::Dialog::builder()
        .title(title)
        .content_width(480)
        .content_height(460)
        .build();

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    vbox.set_margin_start(18);
    vbox.set_margin_end(18);
    vbox.set_margin_top(16);
    vbox.set_margin_bottom(16);

    let hdr = gtk4::Label::new(Some(title));
    hdr.add_css_class("selah-book-title");
    hdr.set_halign(gtk4::Align::Start);
    vbox.append(&hdr);

    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let list = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    scroll.set_child(Some(&list));
    vbox.append(&scroll);

    let count = match kind {
        StudyDialogKind::Bookmarks => {
            let items = state.borrow().study.list_bookmarks().unwrap_or_default();
            let n = items.len();
            for bm in items {
                let label = bm.label.unwrap_or_else(|| bm.usfm.clone());
                list.append(&jump_card(
                    state,
                    &bm.usfm,
                    &label,
                    None,
                    &dialog,
                    on_navigate,
                ));
            }
            n
        }
        StudyDialogKind::Highlights => {
            let items = state.borrow().study.list_highlights().unwrap_or_default();
            let n = items.len();
            for hl in items {
                let sub = format!("Highlight · {}", hl.color.as_str());
                list.append(&jump_card(
                    state,
                    &hl.usfm,
                    &hl.usfm,
                    Some(&sub),
                    &dialog,
                    on_navigate,
                ));
            }
            n
        }
        StudyDialogKind::Notes => {
            let items = state.borrow().study.list_notes().unwrap_or_default();
            let n = items.len();
            for note in items {
                list.append(&jump_card(
                    state,
                    &note.usfm,
                    &note.usfm,
                    Some(&note.body),
                    &dialog,
                    on_navigate,
                ));
            }
            n
        }
        StudyDialogKind::History => {
            let items = state.borrow().study.list_history(30).unwrap_or_default();
            let n = items.len();
            for h in items {
                list.append(&jump_card(
                    state,
                    &h.usfm,
                    &h.label,
                    Some(&h.usfm),
                    &dialog,
                    on_navigate,
                ));
            }
            n
        }
    };

    if count == 0 {
        let empty = gtk4::Label::new(Some("Nothing saved here yet."));
        empty.add_css_class("selah-muted");
        empty.set_margin_top(24);
        list.append(&empty);
    }

    dialog.set_child(Some(&vbox));
    dialog.present(Some(window));
}

fn jump_card(
    state: &Rc<RefCell<AppState>>,
    usfm: &str,
    title: &str,
    subtitle: Option<&str>,
    dialog: &adw::Dialog,
    on_navigate: &Rc<dyn Fn()>,
) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("selah-card");
    set_pointer(&btn);

    let b = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    let t = gtk4::Label::new(Some(title));
    t.set_halign(gtk4::Align::Start);
    b.append(&t);

    if let Some(sub) = subtitle {
        let s = gtk4::Label::new(Some(sub));
        s.add_css_class("selah-muted");
        s.set_wrap(true);
        s.set_halign(gtk4::Align::Start);
        s.set_xalign(0.0);
        b.append(&s);
    }
    btn.set_child(Some(&b));

    let st = Rc::clone(state);
    let usfm_owned = usfm.to_string();
    let dlg = dialog.clone();
    let nav = Rc::clone(on_navigate);
    btn.connect_clicked(move |_| {
        if let Ok(parsed) = parse_reference(&usfm_owned)
            && jump_to_ref(&st, &parsed.book_usfm, parsed.chapter)
        {
            dlg.close();
            nav();
        }
    });
    btn
}
