import { invoke } from '@tauri-apps/api/core'
import type {
  ContextPacket,
  FilePreview,
  LocalModelConfig,
  LocalModelInfo,
  LocalProviderStatus,
  OperatorMode,
  OperatorResponse,
  PinnedContextItemInput,
  WorkspaceSnapshot,
  WorkspaceSummary,
  SearchResult,
} from '../types'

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

export function listLocalModels() {
  return invoke<LocalModelInfo[]>('list_local_models')
}

export function testLocalProvider() {
  return invoke<LocalProviderStatus>('test_local_provider')
}

export function getLocalModelConfig() {
  return invoke<LocalModelConfig>('get_local_model_config')
}

export function saveLocalModelConfig(config: LocalModelConfig) {
  return invoke<LocalModelConfig>('save_local_model_config', { config })
}

export function searchWorkspace(workspaceId: number, query: string) {
  return invoke<SearchResult[]>('search_workspace', { workspaceId, query })
}

export function readFilePreview(path: string, searchQuery?: string) {
  return invoke<FilePreview>('read_file_preview', { path, searchQuery })
}

export function openPath(workspaceId: number, relativePath: string) {
  return invoke<void>('open_path', { workspaceId, relativePath })
}

export function revealInFinder(workspaceId: number, relativePath: string) {
  return invoke<void>('reveal_in_finder', { workspaceId, relativePath })
}

export function buildContextPacket(workspaceId: number, prompt: string, pinnedItems: PinnedContextItemInput[]) {
  return invoke<ContextPacket>('build_context_packet', { workspaceId, prompt, pinnedItems })
}

export function runOperatorPrompt(workspaceId: number, prompt: string, mode: OperatorMode, pinnedItems: PinnedContextItemInput[]) {
  return invoke<OperatorResponse>('run_operator_prompt', { workspaceId, prompt, mode, pinnedItems })
}
