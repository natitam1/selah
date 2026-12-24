<p align="left">
  <img src="assets/icons/selah.svg" width="56" height="56" alt="Selah logo" />
</p>

# Selah

**A blazing-fast, distraction-free, native Rust Bible app built for Omarchy Linux.**

- **Website:** [https://selah-omarchy.vercel.app](https://selah-omarchy.vercel.app)
- **Inspired by:** [Simply My Bible](https://simplymybible.com/), the official [YouVersion Platform API](https://developers.youversion.com/), and [`michaelshimeles/bible`](https://github.com/michaelshimeles/bible)

<p align="center">
  <img src="web/public/illustrations/sanctuary.webp" width="220" alt="Quiet Scripture reading room" />
  <img src="web/public/illustrations/scroll.webp" width="220" alt="Scholar reading a parchment scroll" />
</p>

## Features

- **100% Native Rust + GTK4 / libadwaita (Wayland):** Zero Electron, zero Chromium overhead, native Pango/HarfBuzz serif typography, RTL support, and instant cold start.
- **First-Class Omarchy Integration (Event-Driven, Zero Polling):**
  - Live-follows `~/.local/state/omarchy/current/theme/colors.toml` (light & dark themes)
  - Live-follows Hyprland `decoration:rounding` via `.socket2.sock` (`configreloaded`)
  - Live-follows `~/.config/omarchy/shell.toml` font scale & `~/.config/omarchy/language`
- **Offline-First + Official YouVersion Platform API v1:**
  - Ships with the complete 66-book public-domain **Berean Standard Bible (BSB)** indexed with **SQLite FTS5** (`<2ms` full-text search across all 31,086 verses).
  - Integrated with **YouVersion Platform API v1** (`api.youversion.com/v1`) for **360+ translations across 277 languages**, searchable translation picker in the GTK4 app, live **Verse of the Day**, required publisher attribution, and strict `Cache-Control` TTL caching.
  - Ships with a built-in non-commercial YouVersion Platform App Key so every user gets all translations and Verse of the Day with zero setup. Power users can override it anytime via `YVP_APP_KEY`, Linux Secret Service (`oo7`) keyring (`selah key set <KEY>`), or `SELAH_YVP_APP_KEY` at build time.
- **Headless CLI & Agent-Drivable:** Query passages, browse translations across languages, run FTS5 search, and fetch Verse of the Day with `--json` output and zero display required.

## Quick Install on Omarchy

```bash
chmod +x scripts/install-local.sh
./scripts/install-local.sh
```

Then press **`Super + Space`** and type **`Selah`**, or run `selah` from your terminal.

To enable a built-in YouVersion Platform App Key at build time:

```bash
SELAH_YVP_APP_KEY="YOUR_APP_KEY" cargo build --release --bin selah
./scripts/install-local.sh
```

Or store an optional override securely in Linux Secret Service (`oo7`):

```bash
selah key set "YOUR_APP_KEY"
selah key status
```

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
selah passage "PSA.23" --yvp-id 12 --json
selah translations --lang en
selah search "shepherd" --limit 10 --json
selah votd --json
selah books --json
selah key status
selah export ~/study-notes.md
selah skill install
```

## Security

- Compiled with `#![forbid(unsafe_code)]`, `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`.
- Strict `rustls` TLS (zero OpenSSL C dependency).
- Atomic SQLite WAL study database and temp-file + `sync_all` + rename Markdown exports.
- Uses YouVersion's documented non-secret client App Key for zero-setup access (no account secrets or private credentials in the repo).

## License

Dual-licensed under **MIT** ([LICENSE-MIT](LICENSE-MIT)) or **Apache-2.0** ([LICENSE-APACHE](LICENSE-APACHE)).
The bundled Berean Standard Bible (BSB) text is **Public Domain (CC0 1.0)**.
YouVersion Platform Bible content is displayed with publisher attribution per [platform.youversion.com](https://platform.youversion.com).
