use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    pub modified: Option<SystemTime>,
}

#[derive(Debug, Default)]
pub struct ScanResult {
    pub entries: Vec<Entry>,
    pub total_size: u64,
    pub file_count: usize,
    pub dir_count: usize,
}

pub fn scan_directory(path: &Path, top_n: Option<usize>) -> ScanResult {
    let mut entries: Vec<Entry> = Vec::new();
    let mut total_size = 0u64;
    let mut file_count = 0usize;
    let mut dir_count = 0usize;

    for entry in WalkDir::new(path)
        .min_depth(1)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let metadata = match std::fs::metadata(entry.path()) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = entry.file_type().is_dir();
        let size = metadata.len();
        total_size += size;
        if is_dir {
            dir_count += 1;
        } else {
            file_count += 1;
        }

        entries.push(Entry {
            path: entry.path().to_path_buf(),
            size,
            is_dir,
            modified: metadata.modified().ok(),
        });
    }

    entries.sort_by(|a, b| b.size.cmp(&a.size));
    if let Some(n) = top_n {
        if n < entries.len() {
            entries.truncate(n);
        }
    }
    ScanResult {
        entries,
        total_size,
        file_count,
        dir_count,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;
    #[test]
    fn test_scan_empty_dir() {
        let dir = TempDir::new().unwrap();

        let result = scan_directory(dir.path(), None);
        assert_eq!(result.total_size, 0);
        assert_eq!(result.file_count, 0);
        assert_eq!(result.dir_count, 0);
        assert!(result.entries.is_empty());
    }

    #[test]
    fn test_scan_single_file() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, "hello").unwrap();
        let result = scan_directory(dir.path(), None);
        assert_eq!(result.file_count, 1);
        assert_eq!(result.dir_count, 0);
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].size, 5);
        assert_eq!(result.entries[0].is_dir, false);
    }

    #[test]
    fn test_scan_multiple_files_sorted() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("small.txt"), "a").unwrap();
        fs::write(dir.path().join("medium.txt"), "bbbbbbbbbb").unwrap(); // 10
        fs::write(dir.path().join("large.txt"), "cccccccccccccccccccc").unwrap(); // 20

        let result = scan_directory(dir.path(), None);
        assert_eq!(result.file_count, 3);
        assert_eq!(result.total_size, 31);
        assert_eq!(result.entries[0].size, 20);
        assert_eq!(result.entries[1].size, 10);
        assert_eq!(result.entries[2].size, 1);
    }

    #[test]
    fn test_scan_top_n() {
        let dir = TempDir::new().unwrap();
        for i in 0..10 {
            fs::write(dir.path().join(format!("{}.txt", i)), &[i; 100]).unwrap();
        }

        let result = scan_directory(dir.path(), Some(3));

        assert_eq!(result.entries.len(), 3);
        assert_eq!(result.total_size, 10 * 100);
    }

    #[test]
    fn test_scan_subdirectories() {
        let dir = TempDir::new().unwrap();
        let sub = dir.path().join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("inner.txt"), "hello").unwrap();

        let result = scan_directory(dir.path(), None);
        assert_eq!(result.file_count, 1);
        assert!(result.entries.iter().any(|e| e.is_dir));
    }

    #[test]
    fn test_scan_nonexistent_path() {
        let result = scan_directory(
            &std::path::PathBuf::from("/tmp/pang_nonexistent_xxxxx"),
            None,
        );
        assert_eq!(result.total_size, 0);
        assert_eq!(result.entries.len(), 0);
    }
}
