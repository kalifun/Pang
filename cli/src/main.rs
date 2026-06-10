use std::path::PathBuf;

use clap::{Parser, Subcommand};
use pang_core::scanner::scan_directory;
use pang_core::format::bytes_to_human;

#[derive(Parser)]
#[command(name = "pang")]
#[command(version = "0.1.0")]
#[command(about = "🦀 Clean your Mac like a crab's pang", long_about = None)]
struct Cli {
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
}

fn handle_scan(path: PathBuf, top: usize) {
    let result = scan_directory(&path, Some(top));
    for entry in &result.entries {
        let size = bytes_to_human(entry.size);
        let kind = if entry.is_dir { "📁" } else { "📄" };
        println!("{:>8} {}  {}", size, kind, entry.path.display());
    }

    println!();
    println!(
        "Total: {}, {} files, {} directories",
        bytes_to_human(result.total_size),
        result.file_count,
        result.dir_count,
    );
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Scan { path, top } => {
            handle_scan(path, top);
        }
    }
}
