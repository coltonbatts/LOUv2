use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use walkdir::{DirEntry, WalkDir};

use crate::error::AppResult;
use crate::types::{FileTreeNode, RecentFile, ScanOutput};

const TREE_DEPTH_LIMIT: usize = 3;
const TREE_NODE_LIMIT: usize = 80;
const RECENT_FILE_LIMIT: usize = 8;
const ROOT_MARKERS: [&str; 5] = [".git", "package.json", "Cargo.toml", "pyproject.toml", "README.md"];
const SKIP_DIRECTORIES: [&str; 8] = [
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".venv",
    "__pycache__",
];
const SUPPORTED_TEXT_EXTENSIONS: [&str; 11] = [
    "md", "txt", "rs", "ts", "tsx", "js", "jsx", "json", "yaml", "yml", "toml",
];
const MAX_FILE_SIZE: u64 = 1024 * 1024; // 1MB

pub fn scan_workspace(root_path: &Path) -> AppResult<ScanOutput> {
    let scanned_at = now_ts();
    let mut tree_nodes = Vec::new();
    let mut recent_files = Vec::new();
    let mut file_contents = Vec::new();
    let mut file_count = 0_u64;
    let mut dir_count = 0_u64;

    for entry in WalkDir::new(root_path)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| should_visit(entry))
    {
        let entry = entry?;

        if entry.depth() == 0 {
            continue;
        }

        let relative_path = entry
            .path()
            .strip_prefix(root_path)
            .expect("walkdir entry should remain under root")
            .to_string_lossy()
            .into_owned();

        if entry.file_type().is_dir() {
            dir_count += 1;
        } else if entry.file_type().is_file() {
            file_count += 1;

            if let Ok(metadata) = entry.metadata() {
                let size_bytes = metadata.len();
                recent_files.push(RecentFile {
                    relative_path: relative_path.clone(),
                    modified_at: metadata
                        .modified()
                        .ok()
                        .and_then(system_time_to_timestamp)
                        .unwrap_or(scanned_at),
                    size_bytes,
                });

                if size_bytes <= MAX_FILE_SIZE {
                    if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                        if SUPPORTED_TEXT_EXTENSIONS.contains(&ext) {
                            if let Ok(content_text) = std::fs::read_to_string(entry.path()) {
                                file_contents.push(crate::types::FileContent {
                                    relative_path: relative_path.clone(),
                                    title: entry.file_name().to_str().map(|s| s.to_string()),
                                    content_text,
                                });
                            }
                        }
                    }
                }
            }
        }

        if entry.depth() <= TREE_DEPTH_LIMIT && tree_nodes.len() < TREE_NODE_LIMIT {
            let modified_at = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(system_time_to_timestamp)
                .unwrap_or(scanned_at);
            
            tree_nodes.push(FileTreeNode {
                name: entry.file_name().to_string_lossy().into_owned(),
                relative_path,
                depth: (entry.depth() - 1) as u8,
                is_dir: entry.file_type().is_dir(),
                modified_at,
            });
        }
    }

    tree_nodes.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    recent_files.sort_by(|left, right| right.modified_at.cmp(&left.modified_at));
    recent_files.truncate(RECENT_FILE_LIMIT);

    Ok(ScanOutput {
        scanned_at,
        markers: detect_root_markers(root_path),
        file_tree: tree_nodes,
        recent_files,
        file_contents,
        file_count,
        dir_count,
    })
}

fn detect_root_markers(root_path: &Path) -> Vec<String> {
    let mut markers = ROOT_MARKERS
        .iter()
        .filter(|marker| root_path.join(marker).exists())
        .map(|marker| marker.to_string())
        .collect::<Vec<_>>();

    markers.sort();
    markers
}

fn should_visit(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }

    if !entry.file_type().is_dir() {
        return true;
    }

    let name = entry.file_name().to_string_lossy();
    !SKIP_DIRECTORIES.iter().any(|skip| *skip == name)
}

fn system_time_to_timestamp(value: SystemTime) -> Option<i64> {
    value.duration_since(UNIX_EPOCH).ok().map(|duration| duration.as_secs() as i64)
}

fn now_ts() -> i64 {
    system_time_to_timestamp(SystemTime::now()).unwrap_or_default()
}
