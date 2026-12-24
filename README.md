<p align="left">
  <img src="assets/icons/selah.svg" width="56" height="56" alt="Selah logo" />
</p>

# Selah

**A blazing-fast, distraction-free, native Rust Bible app built for Omarchy Linux.**

Inspired by the calm focus of [Simply My Bible](https://simplymybible.com/), the official [YouVersion Platform API](https://developers.youversion.com/), and the Rust engineering craft of [`michaelshimeles/bible`](https://github.com/michaelshimeles/bible).

## Features

- **100% Native Rust + GTK4 / libadwaita (Wayland):** Zero Electron, zero Chromium overhead, native Pango/HarfBuzz serif typography, RTL support, and instant cold start.
- **First-Class Omarchy Integration (Event-Driven, Zero Polling):**
  - Live-follows `~/.local/state/omarchy/current/theme/colors.toml` (light & dark themes)
  - Live-follows Hyprland `decoration:rounding` via `.socket2.sock` (`configreloaded`)
  - Live-follows `~/.config/omarchy/shell.toml` font scale & `~/.config/omarchy/language`
- **Offline-First + Official YouVersion Platform API v1:**
  - Ships with the complete 66-book public-domain **Berean Standard Bible (BSB)** indexed with **SQLite FTS5** (`<2ms` full-text search across all 31,086 verses).
  - Connect your free non-commercial App Key from [platform.youversion.com](https://platform.youversion.com) via `selah key set <KEY>` (stored in Linux Secret Service via `oo7`) to fetch licensed YouVersion translations and Verse of the Day with strict `Cache-Control` compliance.
- **Headless CLI & Agent-Drivable:** Query passages, full-text search, and Verse of the Day with `--json` output and zero display required.

## Quick Install on Omarchy

```bash
chmod +x scripts/install-local.sh
./scripts/install-local.sh
```

Then press **`Super + Space`** and type **`Selah`**, or run `selah` from your terminal.

## Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `Ctrl+K` or `g` | Jump to any book, chapter, or verse (`John 3:16`, `ps 23`, `1 cor 13`) |
| `/` | Instant full-text search across all 31,086 verses |
| `[` / `]` | Previous / Next chapter |
| `j` / `k` | Smooth scroll down / up |
| `Ctrl+B` | Toggle 66-book sidebar |
| `z` | Toggle distraction-free Zen mode |
| `Ctrl++` / `Ctrl+-` | Increase / decrease reading font size |
| `Esc` | Return to reading canvas |
| `?` | Show keyboard shortcuts overlay |
| `q` / `Ctrl+Q` | Quit Selah |

## Headless CLI

```bash
selah passage "John 3:16-18" --json
selah search "shepherd" --limit 10 --json
selah votd --json
selah books --json
selah export ~/study-notes.md
selah skill install
```

## License

Dual-licensed under **MIT** ([LICENSE-MIT](LICENSE-MIT)) or **Apache-2.0** ([LICENSE-APACHE](LICENSE-APACHE)).
The bundled Berean Standard Bible (BSB) text is **Public Domain (CC0 1.0)**.
