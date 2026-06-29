use pang_core::cleaner::{self, Cleaner};
use pang_core::format::bytes_to_human;

pub fn handle_clean(dry_run: bool, estimate_only: bool) {
    let cleaners: Vec<Box<dyn Cleaner>> = cleaner::builtin_cleaners();

    let preview = dry_run || estimate_only;
    let summary = cleaner::run_all(&cleaners, preview);

    println!();
    let total: u64 = summary.items.iter().map(|r| r.size).sum();
    if estimate_only {
        println!("🔍 预估可清理空间：");
        for item in &summary.items {
            println!("  {:>10}  {}", bytes_to_human(item.size), item.name);
        }
        println!("  {:>10}  总计", bytes_to_human(total));
    } else if dry_run {
        println!(
            "📋 预览：共 {} 项，可释放 {}",
            summary.items.len(),
            bytes_to_human(total)
        );
    } else {
        println!("✅ 清理完成：共释放 {}", bytes_to_human(total));
    }
}
