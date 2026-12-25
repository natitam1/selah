//! Publication-grade Scripture reader canvas using `gtk4::TextView` + Pango `TextTag`s:
//! - Direct Pango `family` + `size` tags on `TextBuffer` AND Book Title so every font
//!   (including custom uploaded `.ttf`/`.otf` fonts) renders immediately.
//! - Single-verse click highlighting ONLY (no multi-verse selection accumulation, no raw text
//!   drag selection highlight; one persistent `gtk4::Popover` that auto-clears on outside click / Esc).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::prelude::*;
use selah_core::HighlightColor;
use selah_youversion::{ChapterBlock, ChapterDocument, VerseSpan};

use crate::ui::modal_host::ModalHost;
use crate::ui::state::{AppState, VerseRange, clear_box, set_pointer, show_toast};

/// Renders a [`ChapterDocument`] into `reading_container` with single-verse click highlighting.
#[allow(clippy::too_many_arguments)]
pub fn render_document(
    state: &Rc<RefCell<AppState>>,
    reading_container: &gtk4::Box,
    doc: &ChapterDocument,
    highlights: &HashMap<String, HighlightColor>,
    modal_host: &ModalHost,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) {
    clear_box(reading_container);

    let (is_dark, paragraph_mode, line_spacing, font_family, font_size) = {
        let mut st = state.borrow_mut();
        st.current_doc = Some(doc.clone());
        st.selected_verse = None;
        st.verse_ranges.clear();
        (
            st.is_dark(),
            st.prefs.paragraph_mode,
            st.prefs.line_spacing,
            st.prefs.font_family.clone(),
            st.prefs.font_size,
        )
    };

    // 1. Centered Book Title + subtle hairline divider (using chosen font family!)
    let title_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    title_box.set_halign(gtk4::Align::Center);
    title_box.set_margin_top(10);
    title_box.set_margin_bottom(22);

    let book_title = gtk4::Label::new(Some(&doc.book_name));
    book_title.add_css_class("selah-book-title");
    book_title.set_halign(gtk4::Align::Center);
    {
        let attrs = pango::AttrList::new();
        let mut desc = pango::FontDescription::new();
        desc.set_family(&font_family);
        desc.set_weight(pango::Weight::Bold);
        desc.set_absolute_size(f64::from((font_size + 11).clamp(24, 40)) * f64::from(pango::SCALE));
        attrs.insert(pango::AttrFontDesc::new(&desc));
        book_title.set_attributes(Some(&attrs));
    }
    title_box.append(&book_title);

    let rule = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    rule.add_css_class("selah-book-rule");
    rule.set_halign(gtk4::Align::Center);
    title_box.append(&rule);

    reading_container.append(&title_box);

    // 2. Non-editable TextView for crisp multi-line flowing paragraphs & single-verse click highlights
    let text_view = gtk4::TextView::new();
    text_view.add_css_class("selah-reader");
    text_view.set_editable(false);
    text_view.set_cursor_visible(false);
    text_view.set_can_focus(false);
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

    // Base Pango font tag guarantees custom & system fonts render 100% directly via Pango!
    let tag_base = gtk4::TextTag::builder()
        .name("base_font")
        .family(&font_family)
        .size(i32::from(font_size) * pango::SCALE)
        .build();
    let tag_dropcap = gtk4::TextTag::builder()
        .name("dropcap")
        .scale(2.25)
        .weight(700)
        .foreground(dropcap_hex)
        .build();
    let tag_heading = gtk4::TextTag::builder()
        .name("heading")
        .weight(700)
        .scale(1.06)
        .pixels_above_lines(14)
        .pixels_below_lines(4)
        .build();
    let tag_crossref = gtk4::TextTag::builder()
        .name("crossref")
        .style(gtk4::pango::Style::Italic)
        .scale(0.84)
        .foreground(muted_hex)
        .pixels_below_lines(8)
        .build();
    let tag_vnum = gtk4::TextTag::builder()
        .name("vnum")
        .scale(0.64)
        .rise(5 * pango::SCALE)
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
        .pixels_below_lines(2)
        .build();
    let tag_poetry2 = gtk4::TextTag::builder()
        .name("poetry2")
        .left_margin(44)
        .pixels_below_lines(2)
        .build();
    let tag_selected = gtk4::TextTag::builder()
        .name("selected")
        .underline(gtk4::pango::Underline::Low)
        .build();

    let _ = tag_table.add(&tag_base);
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
        if !first_in_para {
            let mut end = buf.end_iter();
            buf.insert(&mut end, " ");
        }

        let span_start = buf.end_iter().offset();

        if !*dropcap_done && span.verse > 0 {
            *dropcap_done = true;
            let dc = format!("{}  ", doc.chapter);
            let s_off = buf.end_iter().offset();
            let mut end = buf.end_iter();
            buf.insert(&mut end, &dc);
            let s_it = buf.iter_at_offset(s_off);
            let e_it = buf.end_iter();
            buf.apply_tag(&tag_dropcap, &s_it, &e_it);
            if span.verse > 1 && span.show_number {
                let vn = format!("{}\u{202F}", span.verse);
                let vs_off = buf.end_iter().offset();
                let mut vend = buf.end_iter();
                buf.insert(&mut vend, &vn);
                let vs_it = buf.iter_at_offset(vs_off);
                let ve_it = buf.end_iter();
                buf.apply_tag(&tag_vnum, &vs_it, &ve_it);
            }
        } else if span.show_number && span.verse > 0 {
            let vn = format!("{}\u{202F}", span.verse);
            let vs_off = buf.end_iter().offset();
            let mut vend = buf.end_iter();
            buf.insert(&mut vend, &vn);
            let vs_it = buf.iter_at_offset(vs_off);
            let ve_it = buf.end_iter();
            buf.apply_tag(&tag_vnum, &vs_it, &ve_it);
        }

        let txt_start = buf.end_iter().offset();
        let mut end = buf.end_iter();
        buf.insert(&mut end, &span.text);
        let span_end = buf.end_iter().offset();

        let txt_start_iter = buf.iter_at_offset(txt_start);
        let txt_end_iter = buf.iter_at_offset(span_end);
        if span.red_letter {
            buf.apply_tag(&tag_red, &txt_start_iter, &txt_end_iter);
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
                let s_off = buf.end_iter().offset();
                let mut end = buf.end_iter();
                buf.insert(&mut end, h);
                let s_it = buf.iter_at_offset(s_off);
                let e_it = buf.end_iter();
                buf.apply_tag(&tag_heading, &s_it, &e_it);
            }
            ChapterBlock::CrossRef(r) => {
                let s_off = buf.end_iter().offset();
                let mut end = buf.end_iter();
                buf.insert(&mut end, r);
                let s_it = buf.iter_at_offset(s_off);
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
                            let mut end = buf.end_iter();
                            buf.insert(&mut end, "\n");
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

    // Apply chosen Pango font family + base font size across the whole chapter buffer
    buf.apply_tag(&tag_base, &buf.start_iter(), &buf.end_iter());

    // Prevent drag-selection range highlight on TextBuffer
    buf.connect_mark_set(|b, _, mark| {
        if mark.name().as_deref() == Some("selection_bound") {
            let ins = b.iter_at_mark(&b.get_insert());
            b.select_range(&ins, &ins);
        }
    });

    state.borrow_mut().verse_ranges = ranges;

    // 3. Persistent single-verse action popover attached once to `text_view`
    let action_popover = gtk4::Popover::new();
    action_popover.set_parent(&text_view);
    action_popover.set_has_arrow(true);
    action_popover.set_autohide(true);

    // Clear dotted underline whenever the popover closes (outside click or Esc or action)
    {
        let tv_c = text_view.clone();
        let st_c = Rc::clone(state);
        action_popover.connect_closed(move |_| {
            st_c.borrow_mut().selected_verse = None;
            let b = tv_c.buffer();
            if let Some(sel_tag) = b.tag_table().lookup("selected") {
                b.remove_tag(&sel_tag, &b.start_iter(), &b.end_iter());
            }
        });
    }

    // Ensure popover is cleanly unparented when text_view is destroyed on chapter switch
    {
        let pop_destroy = action_popover.clone();
        text_view.connect_destroy(move |_| {
            pop_destroy.unparent();
        });
    }

    // 4. Pointer cursor over verses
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

    // 5. Click-to-highlight SINGLE verse ONLY (never multi-verse accumulation!)
    let click = gtk4::GestureClick::new();
    {
        let tv = text_view.clone();
        let st = Rc::clone(state);
        let mh = modal_host.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        let doc_clone = doc.clone();
        let verse_texts_rc = Rc::new(verse_texts);
        let pop = action_popover;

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
                pop.popdown();
                return;
            };

            let prev_selected = st.borrow().selected_verse;
            if prev_selected == Some(v_num) && pop.is_visible() {
                pop.popdown();
                return;
            }

            // Select ONLY this single clicked verse!
            st.borrow_mut().selected_verse = Some(v_num);

            let b = tv.buffer();
            if let Some(sel_tag) = b.tag_table().lookup("selected") {
                b.remove_tag(&sel_tag, &b.start_iter(), &b.end_iter());
                for r in &st.borrow().verse_ranges {
                    if r.verse == v_num {
                        let s_it = b.iter_at_offset(r.start_offset);
                        let e_it = b.iter_at_offset(r.end_offset);
                        b.apply_tag(&sel_tag, &s_it, &e_it);
                    }
                }
            }

            populate_and_open_verse_popover(
                &pop,
                x as i32,
                y as i32,
                &st,
                &doc_clone,
                v_num,
                &verse_texts_rc,
                &mh,
                &toast,
                &rerender,
            );
        });
    }
    text_view.add_controller(click);

    reading_container.append(&text_view);

    // 6. Quiet attribution footer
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
fn populate_and_open_verse_popover(
    popover: &gtk4::Popover,
    x: i32,
    y: i32,
    state: &Rc<RefCell<AppState>>,
    doc: &ChapterDocument,
    verse: u16,
    verse_texts: &Rc<HashMap<u16, String>>,
    modal_host: &ModalHost,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) {
    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    root.set_margin_start(12);
    root.set_margin_end(12);
    root.set_margin_top(10);
    root.set_margin_bottom(10);

    let ref_label = format!("{} {}:{verse}", doc.book_name, doc.chapter);
    let usfm = format!("{}.{}.{verse}", doc.book_usfm, doc.chapter);

    let hdr = gtk4::Label::new(Some(&ref_label));
    hdr.set_halign(gtk4::Align::Center);
    hdr.set_attributes(Some(&bold_attrs()));
    root.append(&hdr);

    // Row 1: Clear (×) + 6 pastel highlight swatches
    let swatch_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 7);
    swatch_row.set_halign(gtk4::Align::Center);

    let clear_btn = gtk4::Button::with_label("×");
    clear_btn.add_css_class("selah-swatch");
    clear_btn.add_css_class("selah-swatch-clear");
    clear_btn.set_tooltip_text(Some("Remove highlight"));
    set_pointer(&clear_btn);
    {
        let st = Rc::clone(state);
        let u = usfm.clone();
        let pop = popover.clone();
        let rerender = Rc::clone(on_rerender);
        clear_btn.connect_clicked(move |_| {
            {
                let mut g = st.borrow_mut();
                let _ = g.study.remove_highlight(&u);
                g.selected_verse = None;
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
        let u = usfm.clone();
        let pop = popover.clone();
        let rerender = Rc::clone(on_rerender);
        btn.connect_clicked(move |_| {
            {
                let mut g = st.borrow_mut();
                let bid = g.prefs.active_bible_id.clone();
                let _ = g.study.set_highlight(&u, &bid, color);
                g.selected_verse = None;
            }
            pop.popdown();
            rerender();
        });
        swatch_row.append(&btn);
    }
    root.append(&swatch_row);

    // Row 2: Save (Bookmark), Note, Copy
    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    actions.set_halign(gtk4::Align::Center);

    let save_btn = gtk4::Button::with_label("Save");
    save_btn.add_css_class("selah-pill-btn");
    set_pointer(&save_btn);
    {
        let st = Rc::clone(state);
        let u = usfm.clone();
        let label = ref_label.clone();
        let pop = popover.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        save_btn.connect_clicked(move |_| {
            let saved = st
                .borrow()
                .study
                .toggle_bookmark(&u, Some(&label))
                .unwrap_or(false);
            st.borrow_mut().selected_verse = None;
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
        let u = usfm.clone();
        let label = ref_label.clone();
        let pop = popover.clone();
        let mh = modal_host.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        note_btn.connect_clicked(move |_| {
            pop.popdown();
            open_note_modal(&st, &u, &label, &mh, &toast, &rerender);
        });
    }

    let copy_btn = gtk4::Button::with_label("Copy");
    copy_btn.add_css_class("selah-pill-btn");
    set_pointer(&copy_btn);
    {
        let st = Rc::clone(state);
        let texts = Rc::clone(verse_texts);
        let ref_str = ref_label;
        let abbrev = doc.translation_abbrev.clone();
        let pop = popover.clone();
        let toast = toast_label.clone();
        copy_btn.connect_clicked(move |_| {
            let body = texts.get(&verse).cloned().unwrap_or_default();
            let formatted = format!("{body} — {ref_str} ({abbrev})");
            if let Some(display) = gdk::Display::default() {
                display.clipboard().set_text(&formatted);
            }
            st.borrow_mut().selected_verse = None;
            pop.popdown();
            show_toast(&toast, "Copied to clipboard");
        });
    }

    actions.append(&save_btn);
    actions.append(&note_btn);
    actions.append(&copy_btn);
    root.append(&actions);

    popover.set_child(Some(&root));
    popover.set_pointing_to(Some(&gdk::Rectangle::new(x, y, 1, 1)));
    popover.popup();
}

fn open_note_modal(
    state: &Rc<RefCell<AppState>>,
    usfm: &str,
    ref_label: &str,
    modal_host: &ModalHost,
    toast_label: &gtk4::Label,
    on_rerender: &Rc<dyn Fn()>,
) {
    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    vbox.set_margin_start(18);
    vbox.set_margin_end(18);
    vbox.set_margin_top(16);
    vbox.set_margin_bottom(16);

    let title = gtk4::Label::new(Some(&format!("Note · {ref_label}")));
    title.set_halign(gtk4::Align::Start);
    title.set_attributes(Some(&bold_attrs()));
    vbox.append(&title);

    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let tv = gtk4::TextView::new();
    tv.set_wrap_mode(gtk4::WrapMode::WordChar);
    tv.set_top_margin(8);
    tv.set_bottom_margin(8);
    tv.set_left_margin(10);
    tv.set_right_margin(10);
    scroll.set_child(Some(&tv));
    scroll.add_css_class("selah-card");
    vbox.append(&scroll);

    let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    btn_row.set_halign(gtk4::Align::End);

    let cancel = gtk4::Button::with_label("Cancel");
    cancel.add_css_class("selah-pill-btn");
    set_pointer(&cancel);
    {
        let mh = modal_host.clone();
        cancel.connect_clicked(move |_| mh.close());
    }

    let save = gtk4::Button::with_label("Save Note");
    save.add_css_class("selah-accent-btn");
    set_pointer(&save);
    {
        let st = Rc::clone(state);
        let usfm_owned = usfm.to_string();
        let mh = modal_host.clone();
        let tv_ref = tv.clone();
        let toast = toast_label.clone();
        let rerender = Rc::clone(on_rerender);
        save.connect_clicked(move |_| {
            let b = tv_ref.buffer();
            let text = b.text(&b.start_iter(), &b.end_iter(), false);
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                let bid = st.borrow().prefs.active_bible_id.clone();
                let _ = st.borrow().study.add_note(&usfm_owned, &bid, trimmed);
                show_toast(&toast, "Note saved");
            }
            st.borrow_mut().selected_verse = None;
            mh.close();
            rerender();
        });
    }

    btn_row.append(&cancel);
    btn_row.append(&save);
    vbox.append(&btn_row);

    modal_host.present(&vbox, 440, 260);
    let _ = tv.grab_focus();
}

fn bold_attrs() -> pango::AttrList {
    let list = pango::AttrList::new();
    list.insert(pango::AttrInt::new_weight(pango::Weight::Bold));
    list
}
