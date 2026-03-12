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
