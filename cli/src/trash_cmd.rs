use pang_core::format::bytes_to_human;
use pang_core::trash_op::{OpKind, TrashConfig, trash_paths};
use std::path::{Path, PathBuf};

pub fn handle_trash(paths: Vec<PathBuf>, permanent: bool, dry_run: bool) {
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
