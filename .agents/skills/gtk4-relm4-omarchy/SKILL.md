---
name: gtk4-relm4-omarchy
description: Architecture and styling rules for building native Wayland GTK4 + Relm4 desktop applications on Omarchy Linux with live colors.toml theming, Hyprland socket2 corner rounding, Pango Scripture typography, and xdg-desktop-portal integration.
---

# GTK4 + Relm4 on Omarchy Linux

## Live Omarchy Integration
1. **Theme palette:** Watch `~/.local/state/omarchy/current/theme/colors.toml` (and its parent directory for atomic symlink swaps) using `notify`. Never poll on a timer.
2. **Hyprland rounding:** Query `hyprctl getoption decoration:rounding -j` on startup and subscribe to `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock` for `configreloaded` events. Apply `--radius` to GTK4 CSS dynamically.
3. **Font scaling & language:** Watch `~/.config/omarchy/shell.toml` (`[font] base-size`) and `~/.config/omarchy/language` (support RTL layout direction for `ar`, `he`, `fa`, `ur`).
4. **Wayland App ID:** Set `application_id` and `glib::set_prgname("selah")` to match `selah.desktop` and `selah.svg` so the Omarchy launcher (`Super + Space`) and Hyprland bar match the window cleanly.
5. **Native Dialogs:** Use `ashpd` (`org.freedesktop.portal.FileChooser`) for export/import file dialogs rather than non-portal fallbacks.

## GTK4 / Relm4 Best Practices
- Keep all network I/O (`reqwest`), SQLite queries, and file watchers off the GTK main thread; send immutable snapshots over async channels (`relm4::ComponentSender` / `tokio::sync::mpsc`).
- Never call `.unwrap()` or `.expect()` in UI handlers; surface actionable errors in an inline banner or toast.
- Disable single-key shortcuts (`j`, `k`, `/`, `?`, `q`, `z`, `[`, `]`) whenever a `gtk4::Entry` or `gtk4::SearchEntry` or `gtk4::TextView` has focus.
- Use Pango markup (properly escaped via `glib::markup_escape_text`) for crisp Scripture typography: superscript verse numbers, poetry hanging indents, red-letter Christ text using the theme's `red` token, and translucent highlight background tints.
