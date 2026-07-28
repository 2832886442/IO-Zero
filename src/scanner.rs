use crate::error::{IoZeroError, Result};
use std::path::{Path, PathBuf};

pub struct Scanner {
    base_path: PathBuf,
    recursive: bool,
}

impl Scanner {
    pub fn new(base_path: &Path, recursive: bool) -> Self {
        Scanner {
            base_path: base_path.to_path_buf(),
            recursive,
        }
    }

    pub fn scan(&self) -> Result<Vec<PathBuf>> {
        if !self.base_path.exists() {
            return Err(IoZeroError::PathNotFound(
                self.base_path.display().to_string(),
            ));
        }

        if !self.base_path.is_dir() {
            return Err(IoZeroError::NotADirectory(
                self.base_path.display().to_string(),
            ));
        }

        let mut results = Vec::new();

        if self.recursive {
            self.scan_recursive(&self.base_path, &mut results)?;
        } else {
            self.scan_flat(&mut results)?;
        }

        Ok(results)
    }

    fn scan_flat(&self, results: &mut Vec<PathBuf>) -> Result<()> {
        for entry in std::fs::read_dir(&self.base_path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                results.push(path);
            }
        }
        Ok(())
    }

    fn scan_recursive(&self, dir: &Path, results: &mut Vec<PathBuf>) -> Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                self.scan_recursive(&path, results)?;
            } else if path.is_file() {
                results.push(path);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_scan_flat() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("file1.txt"), "content1").unwrap();
        std::fs::write(dir.path().join("file2.txt"), "content2").unwrap();
        std::fs::create_dir(dir.path().join("subdir")).unwrap();
        std::fs::write(dir.path().join("subdir").join("file3.txt"), "content3").unwrap();

        let scanner = Scanner::new(dir.path(), false);
        let files = scanner.scan().unwrap();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_scan_recursive() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("file1.txt"), "content1").unwrap();
        std::fs::create_dir(dir.path().join("subdir")).unwrap();
        std::fs::write(dir.path().join("subdir").join("file2.txt"), "content2").unwrap();

        let scanner = Scanner::new(dir.path(), true);
        let files = scanner.scan().unwrap();
        assert_eq!(files.len(), 2);
    }
}
