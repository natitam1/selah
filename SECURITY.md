# Security Policy

## Reporting a Vulnerability

If you discover a security issue in **Selah** (such as keyring credential handling, TLS/network handling, SQLite injection, or dependency advisories), please report it privately via GitHub Security Advisories rather than opening a public issue.

## Security Guarantees

- `#![forbid(unsafe_code)]` is enforced across all Rust workspace crates.
- `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` is enforced in production code.
- YouVersion Platform API keys and OAuth tokens are stored exclusively in the Linux Secret Service (`oo7`) — never written in plaintext to `~/.config/`.
- All network calls use `reqwest` with `rustls` TLS and strict timeouts.
- Zero analytics, zero telemetry, zero third-party trackers.
