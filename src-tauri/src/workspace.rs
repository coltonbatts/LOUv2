use std::fs;
use std::path::PathBuf;

use rusqlite::{OptionalExtension, params};
use tauri::State;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::models::{LocalModelConfig, LocalModelInfo, LocalProviderStatus};
use crate::preview;
use crate::scanner;
use crate::summary::SummaryInput;
use crate::types::{
    ChangeCounts, FilePreview, RecentFile, ScanHistoryItem, ScanRecord, ScanStatus, SearchResult,
    WorkspaceHealth, WorkspaceRecord, WorkspaceSnapshot, WorkspaceSummary,
};

#[tauri::command]
pub fn add_workspace(
    root_path: String,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshot, AppError> {
    let canonical_path = canonicalize_workspace_path(root_path)?;
    let name = canonical_path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| canonical_path.to_string_lossy().into_owned());
    let now = now_ts();
    let path_string = canonical_path.to_string_lossy().into_owned();

    let workspace_id = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");

        if let Some(existing_id) = connection
            .query_row(
                "SELECT id FROM workspaces WHERE root_path = ?1",
                params![path_string],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
        {
            connection.execute(
                "UPDATE workspaces SET name = ?1, updated_at = ?2 WHERE id = ?3",
                params![name, now, existing_id],
            )?;
            existing_id
        } else {
            connection.execute(
                "INSERT INTO workspaces (name, root_path, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
                params![name, path_string, now, now],
            )?;
            connection.last_insert_rowid()
        }
    };

    persist_scan(&state, workspace_id)
}

#[tauri::command]
pub fn list_workspaces(state: State<'_, AppState>) -> Result<Vec<WorkspaceSnapshot>, AppError> {
    let connection = state
        .db
        .lock()
        .expect("database mutex should not be poisoned");
    let mut statement = connection.prepare(
        "SELECT id, name, root_path, created_at, updated_at FROM workspaces ORDER BY updated_at DESC, id DESC",
    )?;

    let workspace_rows = statement.query_map([], |row| {
        Ok(WorkspaceRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            root_path: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })?;

    let mut snapshots = Vec::new();

    for workspace_row in workspace_rows {
        snapshots.push(load_workspace_snapshot(&connection, workspace_row?.id)?);
    }

    Ok(snapshots)
}

#[tauri::command]
pub fn scan_workspace(
    workspace_id: i64,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshot, AppError> {
    persist_scan(&state, workspace_id)
}

#[tauri::command]
pub async fn list_local_models(
    state: State<'_, AppState>,
) -> Result<Vec<LocalModelInfo>, AppError> {
    state.model_manager.list_local_models().await
}

#[tauri::command]
pub async fn test_local_provider(
    state: State<'_, AppState>,
) -> Result<LocalProviderStatus, AppError> {
    Ok(state.model_manager.test_local_provider().await)
}

#[tauri::command]
pub fn get_local_model_config(state: State<'_, AppState>) -> Result<LocalModelConfig, AppError> {
    state.model_manager.load_local_config()
}

#[tauri::command]
pub fn save_local_model_config(
    config: LocalModelConfig,
    state: State<'_, AppState>,
) -> Result<LocalModelConfig, AppError> {
    state.model_manager.save_local_config(config)
}

#[tauri::command]
pub async fn summarize_workspace(
    workspace_id: i64,
    state: State<'_, AppState>,
) -> Result<WorkspaceSummary, AppError> {
    let snapshot = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        load_workspace_snapshot(&connection, workspace_id)?
    };

    let input = SummaryInput {
        workspace: snapshot,
    };
    let generated = state.model_manager.summarize_workspace(&input).await?;

    Ok(WorkspaceSummary {
        workspace_id,
        provider_label: generated.provider_label,
        generated_at: now_ts(),
        content: generated.content,
        source: generated.source,
        model_id: generated.model_id,
        fallback_reason: generated.fallback_reason,
    })
}

#[tauri::command]
pub fn search_workspace(
    workspace_id: i64,
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<SearchResult>, AppError> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }

    let connection = state
        .db
        .lock()
        .expect("database mutex should not be poisoned");

    // BM25 for ranking, snippet for highlighting.
    // Querying content_index table.
    let mut statement = connection.prepare(
        "SELECT relative_path, snippet(content_index, 4, '', '', '...', 64) as snippet, bm25(content_index) as rank
         FROM content_index
         WHERE workspace_id = ?1 AND content_index MATCH ?2
         ORDER BY rank
         LIMIT 20",
    )?;

    // We can use the simple query syntax for MATCH which handles basic text matching
    // Replace fts operators and syntax tokens with spaces to prevent misuse
    let clean_query = query.replace('"', " ").replace("'", " ");
    // Add implicit quotes around the query to make it a phrase match if it has spaces, or prefix match.
    // Or just let FTS handle the text. We will wrap in quotes to prevent FTS5 syntax errors.
    let fts_query = format!("\"{}\"", clean_query.trim());

    let results = statement.query_map(params![workspace_id, fts_query], |row| {
        Ok(SearchResult {
            relative_path: row.get(0)?,
            snippet: row.get(1)?,
            // Inverse rank as bm25 returns smaller (more negative usually but we just want it ascending)
            rank: row.get(2)?,
        })
    })?;

    let mut search_results = Vec::new();
    for row in results {
        if let Ok(res) = row {
            search_results.push(res);
        }
    }

    // if simple match failed or no results, try prefix search for each term
    if search_results.is_empty() {
        let terms: Vec<&str> = clean_query.split_whitespace().collect();
        if !terms.is_empty() {
            let prefix_query = terms.join("* ") + "*";
            let mut prefix_stmt = connection.prepare(
                "SELECT relative_path, snippet(content_index, 4, '', '', '...', 64) as snippet, bm25(content_index) as rank
                 FROM content_index
                 WHERE workspace_id = ?1 AND content_index MATCH ?2
                 ORDER BY rank
                 LIMIT 20",
            )?;

            let prefix_results =
                prefix_stmt.query_map(params![workspace_id, prefix_query], |row| {
                    Ok(SearchResult {
                        relative_path: row.get(0)?,
                        snippet: row.get(1)?,
                        rank: row.get(2)?,
                    })
                })?;

            for row in prefix_results {
                if let Ok(res) = row {
                    search_results.push(res);
                }
            }
        }
    }

    Ok(search_results)
}

#[tauri::command]
pub fn read_file_preview(
    path: String,
    search_query: Option<String>,
    state: State<'_, AppState>,
) -> Result<FilePreview, AppError> {
    let connection = state
        .db
        .lock()
        .expect("database mutex should not be poisoned");
    let (workspace, canonical_target, relative_path) =
        resolve_trusted_preview_path(&connection, &path)?;

    preview::build_file_preview(
        &canonical_target,
        relative_path,
        workspace.id,
        search_query.as_deref(),
    )
}

#[tauri::command]
pub fn open_path(
    workspace_id: i64,
    relative_path: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let target = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        resolve_and_validate_path(&connection, workspace_id, &relative_path)?
    };

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&target)
            .spawn()
            .map_err(AppError::from)?;
    }

    Ok(())
}

#[tauri::command]
pub fn reveal_in_finder(
    workspace_id: i64,
    relative_path: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let target = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        resolve_and_validate_path(&connection, workspace_id, &relative_path)?
    };

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(&target)
            .spawn()
            .map_err(AppError::from)?;
    }

    Ok(())
}

pub(crate) fn resolve_and_validate_path(
    connection: &rusqlite::Connection,
    workspace_id: i64,
    relative_path: &str,
) -> AppResult<PathBuf> {
    let workspace = load_workspace_record(connection, workspace_id)?;
    let canonical_root = canonicalize_workspace_path(workspace.root_path)?;

    let target_path = canonical_root.join(relative_path);
    if !target_path.exists() {
        return Err(AppError::invalid_path(target_path));
    }

    let canonical_target = fs::canonicalize(&target_path)?;

    if !canonical_target.starts_with(&canonical_root) {
        return Err(AppError::invalid_path(canonical_target));
    }

    Ok(canonical_target)
}

fn resolve_trusted_preview_path(
    connection: &rusqlite::Connection,
    path: &str,
) -> AppResult<(WorkspaceRecord, PathBuf, String)> {
    let requested_path = PathBuf::from(path);
    if !requested_path.is_absolute() || !requested_path.exists() {
        return Err(AppError::invalid_path(requested_path));
    }

    let canonical_target = fs::canonicalize(&requested_path)?;

    let mut statement = connection.prepare(
        "SELECT id, name, root_path, created_at, updated_at FROM workspaces ORDER BY id ASC",
    )?;

    let workspace_rows = statement.query_map([], |row| {
        Ok(WorkspaceRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            root_path: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })?;

    let mut best_match: Option<(WorkspaceRecord, PathBuf)> = None;
    let mut best_depth = 0_usize;

    for workspace_row in workspace_rows {
        let workspace = workspace_row?;
        let canonical_root = canonicalize_workspace_path(workspace.root_path.clone())?;
        if canonical_target.starts_with(&canonical_root) {
            let depth = canonical_root.components().count();
            if depth >= best_depth {
                best_depth = depth;
                best_match = Some((workspace, canonical_root));
            }
        }
    }

    let Some((workspace, canonical_root)) = best_match else {
        return Err(AppError::invalid_path(canonical_target));
    };

    let relative_path = canonical_target
        .strip_prefix(&canonical_root)
        .map_err(|_| AppError::invalid_path(canonical_target.clone()))?
        .to_string_lossy()
        .into_owned();

    if relative_path.is_empty() {
        return Err(AppError::invalid_path(canonical_target));
    }

    Ok((workspace, canonical_target, relative_path))
}

fn persist_scan(state: &AppState, workspace_id: i64) -> AppResult<WorkspaceSnapshot> {
    let workspace = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        load_workspace_record(&connection, workspace_id)?
    };

    let previous_snapshot = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        load_workspace_snapshot(&connection, workspace_id).ok()
    };

    let scan_output_result = scanner::scan_workspace(PathBuf::from(&workspace.root_path).as_path());
    let now = now_ts();

    let (
        markers_json,
        tree_json,
        file_count,
        dir_count,
        status,
        added,
        removed,
        modified,
        recent_files,
        file_contents,
    ) = match scan_output_result {
        Ok(scan_output) => {
            let markers_json = serde_json::to_string(&scan_output.markers)?;
            let tree_json = serde_json::to_string(&scan_output.file_tree)?;

            let dummy_new = WorkspaceSnapshot {
                id: workspace.id,
                name: workspace.name.clone(),
                root_path: workspace.root_path.clone(),
                created_at: workspace.created_at,
                updated_at: scan_output.scanned_at,
                last_scan_at: Some(scan_output.scanned_at),
                detected_markers: scan_output.markers.clone(),
                recent_files: scan_output.recent_files.clone(),
                file_tree: scan_output.file_tree.clone(),
                file_count: scan_output.file_count,
                dir_count: scan_output.dir_count,
                added_files: Vec::new(),
                removed_files: Vec::new(),
                modified_files: Vec::new(),
                change_counts: ChangeCounts {
                    added: 0,
                    removed: 0,
                    modified: 0,
                },
                resume_suggestion: None,
                health_state: WorkspaceHealth::Ready,
                latest_scan_status: Some(ScanStatus::Success),
                recent_scan_history: Vec::new(),
            };

            let diff = crate::scan_diff::compute_diff(previous_snapshot.as_ref(), &dummy_new);

            (
                markers_json,
                tree_json,
                scan_output.file_count as i64,
                scan_output.dir_count as i64,
                "success".to_string(),
                diff.counts.added as i64,
                diff.counts.removed as i64,
                diff.counts.modified as i64,
                scan_output.recent_files,
                scan_output.file_contents,
            )
        }
        Err(_) => (
            "[]".to_string(),
            "[]".to_string(),
            0,
            0,
            "failed".to_string(),
            0,
            0,
            0,
            Vec::new(),
            Vec::new(),
        ),
    };

    {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        connection.execute(
            "INSERT INTO scans (workspace_id, scanned_at, markers_json, tree_json, file_count, dir_count, status, added_count, removed_count, modified_count) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                workspace_id,
                now,
                markers_json,
                tree_json,
                file_count,
                dir_count,
                status,
                added,
                removed,
                modified
            ],
        )?;
        let scan_id = connection.last_insert_rowid();

        if status == "success" {
            connection.execute(
                "DELETE FROM recent_files WHERE workspace_id = ?1",
                params![workspace_id],
            )?;

            for recent_file in recent_files {
                let absolute_path = PathBuf::from(&workspace.root_path)
                    .join(&recent_file.relative_path)
                    .to_string_lossy()
                    .into_owned();

                connection.execute(
                    "INSERT INTO recent_files (workspace_id, scan_id, relative_path, absolute_path, modified_at, size_bytes) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        workspace_id,
                        scan_id,
                        recent_file.relative_path,
                        absolute_path,
                        recent_file.modified_at,
                        recent_file.size_bytes as i64
                    ],
                )?;
            }

            // Update FTS index
            connection.execute(
                "DELETE FROM content_index WHERE workspace_id = ?1",
                params![workspace_id],
            )?;

            let mut insert_content = connection.prepare(
                "INSERT INTO content_index (workspace_id, scan_id, relative_path, title, content_text) VALUES (?1, ?2, ?3, ?4, ?5)"
            )?;

            for file_content in file_contents {
                insert_content.execute(params![
                    workspace_id,
                    scan_id,
                    file_content.relative_path,
                    file_content.title,
                    file_content.content_text
                ])?;
            }
        }

        connection.execute(
            "UPDATE workspaces SET updated_at = ?1 WHERE id = ?2",
            params![now, workspace_id],
        )?;
    }

    let connection = state
        .db
        .lock()
        .expect("database mutex should not be poisoned");
    load_workspace_snapshot(&connection, workspace_id)
}

pub(crate) fn load_workspace_snapshot(
    connection: &rusqlite::Connection,
    workspace_id: i64,
) -> AppResult<WorkspaceSnapshot> {
    let workspace = load_workspace_record(connection, workspace_id)?;

    let mut statement = connection.prepare(
        "SELECT scanned_at, markers_json, tree_json, file_count, dir_count, status, added_count, removed_count, modified_count
         FROM scans
         WHERE workspace_id = ?1
         ORDER BY scanned_at DESC, id DESC
         LIMIT 6",
    )?;

    let mut scans_iter = statement.query_map(params![workspace_id], |row| {
        Ok(ScanRecord {
            scanned_at: row.get(0)?,
            markers_json: row.get(1)?,
            tree_json: row.get(2)?,
            file_count: row.get::<_, i64>(3)? as u64,
            dir_count: row.get::<_, i64>(4)? as u64,
            status: row.get(5)?,
            added_count: row.get::<_, i64>(6)? as usize,
            removed_count: row.get::<_, i64>(7)? as usize,
            modified_count: row.get::<_, i64>(8)? as usize,
        })
    })?;

    let mut history_records = Vec::new();
    while let Some(res) = scans_iter.next() {
        if let Ok(record) = res {
            history_records.push(record);
        }
    }

    let latest_scan = history_records.first().cloned();
    let previous_scan = history_records.get(1).cloned();

    let recent_files = load_recent_files(connection, workspace_id)?;

    let mut recent_scan_history = Vec::new();
    // take up to 5 for history
    for record in history_records.iter().take(5) {
        let scan_status = if record.status == "failed" {
            ScanStatus::Failed
        } else {
            ScanStatus::Success
        };

        recent_scan_history.push(ScanHistoryItem {
            scanned_at: record.scanned_at,
            file_count: record.file_count,
            dir_count: record.dir_count,
            change_counts: ChangeCounts {
                added: record.added_count,
                removed: record.removed_count,
                modified: record.modified_count,
            },
            scan_status,
        });
    }

    let now = now_ts();
    const STALE_THRESHOLD_SECS: i64 = 24 * 60 * 60; // 24 hours

    let health_state = match latest_scan.as_ref() {
        None => WorkspaceHealth::NeverScanned,
        Some(scan) if scan.status == "failed" => WorkspaceHealth::ScanFailed,
        Some(scan) if now - scan.scanned_at > STALE_THRESHOLD_SECS => WorkspaceHealth::Stale,
        _ => WorkspaceHealth::Ready,
    };

    let latest_scan_status = match latest_scan.as_ref() {
        Some(scan) if scan.status == "failed" => Some(ScanStatus::Failed),
        Some(_) => Some(ScanStatus::Success),
        None => None,
    };

    if let Some(scan) = latest_scan {
        if scan.status == "failed" {
            return Ok(WorkspaceSnapshot {
                id: workspace.id,
                name: workspace.name,
                root_path: workspace.root_path,
                created_at: workspace.created_at,
                updated_at: workspace.updated_at,
                last_scan_at: Some(scan.scanned_at),
                detected_markers: Vec::new(),
                recent_files,
                file_tree: Vec::new(),
                file_count: 0,
                dir_count: 0,
                added_files: Vec::new(),
                removed_files: Vec::new(),
                modified_files: Vec::new(),
                change_counts: ChangeCounts {
                    added: 0,
                    removed: 0,
                    modified: 0,
                },
                resume_suggestion: None,
                health_state,
                latest_scan_status,
                recent_scan_history,
            });
        }

        let mut snapshot = WorkspaceSnapshot {
            id: workspace.id,
            name: workspace.name.clone(),
            root_path: workspace.root_path.clone(),
            created_at: workspace.created_at,
            updated_at: workspace.updated_at,
            last_scan_at: Some(scan.scanned_at),
            detected_markers: serde_json::from_str(&scan.markers_json).unwrap_or_default(),
            recent_files,
            file_tree: serde_json::from_str(&scan.tree_json).unwrap_or_default(),
            file_count: scan.file_count,
            dir_count: scan.dir_count,
            added_files: Vec::new(),
            removed_files: Vec::new(),
            modified_files: Vec::new(),
            change_counts: ChangeCounts {
                added: 0,
                removed: 0,
                modified: 0,
            },
            resume_suggestion: None,
            health_state,
            latest_scan_status,
            recent_scan_history,
        };

        let old_snapshot = previous_scan.map(|old_scan| WorkspaceSnapshot {
            id: workspace.id,
            name: workspace.name.clone(),
            root_path: workspace.root_path.clone(),
            created_at: workspace.created_at,
            updated_at: old_scan.scanned_at,
            last_scan_at: Some(old_scan.scanned_at),
            detected_markers: serde_json::from_str(&old_scan.markers_json).unwrap_or_default(),
            recent_files: Vec::new(),
            file_tree: serde_json::from_str(&old_scan.tree_json).unwrap_or_default(),
            file_count: old_scan.file_count,
            dir_count: old_scan.dir_count,
            added_files: Vec::new(),
            removed_files: Vec::new(),
            modified_files: Vec::new(),
            change_counts: ChangeCounts {
                added: 0,
                removed: 0,
                modified: 0,
            },
            resume_suggestion: None,
            health_state: WorkspaceHealth::Ready,
            latest_scan_status: Some(ScanStatus::Success),
            recent_scan_history: Vec::new(),
        });

        let diff = crate::scan_diff::compute_diff(old_snapshot.as_ref(), &snapshot);
        snapshot.resume_suggestion = crate::summary::generate_resume_suggestion(&diff, &snapshot);
        snapshot.added_files = diff.added_files;
        snapshot.removed_files = diff.removed_files;
        snapshot.modified_files = diff.modified_files;
        snapshot.change_counts = diff.counts;

        Ok(snapshot)
    } else {
        Ok(WorkspaceSnapshot {
            id: workspace.id,
            name: workspace.name,
            root_path: workspace.root_path,
            created_at: workspace.created_at,
            updated_at: workspace.updated_at,
            last_scan_at: None,
            detected_markers: Vec::new(),
            recent_files,
            file_tree: Vec::new(),
            file_count: 0,
            dir_count: 0,
            added_files: Vec::new(),
            removed_files: Vec::new(),
            modified_files: Vec::new(),
            change_counts: ChangeCounts {
                added: 0,
                removed: 0,
                modified: 0,
            },
            resume_suggestion: None,
            health_state,
            latest_scan_status,
            recent_scan_history,
        })
    }
}

fn load_workspace_record(
    connection: &rusqlite::Connection,
    workspace_id: i64,
) -> AppResult<WorkspaceRecord> {
    connection
        .query_row(
            "SELECT id, name, root_path, created_at, updated_at FROM workspaces WHERE id = ?1",
            params![workspace_id],
            |row| {
                Ok(WorkspaceRecord {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    root_path: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )
        .optional()?
        .ok_or(AppError::WorkspaceNotFound(workspace_id))
}

fn load_recent_files(
    connection: &rusqlite::Connection,
    workspace_id: i64,
) -> AppResult<Vec<RecentFile>> {
    let mut statement = connection.prepare(
        "SELECT relative_path, modified_at, size_bytes
         FROM recent_files
         WHERE workspace_id = ?1
         ORDER BY modified_at DESC, id DESC
         LIMIT 8",
    )?;

    let rows = statement.query_map(params![workspace_id], |row| {
        Ok(RecentFile {
            relative_path: row.get(0)?,
            modified_at: row.get(1)?,
            size_bytes: row.get::<_, i64>(2)? as u64,
        })
    })?;

    let mut recent_files = Vec::new();
    for row in rows {
        recent_files.push(row?);
    }

    Ok(recent_files)
}

fn canonicalize_workspace_path(root_path: String) -> AppResult<PathBuf> {
    let path = PathBuf::from(root_path);

    if !path.exists() {
        return Err(AppError::invalid_path(path));
    }

    let canonical = fs::canonicalize(&path)?;

    if !canonical.is_dir() {
        return Err(AppError::invalid_path(canonical));
    }

    Ok(canonical)
}

fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}
