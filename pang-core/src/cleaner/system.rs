use crate::trash_op::OpKind::Trash;
use crate::trash_op::TrashConfig;
use std::path::Path;
use walkdir::WalkDir;

use crate::error::PangError;
use crate::{cleaner::Cleaner, size::path_size};

const SYSTEM_CACHE_DIRS: &[&str] = &["/Library/Caches", "/Library/Logs"];

pub struct SystemCacheCleaner;

impl Cleaner for SystemCacheCleaner {
    fn name(&self) -> &str {
        "系统缓存"
    }

    fn clean(&self, dry_run: bool) -> Result<u64, PangError> {
        let mut total = 0u64;
        for dir in SYSTEM_CACHE_DIRS {
            let path = Path::new(dir);
            if !path.exists() {
                continue;
            }

            for entry in WalkDir::new(path)
                .min_depth(1)
                .max_depth(1)
                .follow_links(false)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let size = path_size(entry.path());
                if dry_run {
                    total += size;
                } else {
                    let config = TrashConfig::new(Trash);
                    match crate::trash_op::trash_path(entry.path(), &config) {
                        Ok(_) => total += size,
                        Err(e) => eprintln!("  ⚠️  跳过 {}: {}", entry.path().display(), e),
                    }
                }
            }
        }
        Ok(total)
    }

    fn estimate(&self) -> Result<u64, PangError> {
        let mut total = 0u64;
        for dir in SYSTEM_CACHE_DIRS {
            total += path_size(Path::new(dir));
        }

        Ok(total)
    }
}
