use crate::error::Result;
use globset::{Glob, GlobSetBuilder};
use infer;
use regex::Regex;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct MatcherConfig {
    pub pattern: String,
    pub use_regex: bool,
    pub use_glob: bool,
    pub ignore_case: bool,
    pub extensions: Option<Vec<String>>,
    pub file_type: Option<String>,
}

pub struct Matcher {
    config: MatcherConfig,
    regex: Option<Regex>,
    glob: Option<globset::GlobSet>,
}

impl Matcher {
    pub fn new(config: MatcherConfig) -> Result<Self> {
        let regex = if config.use_regex {
            let pattern = if config.ignore_case {
                format!("(?i){}", config.pattern)
            } else {
                config.pattern.clone()
            };
            Some(Regex::new(&pattern)?)
        } else {
            None
        };

        let glob = if config.use_glob {
            let mut builder = GlobSetBuilder::new();
            let pattern = if config.ignore_case {
                format!("**/{}", config.pattern)
            } else {
                format!("**/{}", config.pattern)
            };
            builder.add(Glob::new(&pattern)?);
            Some(builder.build()?)
        } else {
            None
        };

        Ok(Matcher {
            config,
            regex,
            glob,
        })
    }

    pub fn matches(&self, file_path: &Path) -> bool {
        let file_name = match file_path.file_name().and_then(|s| s.to_str()) {
            Some(name) => name,
            None => return false,
        };

        let mut name_to_check = file_name.to_string();
        if self.config.ignore_case && !self.config.use_regex {
            name_to_check = name_to_check.to_lowercase();
        }

        let pattern_to_check = if self.config.ignore_case && !self.config.use_regex {
            self.config.pattern.to_lowercase()
        } else {
            self.config.pattern.clone()
        };

        let pattern_matches = if let Some(regex) = &self.regex {
            regex.is_match(file_name)
        } else if let Some(glob) = &self.glob {
            glob.is_match(file_path)
        } else {
            name_to_check.contains(&pattern_to_check)
        };

        if !pattern_matches {
            return false;
        }

        if let Some(extensions) = &self.config.extensions {
            let file_ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !extensions
                .iter()
                .any(|ext| ext.eq_ignore_ascii_case(file_ext))
            {
                return false;
            }
        }

        if let Some(file_type) = &self.config.file_type {
            if !self.matches_file_type(file_path, file_type) {
                return false;
            }
        }

        true
    }

    pub fn filter(&self, files: &[PathBuf]) -> Vec<PathBuf> {
        files.iter().filter(|f| self.matches(f)).cloned().collect()
    }

    fn matches_file_type(&self, file_path: &Path, file_type: &str) -> bool {
        match infer::get_from_path(file_path) {
            Ok(Some(info)) => match file_type.to_lowercase().as_str() {
                "image" => info.mime_type().starts_with("image/"),
                "video" => info.mime_type().starts_with("video/"),
                "audio" => info.mime_type().starts_with("audio/"),
                "document" => {
                    info.mime_type().starts_with("text/")
                        || info.mime_type().contains("document")
                        || info.mime_type().contains("pdf")
                }
                "archive" => {
                    info.mime_type().contains("archive")
                        || info.mime_type().contains("zip")
                        || info.mime_type().contains("tar")
                }
                _ => true,
            },
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substring_match() {
        let config = MatcherConfig {
            pattern: "test".to_string(),
            use_regex: false,
            use_glob: false,
            ignore_case: false,
            extensions: None,
            file_type: None,
        };
        let matcher = Matcher::new(config).unwrap();
        assert!(matcher.matches(Path::new("test_file.txt")));
        assert!(matcher.matches(Path::new("my_test.txt")));
        assert!(!matcher.matches(Path::new("other_file.txt")));
    }

    #[test]
    fn test_case_insensitive() {
        let config = MatcherConfig {
            pattern: "TEST".to_string(),
            use_regex: false,
            use_glob: false,
            ignore_case: true,
            extensions: None,
            file_type: None,
        };
        let matcher = Matcher::new(config).unwrap();
        assert!(matcher.matches(Path::new("test_file.txt")));
        assert!(matcher.matches(Path::new("Test_file.txt")));
    }
}
