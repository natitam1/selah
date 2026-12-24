# Contributing to Selah

Thank you for helping make **Selah** the cleanest, fastest native Bible reader for Omarchy Linux!

## Local Development

```bash
# Run all unit & integration tests
cargo test --workspace

# Verify formatting and strict clippy lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Build & install locally into Omarchy's launcher (Super + Space)
./scripts/install-local.sh
```

## Coding Standards
- No `unsafe` code (`#![forbid(unsafe_code)]`).
- No `.unwrap()`, `.expect()`, or `panic!()` in non-test code.
- Keep Omarchy integration strictly event-driven (use `notify` and Hyprland `.socket2.sock`, never polling timers).
- Respect YouVersion Platform API `Cache-Control` headers and publisher copyright attribution.
