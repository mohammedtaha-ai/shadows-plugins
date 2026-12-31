//! `shadows-computer`: gives an assistant the screen, mouse and keyboard of this PC over MCP.

#[cfg(windows)]
mod deck;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod serve;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "shadows-computer",
    version,
    about = "Shadows Computer: lets your assistant see and use this PC, with your permission."
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Let an assistant see and use this PC (it speaks MCP on standard input and output). You
    /// allow it on your screen first, and every risky action waits for your click.
    Serve {
        /// Show the Island on this monitor instead of the one you work on.
        #[arg(long, value_name = "ID")]
        monitor: Option<u32>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // Standard output is the protocol: logs go to standard error only.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .init();
    let result = match cli.cmd {
        Cmd::Serve { monitor } => serve(monitor),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn serve(monitor: Option<u32>) -> anyhow::Result<()> {
    platform::init();
    serve::run(monitor)
}

#[cfg(not(windows))]
fn serve(_monitor: Option<u32>) -> anyhow::Result<()> {
    anyhow::bail!("Shadows Computer runs on Windows only.")
}
