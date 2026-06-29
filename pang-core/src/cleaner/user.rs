use std::path::Path;
use std::path::PathBuf;

use walkdir::WalkDir;

use crate::cleaner::Cleaner;
use crate::size::path_size;

pub struct UserCacheCleaner;

impl UserCacheCleaner {
    fn cache_dirs(&self) -> Vec<PathBuf> {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
        let home_path = Path::new(&home);

        vec![
            home_path.join("Library/Caches"),
            home_path.join("Library/Logs"),
            home_path.join(".cache"),
        ]
    }
}

impl Cleaner for UserCacheCleaner {
    fn name(&self) -> &str {
        "用户缓存"
    }

    fn estimate(&self) -> Result<u64, crate::error::PangError> {
        let mut total = 0u64;
        for dir in self.cache_dirs() {
            if dir.exists() {
                total += path_size(&dir)
            }
        }

        Ok(total)
    }

    fn clean(&self, dry_run: bool) -> Result<u64, crate::error::PangError> {
        let mut total = 0u64;

        for dir in self.cache_dirs() {
            if !dir.exists() {
                continue;
            }

            for entry in WalkDir::new(&dir)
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
                    let config = crate::trash_op::TrashConfig::new(crate::trash_op::OpKind::Trash);
                    match crate::trash_op::trash_path(entry.path(), &config) {
                        Ok(_) => total += size,
                        Err(e) => eprintln!("  ⚠️  跳过 {}: {}", entry.path().display(), e),
                    }
                }
            }
        }

        Ok(total)
    }
}
