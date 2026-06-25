use crate::oplog::OpLog;
use crate::{
    error::PangError,
    oplog::{OpLogEntry, OpMode, OpStatus},
    safety,
};
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OpKind {
    DryRun,
    Trash,
    Permanent,
}

#[derive(Debug, Clone)]
pub struct TrashConfig {
    pub kind: OpKind,
    pub logging: bool,
}

impl TrashConfig {
    pub fn new(kind: OpKind) -> Self {
        TrashConfig {
            kind,
            logging: true,
        }
    }

    pub fn logging(mut self, enable: bool) -> Self {
        self.logging = enable;
        self
    }
}

pub fn trash_path(path: &Path, config: &TrashConfig) -> Result<u64, PangError> {
    safety::validate(path)?;
    if !path.exists() {
        return Err(PangError::PathNotFound(path.to_string_lossy().to_string()));
    }
    let size = path_size(path);
    match config.kind {
        OpKind::DryRun => {
            if config.logging {
                ops_log(OpMode::DryRun, OpStatus::Skipped, path, size);
            }
        }

        OpKind::Trash => {
            trash::delete(path).map_err(|e| {
                PangError::Io(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    e.to_string(),
                ))
            })?;
            if config.logging {
                ops_log(OpMode::Trash, OpStatus::OK, path, size);
            }
        }
        OpKind::Permanent => {
            if path.is_dir() {
                std::fs::remove_dir_all(path)?;
            } else {
                std::fs::remove_file(path)?
            }

            if config.logging {
                ops_log(OpMode::Permanent, OpStatus::OK, path, size);
            }
        }
    }
    Ok(size)
}

fn ops_log(mode: OpMode, status: OpStatus, path: &Path, size: u64) {
    let oplog = OpLog::new();
    let entry = OpLogEntry {
        timestamp: crate::oplog::iso_timestamp(),
        mode,
        size,
        status,
        path: path.to_string_lossy().to_string(),
    };
    let _ = oplog.write(&entry);
}

fn path_size(path: &Path) -> u64 {
    if path.is_file() || path.is_symlink() {
        return path.metadata().map(|m| m.len()).unwrap_or(0);
    }
    if path.is_dir() {
        return WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum();
    }
    0
}

pub fn trash_paths(paths: &[&Path], config: &TrashConfig) -> Result<(usize, u64), PangError> {
    let mut count = 0;
    let mut total_size = 0;
    for &path in paths {
        match trash_path(path, config) {
            Ok(size) => {
                count += 1;
                total_size += size;
            }
            Err(e) => {
                eprintln!(" 跳过 {}: {}", path.display(), e);
            }
        }
    }
    Ok((count, total_size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_dry_run_does_not_delete() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, "hello").unwrap();

        let config = TrashConfig::new(OpKind::DryRun).logging(false);

        let result = trash_path(&file, &config);
        assert!(result.is_ok());
        assert!(file.exists(), "dry-run 不应该删除文件");
    }

    #[test]
    fn test_trash_nonexistent_path() {
        let config = TrashConfig::new(OpKind::DryRun).logging(false);
        let result = trash_path(Path::new("/tmp/pang_nonexistent_xxxxx"), &config);
        assert!(result.is_err());
    }
}
