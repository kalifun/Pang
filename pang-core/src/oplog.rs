use std::io::Write;
use std::{
    fs::{self, OpenOptions},
    path::PathBuf,
};

use chrono::Utc;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum OpMode {
    Trash,
    Permanent,
    DryRun,
    Clean,
    Uninstall,
}

impl std::fmt::Display for OpMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpMode::Trash => write!(f, "trash"),
            OpMode::Permanent => write!(f, "permanent"),
            OpMode::DryRun => write!(f, "dryrun"),
            OpMode::Clean => write!(f, "clean"),
            OpMode::Uninstall => write!(f, "uninstall"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum OpStatus {
    OK,
    Rejected { reason: String },
    Error { detail: String },
    Skipped,
}

impl std::fmt::Display for OpStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpStatus::OK => write!(f, "Ok"),
            OpStatus::Rejected { reason } => write!(f, "rejectd: {}", reason),
            OpStatus::Error { detail } => write!(f, "detail: {}", detail),
            OpStatus::Skipped => write!(f, "skipped"),
        }
    }
}

#[derive(Debug, serde::Serialize)]
pub struct OpLogEntry {
    pub timestamp: String,
    pub mode: OpMode,
    pub size: u64,
    pub status: OpStatus,
    pub path: String,
}

pub struct OpLog {
    path: PathBuf,
}

impl OpLog {
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
        let path = PathBuf::from(home).join("Library/Logs/pang/operations.log");
        Self { path }
    }

    pub fn with_path(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn write(&self, entry: &OpLogEntry) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let line = serde_json::to_string(entry)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", line)?;
        Ok(())
    }
}

pub fn iso_timestamp() -> String {
    Utc::now().to_rfc3339()
}
