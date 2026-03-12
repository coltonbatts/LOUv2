use std::collections::HashMap;

use crate::types::{ChangeCounts, WorkspaceSnapshot};

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanDiffResult {
    pub added_files: Vec<String>,
    pub removed_files: Vec<String>,
    pub modified_files: Vec<String>,
    pub counts: ChangeCounts,
}

pub fn compute_diff(
    old_snapshot: Option<&WorkspaceSnapshot>,
    new_snapshot: &WorkspaceSnapshot,
) -> ScanDiffResult {
    match old_snapshot {
        Some(old) => compute_diff_impl(old, new_snapshot),
        None => compute_initial_diff(new_snapshot),
    }
}

fn compute_initial_diff(new_snapshot: &WorkspaceSnapshot) -> ScanDiffResult {
    let added_files: Vec<String> = new_snapshot
        .file_tree
        .iter()
        .filter(|node| !node.is_dir)
        .map(|node| node.relative_path.clone())
        .collect();

    let counts = ChangeCounts {
        added: added_files.len(),
        removed: 0,
        modified: 0,
    };

    ScanDiffResult {
        added_files,
        removed_files: Vec::new(),
        modified_files: Vec::new(),
        counts,
    }
}

fn compute_diff_impl(
    old_snapshot: &WorkspaceSnapshot,
    new_snapshot: &WorkspaceSnapshot,
) -> ScanDiffResult {
    let mut old_map = HashMap::new();
    for node in &old_snapshot.file_tree {
        if !node.is_dir {
            old_map.insert(&node.relative_path, node.modified_at);
        }
    }

    let mut new_map = HashMap::new();
    for node in &new_snapshot.file_tree {
        if !node.is_dir {
            new_map.insert(&node.relative_path, node.modified_at);
        }
    }

    let mut added_files = Vec::new();
    let mut modified_files = Vec::new();

    for (path, &new_mod) in &new_map {
        if let Some(&old_mod) = old_map.get(path) {
            if new_mod > old_mod {
                modified_files.push((*path).clone());
            }
        } else {
            added_files.push((*path).clone());
        }
    }

    let mut removed_files = Vec::new();
    for path in old_map.keys() {
        if !new_map.contains_key(*path) {
            removed_files.push((**path).clone());
        }
    }

    added_files.sort();
    removed_files.sort();
    modified_files.sort();

    let counts = ChangeCounts {
        added: added_files.len(),
        removed: removed_files.len(),
        modified: modified_files.len(),
    };

    ScanDiffResult {
        added_files,
        removed_files,
        modified_files,
        counts,
    }
}
