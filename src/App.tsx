import { useEffect, useMemo, useRef, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import {
  addWorkspace,
  listWorkspaces,
  openPath,
  readFilePreview,
  revealInFinder,
  scanWorkspace,
  searchWorkspace,
  summarizeWorkspace,
  testLocalProvider,
} from './lib/api'
import { CommandBar } from './components/CommandBar'
import { FilePreviewPanel } from './components/FilePreviewPanel'
import { SummaryPanel } from './components/SummaryPanel'
import { WorkspaceCard } from './components/WorkspaceCard'
import { SearchResults } from './components/SearchResults'
import type {
  FilePreview,
  LocalProviderStatus,
  WorkspaceSnapshot,
  WorkspaceSummary,
  SearchResult,
} from './types'

function App() {
  const [workspaces, setWorkspaces] = useState<WorkspaceSnapshot[]>([])
  const [activeWorkspaceId, setActiveWorkspaceId] = useState<number | null>(null)
  const [commandValue, setCommandValue] = useState('')
  const [summary, setSummary] = useState<WorkspaceSummary | null>(null)
  const [providerStatus, setProviderStatus] = useState<LocalProviderStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [scanningId, setScanningId] = useState<number | null>(null)
  const [summarizing, setSummarizing] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [searchResults, setSearchResults] = useState<SearchResult[] | null>(null)
  const [searchQuery, setSearchQuery] = useState('')
  const [searching, setSearching] = useState(false)
  const [preview, setPreview] = useState<FilePreview | null>(null)
  const [previewLoading, setPreviewLoading] = useState(false)
  const [previewError, setPreviewError] = useState<string | null>(null)
  const [selectedPreviewPath, setSelectedPreviewPath] = useState<string | null>(null)
  const commandRef = useRef<HTMLInputElement | null>(null)

  useEffect(() => {
    void loadWorkspaces()
    void refreshProviderStatus()
  }, [])

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault()
        commandRef.current?.focus()
      }
    }

    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [])

  const activeWorkspace = useMemo(
    () => workspaces.find((workspace) => workspace.id === activeWorkspaceId) ?? null,
    [activeWorkspaceId, workspaces],
  )

  async function loadWorkspaces() {
    setLoading(true)
    setError(null)

    try {
      const nextWorkspaces = await listWorkspaces()
      setWorkspaces(nextWorkspaces)
      setActiveWorkspaceId((current) => current ?? nextWorkspaces[0]?.id ?? null)
    } catch (loadError) {
      setError(toErrorMessage(loadError))
    } finally {
      setLoading(false)
    }
  }

  async function refreshProviderStatus() {
    try {
      const nextStatus = await testLocalProvider()
      setProviderStatus(nextStatus)
    } catch {
      setProviderStatus(null)
    }
  }

  async function handleAddWorkspace() {
    setError(null)

    try {
      const selectedPath = await open({
        directory: true,
        multiple: false,
        title: 'Select a trusted workspace',
      })

      if (!selectedPath || Array.isArray(selectedPath)) {
        return
      }

      const workspace = await addWorkspace(selectedPath)

      setWorkspaces((current) => upsertWorkspace(current, workspace))
      setActiveWorkspaceId(workspace.id)
      setSummary(null)
      clearSearchView()
    } catch (addError) {
      setError(toErrorMessage(addError))
    }
  }

  async function handleScanWorkspace(workspaceId: number) {
    setScanningId(workspaceId)
    setError(null)

    try {
      const nextWorkspace = await scanWorkspace(workspaceId)
      setWorkspaces((current) => upsertWorkspace(current, nextWorkspace))
    } catch (scanError) {
      setError(toErrorMessage(scanError))
    } finally {
      setScanningId(null)
    }
  }

  async function handleRunCommand() {
    if (!activeWorkspace || !commandValue) {
      return
    }

      const normalized = commandValue.trim().toLowerCase()

    if ('what changed'.startsWith(normalized) && normalized.length > 0) {
      setCommandValue('what changed')
      await handleScanWorkspace(activeWorkspace.id)
      return
    }

    if (normalized.startsWith('find ')) {
      const query = commandValue.substring(5).trim()
      if (!query) {
        setError('Please provide a search query.')
        return
      }
      
      setSearchQuery(query)
      setSearching(true)
      setError(null)
      setSummary(null)
      setPreview(null)
      setPreviewError(null)
      setSelectedPreviewPath(null)
      
      try {
        const results = await searchWorkspace(activeWorkspace.id, query)
        setSearchResults(results)
        if (results.length > 0) {
          await loadPreview(results[0], activeWorkspace, query)
        }
      } catch (searchError) {
        setError(toErrorMessage(searchError))
        setSearchResults(null)
        setPreview(null)
      } finally {
        setSearching(false)
      }
      return
    }

    const isSummaryCommand = normalized.length === 0 || 'summarize this workspace'.startsWith(normalized)

    if (!isSummaryCommand) {
      setError('Unknown command string.')
      return
    }

    setSummarizing(true)
    setError(null)

    try {
      const nextSummary = await summarizeWorkspace(activeWorkspace.id)
      setSummary(nextSummary)
      clearSearchView()
      setCommandValue('Summarize this workspace')
    } catch (summaryError) {
      setError(toErrorMessage(summaryError))
    } finally {
      await refreshProviderStatus()
      setSummarizing(false)
    }
  }

  async function handlePreviewResult(result: SearchResult) {
    if (!activeWorkspace) return

    await loadPreview(result, activeWorkspace, searchQuery)
  }

  async function handleOpenResult(result: SearchResult) {
    if (!activeWorkspaceId) return
    try {
      await openPath(activeWorkspaceId, result.relativePath)
    } catch (err) {
      setError(toErrorMessage(err))
    }
  }

  async function handleRevealResult(result: SearchResult) {
    if (!activeWorkspaceId) return
    try {
      await revealInFinder(activeWorkspaceId, result.relativePath)
    } catch (err) {
      setError(toErrorMessage(err))
    }
  }

  async function loadPreview(result: SearchResult, workspace: WorkspaceSnapshot, query: string) {
    const absolutePath = joinWorkspacePath(workspace.rootPath, result.relativePath)

    setPreviewLoading(true)
    setPreviewError(null)
    setSelectedPreviewPath(result.relativePath)

    try {
      const nextPreview = await readFilePreview(absolutePath, query)
      setPreview(nextPreview)
    } catch (previewLoadError) {
      setPreview(null)
      setPreviewError(toErrorMessage(previewLoadError))
    } finally {
      setPreviewLoading(false)
    }
  }

  function clearSearchView() {
    setSearchResults(null)
    setPreview(null)
    setPreviewError(null)
    setSelectedPreviewPath(null)
  }

  return (
    <main className="app-shell">
      <CommandBar
        disabled={!activeWorkspace}
        inputRef={commandRef}
        onAddWorkspace={handleAddWorkspace}
        onSubmit={() => void handleRunCommand()}
        onValueChange={setCommandValue}
        value={commandValue}
      />

      {error ? <p className="error-banner">{error}</p> : null}

      {loading ? (
        <section className="empty-state">
          <p>Loading trusted workspaces…</p>
        </section>
      ) : workspaces.length === 0 ? (
        <section className="empty-state">
          <p className="workspace-label">No workspace selected</p>
          <h2>Add a trusted folder to create the first resume card.</h2>
          <button className="primary-button" onClick={handleAddWorkspace} type="button">
            Choose Workspace Folder
          </button>
        </section>
      ) : (
        <section className="content-grid">
          <div className="workspace-stack">
            {workspaces.map((workspace) => (
              <WorkspaceCard
                isActive={workspace.id === activeWorkspaceId}
                key={workspace.id}
                onScan={() => void handleScanWorkspace(workspace.id)}
                onSelect={() => {
                  setActiveWorkspaceId(workspace.id)
                  setSummary(null)
                  clearSearchView()
                }}
                scanning={scanningId === workspace.id}
                workspace={workspace}
              />
            ))}
          </div>

          {searchResults !== null || searching ? (
            <div className="search-stack">
              <SearchResults
                key={searchQuery}
                activeRelativePath={preview?.relativePath ?? selectedPreviewPath}
                loading={searching}
                query={searchQuery}
                results={searchResults ?? []}
                onOpen={handleOpenResult}
                onPreview={(result) => void handlePreviewResult(result)}
                onReveal={handleRevealResult}
              />
              <FilePreviewPanel
                error={previewError}
                hasResults={(searchResults?.length ?? 0) > 0}
                loading={previewLoading}
                preview={preview}
              />
            </div>
          ) : (
            <SummaryPanel loading={summarizing} providerStatus={providerStatus} summary={summary} />
          )}
        </section>
      )}
    </main>
  )
}

function upsertWorkspace(current: WorkspaceSnapshot[], nextWorkspace: WorkspaceSnapshot) {
  const otherWorkspaces = current.filter((workspace) => workspace.id !== nextWorkspace.id)
  return [nextWorkspace, ...otherWorkspaces].sort((left, right) => right.updatedAt - left.updatedAt)
}

function toErrorMessage(error: unknown) {
  if (error instanceof Error) {
    return error.message
  }

  return typeof error === 'string' ? error : 'Unknown error'
}

function joinWorkspacePath(rootPath: string, relativePath: string) {
  return rootPath.endsWith('/') ? `${rootPath}${relativePath}` : `${rootPath}/${relativePath}`
}

export default App
