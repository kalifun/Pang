mod clean_cmd;
mod scan_cmd;
mod trash_cmd;
use crate::clean_cmd::handle_clean;
use crate::scan_cmd::handle_scan;
use crate::trash_cmd::handle_trash;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pang")]
#[command(version = "0.1.0")]
#[command(about = "🦀 Clean your Mac like a crab's pang", long_about = None)]
struct Cli {
    #[arg(long, global = true)]
    dry_run: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Scan {
        path: PathBuf,
        #[arg(long, default_value = "20")]
        top: usize,
    },
    Trash {
        paths: Vec<PathBuf>,
        #[arg(long)]
        permanent: bool,
    },
    Clean {
        #[arg(long)]
        estimate: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Scan { path, top } => {
            handle_scan(path, top);
        }
        Command::Trash { paths, permanent } => {
            handle_trash(paths, permanent, cli.dry_run);
        }
        Command::Clean { estimate } => {
            handle_clean(cli.dry_run, estimate);
        }
    }
}
