//! Live Omarchy Linux desktop integration (event-driven, zero polling).
//!
//! Follows Omarchy's native app conventions:
//! - Live theme palette from `~/.local/state/omarchy/current/theme/colors.toml`
//! - Live font base size from `~/.config/omarchy/shell.toml`
//! - Live language & RTL direction from `~/.config/omarchy/language`
//! - Live Hyprland `decoration:rounding` via `hyprctl` + Hyprland `.socket2.sock`

use std::path::{Path, PathBuf};
use std::process::Command;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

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
    /// Omarchy fallback dark palette with `#FFD60A` accent when Omarchy is not installed.
    fn default() -> Self {
        Self {
            is_light: false,
            accent: "#FFD60A".into(),
            accent_foreground: "#111111".into(),
            selection: "#2C2E34".into(),
            muted: "#4B4E57".into(),
            background: "#141519".into(),
            dark_background: "#0F1014".into(),
            darker_background: "#0A0B0E".into(),
            lighter_background: "#1D1F25".into(),
            foreground: "#E8E8EC".into(),
            dark_foreground: "#8A8D98".into(),
            light_foreground: "#B5B8C4".into(),
            red: "#E06C75".into(),
            yellow: "#E5C07B".into(),
            orange: "#D19A66".into(),
            green: "#98C379".into(),
            cyan: "#56B6C2".into(),
            blue: "#61AFEF".into(),
            magenta: "#C678DD".into(),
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
                // Strip optional trailing comments and quotes (supports quoted, bare, or commented).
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

        // Infer light/dark from background luminance if mode was omitted.
        if !map.contains_key("mode") {
            self.is_light = relative_luminance(&self.background) > 0.45;
        }
        self.accent_foreground = if relative_luminance(&self.accent) > 0.42 {
            "#111111".into()
        } else {
            "#FFFFFF".into()
        };
    }

    /// Returns true if the active Omarchy language is right-to-left.
    #[must_use]
    pub fn is_rtl(&self) -> bool {
        let base = self.language.split(['-', '_']).next().unwrap_or("en");
        matches!(base, "ar" | "he" | "fa" | "ur")
    }

    /// Generates dynamic GTK4 CSS matching the live Omarchy palette and Hyprland corner rounding.
    #[must_use]
    pub fn to_gtk_css(&self, reading_font_size: u16) -> String {
        let r = self.radius;
        let r_sm = r.min(4);
        let ui_px = (self.base_font_size + 2).clamp(11, 20);
        let border = if self.is_light {
            &self.muted
        } else {
            &self.lighter_background
        };

        format!(
            r#"
            window, .background {{
                background-color: {bg};
                color: {fg};
                font-size: {ui_px}px;
            }}
            headerbar, .selah-topbar {{
                background-color: {bg};
                color: {fg};
                border-bottom: 1px solid {border};
                box-shadow: none;
                min-height: 40px;
            }}
            .selah-sidebar {{
                background-color: {dark_bg};
                border-right: 1px solid {border};
            }}
            .selah-pill {{
                background-color: {lighter_bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: {r_sm}px;
                padding: 4px 10px;
                font-weight: 600;
            }}
            .selah-pill:hover {{
                background-color: {selection};
            }}
            .selah-accent-btn {{
                background-color: {accent};
                color: {accent_fg};
                border-radius: {r_sm}px;
                font-weight: 600;
                padding: 6px 12px;
            }}
            .selah-card {{
                background-color: {dark_bg};
                border: 1px solid {border};
                border-radius: {r}px;
                padding: 12px;
            }}
            .selah-chapter-title {{
                font-family: "Literata", "Noto Serif", "Georgia", serif;
                font-size: {title_px}px;
                font-weight: 700;
                color: {fg};
            }}
            .selah-scripture {{
                font-family: "Literata", "Noto Serif", "Georgia", serif;
                font-size: {reading_font_size}px;
                color: {fg};
            }}
            .selah-muted {{
                color: {dark_fg};
                font-size: {muted_px}px;
            }}
            .selah-verse-row {{
                padding: 4px 8px;
                border-radius: {r_sm}px;
            }}
            .selah-verse-row:hover {{
                background-color: alpha({selection}, 0.55);
            }}
            .selah-hl-yellow {{ background-color: alpha({yellow}, 0.24); }}
            .selah-hl-green {{ background-color: alpha({green}, 0.22); }}
            .selah-hl-blue {{ background-color: alpha({blue}, 0.22); }}
            .selah-hl-magenta {{ background-color: alpha({magenta}, 0.22); }}
            .selah-hl-orange {{ background-color: alpha({orange}, 0.24); }}
            entry, searchentry {{
                background-color: {lighter_bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: {r_sm}px;
            }}
            entry:focus-within, searchentry:focus-within {{
                border-color: {accent};
            }}
            "#,
            bg = self.background,
            fg = self.foreground,
            dark_bg = self.dark_background,
            lighter_bg = self.lighter_background,
            dark_fg = self.dark_foreground,
            selection = self.selection,
            accent = self.accent,
            accent_fg = self.accent_foreground,
            yellow = self.yellow,
            green = self.green,
            blue = self.blue,
            magenta = self.magenta,
            orange = self.orange,
            title_px = reading_font_size + 10,
            muted_px = ui_px.saturating_sub(1),
        )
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
/// Sends a fresh [`OmarchyTheme`] whenever the desktop theme, font, language, or Hyprland config reloads.
pub fn spawn_live_watcher(tx: mpsc::UnboundedSender<OmarchyTheme>) {
    // 1. Filesystem watcher for Omarchy state & config directories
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

        // Park thread forever while watcher remains alive.
        loop {
            std::thread::park();
        }
    });

    // 2. Async Hyprland event socket listener for `configreloaded`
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
    fn parses_light_rose_pine_omarchy_theme_and_generates_css() {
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
        assert_eq!(theme.accent, "#56949f");
        assert_eq!(theme.background, "#faf4ed");
        assert_eq!(theme.base_font_size, 11);
        assert!(theme.is_rtl());

        let css = theme.to_gtk_css(18);
        assert!(css.contains("#faf4ed"));
        assert!(css.contains("border-radius: 0px"));
    }
}
