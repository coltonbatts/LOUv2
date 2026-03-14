export type ProjectMarker = '.git' | 'package.json' | 'Cargo.toml' | 'pyproject.toml' | 'README.md'

export interface FileTreeNode {
  name: string
  relativePath: string
  depth: number
  isDir: boolean
}

export interface RecentFile {
  relativePath: string
  modifiedAt: number
  sizeBytes: number
}

export interface WorkspaceSnapshot {
  id: number
  name: string
  rootPath: string
  createdAt: number
  updatedAt: number
  lastScanAt: number | null
  detectedMarkers: ProjectMarker[]
  recentFiles: RecentFile[]
  fileTree: FileTreeNode[]
  fileCount: number
  dirCount: number
  addedFiles: string[]
  removedFiles: string[]
  modifiedFiles: string[]
  changeCounts: ChangeCounts
  resumeSuggestion: string | null
  healthState: WorkspaceHealth
  latestScanStatus: ScanStatus | null
  recentScanHistory: ScanHistoryItem[]
}

export type WorkspaceHealth = 'never_scanned' | 'ready' | 'scanning' | 'stale' | 'scan_failed'
export type ScanStatus = 'success' | 'failed'

export interface ScanHistoryItem {
  scannedAt: number
  fileCount: number
  dirCount: number
  changeCounts: ChangeCounts
  scanStatus: ScanStatus
}

export interface ChangeCounts {
  added: number
  removed: number
  modified: number
}

export interface WorkspaceSummary {
  workspaceId: number
  providerLabel: string
  generatedAt: number
  content: string
  source: SummarySource
  modelId: string | null
  fallbackReason: string | null
}

export type SummarySource = 'deterministic' | 'local_model' | 'fallback_after_error'

export type LocalApiFlavor = 'chat_completions' | 'responses'

export interface LocalModelConfig {
  enabled: boolean
  baseUrl: string
  modelId: string | null
  timeoutMs: number
  allowDeterministicFallback: boolean
  apiFlavor: LocalApiFlavor
  temperature: number
  topP: number
  topK: number
}

export interface LocalModelInfo {
  id: string
  ownedBy: string | null
}

export interface LocalProviderStatus {
  enabled: boolean
  healthy: boolean
  baseUrl: string
  configuredModelId: string | null
  selectedModelId: string | null
  timeoutMs: number
  allowDeterministicFallback: boolean
  apiFlavor: LocalApiFlavor
  configPath: string
  providerLabel: string
  availableModels: LocalModelInfo[]
  lastError: string | null
}

export interface SearchResult {
  relativePath: string
  snippet: string
  rank: number
}

export interface PreviewMatchContext {
  query: string
  matchedText: string
  lineNumber: number
  columnNumber: number
  startOffset: number
  endOffset: number
}

export type PreviewContentKind = 'full' | 'excerpt'

export interface FilePreview {
  absolutePath: string
  relativePath: string
  workspaceId: number
  fileName: string
  modifiedAt: number
  sizeBytes: number
  content: string
  contentKind: PreviewContentKind
  matchContext: PreviewMatchContext | null
}

export type ContextPacketMode = 'model_only' | 'context_assisted' | 'deterministic'

export type ContextSourceType =
  | 'workspace_summary'
  | 'scan_diff'
  | 'recent_file'
  | 'search_hit'
  | 'file_excerpt'
  | 'full_file'
  | 'note'

export interface ContextPacketBudget {
  targetInputTokens: number
  contextTokens: number
  systemTokens: number
  outputTokens: number
}

export interface TruncationReport {
  truncated: boolean
  summary: string
  omittedItems: string[]
}

export interface ContextPacketItem {
  id: string
  sourceType: ContextSourceType
  title: string
  path: string | null
  snippet: string
  charCount: number
  estimatedTokens: number
  priority: number
  included: boolean
  autoAdded: boolean
  pinned: boolean
}

export interface ContextPacket {
  packetId: string
  workspaceId: number
  prompt: string
  mode: ContextPacketMode
  items: ContextPacketItem[]
  budget: ContextPacketBudget
  estimatedTokens: number
  truncationReport: TruncationReport
  createdAt: number
  renderedText: string
}

export type OperatorResponseSource = 'local_model'
export type OperatorMode = 'answer_question' | 'generate_tags' | 'choose_tool_action'

export interface OperatorResponse {
  packet: ContextPacket
  providerLabel: string
  generatedAt: number
  content: string
  source: OperatorResponseSource
  modelId: string | null
}

export type PinnedContextItemInput =
  | {
      kind: 'search_hit'
      relativePath: string
      snippet: string
      query: string | null
    }
  | {
      kind: 'preview'
      relativePath: string
      query: string | null
    }
  | {
      kind: 'note'
      title: string
      content: string
    }
