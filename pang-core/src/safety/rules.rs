use std::path::Path;

const PROTECTED_PREFIXES: &[&str] = &[
    "/System",
    "/etc",
    "/private/etc",
    "/bin",
    "/sbin",
    "/usr",
    "/var/db",
    "/Library/Apple",
    "/Library/Extensions",
];

pub fn is_protected(path: &Path) -> bool {
    if has_traversal(path) {
        return true;
    }

    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    PROTECTED_PREFIXES.iter().any(|p| canonical.starts_with(p))
}

fn has_traversal(path: &Path) -> bool {
    let s = path.to_string_lossy();
    s.contains("/../") || s.starts_with("../") || s.ends_with("/..") || s == ".."
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    #[test]
    fn test_protected_system_path() {
        assert!(is_protected(Path::new("/System/Library/Caches")));
        assert!(is_protected(Path::new("/etc/hosts")));
        assert!(is_protected(Path::new("/usr/bin")));
    }

    #[test]
    fn test_user_path_is_safe() {
        let dir = tempfile::TempDir::new().unwrap();
        assert!(!is_protected(dir.path()));
    }

    #[test]
    fn test_traversal_is_detected() {
        assert!(is_protected(Path::new("/Users/x/../../etc")));
        assert!(!is_protected(Path::new("/Users/x/Downloads")));
    }

    #[test]
    fn test_symlink_to_system_is_protected() {
        let dir = tempfile::TempDir::new().unwrap();
        let link = dir.path().join("link_to_system");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/System", &link).unwrap();
            assert!(is_protected(&link));
        }
    }

    #[test]
    fn test_symlink_to_user_path_is_safe() {
        let dir = tempfile::TempDir::new().unwrap();
        let target = dir.path().join("target");
        let link = dir.path().join("link");
        fs::write(&target, "test").unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&target, &link).unwrap();
            assert!(!is_protected(&link));
        }
    }
}
