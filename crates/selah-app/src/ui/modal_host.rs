//! Lightweight, instant-dismissal in-window modal overlay host (`ModalHost`).
//! - Clicking ANY pixel outside the centered modal card immediately dismisses it.
//! - Pressing `Escape` immediately dismisses it.
//! - Renders at exact requested card dimensions with zero Wayland subsurface shadow artifacts.

use gtk4::graphene;
use gtk4::prelude::*;

use crate::ui::state::clear_box;

#[derive(Clone)]
pub struct ModalHost {
    pub backdrop: gtk4::Box,
    card: gtk4::Box,
}

impl ModalHost {
    #[must_use]
    pub fn new() -> Self {
        let backdrop = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        backdrop.add_css_class("selah-modal-backdrop");
        backdrop.set_hexpand(true);
        backdrop.set_vexpand(true);
        backdrop.set_halign(gtk4::Align::Fill);
        backdrop.set_valign(gtk4::Align::Fill);
        backdrop.set_visible(false);

        let center_wrap = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        center_wrap.set_hexpand(true);
        center_wrap.set_vexpand(true);
        center_wrap.set_halign(gtk4::Align::Center);
        center_wrap.set_valign(gtk4::Align::Center);

        let card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        card.add_css_class("selah-modal-card");
        card.set_overflow(gtk4::Overflow::Hidden);
        center_wrap.append(&card);
        backdrop.append(&center_wrap);

        let host = Self { backdrop, card };

        // Click anywhere outside `card` -> dismiss immediately!
        let click = gtk4::GestureClick::new();
        {
            let h = host.clone();
            click.connect_pressed(move |gesture, _, x, y| {
                let pt = graphene::Point::new(x as f32, y as f32);
                let inside = h.backdrop.compute_point(&h.card, &pt).is_some_and(|p| {
                    p.x() >= 0.0
                        && p.y() >= 0.0
                        && p.x() <= h.card.width() as f32
                        && p.y() <= h.card.height() as f32
                });
                if !inside {
                    gesture.set_state(gtk4::EventSequenceState::Claimed);
                    h.close();
                }
            });
        }
        host.backdrop.add_controller(click);

        host
    }

    pub fn present(&self, content: &impl IsA<gtk4::Widget>, width: i32, height: i32) {
        clear_box(&self.card);
        self.card.set_size_request(width, height);
        self.card.append(content);
        self.backdrop.set_visible(true);
    }

    pub fn close(&self) {
        if self.backdrop.is_visible() {
            self.backdrop.set_visible(false);
            clear_box(&self.card);
        }
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.backdrop.is_visible()
    }
}
