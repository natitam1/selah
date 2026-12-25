//! Native GTK4 Audio Bible Player Bar (`gtk4::MediaFile` backed by GStreamer).
//! Streams real YouVersion Audio Bible chapters from `/v1/audio-bibles/{id}/books/{book}/chapters/{ch}`.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use selah_youversion::{YouVersionClient, load_app_key};

use crate::ui::state::{set_pointer, show_toast};

#[derive(Clone)]
pub struct AudioPlayerBar {
    pub root: gtk4::Box,
    title_lbl: gtk4::Label,
    time_lbl: gtk4::Label,
    play_btn: gtk4::Button,
    progress: gtk4::ProgressBar,
    media: Rc<RefCell<Option<gtk4::MediaFile>>>,
}

impl AudioPlayerBar {
    #[must_use]
    pub fn new() -> Self {
        let root = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        root.add_css_class("selah-audio-bar");
        root.set_halign(gtk4::Align::Center);
        root.set_valign(gtk4::Align::End);
        root.set_margin_bottom(20);
        root.set_visible(false);

        let play_btn = gtk4::Button::from_icon_name("media-playback-pause-symbolic");
        play_btn.add_css_class("selah-accent-btn");
        set_pointer(&play_btn);

        let info_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        info_box.set_width_request(220);

        let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let title_lbl = gtk4::Label::new(Some("Audio Bible"));
        title_lbl.set_halign(gtk4::Align::Start);
        title_lbl.set_hexpand(true);
        let time_lbl = gtk4::Label::new(Some("0:00"));
        time_lbl.add_css_class("selah-muted");
        top_row.append(&title_lbl);
        top_row.append(&time_lbl);

        let progress = gtk4::ProgressBar::new();
        info_box.append(&top_row);
        info_box.append(&progress);

        let close_btn = gtk4::Button::from_icon_name("window-close-symbolic");
        close_btn.add_css_class("selah-icon-btn");
        set_pointer(&close_btn);

        root.append(&play_btn);
        root.append(&info_box);
        root.append(&close_btn);

        let media: Rc<RefCell<Option<gtk4::MediaFile>>> = Rc::new(RefCell::new(None));

        {
            let m = Rc::clone(&media);
            let pb = play_btn.clone();
            play_btn.connect_clicked(move |_| {
                if let Some(mf) = m.borrow().as_ref() {
                    if mf.is_playing() {
                        mf.pause();
                        pb.set_icon_name("media-playback-start-symbolic");
                    } else {
                        mf.play();
                        pb.set_icon_name("media-playback-pause-symbolic");
                    }
                }
            });
        }
        {
            let m = Rc::clone(&media);
            let r = root.clone();
            close_btn.connect_clicked(move |_| {
                if let Some(mf) = m.borrow_mut().take() {
                    mf.pause();
                    mf.clear();
                }
                r.set_visible(false);
            });
        }

        // Poll playback progress while visible
        {
            let m = Rc::clone(&media);
            let prog = progress.clone();
            let t_lbl = time_lbl.clone();
            let r = root.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(350), move || {
                if r.is_visible()
                    && let Some(mf) = m.borrow().as_ref()
                {
                    let pos_us = mf.timestamp();
                    let dur_us = mf.duration();
                    if dur_us > 0 {
                        let frac = (pos_us as f64 / dur_us as f64).clamp(0.0, 1.0);
                        prog.set_fraction(frac);
                        t_lbl.set_text(&format!(
                            "{} / {}",
                            fmt_secs(pos_us / 1_000_000),
                            fmt_secs(dur_us / 1_000_000)
                        ));
                    }
                }
                glib::ControlFlow::Continue
            });
        }

        Self {
            root,
            title_lbl,
            time_lbl,
            play_btn,
            progress,
            media,
        }
    }

    pub fn stop(&self) {
        if let Some(mf) = self.media.borrow_mut().take() {
            mf.pause();
            mf.clear();
        }
        self.root.set_visible(false);
    }

    pub fn play_chapter(
        &self,
        bible_id: u32,
        book_usfm: String,
        chapter: u16,
        display_label: String,
        toast_label: &gtk4::Label,
    ) {
        self.stop();
        self.title_lbl
            .set_text(&format!("Loading {display_label}…"));
        self.time_lbl.set_text("…");
        self.progress.set_fraction(0.0);
        self.root.set_visible(true);

        let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
        std::thread::spawn(move || {
            let res = (|| -> Result<String, String> {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())?;
                rt.block_on(async {
                    let key = load_app_key()
                        .await
                        .ok_or_else(|| "No YouVersion App Key active".to_string())?;
                    let client = YouVersionClient::new(key).map_err(|e| e.to_string())?;
                    let audio_list = client
                        .list_audio_bibles(Some(bible_id), None)
                        .await
                        .map_err(|e| e.to_string())?;
                    let first = audio_list.data.first().ok_or_else(|| {
                        "No Audio Bible available for this translation".to_string()
                    })?;
                    let ch = client
                        .get_audio_chapter(&first.id, &book_usfm, chapter)
                        .await
                        .map_err(|_| {
                            format!("No audio recording for {book_usfm} {chapter} in this version")
                        })?;
                    let src = ch
                        .playback_sources
                        .first()
                        .ok_or_else(|| "No playable audio stream returned".to_string())?;
                    Ok(src.url.clone())
                })
            })();
            let _ = tx.send(res);
        });

        let bar = self.clone();
        let toast = toast_label.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            if let Ok(res) = rx.try_recv() {
                match res {
                    Ok(url) => {
                        let file = gtk4::gio::File::for_uri(&url);
                        let mf = gtk4::MediaFile::for_file(&file);
                        mf.play();
                        *bar.media.borrow_mut() = Some(mf);
                        bar.title_lbl.set_text(&display_label);
                        bar.play_btn.set_icon_name("media-playback-pause-symbolic");
                    }
                    Err(msg) => {
                        bar.root.set_visible(false);
                        show_toast(&toast, &msg);
                    }
                }
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }
}

fn fmt_secs(secs: i64) -> String {
    let s = secs.max(0);
    format!("{}:{:02}", s / 60, s % 60)
}
