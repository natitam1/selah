//! Right-pane full desktop Study Views (Bookmarks, Highlights, Notes, History).
//! Replaces the Bible reading canvas in the right pane (no blocking modals!),
//! with a crisp `← Back to Bible` header, verse previews, delete actions, and one-click jump.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita as adw;
use selah_core::parse_reference;

use crate::ui::state::{
    ActivePane, AppState, StudyViewKind, clear_box, jump_to_ref, set_pointer, show_toast,
};

#[derive(Clone)]
pub struct StudyPane {
    pub root: gtk4::ScrolledWindow,
    container: gtk4::Box,
}

impl StudyPane {
    #[must_use]
    pub fn new() -> Self {
        let scroll = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .build();

        let clamp = adw::Clamp::builder()
            .maximum_size(680)
            .tightening_threshold(560)
            .build();

        let container = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
        container.set_margin_top(28);
        container.set_margin_bottom(64);
        container.set_margin_start(36);
        container.set_margin_end(36);

        clamp.set_child(Some(&container));
        scroll.set_child(Some(&clamp));

        Self {
            root: scroll,
            container,
        }
    }

    pub fn render(
        &self,
        state: &Rc<RefCell<AppState>>,
        kind: StudyViewKind,
        toast_label: &gtk4::Label,
        on_navigate: &Rc<dyn Fn()>,
    ) {
        clear_box(&self.container);

        // Top header row: `← Back to Bible` + Section Title
        let hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        hdr.set_margin_bottom(8);

        let back_btn = gtk4::Button::with_label("←  Back to Bible");
        back_btn.add_css_class("selah-pill-btn");
        back_btn.set_valign(gtk4::Align::Center);
        set_pointer(&back_btn);
        {
            let st = Rc::clone(state);
            let nav = Rc::clone(on_navigate);
            back_btn.connect_clicked(move |_| {
                st.borrow_mut().active_pane = ActivePane::Reader;
                nav();
            });
        }
        hdr.append(&back_btn);

        let title_str = match kind {
            StudyViewKind::Bookmarks => "Bookmarks",
            StudyViewKind::Highlights => "Highlights",
            StudyViewKind::Notes => "Notes",
            StudyViewKind::History => "Reading History",
        };
        let title_lbl = gtk4::Label::new(Some(title_str));
        title_lbl.add_css_class("selah-section-title");
        title_lbl.set_halign(gtk4::Align::Start);
        title_lbl.set_valign(gtk4::Align::Center);
        title_lbl.set_hexpand(true);
        hdr.append(&title_lbl);

        self.container.append(&hdr);

        let list = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        self.container.append(&list);

        match kind {
            StudyViewKind::Bookmarks => {
                let items = state.borrow().study.list_bookmarks().unwrap_or_default();
                if items.is_empty() {
                    list.append(&empty_state(
                        "No bookmarks yet. Click any verse while reading and press Save.",
                    ));
                    return;
                }
                for bm in items {
                    let display = bm.label.clone().unwrap_or_else(|| pretty_ref(&bm.usfm));
                    let preview = verse_preview(state, &bm.usfm);
                    let id = bm.id.clone();
                    let usfm = bm.usfm.clone();
                    let pane = self.clone();
                    let st_del = Rc::clone(state);
                    let toast_del = toast_label.clone();
                    let nav_del = Rc::clone(on_navigate);

                    list.append(&study_item_card(
                        &display,
                        preview.as_deref(),
                        None,
                        state,
                        &usfm,
                        on_navigate,
                        Some(Rc::new(move || {
                            let _ = st_del.borrow().study.remove_bookmark(&id);
                            show_toast(&toast_del, "Bookmark removed");
                            pane.render(&st_del, StudyViewKind::Bookmarks, &toast_del, &nav_del);
                        })),
                    ));
                }
            }
            StudyViewKind::Highlights => {
                let items = state.borrow().study.list_highlights().unwrap_or_default();
                if items.is_empty() {
                    list.append(&empty_state(
                        "No highlighted verses yet. Click any verse in the Bible and pick a color swatch.",
                    ));
                    return;
                }
                for hl in items {
                    let display = pretty_ref(&hl.usfm);
                    let preview = verse_preview(state, &hl.usfm);
                    let swatch_class = format!("selah-swatch-{}", hl.color.as_str());
                    let usfm = hl.usfm.clone();
                    let usfm_del = hl.usfm.clone();
                    let pane = self.clone();
                    let st_del = Rc::clone(state);
                    let toast_del = toast_label.clone();
                    let nav_del = Rc::clone(on_navigate);

                    list.append(&study_item_card(
                        &display,
                        preview.as_deref(),
                        Some(&swatch_class),
                        state,
                        &usfm,
                        on_navigate,
                        Some(Rc::new(move || {
                            let _ = st_del.borrow().study.remove_highlight(&usfm_del);
                            show_toast(&toast_del, "Highlight removed");
                            pane.render(&st_del, StudyViewKind::Highlights, &toast_del, &nav_del);
                        })),
                    ));
                }
            }
            StudyViewKind::Notes => {
                let items = state.borrow().study.list_notes().unwrap_or_default();
                if items.is_empty() {
                    list.append(&empty_state(
                        "No study notes yet. Click any verse while reading and press Note.",
                    ));
                    return;
                }
                for note in items {
                    let display = pretty_ref(&note.usfm);
                    let id = note.id.clone();
                    let usfm = note.usfm.clone();
                    let pane = self.clone();
                    let st_del = Rc::clone(state);
                    let toast_del = toast_label.clone();
                    let nav_del = Rc::clone(on_navigate);

                    list.append(&study_item_card(
                        &display,
                        Some(&note.body),
                        None,
                        state,
                        &usfm,
                        on_navigate,
                        Some(Rc::new(move || {
                            let _ = st_del.borrow().study.delete_note(&id);
                            show_toast(&toast_del, "Note deleted");
                            pane.render(&st_del, StudyViewKind::Notes, &toast_del, &nav_del);
                        })),
                    ));
                }
            }
            StudyViewKind::History => {
                let items = state.borrow().study.list_history(40).unwrap_or_default();
                if items.is_empty() {
                    list.append(&empty_state("No recent chapters yet."));
                    return;
                }
                for h in items {
                    list.append(&study_item_card(
                        &h.label,
                        Some(&h.usfm),
                        None,
                        state,
                        &h.usfm,
                        on_navigate,
                        None,
                    ));
                }
            }
        }
    }
}

fn empty_state(msg: &str) -> gtk4::Label {
    let lbl = gtk4::Label::new(Some(msg));
    lbl.add_css_class("selah-muted");
    lbl.set_wrap(true);
    lbl.set_halign(gtk4::Align::Start);
    lbl.set_xalign(0.0);
    lbl.set_margin_top(16);
    lbl
}

fn pretty_ref(usfm: &str) -> String {
    parse_reference(usfm)
        .map(|r| r.display_label())
        .unwrap_or_else(|_| usfm.to_string())
}

fn verse_preview(state: &Rc<RefCell<AppState>>, usfm: &str) -> Option<String> {
    let st = state.borrow();
    let p = st.bible.passage_str(usfm).ok()?;
    let first = p.verses.first()?;
    Some(first.text.clone())
}

fn study_item_card(
    title: &str,
    subtitle: Option<&str>,
    swatch_class: Option<&str>,
    state: &Rc<RefCell<AppState>>,
    usfm: &str,
    on_navigate: &Rc<dyn Fn()>,
    on_delete: Option<Rc<dyn Fn()>>,
) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    card.add_css_class("selah-card");

    let open_btn = gtk4::Button::new();
    open_btn.add_css_class("selah-sidebar-row");
    open_btn.set_hexpand(true);
    set_pointer(&open_btn);

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);

    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    if let Some(sc) = swatch_class {
        let dot = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        dot.add_css_class("selah-swatch");
        dot.add_css_class(sc);
        dot.set_size_request(14, 14);
        dot.set_valign(gtk4::Align::Center);
        top.append(&dot);
    }
    let t_lbl = gtk4::Label::new(Some(title));
    t_lbl.set_halign(gtk4::Align::Start);
    t_lbl.set_xalign(0.0);
    let attrs = gtk4::pango::AttrList::new();
    attrs.insert(gtk4::pango::AttrInt::new_weight(
        gtk4::pango::Weight::Semibold,
    ));
    t_lbl.set_attributes(Some(&attrs));
    top.append(&t_lbl);
    vbox.append(&top);

    if let Some(sub) = subtitle
        && !sub.is_empty()
    {
        let s_lbl = gtk4::Label::new(Some(sub));
        s_lbl.add_css_class("selah-muted");
        s_lbl.set_halign(gtk4::Align::Start);
        s_lbl.set_xalign(0.0);
        s_lbl.set_wrap(true);
        vbox.append(&s_lbl);
    }

    open_btn.set_child(Some(&vbox));
    {
        let st = Rc::clone(state);
        let nav = Rc::clone(on_navigate);
        let u = usfm.to_string();
        open_btn.connect_clicked(move |_| {
            if let Ok(parsed) = parse_reference(&u)
                && jump_to_ref(&st, &parsed.book_usfm, parsed.chapter)
            {
                nav();
            }
        });
    }
    card.append(&open_btn);

    if let Some(del_cb) = on_delete {
        let del_btn = gtk4::Button::from_icon_name("user-trash-symbolic");
        del_btn.add_css_class("selah-icon-btn");
        del_btn.set_valign(gtk4::Align::Center);
        del_btn.set_tooltip_text(Some("Delete"));
        set_pointer(&del_btn);
        del_btn.connect_clicked(move |_| del_cb());
        card.append(&del_btn);
    }

    card
}
