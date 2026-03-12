use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{AppError, AppResult};
use crate::types::{FilePreview, PreviewContentKind, PreviewMatchContext};

const SUPPORTED_TEXT_EXTENSIONS: [&str; 11] = [
    "md", "txt", "rs", "ts", "tsx", "js", "jsx", "json", "yaml", "yml", "toml",
];
const MAX_PREVIEW_BYTES: u64 = 1024 * 1024;
const FULL_TEXT_PREVIEW_BYTES: usize = 128 * 1024;
const EXCERPT_CONTEXT_BYTES: usize = 1_200;

pub(crate) fn max_preview_bytes() -> u64 {
    MAX_PREVIEW_BYTES
}

pub(crate) fn is_supported_text_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            SUPPORTED_TEXT_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
        .unwrap_or(false)
}

pub(crate) fn build_file_preview(
    canonical_path: &Path,
    relative_path: String,
    workspace_id: i64,
    search_query: Option<&str>,
) -> AppResult<FilePreview> {
    let metadata = fs::metadata(canonical_path)?;
    if !metadata.is_file() {
        return Err(AppError::invalid_path(canonical_path.to_path_buf()));
    }

    if !is_supported_text_path(canonical_path) {
        return Err(AppError::unsupported_preview_type(
            canonical_path.to_path_buf(),
        ));
    }

    let size_bytes = metadata.len();
    if size_bytes > MAX_PREVIEW_BYTES {
        return Err(AppError::preview_too_large(size_bytes, MAX_PREVIEW_BYTES));
    }

    let content_text = fs::read_to_string(canonical_path)
        .map_err(|_| AppError::unsupported_preview_type(canonical_path.to_path_buf()))?;

    let file_name = canonical_path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| canonical_path.to_string_lossy().into_owned());

    let modified_at = metadata
        .modified()
        .ok()
        .and_then(system_time_to_timestamp)
        .unwrap_or_default();

    let (content, content_kind) = if content_text.len() <= FULL_TEXT_PREVIEW_BYTES {
        (content_text, PreviewContentKind::Full)
    } else {
        (
            build_excerpt(&content_text, search_query),
            PreviewContentKind::Excerpt,
        )
    };

    let match_context = search_query.and_then(|query| build_match_context(&content, query));

    Ok(FilePreview {
        absolute_path: canonical_path.to_string_lossy().into_owned(),
        relative_path,
        workspace_id,
        file_name,
        modified_at,
        size_bytes,
        content,
        content_kind,
        match_context,
    })
}

fn build_excerpt(content: &str, search_query: Option<&str>) -> String {
    let focus = search_query
        .and_then(|query| find_match_bounds(content, query))
        .map(|(start, end, _)| (start, end));

    let (start, end) = if let Some((focus_start, focus_end)) = focus {
        let start = floor_char_boundary(content, focus_start.saturating_sub(EXCERPT_CONTEXT_BYTES));
        let end = ceil_char_boundary(content, focus_end.saturating_add(EXCERPT_CONTEXT_BYTES));
        (start, end)
    } else {
        let end = ceil_char_boundary(content, FULL_TEXT_PREVIEW_BYTES.min(content.len()));
        (0, end)
    };

    let mut excerpt = String::new();
    if start > 0 {
        excerpt.push_str("...\n");
    }
    excerpt.push_str(&content[start..end]);
    if end < content.len() {
        excerpt.push_str("\n...");
    }

    excerpt
}

fn build_match_context(content: &str, query: &str) -> Option<PreviewMatchContext> {
    let (start, end, matched_text) = find_match_bounds(content, query)?;
    let (line_number, column_number) = line_and_column(content, start);

    Some(PreviewMatchContext {
        query: query.trim().to_string(),
        matched_text,
        line_number,
        column_number,
        start_offset: content[..start].chars().count(),
        end_offset: content[..end].chars().count(),
    })
}

fn find_match_bounds(content: &str, query: &str) -> Option<(usize, usize, String)> {
    let candidates = query_candidates(query);

    for candidate in candidates {
        if let Some(start) = find_ascii_case_insensitive(content, &candidate) {
            let end = start.saturating_add(candidate.len());
            let matched_text = content.get(start..end)?.to_string();
            return Some((start, end, matched_text));
        }
    }

    None
}

fn query_candidates(query: &str) -> Vec<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let mut candidates = vec![trimmed.to_string()];

    for token in trimmed.split_whitespace() {
        let token =
            token.trim_matches(|char: char| !char.is_alphanumeric() && char != '_' && char != '.');
        if token.len() >= 2 && !candidates.iter().any(|candidate| candidate == token) {
            candidates.push(token.to_string());
        }
    }

    candidates
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }

    let haystack_bytes = haystack.as_bytes();
    let needle_bytes = needle.as_bytes();

    if needle_bytes.len() > haystack_bytes.len() {
        return None;
    }

    haystack_bytes
        .windows(needle_bytes.len())
        .position(|window| {
            window
                .iter()
                .zip(needle_bytes.iter())
                .all(|(left, right)| left.eq_ignore_ascii_case(right))
        })
}

fn line_and_column(content: &str, offset: usize) -> (usize, usize) {
    let mut line_number = 1;
    let mut column_number = 1;

    for character in content[..offset].chars() {
        if character == '\n' {
            line_number += 1;
            column_number = 1;
        } else {
            column_number += 1;
        }
    }

    (line_number, column_number)
}

fn floor_char_boundary(value: &str, mut index: usize) -> usize {
    index = index.min(value.len());
    while index > 0 && !value.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn ceil_char_boundary(value: &str, mut index: usize) -> usize {
    index = index.min(value.len());
    while index < value.len() && !value.is_char_boundary(index) {
        index += 1;
    }
    index
}

fn system_time_to_timestamp(value: SystemTime) -> Option<i64> {
    value
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::{build_excerpt, build_match_context, is_supported_text_path};
    use std::path::Path;

    #[test]
    fn supported_text_path_should_ignore_extension_case() {
        assert!(is_supported_text_path(Path::new("/tmp/sample.TSX")));
        assert!(!is_supported_text_path(Path::new("/tmp/sample.png")));
    }

    #[test]
    fn excerpt_should_center_the_match_when_present() {
        let content = format!("{}needle{}", "a".repeat(2_000), "b".repeat(2_000));
        let excerpt = build_excerpt(&content, Some("needle"));

        assert!(excerpt.starts_with("...\n"));
        assert!(excerpt.contains("needle"));
        assert!(excerpt.ends_with("\n..."));
    }

    #[test]
    fn match_context_should_fall_back_to_token_matches() {
        let content = "alpha beta gamma";
        let context = build_match_context(content, "missing beta").expect("context should exist");

        assert_eq!(context.matched_text, "beta");
        assert_eq!(context.line_number, 1);
        assert_eq!(context.column_number, 7);
    }
}
