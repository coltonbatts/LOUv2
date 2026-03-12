use std::path::PathBuf;

use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Scan error: {0}")]
    WalkDir(#[from] walkdir::Error),
    #[error("Invalid workspace path: {0}")]
    InvalidWorkspacePath(String),
    #[error("Preview only supports trusted text files: {0}")]
    UnsupportedPreviewType(String),
    #[error("Preview is capped at {limit_bytes} bytes but file is {size_bytes} bytes")]
    PreviewTooLarge { size_bytes: u64, limit_bytes: u64 },
    #[error("Workspace {0} was not found")]
    WorkspaceNotFound(i64),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Model provider error: {0}")]
    ModelProvider(String),
    #[error("Tauri path error: {0}")]
    TauriPath(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}

impl AppError {
    pub fn invalid_path(path: PathBuf) -> Self {
        Self::InvalidWorkspacePath(path.to_string_lossy().into_owned())
    }

    pub fn unsupported_preview_type(path: PathBuf) -> Self {
        Self::UnsupportedPreviewType(path.to_string_lossy().into_owned())
    }

    pub fn preview_too_large(size_bytes: u64, limit_bytes: u64) -> Self {
        Self::PreviewTooLarge {
            size_bytes,
            limit_bytes,
        }
    }
}

impl From<reqwest::Error> for AppError {
    fn from(value: reqwest::Error) -> Self {
        Self::Http(value.to_string())
    }
}
