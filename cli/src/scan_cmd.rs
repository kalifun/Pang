use pang_core::format::bytes_to_human;
use pang_core::scanner::scan_directory;
use std::path::PathBuf;

pub fn handle_scan(path: PathBuf, top: usize) {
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
