use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::preview;
use crate::summary::{SummaryInput, build_deterministic_summary};
use crate::types::{OperatorMode, PreviewContentKind, WorkspaceSnapshot};
use crate::workspace;

const DEFAULT_INPUT_TOKEN_BUDGET: u32 = 8_000;
const SYSTEM_TOKEN_BUDGET: u32 = DEFAULT_INPUT_TOKEN_BUDGET / 10;
const OUTPUT_TOKEN_BUDGET: u32 = DEFAULT_INPUT_TOKEN_BUDGET / 4;
const CONTEXT_TOKEN_BUDGET: u32 =
    DEFAULT_INPUT_TOKEN_BUDGET - SYSTEM_TOKEN_BUDGET - OUTPUT_TOKEN_BUDGET;

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextPacketMode {
    ModelOnly,
    ContextAssisted,
    Deterministic,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextSourceType {
    WorkspaceSummary,
    ScanDiff,
    RecentFile,
    SearchHit,
    FileExcerpt,
    FullFile,
    Note,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextPacketBudget {
    pub target_input_tokens: u32,
    pub context_tokens: u32,
    pub system_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TruncationReport {
    pub truncated: bool,
    pub summary: String,
    pub omitted_items: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextPacketItem {
    pub id: String,
    pub source_type: ContextSourceType,
    pub title: String,
    pub path: Option<String>,
    pub snippet: String,
    pub char_count: usize,
    pub estimated_tokens: u32,
    pub priority: u8,
    pub included: bool,
    pub auto_added: bool,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextPacket {
    pub packet_id: String,
    pub workspace_id: i64,
    pub prompt: String,
    pub mode: ContextPacketMode,
    pub items: Vec<ContextPacketItem>,
    pub budget: ContextPacketBudget,
    pub estimated_tokens: u32,
    pub truncation_report: TruncationReport,
    pub created_at: i64,
    pub rendered_text: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatorResponseSource {
    LocalModel,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatorResponse {
    pub packet: ContextPacket,
    pub provider_label: String,
    pub generated_at: i64,
    pub content: String,
    pub source: OperatorResponseSource,
    pub model_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum PinnedContextItemInput {
    SearchHit {
        relative_path: String,
        snippet: String,
        query: Option<String>,
    },
    Preview {
        relative_path: String,
        query: Option<String>,
    },
    Note {
        title: String,
        content: String,
    },
}

#[tauri::command]
pub fn build_context_packet(
    workspace_id: i64,
    prompt: String,
    pinned_items: Vec<PinnedContextItemInput>,
    state: State<'_, AppState>,
) -> Result<ContextPacket, AppError> {
    let connection = state
        .db
        .lock()
        .expect("database mutex should not be poisoned");

    build_context_packet_with_connection(&connection, workspace_id, prompt, pinned_items)
}

#[tauri::command]
pub async fn run_operator_prompt(
    workspace_id: i64,
    prompt: String,
    mode: OperatorMode,
    pinned_items: Vec<PinnedContextItemInput>,
    state: State<'_, AppState>,
) -> Result<OperatorResponse, AppError> {
    let packet = {
        let connection = state
            .db
            .lock()
            .expect("database mutex should not be poisoned");
        build_context_packet_with_connection(&connection, workspace_id, prompt, pinned_items)?
    };

    let generated = state
        .model_manager
        .run_operator_packet(&packet.rendered_text, mode)
        .await?;

    Ok(OperatorResponse {
        packet,
        provider_label: generated.provider_label,
        generated_at: now_ts(),
        content: generated.content,
        source: OperatorResponseSource::LocalModel,
        model_id: generated.model_id,
    })
}

fn build_context_packet_with_connection(
    connection: &rusqlite::Connection,
    workspace_id: i64,
    prompt: String,
    pinned_items: Vec<PinnedContextItemInput>,
) -> Result<ContextPacket, AppError> {
    let snapshot = workspace::load_workspace_snapshot(connection, workspace_id)?;

    let mut items = vec![
        build_workspace_summary_item(&snapshot),
        build_recent_changes_item(&snapshot),
    ];

    let pinned_context_items = build_pinned_items(connection, workspace_id, &pinned_items)?;

    items.extend(pinned_context_items);
    items.sort_by(|left, right| {
        right
            .priority
            .cmp(&left.priority)
            .then_with(|| left.title.cmp(&right.title))
    });

    let prompt = prompt.trim().to_string();
    let prompt_tokens = estimate_tokens(prompt.len());
    let context_tokens = items.iter().map(|item| item.estimated_tokens).sum::<u32>();
    let estimated_tokens = prompt_tokens + context_tokens + SYSTEM_TOKEN_BUDGET;
    let overage = context_tokens.saturating_sub(CONTEXT_TOKEN_BUDGET);
    let truncation_report = if overage > 0 {
        TruncationReport {
            truncated: false,
            summary: format!(
                "Context is {} estimated tokens over the recommended packet budget. No automatic trimming is applied in this slice.",
                overage
            ),
            omitted_items: Vec::new(),
        }
    } else {
        TruncationReport {
            truncated: false,
            summary: "Packet is within the default local-model input budget.".to_string(),
            omitted_items: Vec::new(),
        }
    };

    let created_at = now_ts();
    let mode = if items.is_empty() {
        ContextPacketMode::ModelOnly
    } else {
        ContextPacketMode::ContextAssisted
    };

    Ok(ContextPacket {
        packet_id: format!("workspace-{workspace_id}-{created_at}"),
        workspace_id,
        prompt: prompt.clone(),
        mode,
        items: items.clone(),
        budget: ContextPacketBudget {
            target_input_tokens: DEFAULT_INPUT_TOKEN_BUDGET,
            context_tokens: CONTEXT_TOKEN_BUDGET,
            system_tokens: SYSTEM_TOKEN_BUDGET,
            output_tokens: OUTPUT_TOKEN_BUDGET,
        },
        estimated_tokens,
        truncation_report,
        created_at,
        rendered_text: render_packet(&prompt, &items),
    })
}

fn build_pinned_items(
    connection: &rusqlite::Connection,
    workspace_id: i64,
    pinned_items: &[PinnedContextItemInput],
) -> AppResult<Vec<ContextPacketItem>> {
    let mut items = Vec::new();

    for pinned_item in pinned_items {
        match pinned_item {
            PinnedContextItemInput::SearchHit {
                relative_path,
                snippet,
                query,
            } => {
                let normalized_path = relative_path.trim().to_string();
                let normalized_snippet = snippet.trim().to_string();
                if normalized_path.is_empty() || normalized_snippet.is_empty() {
                    continue;
                }

                items.push(build_item(
                    format!(
                        "search_hit:{}:{}",
                        normalized_path,
                        query.clone().unwrap_or_default()
                    ),
                    ContextSourceType::SearchHit,
                    format!(
                        "Search hit{}",
                        query
                            .as_ref()
                            .filter(|value| !value.trim().is_empty())
                            .map(|value| format!(" for \"{}\"", value.trim()))
                            .unwrap_or_default()
                    ),
                    Some(normalized_path),
                    normalized_snippet,
                    90,
                    false,
                    true,
                ));
            }
            PinnedContextItemInput::Preview {
                relative_path,
                query,
            } => {
                let canonical_path =
                    workspace::resolve_and_validate_path(connection, workspace_id, relative_path)?;
                let preview =
                    build_preview_item(workspace_id, canonical_path, relative_path, query)?;
                items.push(preview);
            }
            PinnedContextItemInput::Note { title, content } => {
                let normalized_title = title.trim().to_string();
                let normalized_content = content.trim().to_string();
                if normalized_content.is_empty() {
                    continue;
                }

                let id = if normalized_title.is_empty() {
                    format!("note:{}", normalized_content)
                } else {
                    format!("note:{normalized_title}")
                };

                items.push(build_item(
                    id,
                    ContextSourceType::Note,
                    if normalized_title.is_empty() {
                        "Session note".to_string()
                    } else {
                        normalized_title
                    },
                    None,
                    normalized_content,
                    85,
                    false,
                    true,
                ));
            }
        }
    }

    Ok(items)
}

fn build_preview_item(
    workspace_id: i64,
    canonical_path: PathBuf,
    relative_path: &str,
    query: &Option<String>,
) -> AppResult<ContextPacketItem> {
    let preview = preview::build_file_preview(
        &canonical_path,
        relative_path.to_string(),
        workspace_id,
        query.as_deref(),
    )?;

    let source_type = match preview.content_kind {
        PreviewContentKind::Full => ContextSourceType::FullFile,
        PreviewContentKind::Excerpt => ContextSourceType::FileExcerpt,
    };
    let query_suffix = query
        .as_ref()
        .filter(|value| !value.trim().is_empty())
        .map(|value| format!(" ({})", value.trim()))
        .unwrap_or_default();

    Ok(build_item(
        format!(
            "preview:{}:{}",
            relative_path.trim(),
            query.clone().unwrap_or_default()
        ),
        source_type,
        format!("Pinned preview{query_suffix}"),
        Some(relative_path.trim().to_string()),
        preview.content.trim().to_string(),
        100,
        false,
        true,
    ))
}

fn build_workspace_summary_item(snapshot: &WorkspaceSnapshot) -> ContextPacketItem {
    let summary = build_deterministic_summary(&SummaryInput {
        workspace: snapshot.clone(),
    });

    build_item(
        "auto:workspace_summary".to_string(),
        ContextSourceType::WorkspaceSummary,
        "Workspace snapshot".to_string(),
        None,
        summary,
        40,
        true,
        false,
    )
}

fn build_recent_changes_item(snapshot: &WorkspaceSnapshot) -> ContextPacketItem {
    let mut lines = Vec::new();

    if let Some(last_scan_at) = snapshot.last_scan_at {
        lines.push(format!("Last successful scan: {}", last_scan_at));
    } else {
        lines.push("This workspace has not been scanned yet.".to_string());
    }

    lines.push(format!(
        "Recent change counts: {} added, {} modified, {} removed.",
        snapshot.change_counts.added,
        snapshot.change_counts.modified,
        snapshot.change_counts.removed
    ));

    if !snapshot.modified_files.is_empty() {
        lines.push(format!(
            "Modified files: {}",
            snapshot
                .modified_files
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    if !snapshot.added_files.is_empty() {
        lines.push(format!(
            "Added files: {}",
            snapshot
                .added_files
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    if !snapshot.removed_files.is_empty() {
        lines.push(format!(
            "Removed files: {}",
            snapshot
                .removed_files
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    if !snapshot.recent_files.is_empty() {
        lines.push(format!(
            "Most recent files: {}",
            snapshot
                .recent_files
                .iter()
                .take(6)
                .map(|file| file.relative_path.clone())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    build_item(
        "auto:scan_diff".to_string(),
        ContextSourceType::ScanDiff,
        "Recent changes".to_string(),
        None,
        lines.join("\n"),
        35,
        true,
        false,
    )
}

fn build_item(
    id: String,
    source_type: ContextSourceType,
    title: String,
    path: Option<String>,
    snippet: String,
    priority: u8,
    auto_added: bool,
    pinned: bool,
) -> ContextPacketItem {
    let char_count = snippet.chars().count();
    ContextPacketItem {
        id,
        source_type,
        title,
        path,
        snippet,
        char_count,
        estimated_tokens: estimate_tokens(char_count),
        priority,
        included: true,
        auto_added,
        pinned,
    }
}

fn render_packet(prompt: &str, items: &[ContextPacketItem]) -> String {
    let mut sections = Vec::new();
    sections.push(if prompt.is_empty() {
        "User prompt:\n(no prompt yet)".to_string()
    } else {
        format!("User prompt:\n{prompt}")
    });

    for item in items {
        let path_line = item
            .path
            .as_ref()
            .map(|path| format!("\nPath: {path}"))
            .unwrap_or_default();
        sections.push(format!(
            "[{}] {}{}{}\n{}",
            item_type_label(&item.source_type),
            item.title,
            if item.auto_added { " [auto-added]" } else { "" },
            path_line,
            item.snippet
        ));
    }

    sections.join("\n\n---\n\n")
}

fn item_type_label(source_type: &ContextSourceType) -> &'static str {
    match source_type {
        ContextSourceType::WorkspaceSummary => "workspace_summary",
        ContextSourceType::ScanDiff => "scan_diff",
        ContextSourceType::RecentFile => "recent_file",
        ContextSourceType::SearchHit => "search_hit",
        ContextSourceType::FileExcerpt => "file_excerpt",
        ContextSourceType::FullFile => "full_file",
        ContextSourceType::Note => "note",
    }
}

fn estimate_tokens(char_count: usize) -> u32 {
    let char_count = u32::try_from(char_count).unwrap_or(u32::MAX);
    char_count.saturating_add(3) / 4
}

fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}
