# LOU Product Requirements Document

## Product Summary
LOU is a local-first desktop application that helps developers quickly re-orient themselves inside trusted code workspaces. The app scans local folders, stores workspace snapshots and scan history, indexes text content for search, and produces a deterministic workspace summary plus a suggested resume point.

## Problem
Developers lose time every time they return to a project after context switching. Existing tools solve fragments of the problem:

- file explorers show structure, but not meaning
- Git shows diffs, but not what to reopen next
- IDEs assume the user already knows where to look
- AI tools often require cloud access, setup friction, or too much context

LOU should make project re-entry fast, local, and low-friction.

## Target Users
- Solo developers with many active side projects
- Freelancers and consultants switching between client repos
- Startup engineers moving across product, tooling, and prototypes
- Any developer returning to a dormant or partially understood local workspace

## Jobs To Be Done
- When I reopen a project, I want a quick summary so I remember what it is.
- When I suspect work has changed, I want a clear recent-change snapshot.
- When I search for a concept, I want relevant files and local previews immediately.
- When I need to resume work, I want guidance on the most likely active files or directories.

## Goals
- Reduce the time required to regain project context.
- Provide a safe local-only workflow for inspecting trusted folders.
- Make workspace resumption possible from a single lightweight UI.
- Surface enough recent structure and change data to drive the next action.

## Non-Goals
- Replace a full IDE or code editor
- Provide full Git diff visualization
- Support collaborative cloud workspaces in v1
- Depend on remote AI inference for core functionality
- Edit source files directly inside the app

## Product Scope

### In Scope for Current Version
- Add one or more trusted local workspaces
- Persist workspaces and scan metadata in local SQLite storage
- Scan workspaces recursively while skipping common generated folders
- Detect root markers such as `.git`, `package.json`, `Cargo.toml`, `pyproject.toml`, and `README.md`
- Capture a shallow file tree snapshot
- Capture recent files and sizes
- Track scan history and counts of added, removed, and modified files
- Generate a deterministic local workspace summary
- Generate a resume suggestion based on recent changes
- Build a local full-text index for supported text files
- Search indexed content and return ranked results with snippets
- Preview matching files locally before opening them
- Open files or reveal them in Finder on macOS

### Out of Scope for Current Version
- Cloud sync
- Team sharing
- Remote repository ingestion
- Semantic search
- Inline editing
- Git branch or commit graph visualization
- Windows/Linux shell integration parity

## User Experience

### Primary Flow
1. User launches LOU.
2. User adds a trusted workspace folder.
3. LOU scans the folder and creates a snapshot.
4. User sees workspace cards with health, markers, recent files, file tree, and scan history.
5. User runs a command:
   - `Summarize this workspace`
   - `what changed`
   - `find <query>`
6. User reads the summary, reviews search results, previews files, or opens a file in the OS.

### Core UI Areas
- Command bar for high-frequency actions
- Workspace cards for project-level context
- Summary panel for deterministic project overview
- Search results panel for ranked file matches
- File preview panel for local inspection before handoff to Finder/editor

## Functional Requirements

### 1. Trusted Workspace Management
- The app must allow the user to add a local folder through a system picker.
- The app must persist trusted workspaces across app restarts.
- The app must deduplicate workspaces by canonicalized root path.
- The app must only preview or open files that resolve inside a trusted workspace root.

### 2. Workspace Scanning
- The app must scan a workspace recursively.
- The scanner must skip common generated or heavyweight directories such as `node_modules`, `target`, `dist`, `build`, `.next`, `.venv`, `.git`, and `__pycache__`.
- The scanner must capture file count, directory count, file tree snapshot, root markers, and recent files.
- The app must record the time of each scan.

### 3. Change Detection and History
- The app must compare the latest successful scan with the previous snapshot.
- The app must classify file changes as added, removed, or modified.
- The app must display recent scan history with change counts.
- The app must expose workspace health states: `never_scanned`, `ready`, `stale`, `scan_failed`, and a transient `scanning` UI state.

### 4. Workspace Summary
- The app must generate a deterministic local summary from the latest workspace snapshot.
- The summary must include project type inference, root path, scan timing, inventory counts, detected markers, top-level structure, and recent activity.
- The app must not require an external model provider for v1 summaries.

### 5. Resume Suggestion
- The app should infer the most likely active area by looking at recently added and modified files.
- The app should recommend a small set of files to reopen.
- The resume suggestion should read like a practical “where to start next” note rather than a generic description.

### 6. Search
- The app must index supported text files locally into SQLite FTS.
- The app must support lexical search using a simple user query.
- Search results must include relative path, snippet, and rank.
- The app should fall back to prefix-style matching when exact phrase search returns no results.

### 7. File Preview and Handoff
- The app must preview supported text files locally.
- The app must reject unsupported file types and oversized files.
- When possible, the app must highlight the matched search text and show line/column context.
- The app must allow the user to open a result or reveal it in Finder on macOS.

## Non-Functional Requirements
- Local-first by default
- No required network connectivity for core features
- Deterministic summary generation for predictable behavior
- Safe path validation to prevent traversal outside trusted roots
- Reasonable scan performance for typical developer projects
- Storage backed by SQLite in app data directory

## Success Metrics
- Time to first useful summary after adding a workspace
- Time from app open to first useful “resume point”
- Percentage of searches that lead to a preview or file open
- Repeat usage across multiple workspaces
- Low failure rate on rescans and preview generation

## Risks
- Large repositories may produce slow scans or heavy indexes.
- Timestamp-based modified detection may miss edge cases compared to Git-aware change tracking.
- Deterministic summaries may feel too shallow without richer heuristics.
- Current OS handoff behavior is macOS-specific.

## Future Opportunities
- Git-aware change summaries
- Semantic search and symbol-aware indexing
- Better “resume my last task” heuristics
- User-defined notes pinned to a workspace
- Cross-platform open/reveal behavior
- Optional AI-assisted summaries layered on top of the local baseline

## Open Questions
- Should the summary stay fully deterministic, or should AI become an optional enhancement?
- Should “what changed” evolve into a dedicated diff view rather than just triggering a rescan?
- Should LOU track last-opened files and user actions to improve resume suggestions?
- What repository size should define the practical performance target for v1?
