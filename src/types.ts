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
}

export interface SearchResult {
  relativePath: string
  snippet: string
  rank: number
}
