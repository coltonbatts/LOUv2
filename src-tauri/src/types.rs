use serde::{Deserialize, Serialize};

use crate::models::SummarySource;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileTreeNode {
    pub name: String,
    pub relative_path: String,
    pub depth: u8,
    pub is_dir: bool,
    pub modified_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    pub relative_path: String,
    pub title: Option<String>,
    pub content_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub relative_path: String,
    pub snippet: String,
    pub rank: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewMatchContext {
    pub query: String,
    pub matched_text: String,
    pub line_number: usize,
    pub column_number: usize,
    pub start_offset: usize,
    pub end_offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewContentKind {
    Full,
    Excerpt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreview {
    pub absolute_path: String,
    pub relative_path: String,
    pub workspace_id: i64,
    pub file_name: String,
    pub modified_at: i64,
    pub size_bytes: u64,
    pub content: String,
    pub content_kind: PreviewContentKind,
    pub match_context: Option<PreviewMatchContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    pub relative_path: String,
    pub modified_at: i64,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceHealth {
    NeverScanned,
    Ready,
    Scanning,
    Stale,
    ScanFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStatus {
    Success,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanHistoryItem {
    pub scanned_at: i64,
    pub file_count: u64,
    pub dir_count: u64,
    pub change_counts: ChangeCounts,
    pub scan_status: ScanStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeCounts {
    pub added: usize,
    pub removed: usize,
    pub modified: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    pub id: i64,
    pub name: String,
    pub root_path: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_scan_at: Option<i64>,
    pub detected_markers: Vec<String>,
    pub recent_files: Vec<RecentFile>,
    pub file_tree: Vec<FileTreeNode>,
    pub file_count: u64,
    pub dir_count: u64,
    pub added_files: Vec<String>,
    pub removed_files: Vec<String>,
    pub modified_files: Vec<String>,
    pub change_counts: ChangeCounts,
    pub resume_suggestion: Option<String>,
    pub health_state: WorkspaceHealth,
    pub latest_scan_status: Option<ScanStatus>,
    pub recent_scan_history: Vec<ScanHistoryItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSummary {
    pub workspace_id: i64,
    pub provider_label: String,
    pub generated_at: i64,
    pub content: String,
    pub source: SummarySource,
    pub model_id: Option<String>,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WorkspaceRecord {
    pub id: i64,
    pub name: String,
    pub root_path: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone)]
pub struct ScanRecord {
    pub scanned_at: i64,
    pub markers_json: String,
    pub tree_json: String,
    pub file_count: u64,
    pub dir_count: u64,
    pub status: String,
    pub added_count: usize,
    pub removed_count: usize,
    pub modified_count: usize,
}

#[derive(Debug, Clone)]
pub struct ScanOutput {
    pub scanned_at: i64,
    pub markers: Vec<String>,
    pub file_tree: Vec<FileTreeNode>,
    pub recent_files: Vec<RecentFile>,
    pub file_contents: Vec<FileContent>,
    pub file_count: u64,
    pub dir_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatorMode {
    AnswerQuestion,
    GenerateTags,
    ChooseToolAction,
}
