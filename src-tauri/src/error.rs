use std::path::PathBuf;

use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Scan error: {0}")]
    WalkDir(#[from] walkdir::Error),
    #[error("Invalid workspace path: {0}")]
    InvalidWorkspacePath(String),
    #[error("Workspace {0} was not found")]
    WorkspaceNotFound(i64),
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
}
