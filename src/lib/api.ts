import { invoke } from '@tauri-apps/api/core'
import type { WorkspaceSnapshot, WorkspaceSummary, SearchResult } from '../types'

export function addWorkspace(rootPath: string) {
  return invoke<WorkspaceSnapshot>('add_workspace', { rootPath })
}

export function listWorkspaces() {
  return invoke<WorkspaceSnapshot[]>('list_workspaces')
}

export function scanWorkspace(workspaceId: number) {
  return invoke<WorkspaceSnapshot>('scan_workspace', { workspaceId })
}

export function summarizeWorkspace(workspaceId: number) {
  return invoke<WorkspaceSummary>('summarize_workspace', { workspaceId })
}

export function searchWorkspace(workspaceId: number, query: string) {
  return invoke<SearchResult[]>('search_workspace', { workspaceId, query })
}

export function openPath(workspaceId: number, relativePath: string) {
  return invoke<void>('open_path', { workspaceId, relativePath })
}

export function revealInFinder(workspaceId: number, relativePath: string) {
  return invoke<void>('reveal_in_finder', { workspaceId, relativePath })
}
