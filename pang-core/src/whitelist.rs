use std::{fs, path::Path};

pub struct Whitelist {
    patterns: Vec<String>,
}

impl Whitelist {
    pub fn load() -> Self {
        let config_path = dirs::config_dir()
            .unwrap_or_else(|| Path::new("~/.config").to_path_buf())
            .join("pang")
            .join("whitelist.toml");

        let patterns = if config_path.exists() {
            let content = fs::read_to_string(config_path).unwrap_or_default();
            parse_whitelist_toml(&content)
        } else {
            vec![]
        };
        Self { patterns }
    }

    pub fn is_whitelisted(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();
        self.patterns.iter().any(|p| path_str.contains(p))
    }

    pub fn add(&mut self, pattern: String) {
        if !self.patterns.contains(&pattern) {
            self.patterns.push(pattern);
        }
    }

    pub fn patterns(&self) -> &[String] {
        &self.patterns
    }
}

fn parse_whitelist_toml(content: &str) -> Vec<String> {
    content
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                return None;
            }
            if let Some(val) = line.split('=').nth(1) {
                let val = val.trim().trim_matches('"').trim_matches('\'');
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
            None
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_whitelist() {
        let toml = r#"
[whitelist]
paths = [
    "com.apple",
    "Xcode",
]
"#;
        let patterns = parse_whitelist_toml(toml);
        assert_eq!(patterns.len(), 2);
    }
}
