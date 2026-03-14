import { useDeferredValue, useEffect, useMemo, useRef, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import {
  addWorkspace,
  buildContextPacket,
  getLocalModelConfig,
  listWorkspaces,
  openPath,
  readFilePreview,
  revealInFinder,
  runOperatorPrompt,
  scanWorkspace,
  saveLocalModelConfig,
  searchWorkspace,
  testLocalProvider,
} from './lib/api'
import { CommandBar } from './components/CommandBar'
import { ContextTray } from './components/ContextTray'
import { FilePreviewPanel } from './components/FilePreviewPanel'
import { OperatorRunPanel } from './components/OperatorRunPanel'
import { PromptComposer } from './components/PromptComposer'
import { WorkspaceCard } from './components/WorkspaceCard'
import { SearchResults } from './components/SearchResults'
import type {
  ContextPacket,
  FilePreview,
  LocalModelConfig,
  LocalProviderStatus,
  OperatorMode,
  OperatorResponse,
  PinnedContextItemInput,
  SearchResult,
  WorkspaceSnapshot,
} from './types'

const LIQUIDAI_PRESET = {
  enabled: true,
  baseUrl: 'http://localhost:8080/v1',
  modelId: 'LiquidAI/LFM2.5-1.2B-Thinking-MLX-4bit',
  timeoutMs: 15000,
  allowDeterministicFallback: true,
  apiFlavor: 'chat_completions' as const,
  temperature: 0.1,
  topP: 0.1,
  topK: 50,
}

const LLAMA_CPP_PRESET = {
  enabled: true,
  baseUrl: 'http://localhost:8080/v1',
  timeoutMs: 15000,
  allowDeterministicFallback: true,
  apiFlavor: 'chat_completions' as const,
  temperature: 0,
  topP: 1,
  topK: 0,
}

function App() {
  const [workspaces, setWorkspaces] = useState<WorkspaceSnapshot[]>([])
  const [activeWorkspaceId, setActiveWorkspaceId] = useState<number | null>(null)
  const [searchValue, setSearchValue] = useState('')
  const [promptValue, setPromptValue] = useState('')
  const [modelConfig, setModelConfig] = useState<LocalModelConfig | null>(null)
  const [savedModelConfig, setSavedModelConfig] = useState<LocalModelConfig | null>(null)
  const [providerStatus, setProviderStatus] = useState<LocalProviderStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [scanningId, setScanningId] = useState<number | null>(null)
  const [savingConfig, setSavingConfig] = useState(false)
  const [runningPrompt, setRunningPrompt] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [searchResults, setSearchResults] = useState<SearchResult[] | null>(null)
  const [searchQuery, setSearchQuery] = useState('')
  const [searching, setSearching] = useState(false)
  const [preview, setPreview] = useState<FilePreview | null>(null)
  const [previewLoading, setPreviewLoading] = useState(false)
  const [previewError, setPreviewError] = useState<string | null>(null)
  const [selectedPreviewPath, setSelectedPreviewPath] = useState<string | null>(null)
  const [packet, setPacket] = useState<ContextPacket | null>(null)
  const [packetLoading, setPacketLoading] = useState(false)
  const [packetError, setPacketError] = useState<string | null>(null)
  const [pinnedItems, setPinnedItems] = useState<PinnedContextItemInput[]>([])
  const [operatorMode, setOperatorMode] = useState<OperatorMode>('answer_question')
  const [operatorOutput, setOperatorOutput] = useState<OperatorResponse | null>(null)
  const [operatorError, setOperatorError] = useState<string | null>(null)
  const commandRef = useRef<HTMLInputElement | null>(null)
  const packetBuildId = useRef(0)
  const deferredPromptValue = useDeferredValue(promptValue)

  useEffect(() => {
    void loadWorkspaces()
    void loadModelConfig()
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

  const pinnedItemKeys = useMemo(() => new Set(pinnedItems.map(toPinnedItemKey)), [pinnedItems])
  const configDirty = useMemo(() => JSON.stringify(modelConfig) !== JSON.stringify(savedModelConfig), [modelConfig, savedModelConfig])

  useEffect(() => {
    if (!activeWorkspaceId) {
      return
    }

    void refreshProviderStatus()
  }, [activeWorkspaceId])

  useEffect(() => {
    if (!activeWorkspace) {
      setPacket(null)
      setPacketError(null)
      setPacketLoading(false)
      return
    }

    const currentBuildId = packetBuildId.current + 1
    packetBuildId.current = currentBuildId
    setPacketLoading(true)
    setPacketError(null)
    setOperatorError(null)

    const timeoutId = window.setTimeout(() => {
      void (async () => {
        try {
          const nextPacket = await buildContextPacket(activeWorkspace.id, deferredPromptValue, pinnedItems)
          if (packetBuildId.current !== currentBuildId) {
            return
          }
          setPacket(nextPacket)
        } catch (packetBuildError) {
          if (packetBuildId.current !== currentBuildId) {
            return
          }
          setPacketError(toErrorMessage(packetBuildError))
        } finally {
          if (packetBuildId.current === currentBuildId) {
            setPacketLoading(false)
          }
        }
      })()
    }, 160)

    return () => window.clearTimeout(timeoutId)
  }, [activeWorkspace, deferredPromptValue, pinnedItems])

  async function loadWorkspaces() {
    setLoading(true)
    setError(null)

    try {
      const nextWorkspaces = await listWorkspaces()
      setWorkspaces(nextWorkspaces)
      setActiveWorkspaceId((current) => (nextWorkspaces.some(w => w.id === current) ? current : null))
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

  async function loadModelConfig() {
    try {
      const nextConfig = await getLocalModelConfig()
      setModelConfig(nextConfig)
      setSavedModelConfig(nextConfig)
    } catch (configError) {
      setError(toErrorMessage(configError))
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
      switchWorkspace(workspace.id)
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

  async function handleSearchWorkspace() {
    if (!activeWorkspace) {
      return
    }

    const query = searchValue.trim()
    if (!query) {
      clearSearchView()
      setSearchQuery('')
      return
    }

    setSearchQuery(query)
    setSearching(true)
    setError(null)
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
  }

  async function handlePreviewResult(result: SearchResult) {
    if (!activeWorkspace) {
      return
    }

    await loadPreview(result, activeWorkspace, searchQuery)
  }

  async function handleOpenResult(result: SearchResult) {
    if (!activeWorkspaceId) {
      return
    }

    try {
      await openPath(activeWorkspaceId, result.relativePath)
    } catch (openError) {
      setError(toErrorMessage(openError))
    }
  }

  async function handleRevealResult(result: SearchResult) {
    if (!activeWorkspaceId) {
      return
    }

    try {
      await revealInFinder(activeWorkspaceId, result.relativePath)
    } catch (revealError) {
      setError(toErrorMessage(revealError))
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

  function switchWorkspace(workspaceId: number | null) {
    setActiveWorkspaceId(workspaceId)
    setSearchValue('')
    setSearchQuery('')
    setPromptValue('')
    setPinnedItems([])
    setPacket(null)
    setOperatorOutput(null)
    setOperatorError(null)
    clearSearchView()
  }

  function togglePinnedSearchResult(result: SearchResult) {
    const nextItem: PinnedContextItemInput = {
      kind: 'search_hit',
      relativePath: result.relativePath,
      snippet: result.snippet,
      query: searchQuery || null,
    }

    togglePinnedItem(nextItem)
  }

  function togglePinnedPreview() {
    if (!preview) {
      return
    }

    togglePinnedItem({
      kind: 'preview',
      relativePath: preview.relativePath,
      query: preview.matchContext?.query ?? searchQuery ?? null,
    })
  }

  function togglePinnedItem(nextItem: PinnedContextItemInput) {
    const nextKey = toPinnedItemKey(nextItem)
    setPinnedItems((current) =>
      current.some((item) => toPinnedItemKey(item) === nextKey)
        ? current.filter((item) => toPinnedItemKey(item) !== nextKey)
        : [...current, nextItem],
    )
  }

  function handleRemovePinnedItem(itemId: string) {
    setPinnedItems((current) => current.filter((item) => toPinnedItemKey(item) !== itemId))
  }

  function applyLlamaPreset() {
    setModelConfig((current) =>
      current
        ? {
            ...current,
            ...LLAMA_CPP_PRESET,
            modelId: current.modelId,
          }
        : current,
    )
  }

  function applyLiquidAiPreset() {
    setModelConfig((current) =>
      current
        ? {
            ...current,
            ...LIQUIDAI_PRESET,
          }
        : current,
    )
  }

  async function handleSaveModelConfig() {
    if (!modelConfig) {
      return
    }

    setSavingConfig(true)
    setOperatorError(null)

    try {
      const nextConfig = await saveLocalModelConfig(modelConfig)
      setModelConfig(nextConfig)
      setSavedModelConfig(nextConfig)
      await refreshProviderStatus()
    } catch (saveError) {
      setOperatorError(toErrorMessage(saveError))
    } finally {
      setSavingConfig(false)
    }
  }

  async function handleRunOperatorPrompt() {
    if (!activeWorkspace) {
      return
    }

    const trimmedPrompt = promptValue.trim()
    if (!trimmedPrompt) {
      setOperatorError('Add a concrete workspace question before running the packet.')
      return
    }

    setRunningPrompt(true)
    setOperatorError(null)

    try {
      const response = await runOperatorPrompt(activeWorkspace.id, trimmedPrompt, operatorMode, pinnedItems)
      setOperatorOutput(response)
      setPacket(response.packet)
      await refreshProviderStatus()
    } catch (runError) {
      setOperatorError(toErrorMessage(runError))
    } finally {
      setRunningPrompt(false)
    }
  }

  const activePreviewPinned = preview
    ? pinnedItemKeys.has(
        toPinnedItemKey({
          kind: 'preview',
          relativePath: preview.relativePath,
          query: preview.matchContext?.query ?? searchQuery ?? null,
        }),
      )
    : false

  return (
    <main className="app-shell">
      {activeWorkspace && (
        <CommandBar
          disabled={false}
          inputRef={commandRef}
          onAddWorkspace={handleAddWorkspace}
          onRescan={() => void handleScanWorkspace(activeWorkspace.id)}
          onSubmit={() => void handleSearchWorkspace()}
          onValueChange={setSearchValue}
          providerStatus={providerStatus}
          value={searchValue}
        />
      )}

      {error ? <p className="error-banner">{error}</p> : null}

      {loading ? (
        <section className="empty-state">
          <p>Loading trusted workspaces…</p>
        </section>
      ) : !activeWorkspace ? (
        <section className="home-screen" style={{ padding: '40px', maxWidth: '1400px', margin: '0 auto', width: '100%', display: 'flex', flexDirection: 'column', flex: 1 }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '48px', paddingTop: '20px' }}>
            <div>
              <p className="workspace-label" style={{ margin: 0 }}>LOU</p>
              <h1 style={{ fontSize: '2.5rem', margin: '4px 0 0 0', fontWeight: 600, color: 'var(--ink)' }}>Operator Workspaces</h1>
            </div>
            <button className="primary-button" onClick={handleAddWorkspace} type="button">
              Add Trusted Workspace
            </button>
          </div>

          {workspaces.length === 0 ? (
            <div className="empty-state" style={{ flex: 1, minHeight: '50vh', background: 'var(--panel)', border: '1px solid var(--border)', borderRadius: '24px' }}>
              <p className="workspace-label">No workspaces found</p>
              <h2 style={{ marginTop: '12px', marginBottom: '24px' }}>Add a trusted folder to start an operator workspace.</h2>
              <button className="primary-button" onClick={handleAddWorkspace} type="button">
                Choose Workspace Folder
              </button>
            </div>
          ) : (
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(400px, 1fr))', gap: '24px', alignItems: 'start' }}>
              {workspaces.map((workspace) => (
                <WorkspaceCard
                  isActive={false}
                  key={workspace.id}
                  onScan={() => void handleScanWorkspace(workspace.id)}
                  onSelect={() => switchWorkspace(workspace.id)}
                  scanning={scanningId === workspace.id}
                  workspace={workspace}
                />
              ))}
            </div>
          )}
        </section>
      ) : (
        <section className="content-grid">
          <div className="workspace-stack">
            <WorkspaceCard
              isActive={true}
              key={activeWorkspace.id}
              onClose={() => switchWorkspace(null)}
              onScan={() => void handleScanWorkspace(activeWorkspace.id)}
              onSelect={() => {}}
              scanning={scanningId === activeWorkspace.id}
              workspace={activeWorkspace}
            />
          </div>

          <div className="operator-column">
            <PromptComposer
              onPromptChange={setPromptValue}
              packetError={packetError}
              packetLoading={packetLoading}
              prompt={promptValue}
              providerStatus={providerStatus}
              workspace={activeWorkspace}
            />

            {searchResults !== null || searching || preview ? (
              <div className="operator-acquisition-grid">
                <SearchResults
                  activeRelativePath={preview?.relativePath ?? selectedPreviewPath}
                  isPinned={(result) =>
                    pinnedItemKeys.has(
                      toPinnedItemKey({
                        kind: 'search_hit',
                        relativePath: result.relativePath,
                        snippet: result.snippet,
                        query: searchQuery || null,
                      }),
                    )
                  }
                  loading={searching}
                  onOpen={handleOpenResult}
                  onPin={togglePinnedSearchResult}
                  onPreview={(result) => void handlePreviewResult(result)}
                  onReveal={handleRevealResult}
                  query={searchQuery}
                  results={searchResults ?? []}
                />
                <FilePreviewPanel
                  error={previewError}
                  hasResults={(searchResults?.length ?? 0) > 0}
                  isPinned={activePreviewPinned}
                  loading={previewLoading}
                  onPin={togglePinnedPreview}
                  preview={preview}
                />
              </div>
            ) : (
              <section className="acquisition-placeholder">
                <p className="workspace-label">Context acquisition</p>
                <h2>Search the workspace, preview files, and pin the pieces you want in the packet.</h2>
                <p>
                  Auto-included packet items already cover the workspace snapshot and recent changes. Search narrows the active area; preview turns a hit into inspectable context.
                </p>
              </section>
            )}

            <OperatorRunPanel
              config={modelConfig}
              configDirty={configDirty}
              mode={operatorMode}
              onApplyLlamaPreset={applyLlamaPreset}
              onApplyLiquidAiPreset={applyLiquidAiPreset}
              onConfigChange={(next) => setModelConfig(next)}
              onModeChange={setOperatorMode}
              onRefreshProvider={() => void refreshProviderStatus()}
              onRun={() => void handleRunOperatorPrompt()}
              onSaveConfig={() => void handleSaveModelConfig()}
              output={operatorOutput}
              outputError={operatorError}
              providerStatus={providerStatus}
              runDisabled={!activeWorkspace || !packet || packetLoading}
              running={runningPrompt}
              saving={savingConfig}
            />
          </div>

          <ContextTray
            error={packetError}
            loading={packetLoading}
            onRemovePinnedItem={handleRemovePinnedItem}
            packet={packet}
          />
        </section>
      )}
    </main>
  )
}

function upsertWorkspace(current: WorkspaceSnapshot[], nextWorkspace: WorkspaceSnapshot) {
  const otherWorkspaces = current.filter((workspace) => workspace.id !== nextWorkspace.id)
  return [nextWorkspace, ...otherWorkspaces].sort((left, right) => right.updatedAt - left.updatedAt)
}

function toPinnedItemKey(item: PinnedContextItemInput) {
  switch (item.kind) {
    case 'search_hit':
      return `search_hit:${item.relativePath}:${item.query ?? ''}`
    case 'preview':
      return `preview:${item.relativePath}:${item.query ?? ''}`
    case 'note':
      return `note:${item.title}`
  }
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
