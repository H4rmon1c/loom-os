//! Read-only observation sources.
//!
//! Production uses [`SystemSource`], which reads only fixed real paths and
//! never executes a command or shell. Tests inject a [`FixtureSource`] rooted
//! at a controlled directory so observations are fully testable without
//! depending on the build host. The injected source is a library-only
//! construct and is never exposed as a CLI option to normal users.

use std::fmt;
use std::path::PathBuf;

/// Root-filesystem storage statistics for a single fixed root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageStats {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

/// Errors produced by a read-only source. These are intentionally coarse so
/// that no raw path or system detail leaks into the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceError {
    /// The fixed source was absent or could not be read.
    Unavailable,
    /// The source produced invalid data.
    Invalid,
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            SourceError::Unavailable => "source unavailable",
            SourceError::Invalid => "source data invalid",
        };
        write!(f, "{msg}")
    }
}

impl std::error::Error for SourceError {}

/// An injectable read-only view over the fixed observation sources.
///
/// Observations only ever pass fixed, allowlisted paths to these methods. The
/// production source uses the real system; test sources map the same fixed
/// paths onto a fixture root.
pub trait ReadOnlySource {
    /// Read a fixed file path fully into memory.
    fn read_file(&self, path: &str) -> Result<Vec<u8>, SourceError>;
    /// Read the target of a fixed symlink path.
    fn read_link(&self, path: &str) -> Result<String, SourceError>;
    /// List the entry names of a fixed directory.
    fn read_dir(&self, path: &str) -> Result<Vec<String>, SourceError>;
    /// Report storage statistics for a fixed root path.
    fn storage(&self, root: &str) -> Result<StorageStats, SourceError>;
}

fn map_io(_error: std::io::Error) -> SourceError {
    SourceError::Unavailable
}

/// The production source: reads the real fixed system paths via read-only Rust
/// APIs and `statvfs`. No command is ever executed.
pub struct SystemSource;

impl ReadOnlySource for SystemSource {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, SourceError> {
        std::fs::read(path).map_err(map_io)
    }

    fn read_link(&self, path: &str) -> Result<String, SourceError> {
        std::fs::read_link(path)
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(map_io)
    }

    fn read_dir(&self, path: &str) -> Result<Vec<String>, SourceError> {
        let entries = std::fs::read_dir(path).map_err(map_io)?;
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(map_io)?;
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    fn storage(&self, root: &str) -> Result<StorageStats, SourceError> {
        let c_root = std::ffi::CString::new(root).map_err(|_| SourceError::Invalid)?;
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::statvfs(c_root.as_ptr(), &mut st) };
        if rc != 0 {
            return Err(SourceError::Unavailable);
        }
        let block = st.f_frsize.max(1);
        Ok(StorageStats {
            total_bytes: st.f_blocks.saturating_mul(block),
            available_bytes: st.f_bavail.saturating_mul(block),
        })
    }
}

/// A test-only source that maps the fixed paths onto a fixture root directory
/// and returns a fixed storage result. This is never available to end users;
/// it exists only so unit tests can control the observation inputs.
pub struct FixtureSource {
    root: PathBuf,
    storage: StorageStats,
}

impl FixtureSource {
    pub fn new(root: impl Into<PathBuf>, storage: StorageStats) -> Self {
        FixtureSource {
            root: root.into(),
            storage,
        }
    }

    fn resolve(&self, path: &str) -> PathBuf {
        let trimmed = path.trim_start_matches('/');
        self.root.join(trimmed)
    }
}

impl ReadOnlySource for FixtureSource {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, SourceError> {
        std::fs::read(self.resolve(path)).map_err(map_io)
    }

    fn read_link(&self, path: &str) -> Result<String, SourceError> {
        std::fs::read_link(self.resolve(path))
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(map_io)
    }

    fn read_dir(&self, path: &str) -> Result<Vec<String>, SourceError> {
        let entries = std::fs::read_dir(self.resolve(path)).map_err(map_io)?;
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(map_io)?;
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    fn storage(&self, _root: &str) -> Result<StorageStats, SourceError> {
        Ok(self.storage)
    }
}
