CREATE VIRTUAL TABLE IF NOT EXISTS content_index USING fts5(
  workspace_id UNINDEXED,
  scan_id UNINDEXED,
  relative_path UNINDEXED,
  title,
  content_text
);
