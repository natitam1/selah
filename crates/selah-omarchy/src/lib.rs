//! Live Omarchy Linux desktop integration (event-driven, zero polling) and
//! publication-grade Pure Light / Pure Dark / Omarchy GTK4 styling.

use std::path::{Path, PathBuf};
use std::process::Command;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

/// Visual surface mode for Selah's reading experience.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    /// Crisp pure white (#FFFFFF) canvas with pure black (#000000) ink.
    PureLight,
    /// Deep distraction-free dark (#0E0F12) canvas with crisp #F3F4F6 ink.
    PureDark,
    /// Follows the active Omarchy `colors.toml` wallpaper-matched palette.
    Omarchy,
}

impl ThemeMode {
    #[must_use]
    pub fn parse(s: &str) -> Self {
        match s {
            "pure_dark" => Self::PureDark,
            "omarchy" => Self::Omarchy,
            _ => Self::PureLight,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PureLight => "pure_light",
            Self::PureDark => "pure_dark",
            Self::Omarchy => "omarchy",
        }
    }
}

/// Complete Omarchy color palette + desktop layout tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OmarchyTheme {
    pub is_light: bool,
    pub accent: String,
    pub accent_foreground: String,
    pub selection: String,
    pub muted: String,
    pub background: String,
    pub dark_background: String,
    pub darker_background: String,
    pub lighter_background: String,
    pub foreground: String,
    pub dark_foreground: String,
    pub light_foreground: String,
    pub red: String,
    pub yellow: String,
    pub orange: String,
    pub green: String,
    pub cyan: String,
    pub blue: String,
    pub magenta: String,
    pub radius: u32,
    pub base_font_size: u16,
    pub language: String,
}

impl Default for OmarchyTheme {
    fn default() -> Self {
        Self {
            is_light: true,
            accent: "#3646FF".into(),
            accent_foreground: "#FFFFFF".into(),
            selection: "#F1F2F6".into(),
            muted: "#E8EAEE".into(),
            background: "#FFFFFF".into(),
            dark_background: "#F7F7F8".into(),
            darker_background: "#EFEFF1".into(),
            lighter_background: "#F3F4F6".into(),
            foreground: "#000000".into(),
            dark_foreground: "#6B7280".into(),
            light_foreground: "#4B5563".into(),
            red: "#DC2626".into(),
            yellow: "#FDE047".into(),
            orange: "#FDBA74".into(),
            green: "#86EFAC".into(),
            cyan: "#7DD3FC".into(),
            blue: "#7DD3FC".into(),
            magenta: "#C084FC".into(),
            radius: 0,
            base_font_size: 12,
            language: "en".into(),
        }
    }
}

impl OmarchyTheme {
    /// Loads the live Omarchy theme, shell font size, language, and Hyprland rounding from disk.
    #[must_use]
    pub fn load_live() -> Self {
        let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
        let colors_path = home.join(".local/state/omarchy/current/theme/colors.toml");
        let shell_path = home.join(".config/omarchy/shell.toml");
        let lang_path = home.join(".config/omarchy/language");

        let mut theme = Self::from_files(&colors_path, &shell_path, &lang_path);
        theme.radius = query_hyprland_rounding().unwrap_or(0);
        theme
    }

    /// Parses Omarchy configuration from explicit file paths (used for deterministic tests).
    #[must_use]
    pub fn from_files(colors_path: &Path, shell_path: &Path, lang_path: &Path) -> Self {
        let mut theme = Self::default();

        if let Ok(raw) = std::fs::read_to_string(colors_path) {
            theme.apply_colors_toml(&raw);
        }

        if let Ok(raw) = std::fs::read_to_string(shell_path)
            && let Ok(val) = raw.parse::<toml::Value>()
            && let Some(size) = val
                .get("font")
                .and_then(|f| f.get("base-size"))
                .and_then(toml::Value::as_integer)
        {
            theme.base_font_size = size.clamp(9, 20) as u16;
        }

        if let Ok(lang) = std::fs::read_to_string(lang_path) {
            let trimmed = lang.trim();
            if !trimmed.is_empty() {
                theme.language = trimmed.to_string();
            }
        }

        theme
    }

    fn apply_colors_toml(&mut self, raw: &str) {
        let mut map = std::collections::HashMap::new();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, rest)) = line.split_once('=') {
                let key = k.trim();
                let val_no_comment = match rest.find(" #") {
                    Some(idx) => &rest[..idx],
                    None => rest,
                };
                let val = val_no_comment
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim();
                if !val.is_empty() {
                    map.insert(key.to_string(), val.to_string());
                }
            }
        }

        if let Some(mode) = map.get("mode") {
            self.is_light = mode.eq_ignore_ascii_case("light");
        }
        assign_color(&mut self.accent, &map, "accent");
        assign_color(&mut self.selection, &map, "selection");
        assign_color(&mut self.muted, &map, "muted");
        assign_color(&mut self.background, &map, "background");
        assign_color(&mut self.dark_background, &map, "dark_background");
        assign_color(&mut self.darker_background, &map, "darker_background");
        assign_color(&mut self.lighter_background, &map, "lighter_background");
        assign_color(&mut self.foreground, &map, "foreground");
        assign_color(&mut self.dark_foreground, &map, "dark_foreground");
        assign_color(&mut self.light_foreground, &map, "light_foreground");
        assign_color(&mut self.red, &map, "red");
        assign_color(&mut self.yellow, &map, "yellow");
        assign_color(&mut self.orange, &map, "orange");
        assign_color(&mut self.green, &map, "green");
        assign_color(&mut self.cyan, &map, "cyan");
        assign_color(&mut self.blue, &map, "blue");
        assign_color(&mut self.magenta, &map, "magenta");

        if !map.contains_key("mode") {
            self.is_light = relative_luminance(&self.background) > 0.45;
        }
        self.accent_foreground = if relative_luminance(&self.accent) > 0.42 {
            "#111111".into()
        } else {
            "#FFFFFF".into()
        };
    }

    /// Returns true if the effective palette for `mode` is dark.
    #[must_use]
    pub fn effective_is_dark(&self, mode: ThemeMode) -> bool {
        match mode {
            ThemeMode::PureLight => false,
            ThemeMode::PureDark => true,
            ThemeMode::Omarchy => !self.is_light,
        }
    }

    /// Returns true if the active Omarchy language is right-to-left.
    #[must_use]
    pub fn is_rtl(&self) -> bool {
        let base = self.language.split(['-', '_']).next().unwrap_or("en");
        matches!(base, "ar" | "he" | "fa" | "ur")
    }

    /// Generates clean, senior-designer GTK4 CSS for Pure Light, Pure Dark, or Omarchy mode.
    #[must_use]
    pub fn to_gtk_css_styled(
        &self,
        reading_font_size: u16,
        font_family: &str,
        mode: ThemeMode,
    ) -> String {
        let ui_px = (self.base_font_size + 1).clamp(12, 16);
        let safe_font = font_family.replace('"', "");

        let (bg, sidebar_bg, surface, hover_bg, fg, muted_fg, border, accent, accent_fg, shadow) =
            match mode {
                ThemeMode::PureLight => (
                    "#FFFFFF",
                    "#F8F9FA",
                    "#F2F3F5",
                    "#EAECEF",
                    "#000000",
                    "#6B7280",
                    "#ECEEF2",
                    "#11131B",
                    "#FFFFFF",
                    "rgba(0, 0, 0, 0.08)",
                ),
                ThemeMode::PureDark => (
                    "#0E0F12",
                    "#14161B",
                    "#1D2028",
                    "#262A34",
                    "#F4F4F6",
                    "#9CA3AF",
                    "#22252E",
                    "#F4F4F6",
                    "#0E0F12",
                    "rgba(0, 0, 0, 0.42)",
                ),
                ThemeMode::Omarchy => (
                    self.background.as_str(),
                    self.dark_background.as_str(),
                    self.lighter_background.as_str(),
                    self.selection.as_str(),
                    self.foreground.as_str(),
                    self.dark_foreground.as_str(),
                    if self.is_light {
                        self.muted.as_str()
                    } else {
                        self.lighter_background.as_str()
                    },
                    self.accent.as_str(),
                    self.accent_foreground.as_str(),
                    "rgba(0, 0, 0, 0.14)",
                ),
            };

        format!(
            r#"
            window.selah-window {{
                background-color: {bg};
                color: {fg};
                font-size: {ui_px}px;
            }}
            headerbar, .selah-topbar {{
                background-color: {bg};
                color: {fg};
                border-bottom: 1px solid {border};
                box-shadow: none;
                min-height: 44px;
                padding: 0 12px;
            }}
            .selah-sidebar {{
                background-color: {sidebar_bg};
            }}
            paned > separator {{
                min-width: 5px;
                min-height: 5px;
                background-color: transparent;
                background-image: none;
                border-left: 1px solid {border};
            }}
            paned > separator:hover, paned > separator:active {{
                background-color: {hover_bg};
            }}
            flowboxchild {{
                padding: 0;
                margin: 0;
                min-width: 0;
                outline: none;
                background: transparent;
            }}
            .selah-sidebar-section {{
                color: {muted_fg};
                font-size: 11px;
                font-weight: 600;
                letter-spacing: 0.02em;
            }}
            .selah-sidebar-row {{
                background: transparent;
                color: {fg};
                border: none;
                box-shadow: none;
                border-radius: 8px;
                min-height: 28px;
                padding: 4px 10px;
                font-size: 13px;
                font-weight: 400;
            }}
            .selah-sidebar-row:hover {{
                background-color: {hover_bg};
            }}
            .selah-sidebar-row-active {{
                background-color: {hover_bg};
                font-weight: 600;
            }}
            .selah-ch-cell {{
                background: transparent;
                color: {fg};
                border: none;
                box-shadow: none;
                border-radius: 7px;
                min-width: 28px;
                min-height: 28px;
                padding: 0;
                font-size: 12px;
            }}
            .selah-ch-cell:hover {{
                background-color: {hover_bg};
            }}
            .selah-ch-cell-active {{
                background-color: {accent};
                color: {accent_fg};
                font-weight: 600;
            }}
            .selah-pill-btn, menubutton.selah-pill-btn > button {{
                background-color: {surface};
                color: {fg};
                border: none;
                box-shadow: none;
                border-radius: 999px;
                padding: 0 12px;
                min-height: 30px;
                font-size: 13px;
                font-weight: 500;
            }}
            .selah-pill-btn:hover, menubutton.selah-pill-btn > button:hover {{
                background-color: {hover_bg};
            }}
            .selah-icon-btn, menubutton.selah-icon-btn > button {{
                background: transparent;
                color: {fg};
                border: none;
                box-shadow: none;
                border-radius: 8px;
                min-width: 30px;
                min-height: 30px;
                padding: 0 6px;
                font-size: 13px;
                font-weight: 500;
            }}
            .selah-icon-btn:hover, menubutton.selah-icon-btn > button:hover {{
                background-color: {surface};
            }}
            .selah-nav-arrow {{
                background-color: {surface};
                color: {fg};
                border: 1px solid {border};
                border-radius: 999px;
                min-width: 38px;
                min-height: 38px;
                padding: 0;
                box-shadow: 0 2px 8px {shadow};
            }}
            .selah-nav-arrow:hover {{
                background-color: {hover_bg};
            }}
            .selah-accent-btn {{
                background-color: {accent};
                color: {accent_fg};
                border: none;
                box-shadow: none;
                border-radius: 999px;
                min-height: 30px;
                font-size: 13px;
                font-weight: 600;
                padding: 0 14px;
            }}
            .selah-accent-btn:hover {{
                opacity: 0.9;
            }}
            .selah-book-title {{
                font-family: "{safe_font}", "Noto Serif", "Liberation Serif", serif;
                font-size: {book_title_px}px;
                font-weight: 700;
                color: {fg};
            }}
            .selah-section-title {{
                font-size: 20px;
                font-weight: 700;
                color: {fg};
            }}
            .selah-book-rule {{
                background-color: {border};
                min-height: 2px;
                min-width: 36px;
                border-radius: 2px;
            }}
            textview.selah-reader, textview.selah-reader text {{
                background-color: {bg};
                color: {fg};
                font-family: "{safe_font}", "Noto Serif", "Liberation Serif", serif;
                font-size: {reading_font_size}px;
            }}
            textview.selah-reader text selection {{
                background-color: transparent;
                color: {fg};
            }}
            .selah-muted {{
                color: {muted_fg};
                font-size: 12px;
            }}
            .selah-badge {{
                background-color: {surface};
                color: {muted_fg};
                border-radius: 999px;
                padding: 2px 8px;
                font-size: 11px;
                font-weight: 500;
            }}
            .selah-card {{
                background-color: {sidebar_bg};
                border: 1px solid {border};
                border-radius: 10px;
                padding: 10px 12px;
            }}
            .selah-modal-backdrop {{
                background-color: rgba(0, 0, 0, 0.28);
            }}
            .selah-modal-card {{
                background-color: {bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: 14px;
                box-shadow: 0 18px 48px rgba(0, 0, 0, 0.24);
            }}
            .selah-audio-bar {{
                background-color: {bg};
                border: 1px solid {border};
                border-radius: 999px;
                padding: 6px 14px;
                box-shadow: 0 8px 24px {shadow};
            }}
            .selah-toast {{
                background-color: #18181B;
                color: #FFFFFF;
                border-radius: 999px;
                padding: 7px 16px;
                font-size: 12px;
                font-weight: 500;
                box-shadow: 0 6px 20px rgba(0, 0, 0, 0.25);
            }}
            .selah-swatch {{
                border-radius: 999px;
                min-width: 26px;
                min-height: 26px;
                padding: 0;
                border: 1px solid rgba(0, 0, 0, 0.14);
                box-shadow: none;
            }}
            .selah-swatch-green {{ background-color: #86EFAC; }}
            .selah-swatch-purple {{ background-color: #C084FC; }}
            .selah-swatch-yellow {{ background-color: #FDE047; }}
            .selah-swatch-blue {{ background-color: #7DD3FC; }}
            .selah-swatch-orange {{ background-color: #FDBA74; }}
            .selah-swatch-pink {{ background-color: #F9A8D4; }}
            .selah-swatch-clear {{
                background-color: {surface};
                color: {fg};
            }}
            popover, popover.background {{
                background: transparent;
                background-color: transparent;
                box-shadow: none;
                padding: 0;
            }}
            popover > contents {{
                background-color: {bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: 12px;
                padding: 4px;
                box-shadow: 0 10px 28px {shadow};
            }}
            popover > arrow {{
                background-color: {bg};
                border: 1px solid {border};
            }}
            progressbar trough {{
                background-color: {surface};
                border-radius: 999px;
                min-height: 6px;
            }}
            progressbar progress {{
                background-color: {accent};
                border-radius: 999px;
                min-height: 6px;
            }}
            entry, searchentry {{
                background-color: {surface};
                color: {fg};
                border: 1px solid {border};
                border-radius: 10px;
                min-height: 32px;
                padding: 2px 10px;
                font-size: 13px;
                box-shadow: none;
            }}
            entry:focus-within, searchentry:focus-within {{
                border-color: {accent};
            }}
            "#,
            book_title_px = (reading_font_size + 11).clamp(24, 40),
        )
    }

    /// Backwards-compatible wrapper using default Literata + Omarchy mode.
    #[must_use]
    pub fn to_gtk_css(&self, reading_font_size: u16) -> String {
        self.to_gtk_css_styled(reading_font_size, "Literata", ThemeMode::Omarchy)
    }
}

fn assign_color(dst: &mut String, map: &std::collections::HashMap<String, String>, key: &str) {
    if let Some(val) = map.get(key) {
        *dst = val.clone();
    }
}

/// Computes WCAG relative luminance `[0.0, 1.0]` for a `#RRGGBB` hex string.
#[must_use]
pub fn relative_luminance(hex: &str) -> f64 {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return 0.0;
    }
    let parse_chan = |range: std::ops::Range<usize>| -> f64 {
        let byte = u8::from_str_radix(&clean[range], 16).unwrap_or(0) as f64 / 255.0;
        if byte <= 0.03928 {
            byte / 12.92
        } else {
            ((byte + 0.055) / 1.055).powf(2.4)
        }
    };
    let r = parse_chan(0..2);
    let g = parse_chan(2..4);
    let b = parse_chan(4..6);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Queries `hyprctl getoption decoration:rounding -j` once.
#[must_use]
pub fn query_hyprland_rounding() -> Option<u32> {
    let output = Command::new("hyprctl")
        .args(["getoption", "decoration:rounding", "-j"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    val.get("int")
        .and_then(serde_json::Value::as_u64)
        .map(|v| v as u32)
}

/// Spawns event-driven watchers for Omarchy theme/config files and Hyprland's `.socket2.sock`.
pub fn spawn_live_watcher(tx: mpsc::UnboundedSender<OmarchyTheme>) {
    let tx_fs = tx.clone();
    std::thread::spawn(move || {
        let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
        let watch_targets = [
            home.join(".local/state/omarchy/current/theme"),
            home.join(".local/state/omarchy/current"),
            home.join(".config/omarchy"),
        ];

        let mut watcher: RecommendedWatcher =
            match notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
                if res.is_ok() {
                    let _ = tx_fs.send(OmarchyTheme::load_live());
                }
            }) {
                Ok(w) => w,
                Err(_) => return,
            };

        for dir in watch_targets {
            if dir.exists() {
                let _ = watcher.watch(&dir, RecursiveMode::NonRecursive);
            }
        }

        loop {
            std::thread::park();
        }
    });

    tokio::spawn(async move {
        let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR") else {
            return;
        };
        let Some(sig) = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE") else {
            return;
        };
        let sock_path = PathBuf::from(runtime_dir)
            .join("hypr")
            .join(sig)
            .join(".socket2.sock");

        loop {
            if let Ok(stream) = UnixStream::connect(&sock_path).await {
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                while let Ok(n) = reader.read_line(&mut line).await {
                    if n == 0 {
                        break;
                    }
                    if line.starts_with("configreloaded") {
                        let _ = tx.send(OmarchyTheme::load_live());
                    }
                    line.clear();
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
    });
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_light_rose_pine_omarchy_theme_and_generates_pure_white_css() {
        let dir = tempdir().expect("tempdir");
        let colors = dir.path().join("colors.toml");
        let shell = dir.path().join("shell.toml");
        let lang = dir.path().join("language");

        std::fs::write(
            &colors,
            r##"
mode = "light"
accent = "#56949f" # pine teal
background = "#faf4ed"
dark_background = "#ede7e1"
foreground = "#575279"
red = "#b4637a"
"##,
        )
        .expect("write colors");
        std::fs::write(&shell, "[font]\nbase-size = 11\n").expect("write shell");
        std::fs::write(&lang, "ar\n").expect("write lang");

        let theme = OmarchyTheme::from_files(&colors, &shell, &lang);
        assert!(theme.is_light);
        assert!(theme.is_rtl());

        let pure_css = theme.to_gtk_css_styled(19, "Literata", ThemeMode::PureLight);
        assert!(pure_css.contains("background-color: #FFFFFF"));
        assert!(pure_css.contains("color: #000000"));
        assert!(pure_css.contains("Literata"));

        let omarchy_css = theme.to_gtk_css(18);
        assert!(omarchy_css.contains("#faf4ed"));
    }
}
