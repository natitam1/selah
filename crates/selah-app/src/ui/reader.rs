//! Publication-grade Scripture reader canvas using `gtk4::TextView` + Pango `TextTag`s:
//! - Centered Book Title + subtle divider rule
//! - Big drop-cap Chapter Number at chapter opening
//! - Bold section headings + italic muted cross-references
//! - Flowing Scripture paragraphs (and indented poetry) with superscript muted verse numbers
//! - Pointer cursor on verses + click-to-select (dotted underline) + cursor-anchored floating
//!   popover with 6 pastel highlight swatches, Bookmark/Save, Note composer, and Copy + toast.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::pango;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use selah_core::HighlightColor;
use selah_youversion::{ChapterBlock, ChapterDocument, VerseSpan};

use crate::ui::state::{AppState, VerseRange, clear_box, set_pointer, show_toast};

/// Renders a [`ChapterDocument`] into `reading_container` with full interactive verse selection
/// and cursor-anchored highlighting popover.
#[allow(clippy::too_many_arguments)]
pub fn render_document(
    state: &Rc<RefCell<AppState>>,
    reading_container: &gtk4::Box,
    doc: &ChapterDocument,
    highlights: &HashMap<String, HighlightColor>,
    window: &adw::ApplicationWindow,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) {
    clear_box(reading_container);

    let (is_dark, paragraph_mode, line_spacing, selected_verses) = {
        let mut st = state.borrow_mut();
        st.current_doc = Some(doc.clone());
        st.verse_ranges.clear();
        (
            st.is_dark(),
            st.prefs.paragraph_mode,
            st.prefs.line_spacing,
            st.selected_verses.clone(),
        )
    };

    // 1. Centered Book Title + subtle hairline divider (mobile/web editorial aesthetic)
    let title_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    title_box.set_halign(gtk4::Align::Center);
    title_box.set_margin_top(12);
    title_box.set_margin_bottom(24);

    let book_title = gtk4::Label::new(Some(&doc.book_name));
    book_title.add_css_class("selah-book-title");
    book_title.set_halign(gtk4::Align::Center);
    title_box.append(&book_title);

    let rule = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    rule.add_css_class("selah-book-rule");
    rule.set_halign(gtk4::Align::Center);
    title_box.append(&rule);

    reading_container.append(&title_box);

    // 2. Non-editable TextView for crisp multi-line flowing paragraphs & inline highlights
    let text_view = gtk4::TextView::new();
    text_view.add_css_class("selah-reader");
    text_view.set_editable(false);
    text_view.set_cursor_visible(false);
    text_view.set_wrap_mode(gtk4::WrapMode::WordChar);
    text_view.set_justification(gtk4::Justification::Left);
    let extra_px = ((i32::from(line_spacing) - 100) / 10).clamp(4, 18);
    text_view.set_pixels_inside_wrap(extra_px);
    text_view.set_pixels_below_lines(extra_px + 6);
    text_view.set_left_margin(4);
    text_view.set_right_margin(4);

    let buf = text_view.buffer();
    let tag_table = buf.tag_table();

    let muted_hex = if is_dark { "#9CA3AF" } else { "#8B909A" };
    let dropcap_hex = if is_dark { "#525866" } else { "#B8BCC6" };
    let red_hex = if is_dark { "#F87171" } else { "#B91C1C" };

    let tag_dropcap = gtk4::TextTag::builder()
        .name("dropcap")
        .scale(2.35)
        .weight(700)
        .foreground(dropcap_hex)
        .build();
    let tag_heading = gtk4::TextTag::builder()
        .name("heading")
        .weight(700)
        .scale(1.06)
        .pixels_above_lines(22)
        .pixels_below_lines(6)
        .build();
    let tag_crossref = gtk4::TextTag::builder()
        .name("crossref")
        .style(pango::Style::Italic)
        .scale(0.84)
        .foreground(muted_hex)
        .pixels_below_lines(10)
        .build();
    let tag_vnum = gtk4::TextTag::builder()
        .name("vnum")
        .scale(0.66)
        .rise(5200)
        .weight(600)
        .foreground(muted_hex)
        .build();
    let tag_red = gtk4::TextTag::builder()
        .name("red")
        .foreground(red_hex)
        .build();
    let tag_poetry1 = gtk4::TextTag::builder()
        .name("poetry1")
        .left_margin(24)
        .pixels_below_lines(extra_px)
        .build();
    let tag_poetry2 = gtk4::TextTag::builder()
        .name("poetry2")
        .left_margin(44)
        .pixels_below_lines(extra_px)
        .build();
    let tag_selected = gtk4::TextTag::builder()
        .name("selected")
        .underline(pango::Underline::Low)
        .build();

    let _ = tag_table.add(&tag_dropcap);
    let _ = tag_table.add(&tag_heading);
    let _ = tag_table.add(&tag_crossref);
    let _ = tag_table.add(&tag_vnum);
    let _ = tag_table.add(&tag_red);
    let _ = tag_table.add(&tag_poetry1);
    let _ = tag_table.add(&tag_poetry2);
    let _ = tag_table.add(&tag_selected);

    let mut hl_tags: HashMap<HighlightColor, gtk4::TextTag> = HashMap::new();
    for color in HighlightColor::ALL {
        let t = gtk4::TextTag::builder()
            .name(format!("hl_{}", color.as_str()))
            .background(color.fill_hex(is_dark))
            .build();
        let _ = tag_table.add(&t);
        hl_tags.insert(color, t);
    }

    let mut dropcap_inserted = false;
    let mut ranges: Vec<VerseRange> = Vec::new();
    let mut verse_texts: HashMap<u16, String> = HashMap::new();

    let mut append_span = |buf: &gtk4::TextBuffer,
                           span: &VerseSpan,
                           poetry_tag: Option<&gtk4::TextTag>,
                           dropcap_done: &mut bool,
                           first_in_para: bool| {
        let mut iter = buf.end_iter();
        let span_start = iter.offset();

        if !*dropcap_done && span.verse <= 1 {
            let cap_start = iter.offset();
            buf.insert(&mut iter, &format!("{}  ", doc.chapter));
            let s_it = buf.iter_at_offset(cap_start);
            let e_it = buf.end_iter();
            buf.apply_tag(&tag_dropcap, &s_it, &e_it);
            *dropcap_done = true;
            iter = buf.end_iter();
        } else if span.show_number && span.verse > 0 {
            if !first_in_para {
                buf.insert(&mut iter, "  ");
            }
            let vn_start = iter.offset();
            buf.insert(&mut iter, &format!("{} ", span.verse));
            let s_it = buf.iter_at_offset(vn_start);
            let e_it = buf.end_iter();
            buf.apply_tag(&tag_vnum, &s_it, &e_it);
            iter = buf.end_iter();
        } else if !first_in_para {
            buf.insert(&mut iter, " ");
            iter = buf.end_iter();
        }

        let txt_start = iter.offset();
        buf.insert(&mut iter, &span.text);
        let txt_end_iter = buf.end_iter();
        let span_end = txt_end_iter.offset();

        if span.red_letter {
            let s_it = buf.iter_at_offset(txt_start);
            buf.apply_tag(&tag_red, &s_it, &txt_end_iter);
        }
        if let Some(pt) = poetry_tag {
            let s_it = buf.iter_at_offset(span_start);
            buf.apply_tag(pt, &s_it, &txt_end_iter);
        }

        if span.verse > 0 {
            let usfm_v = format!("{}.{}.{}", doc.book_usfm, doc.chapter, span.verse);
            if let Some(hl_color) = highlights.get(&usfm_v)
                && let Some(htag) = hl_tags.get(hl_color)
            {
                let s_it = buf.iter_at_offset(span_start);
                buf.apply_tag(htag, &s_it, &txt_end_iter);
            }
            if selected_verses.contains(&span.verse) {
                let s_it = buf.iter_at_offset(span_start);
                buf.apply_tag(&tag_selected, &s_it, &txt_end_iter);
            }
            let entry = verse_texts.entry(span.verse).or_default();
            if !entry.is_empty() {
                entry.push(' ');
            }
            entry.push_str(&span.text);
            ranges.push(VerseRange {
                verse: span.verse,
                start_offset: span_start,
                end_offset: span_end,
            });
        }
    };

    for (b_idx, block) in doc.blocks.iter().enumerate() {
        let mut iter = buf.end_iter();
        if b_idx > 0 && iter.offset() > 0 {
            buf.insert(&mut iter, "\n");
        }
        match block {
            ChapterBlock::Heading(h) => {
                let s = buf.end_iter().offset();
                let mut it = buf.end_iter();
                buf.insert(&mut it, h);
                let s_it = buf.iter_at_offset(s);
                let e_it = buf.end_iter();
                buf.apply_tag(&tag_heading, &s_it, &e_it);
            }
            ChapterBlock::CrossRef(r) => {
                let s = buf.end_iter().offset();
                let mut it = buf.end_iter();
                buf.insert(&mut it, r);
                let s_it = buf.iter_at_offset(s);
                let e_it = buf.end_iter();
                buf.apply_tag(&tag_crossref, &s_it, &e_it);
            }
            ChapterBlock::Paragraph(spans) => {
                if paragraph_mode {
                    for (idx, sp) in spans.iter().enumerate() {
                        append_span(&buf, sp, None, &mut dropcap_inserted, idx == 0);
                    }
                } else {
                    for (idx, sp) in spans.iter().enumerate() {
                        if idx > 0 {
                            let mut it = buf.end_iter();
                            buf.insert(&mut it, "\n");
                        }
                        append_span(&buf, sp, None, &mut dropcap_inserted, true);
                    }
                }
            }
            ChapterBlock::PoetryLine { indent, spans } => {
                let pt = if *indent >= 2 {
                    &tag_poetry2
                } else {
                    &tag_poetry1
                };
                for (idx, sp) in spans.iter().enumerate() {
                    append_span(&buf, sp, Some(pt), &mut dropcap_inserted, idx == 0);
                }
            }
        }
    }

    state.borrow_mut().verse_ranges = ranges;

    // 3. Pointer cursor over verses (smooth desktop interaction!)
    let motion = gtk4::EventControllerMotion::new();
    {
        let tv = text_view.clone();
        let st = Rc::clone(state);
        motion.connect_motion(move |_, x, y| {
            let (bx, by) =
                tv.window_to_buffer_coords(gtk4::TextWindowType::Widget, x as i32, y as i32);
            let over_verse = tv.iter_at_location(bx, by).is_some_and(|it| {
                let off = it.offset();
                st.borrow()
                    .verse_ranges
                    .iter()
                    .any(|r| off >= r.start_offset && off <= r.end_offset)
            });
            if over_verse {
                set_pointer(&tv);
            } else {
                tv.set_cursor(None);
            }
        });
    }
    text_view.add_controller(motion);

    // 4. Click-to-select verse(s) + floating contextual popover anchored right at cursor!
    let click = gtk4::GestureClick::new();
    {
        let tv = text_view.clone();
        let st = Rc::clone(state);
        let win = window.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        let doc_clone = doc.clone();
        let verse_texts_rc = Rc::new(verse_texts);

        click.connect_released(move |_, n_press, x, y| {
            if n_press != 1 {
                return;
            }
            let (bx, by) =
                tv.window_to_buffer_coords(gtk4::TextWindowType::Widget, x as i32, y as i32);
            let clicked_verse = tv.iter_at_location(bx, by).and_then(|it| {
                let off = it.offset();
                st.borrow()
                    .verse_ranges
                    .iter()
                    .find(|r| off >= r.start_offset && off <= r.end_offset)
                    .map(|r| r.verse)
            });

            let Some(v_num) = clicked_verse else {
                if !st.borrow().selected_verses.is_empty() {
                    st.borrow_mut().selected_verses.clear();
                    rerender();
                }
                return;
            };

            {
                let mut guard = st.borrow_mut();
                if guard.selected_verses.contains(&v_num) {
                    guard.selected_verses.remove(&v_num);
                } else {
                    guard.selected_verses.insert(v_num);
                }
            }

            let selected: Vec<u16> = st.borrow().selected_verses.iter().copied().collect();
            if selected.is_empty() {
                rerender();
                return;
            }

            // Apply dotted underline visually immediately without losing popover position
            if let Some(sel_tag) = tv.buffer().tag_table().lookup("selected") {
                let b = tv.buffer();
                b.remove_tag(&sel_tag, &b.start_iter(), &b.end_iter());
                for r in &st.borrow().verse_ranges {
                    if selected.contains(&r.verse) {
                        let s_it = b.iter_at_offset(r.start_offset);
                        let e_it = b.iter_at_offset(r.end_offset);
                        b.apply_tag(&sel_tag, &s_it, &e_it);
                    }
                }
            }

            show_verse_action_popover(
                &tv,
                x as i32,
                y as i32,
                &st,
                &doc_clone,
                &selected,
                &verse_texts_rc,
                &win,
                &toast,
                &rerender,
            );
        });
    }
    text_view.add_controller(click);

    reading_container.append(&text_view);

    // 5. Quiet attribution footer
    let attr = gtk4::Label::new(Some(&doc.copyright));
    attr.add_css_class("selah-muted");
    attr.set_wrap(true);
    attr.set_halign(gtk4::Align::Start);
    attr.set_xalign(0.0);
    attr.set_margin_top(28);
    attr.set_margin_bottom(24);
    reading_container.append(&attr);
}

#[allow(clippy::too_many_arguments)]
fn show_verse_action_popover(
    anchor: &gtk4::TextView,
    x: i32,
    y: i32,
    state: &Rc<RefCell<AppState>>,
    doc: &ChapterDocument,
    selected: &[u16],
    verse_texts: &Rc<HashMap<u16, String>>,
    window: &adw::ApplicationWindow,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) {
    let popover = gtk4::Popover::new();
    popover.set_parent(anchor);
    popover.set_has_arrow(true);
    popover.set_autohide(true);
    popover.set_pointing_to(Some(&gdk::Rectangle::new(x, y, 1, 1)));

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    root.set_margin_start(14);
    root.set_margin_end(14);
    root.set_margin_top(12);
    root.set_margin_bottom(12);

    let ref_label = format_selected_ref(&doc.book_name, doc.chapter, selected);
    let hdr = gtk4::Label::new(Some(&ref_label));
    hdr.set_halign(gtk4::Align::Center);
    hdr.set_attributes(Some(&bold_attrs()));
    root.append(&hdr);

    // Row 1: 6 circular pastel highlight swatches + Clear (×)
    let swatch_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    swatch_row.set_halign(gtk4::Align::Center);

    let clear_btn = gtk4::Button::with_label("×");
    clear_btn.add_css_class("selah-swatch");
    clear_btn.add_css_class("selah-swatch-clear");
    clear_btn.set_tooltip_text(Some("Remove highlight"));
    set_pointer(&clear_btn);
    {
        let st = Rc::clone(state);
        let usfm_prefix = format!("{}.{}", doc.book_usfm, doc.chapter);
        let sel = selected.to_vec();
        let pop = popover.clone();
        let rerender = Rc::clone(on_rerender);
        clear_btn.connect_clicked(move |_| {
            {
                let mut guard = st.borrow_mut();
                for v in &sel {
                    let _ = guard.study.remove_highlight(&format!("{usfm_prefix}.{v}"));
                }
                guard.selected_verses.clear();
            }
            pop.popdown();
            rerender();
        });
    }
    swatch_row.append(&clear_btn);

    for color in HighlightColor::ALL {
        let btn = gtk4::Button::new();
        btn.add_css_class("selah-swatch");
        btn.add_css_class(&format!("selah-swatch-{}", color.as_str()));
        btn.set_tooltip_text(Some(&format!("Highlight {}", color.as_str())));
        set_pointer(&btn);
        let st = Rc::clone(state);
        let usfm_prefix = format!("{}.{}", doc.book_usfm, doc.chapter);
        let sel = selected.to_vec();
        let pop = popover.clone();
        let rerender = Rc::clone(on_rerender);
        btn.connect_clicked(move |_| {
            {
                let mut guard = st.borrow_mut();
                let bid = guard.prefs.active_bible_id.clone();
                for v in &sel {
                    let _ = guard
                        .study
                        .set_highlight(&format!("{usfm_prefix}.{v}"), &bid, color);
                }
                guard.selected_verses.clear();
            }
            pop.popdown();
            rerender();
        });
        swatch_row.append(&btn);
    }
    root.append(&swatch_row);

    // Row 2: Save (Bookmark), Note, Copy
    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::Center);

    let save_btn = gtk4::Button::with_label("Save");
    save_btn.add_css_class("selah-pill-btn");
    set_pointer(&save_btn);
    {
        let st = Rc::clone(state);
        let usfm = format!(
            "{}.{}.{}",
            doc.book_usfm,
            doc.chapter,
            selected.first().copied().unwrap_or(1)
        );
        let label = ref_label.clone();
        let pop = popover.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        save_btn.connect_clicked(move |_| {
            let saved = st
                .borrow()
                .study
                .toggle_bookmark(&usfm, Some(&label))
                .unwrap_or(false);
            st.borrow_mut().selected_verses.clear();
            pop.popdown();
            rerender();
            show_toast(
                &toast,
                if saved {
                    "Saved to Bookmarks"
                } else {
                    "Removed from Bookmarks"
                },
            );
        });
    }

    let note_btn = gtk4::Button::with_label("Note");
    note_btn.add_css_class("selah-pill-btn");
    set_pointer(&note_btn);
    {
        let st = Rc::clone(state);
        let usfm = format!(
            "{}.{}.{}",
            doc.book_usfm,
            doc.chapter,
            selected.first().copied().unwrap_or(1)
        );
        let label = ref_label.clone();
        let pop = popover.clone();
        let win = window.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        note_btn.connect_clicked(move |_| {
            pop.popdown();
            open_note_dialog(&st, &usfm, &label, &win, &toast, &rerender);
        });
    }

    let copy_btn = gtk4::Button::with_label("Copy");
    copy_btn.add_css_class("selah-pill-btn");
    set_pointer(&copy_btn);
    {
        let st = Rc::clone(state);
        let sel = selected.to_vec();
        let texts = Rc::clone(verse_texts);
        let ref_str = ref_label.clone();
        let abbrev = doc.translation_abbrev.clone();
        let pop = popover.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        copy_btn.connect_clicked(move |_| {
            let body = sel
                .iter()
                .filter_map(|v| texts.get(v).map(|t| format!("{v} {t}")))
                .collect::<Vec<_>>()
                .join(" ");
            let formatted = format!("{body} — {ref_str} ({abbrev})");
            if let Some(display) = gdk::Display::default() {
                display.clipboard().set_text(&formatted);
            }
            st.borrow_mut().selected_verses.clear();
            pop.popdown();
            rerender();
            show_toast(&toast, "Copied to clipboard");
        });
    }

    actions.append(&save_btn);
    actions.append(&note_btn);
    actions.append(&copy_btn);
    root.append(&actions);

    popover.set_child(Some(&root));
    popover.connect_closed(|p| {
        p.unparent();
    });
    popover.popup();
}

fn open_note_dialog(
    state: &Rc<RefCell<AppState>>,
    usfm: &str,
    ref_label: &str,
    window: &adw::ApplicationWindow,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) {
    let dialog = adw::Dialog::builder()
        .title(format!("Note — {ref_label}"))
        .content_width(440)
        .content_height(260)
        .build();

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    vbox.set_margin_start(18);
    vbox.set_margin_end(18);
    vbox.set_margin_top(16);
    vbox.set_margin_bottom(16);

    let title = gtk4::Label::new(Some(&format!("Study Note · {ref_label}")));
    title.set_halign(gtk4::Align::Start);
    title.set_attributes(Some(&bold_attrs()));
    vbox.append(&title);

    let text_view = gtk4::TextView::new();
    text_view.set_wrap_mode(gtk4::WrapMode::WordChar);
    text_view.set_vexpand(true);
    let scroll = gtk4::ScrolledWindow::builder()
        .min_content_height(120)
        .vexpand(true)
        .child(&text_view)
        .build();
    scroll.add_css_class("selah-card");
    vbox.append(&scroll);

    let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    btn_row.set_halign(gtk4::Align::End);

    let cancel_btn = gtk4::Button::with_label("Cancel");
    cancel_btn.add_css_class("selah-pill-btn");
    set_pointer(&cancel_btn);
    {
        let dlg = dialog.clone();
        cancel_btn.connect_clicked(move |_| {
            dlg.close();
        });
    }

    let save_btn = gtk4::Button::with_label("Save Note");
    save_btn.add_css_class("selah-accent-btn");
    set_pointer(&save_btn);
    {
        let st = Rc::clone(state);
        let usfm_owned = usfm.to_string();
        let tv = text_view.clone();
        let dlg = dialog.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        save_btn.connect_clicked(move |_| {
            let b = tv.buffer();
            let text = b.text(&b.start_iter(), &b.end_iter(), false);
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                let bid = st.borrow().prefs.active_bible_id.clone();
                let _ = st.borrow().study.add_note(&usfm_owned, &bid, trimmed);
                show_toast(&toast, "Note saved");
            }
            st.borrow_mut().selected_verses.clear();
            dlg.close();
            rerender();
        });
    }

    btn_row.append(&cancel_btn);
    btn_row.append(&save_btn);
    vbox.append(&btn_row);

    dialog.set_child(Some(&vbox));
    dialog.present(Some(window));
}

fn format_selected_ref(book_name: &str, chapter: u16, selected: &[u16]) -> String {
    if selected.is_empty() {
        return format!("{book_name} {chapter}");
    }
    if selected.len() == 1 {
        return format!("{book_name} {chapter}:{}", selected[0]);
    }
    let first = selected[0];
    let last = selected[selected.len() - 1];
    let contiguous = selected.windows(2).all(|w| w[1] == w[0].saturating_add(1));
    if contiguous {
        format!("{book_name} {chapter}:{first}\u{2013}{last}")
    } else {
        let nums = selected
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        format!("{book_name} {chapter}:{nums}")
    }
}

fn bold_attrs() -> pango::AttrList {
    let attrs = pango::AttrList::new();
    attrs.insert(pango::AttrInt::new_weight(pango::Weight::Semibold));
    attrs
}
