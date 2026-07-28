use crate::error::{IoZeroError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum OperationType {
    Move,
    Copy,
    Symlink,
    Hardlink,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationRecord {
    pub op_type: OperationType,
    pub source: PathBuf,
    pub destination: PathBuf,
    pub timestamp: u64,
}

pub struct OperationLog {
    records: Vec<OperationRecord>,
}

impl OperationLog {
    pub fn new() -> Self {
        OperationLog {
            records: Vec::new(),
        }
    }

    pub fn add_record(&mut self, op_type: OperationType, source: &Path, destination: &Path) {
        self.records.push(OperationRecord {
            op_type,
            source: source.to_path_buf(),
            destination: destination.to_path_buf(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        });
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let content = serde_json::to_string_pretty(&self.records)?;
        let mut file = File::create(path)?;
        file.write_all(content.as_bytes())?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Vec<OperationRecord>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let records: Vec<OperationRecord> = serde_json::from_reader(reader)?;
        Ok(records)
    }

    pub fn records(&self) -> &[OperationRecord] {
        &self.records
    }

    pub fn extend(&mut self, other: &[OperationRecord]) {
        self.records.extend_from_slice(other);
    }
}

pub struct FileOperations {
    op_type: OperationType,
    force: bool,
    dry_run: bool,
}

impl FileOperations {
    pub fn new(op_type: OperationType, force: bool, dry_run: bool) -> Self {
        FileOperations {
            op_type,
            force,
            dry_run,
        }
    }

    pub fn execute(
        &self,
        source: &Path,
        destination: &Path,
        log: Option<&mut OperationLog>,
    ) -> Result<bool> {
        if self.dry_run {
            println!(
                "[模拟] {:?} '{}' -> '{}'",
                self.op_type,
                source.display(),
                destination.display()
            );
            if let Some(log) = log {
                log.add_record(self.op_type, source, destination);
            }
            return Ok(true);
        }

        if destination.exists() {
            if destination.is_dir() {
                return Err(IoZeroError::CannotOverwriteDirectory(
                    destination.display().to_string(),
                ));
            }
            if self.force {
                fs::remove_file(destination)?;
            } else {
                return Err(IoZeroError::TargetExists(destination.display().to_string()));
            }
        }

        let result = match self.op_type {
            OperationType::Move => self.move_file(source, destination),
            OperationType::Copy => self.copy_file(source, destination),
            OperationType::Symlink => self.create_symlink(source, destination),
            OperationType::Hardlink => self.create_hardlink(source, destination),
        };

        match result {
            Ok(_) => {
                if let Some(log) = log {
                    log.add_record(self.op_type, source, destination);
                }
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    fn move_file(&self, source: &Path, destination: &Path) -> Result<()> {
        match fs::rename(source, destination) {
            Ok(_) => Ok(()),
            Err(e) => {
                if e.kind() == std::io::ErrorKind::CrossesDevices {
                    self.copy_file(source, destination)?;
                    fs::remove_file(source)?;
                    Ok(())
                } else {
                    Err(IoZeroError::FileOperationFailed(e.to_string()))
                }
            }
        }
    }

    fn copy_file(&self, source: &Path, destination: &Path) -> Result<()> {
        fs::copy(source, destination)?;
        Ok(())
    }

    fn create_symlink(&self, source: &Path, destination: &Path) -> Result<()> {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(source, destination)?;
        }
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_file(source, destination)?;
        }
        Ok(())
    }

    fn create_hardlink(&self, source: &Path, destination: &Path) -> Result<()> {
        fs::hard_link(source, destination)?;
        Ok(())
    }

    pub fn undo(records: &[OperationRecord], dry_run: bool) -> Result<()> {
        for record in records.iter().rev() {
            if dry_run {
                println!(
                    "[模拟撤销] 将 '{}' 恢复到 '{}'",
                    record.destination.display(),
                    record.source.display()
                );
                continue;
            }

            if record.destination.exists() {
                match record.op_type {
                    OperationType::Move => {
                        fs::rename(&record.destination, &record.source)?;
                    }
                    OperationType::Copy => {
                        fs::remove_file(&record.destination)?;
                    }
                    OperationType::Symlink | OperationType::Hardlink => {
                        fs::remove_file(&record.destination)?;
                    }
                }
                println!(
                    "撤销: '{}' -> '{}'",
                    record.destination.display(),
                    record.source.display()
                );
            }
        }
        Ok(())
    }
}
