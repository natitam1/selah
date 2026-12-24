#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_SRC="$ROOT_DIR/target/release/selah"

if [[ ! -x "$BIN_SRC" ]]; then
  echo "Building selah in release mode..."
  export PATH="$HOME/.cargo/bin:$PATH"
  (cd "$ROOT_DIR" && cargo build --release --bin selah)
fi

install -Dm755 "$BIN_SRC" "$HOME/.local/bin/selah"
install -Dm644 "$ROOT_DIR/assets/desktop/selah.desktop" "$HOME/.local/share/applications/selah.desktop"
install -Dm644 "$ROOT_DIR/assets/icons/selah.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/selah.svg"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

echo "Installed selah to ~/.local/bin/selah and registered Selah in the Omarchy launcher (Super + Space)."
