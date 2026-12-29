mod catalog;
mod export;
mod parts;
mod server;
mod syscalls;
mod tui;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Parser)]
#[command(version, about = "Learn Linux x86-64 assembly, one command at a time")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the learning workspace on loopback. Terminal execution is off by default.
    Web {
        #[arg(long, default_value_t = 3818)]
        port: u16,
        /// Explicitly allow a real local shell; requires RESH_BEARER_TOKEN.
        #[arg(long)]
        terminal: bool,
        /// Lesson project directory used by the terminal and Resh assets.
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
    },
    /// Browse the same lessons without a browser.
    Tui {
        /// Allow t to open a real local Resh PTY. No command is sent automatically.
        #[arg(long)]
        terminal: bool,
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
    },
    /// Generate a terminal credential for private, in-memory use. Do not share the output.
    Token,
    /// Export the read-only learning catalog for GitHub Pages; never includes terminal assets.
    Export {
        #[arg(long, default_value = "docs/catalog")]
        output: PathBuf,
    },
}

fn workspace(path: PathBuf) -> Result<PathBuf> {
    let path = path.canonicalize()?;
    if !path.join("examples/common.inc").is_file() || !path.join("Makefile").is_file() {
        return Err("workspace must be an assembly catalog checkout (Makefile and examples/common.inc required)".into());
    }
    Ok(path)
}

#[tokio::main]
async fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Web {
            port,
            terminal,
            workspace: path,
        } => server::serve(port, terminal, workspace(path)?).await,
        Command::Tui {
            terminal,
            workspace: path,
        } => tui::run(terminal, workspace(path)?),
        Command::Token => {
            println!("{}", resh_web::BearerAuth::generate_token());
            Ok(())
        }
        Command::Export { output } => export::site(output),
    }
}
