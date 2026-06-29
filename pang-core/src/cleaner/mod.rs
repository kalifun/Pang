pub mod system;
pub mod user;

use crate::error::PangError;
use crate::format::bytes_to_human;

pub trait Cleaner {
    fn name(&self) -> &str;
    fn clean(&self, dry_run: bool) -> Result<u64, PangError>;
    fn estimate(&self) -> Result<u64, PangError>;
}

pub fn builtin_cleaners() -> Vec<Box<dyn Cleaner>> {
    vec![
        Box::new(system::SystemCacheCleaner),
        Box::new(user::UserCacheCleaner),
    ]
}

use indicatif::{ProgressBar, ProgressStyle};

#[derive(Debug, Default)]
pub struct CleanSummary {
    pub items: Vec<CleanResult>,
}

#[derive(Debug)]
pub struct CleanResult {
    pub name: String,
    pub size: u64,
    pub success: bool,
}

pub fn run_all(cleaners: &[Box<dyn Cleaner>], preview: bool) -> CleanSummary {
    let total = cleaners.len() as u64;
    let pb = ProgressBar::new(total);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{prefix:.bold} [{bar:20}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("█▓▒░"),
    );

    let mut summary = CleanSummary::default();

    for cleaner in cleaners {
        pb.set_prefix(format!("🧹 {}", cleaner.name()));
        if preview {
            pb.set_message("扫描中...");
            match cleaner.estimate() {
                Ok(size) => {
                    let size_str = bytes_to_human(size);
                    pb.set_message(format!("{} ✓", size_str));
                    summary.items.push(CleanResult {
                        name: cleaner.name().to_string(),
                        size,
                        success: true,
                    });
                }
                Err(e) => {
                    pb.set_message(format!("❌ {}", e));
                    summary.items.push(CleanResult {
                        name: cleaner.name().to_string(),
                        size: 0,
                        success: false,
                    });
                }
            }
        } else {
            pb.set_message("清理中...");
            match cleaner.clean(false) {
                Ok(size) => {
                    let size_str = bytes_to_human(size);
                    pb.set_message(format!("{} ✓", size_str));
                    summary.items.push(CleanResult {
                        name: cleaner.name().to_string(),
                        size,
                        success: true,
                    });
                }
                Err(e) => {
                    pb.set_message(format!("❌ {}", e));
                    summary.items.push(CleanResult {
                        name: cleaner.name().to_string(),
                        size: 0,
                        success: false,
                    });
                }
            }
        }

        pb.inc(1);
    }

    pb.finish_with_message("清理完成");
    summary
}

pub fn estimate_all(cleaners: &[Box<dyn Cleaner>]) -> Vec<(String, u64)> {
    cleaners
        .iter()
        .map(|c| (c.name().to_string(), c.estimate().unwrap_or(0)))
        .collect()
}
