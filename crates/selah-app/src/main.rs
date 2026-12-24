//! Main entrypoint for `selah` — dispatches display-free CLI commands before touching GTK4.

mod cli;
mod ui;

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let args = cli::Cli::parse();
    match args.command {
        None => ui::run_gui(None),
        Some(cli::Command::Open { reference }) => ui::run_gui(reference),
        Some(cmd) => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            rt.block_on(cli::run_headless(cmd))
        }
    }
}
