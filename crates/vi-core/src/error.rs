//! Error types shared by the VI Launcher core engine.

use std::path::PathBuf;
use thiserror::Error;

/// Result alias used across `vi-core`.
pub type Result<T> = std::result::Result<T, ViError>;

/// Every recoverable failure in the installer and runtime manager maps to a
/// typed variant so the CLI can produce useful diagnostics and JSON output.
#[derive(Debug, Error)]
pub enum ViError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid JSON in {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("manifest validation failed: {0}")]
    Manifest(String),

    #[error("unsupported manifest schema version {0}; expected 1")]
    UnsupportedSchema(u32),

    #[error("invalid semantic version '{value}': {reason}")]
    Version { value: String, reason: String },

    #[error("component '{0}' was not found in the manifest")]
    UnknownComponent(String),

    #[error("dependency cycle detected: {0}")]
    DependencyCycle(String),

    #[error("checksum mismatch for {path}: expected {expected}, got {actual}")]
    ChecksumMismatch {
        path: PathBuf,
        expected: String,
        actual: String,
    },

    #[error("configuration error: {0}")]
    Config(String),

    #[error("mod error: {0}")]
    Mod(String),

    #[error("launch error: {0}")]
    Launch(String),

    #[error("unsafe path '{0}' is not allowed inside the install root")]
    UnsafePath(String),

    #[error("verification failed: {0}")]
    Verification(String),
}

impl ViError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    pub fn json(path: impl Into<PathBuf>, source: serde_json::Error) -> Self {
        Self::Json {
            path: path.into(),
            source,
        }
    }

    pub fn config(message: impl Into<String>) -> Self {
        Self::Config(message.into())
    }

    pub fn mod_error(message: impl Into<String>) -> Self {
        Self::Mod(message.into())
    }

    pub fn launch(message: impl Into<String>) -> Self {
        Self::Launch(message.into())
    }
}
