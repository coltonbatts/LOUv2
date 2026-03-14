use rusqlite::Connection;
use std::fs;
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

pub fn initialize(app: &AppHandle) -> AppResult<Connection> {
    let mut database_path = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::TauriPath(error.to_string()))?;

    fs::create_dir_all(&database_path)?;
    database_path.push("louv2.sqlite3");

    let connection = Connection::open(database_path)?;
    connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;

    let current_version: i32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current_version < 1 {
        connection.execute_batch(include_str!("../migrations/0001_init.sql"))?;
        connection.execute("PRAGMA user_version = 1", [])?;
    }

    if current_version < 2 {
        connection.execute_batch(include_str!("../migrations/0002_scan_history.sql"))?;
        connection.execute("PRAGMA user_version = 2", [])?;
    }

    if current_version < 3 {
        connection.execute_batch(include_str!("../migrations/0003_content_index.sql"))?;
        connection.execute("PRAGMA user_version = 3", [])?;
    }

    Ok(connection)
}
