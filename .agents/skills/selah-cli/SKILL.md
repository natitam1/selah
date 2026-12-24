---
name: selah-cli
description: Drive the selah Bible reader from the command line without a display. Use to look up Scripture passages, run full-text Bible search, fetch the Verse of the Day, or inspect user study notes as structured JSON.
---

# Selah CLI (Headless & Agent Interface)

`selah` supports headless, display-free commands with `--json` output so scripts and coding agents can query Scripture cleanly.

## Commands
```bash
# Look up a passage (USFM or human reference)
selah passage "John 3:16-18" --json
selah passage "PSA.23" --json

# Instant full-text search across offline SQLite FTS5 (<2ms)
selah search "shepherd" --limit 10 --json

# Verse of the Day (local deterministic calendar or live YouVersion API when configured)
selah votd --json

# List books in the active translation
selah books --json

# Open the native GTK4 desktop window (optionally jumping to a passage)
selah open "Romans 8"
```

## Rules
- Always pass `--json` when parsing output programmatically.
- Exit code `0` on success; non-zero with structured error message on `stderr` on failure.
- Respect Bible translation attribution (`copyright` / `promotional_content`) included in the JSON payload.
