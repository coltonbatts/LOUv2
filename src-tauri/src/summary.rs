use crate::scan_diff::ScanDiffResult;
use crate::types::{FileTreeNode, RecentFile, WorkspaceSnapshot};

#[derive(Debug, Clone)]
pub struct SummaryInput {
    pub workspace: WorkspaceSnapshot,
}

pub fn build_deterministic_summary(input: &SummaryInput) -> String {
    let workspace = &input.workspace;
    let project_type = infer_project_type(&workspace.detected_markers);
    let top_level = top_level_entries(&workspace.file_tree);
    let recent_activity = recent_activity_lines(&workspace.recent_files);

    let marker_line = if workspace.detected_markers.is_empty() {
        "No root project markers were detected.".to_string()
    } else {
        format!(
            "Detected markers: {}.",
            workspace.detected_markers.join(", ")
        )
    };

    let structure_line = if top_level.is_empty() {
        "The file tree snapshot is still empty.".to_string()
    } else {
        format!("Top-level structure: {}.", top_level.join(", "))
    };

    let recency_line = if recent_activity.is_empty() {
        "No recently modified files were captured in the latest scan.".to_string()
    } else {
        format!("Recent activity: {}.", recent_activity.join("; "))
    };

    format!(
        "{name} looks like a {project_type}.\n\
         Root path: {root_path}\n\
         Last scan: {last_scan}\n\
         Inventory: {file_count} files across {dir_count} directories.\n\
         {marker_line}\n\
         {structure_line}\n\
         {recency_line}\n\
         Suggested resume point: start with the recently modified files, then verify whether the detected markers still match the current direction of the project.",
        name = workspace.name,
        project_type = project_type,
        root_path = workspace.root_path,
        last_scan = workspace
            .last_scan_at
            .map(|value| value.to_string())
            .unwrap_or_else(|| "not available".to_string()),
        file_count = workspace.file_count,
        dir_count = workspace.dir_count,
        marker_line = marker_line,
        structure_line = structure_line,
        recency_line = recency_line,
    )
}

pub fn build_model_prompt(input: &SummaryInput, deterministic_summary: &str) -> String {
    let workspace = &input.workspace;
    let top_level = top_level_entries(&workspace.file_tree);
    let recent_files = recent_activity_lines(&workspace.recent_files);
    let change_summary = format!(
        "added={}, modified={}, removed={}",
        workspace.change_counts.added,
        workspace.change_counts.modified,
        workspace.change_counts.removed
    );
    let resume_hint = workspace
        .resume_suggestion
        .clone()
        .unwrap_or_else(|| "No diff-based resume suggestion is available yet.".to_string());

    format!(
        "Summarize this local workspace snapshot for a desktop resume card.\n\
         Use only the provided snapshot. Do not infer file contents.\n\
         \n\
         Workspace:\n\
         - name: {name}\n\
         - root_path: {root_path}\n\
         - last_scan: {last_scan}\n\
         - markers: {markers}\n\
         - top_level_entries: {top_level}\n\
         - recent_files: {recent_files}\n\
         - inventory: {file_count} files, {dir_count} directories\n\
         - recent_change_counts: {change_summary}\n\
         - diff_resume_hint: {resume_hint}\n\
         \n\
         Deterministic baseline:\n\
         {deterministic_summary}\n\
         \n\
         Return exactly these four headings and keep the total answer under 160 words:\n\
         Summary:\n\
         Active area:\n\
         Reopen:\n\
         Change interpretation:\n\
         \n\
         Keep file references relative. If the snapshot is weak, say likely or unknown instead of inventing details.",
        name = workspace.name,
        root_path = workspace.root_path,
        last_scan = workspace
            .last_scan_at
            .map(|value| value.to_string())
            .unwrap_or_else(|| "unknown".to_string()),
        markers = if workspace.detected_markers.is_empty() {
            "none".to_string()
        } else {
            workspace.detected_markers.join(", ")
        },
        top_level = if top_level.is_empty() {
            "none".to_string()
        } else {
            top_level.join(", ")
        },
        recent_files = if recent_files.is_empty() {
            "none".to_string()
        } else {
            recent_files.join(", ")
        },
        file_count = workspace.file_count,
        dir_count = workspace.dir_count,
        change_summary = change_summary,
        resume_hint = resume_hint,
        deterministic_summary = deterministic_summary,
    )
}

fn infer_project_type(markers: &[String]) -> &'static str {
    let has_rust = markers.iter().any(|marker| marker == "Cargo.toml");
    let has_node = markers.iter().any(|marker| marker == "package.json");
    let has_python = markers.iter().any(|marker| marker == "pyproject.toml");

    match (has_rust, has_node, has_python) {
        (true, true, _) => "polyglot Rust and JavaScript workspace",
        (true, false, false) => "Rust workspace",
        (false, true, false) => "JavaScript or TypeScript workspace",
        (false, false, true) => "Python workspace",
        (false, true, true) => "JavaScript and Python workspace",
        _ if markers.iter().any(|marker| marker == ".git") => "git-tracked workspace",
        _ => "general project workspace",
    }
}

fn top_level_entries(nodes: &[FileTreeNode]) -> Vec<String> {
    nodes
        .iter()
        .filter(|node| node.depth == 0)
        .map(|node| node.name.clone())
        .take(8)
        .collect()
}

fn recent_activity_lines(files: &[RecentFile]) -> Vec<String> {
    files
        .iter()
        .take(4)
        .map(|file| file.relative_path.clone())
        .collect()
}

pub fn generate_resume_suggestion(
    diff: &ScanDiffResult,
    snapshot: &WorkspaceSnapshot,
) -> Option<String> {
    if diff.counts.added == 0 && diff.counts.modified == 0 && diff.counts.removed == 0 {
        return None;
    }

    let project_type = infer_project_type(&snapshot.detected_markers);

    // Likely active area: Find the directory with the highest count of modified/added files
    let mut dir_counts = std::collections::HashMap::new();
    for file in diff.added_files.iter().chain(diff.modified_files.iter()) {
        if let Some(parent) = std::path::Path::new(file).parent() {
            let dir_name = parent.to_string_lossy().into_owned();
            if !dir_name.is_empty() {
                *dir_counts.entry(dir_name).or_insert(0) += 1;
            }
        }
    }

    let active_area = dir_counts
        .into_iter()
        .max_by_key(|&(_, count)| count)
        .map(|(dir, _)| dir);

    let recent_files: Vec<String> = snapshot
        .recent_files
        .iter()
        .take(3)
        .map(|f| f.relative_path.clone())
        .collect();

    let mut lines = Vec::new();

    if let Some(area) = active_area {
        lines.push(format!("Likely active area: {}", area));
    }

    if !recent_files.is_empty() {
        lines.push(format!(
            "Suggested files to reopen:\n- {}",
            recent_files.join("\n- ")
        ));
    }

    lines.push(format!(
        "Recent activity summary: The project is a {}. Since the last scan, {} files were added, {} modified, and {} removed.",
        project_type, diff.counts.added, diff.counts.modified, diff.counts.removed
    ));

    Some(lines.join("\n\n"))
}
