use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use pang_core::format::bytes_to_human;
use pang_core::scanner::scan_directory;
use pang_core::trash_op::{OpKind, TrashConfig, trash_paths};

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

fn handle_trash(paths: Vec<PathBuf>, permanent: bool, dry_run: bool) {
    let op = if dry_run {
        OpKind::DryRun
    } else if permanent {
        OpKind::Permanent
    } else {
        OpKind::Trash
    };
    let config = TrashConfig::new(op);

    let path_refs: Vec<&Path> = paths.iter().map(|p| p.as_path()).collect();

    match trash_paths(&path_refs, &config) {
        Ok((count, total_size)) => {
            let label = match config.kind {
                OpKind::DryRun => "[DRY-RUN] 将删除",
                OpKind::Permanent => "已永久删除",
                OpKind::Trash => "已移入废纸篓",
            };
            println!(
                "{} {} 个文件/目录，共 {}",
                label,
                count,
                bytes_to_human(total_size)
            );
        }
        Err(e) => {
            eprintln!("操作失败: {}", e);
        }
    }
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
    }
}
