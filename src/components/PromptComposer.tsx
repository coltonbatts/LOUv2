import type { LocalProviderStatus, WorkspaceSnapshot } from '../types'

interface PromptComposerProps {
  prompt: string
  onPromptChange: (value: string) => void
  workspace: WorkspaceSnapshot | null
  providerStatus: LocalProviderStatus | null
  packetLoading: boolean
  packetError: string | null
}

const QUICK_INTENTS = [
  'Explain the active area of this workspace.',
  'What changed since the last scan?',
  'Where should I look first for this task?',
  'Build a reading list for understanding this repo.',
]

export function PromptComposer({
  prompt,
  onPromptChange,
  workspace,
  providerStatus,
  packetLoading,
  packetError,
}: PromptComposerProps) {
  const statusLabel = providerStatus
    ? providerStatus.enabled
      ? providerStatus.healthy
        ? 'Healthy'
        : 'Offline'
      : 'Disabled'
    : 'Checking'

  return (
    <section className="composer-panel">
      <div className="section-heading">
        <div>
          <p className="workspace-label">Operator session</p>
          <h2>{workspace ? workspace.name : 'Select a workspace'}</h2>
        </div>
        <div className="composer-status">
          <span className={`provider-pill provider-pill-${statusLabel.toLowerCase()}`}>{statusLabel}</span>
          <span className="provider-meta">
            {providerStatus?.selectedModelId ?? providerStatus?.configuredModelId ?? 'auto-select first available'}
          </span>
        </div>
      </div>

      <p className="composer-copy">
        Shape the packet first. Search and preview files below, pin what matters, inspect the exact plain-text payload, then run that packet through the local runtime.
      </p>

      <label className="composer-field" htmlFor="workspace-prompt">
        Workspace question
      </label>
      <textarea
        className="composer-input"
        id="workspace-prompt"
        onChange={(event) => onPromptChange(event.target.value)}
        placeholder="Ask a concrete question about the active workspace."
        value={prompt}
      />

      <div className="intent-row">
        {QUICK_INTENTS.map((intent) => (
          <button className="secondary-button" key={intent} onClick={() => onPromptChange(intent)} type="button">
            {intent}
          </button>
        ))}
      </div>

      <div className="composer-footer">
        <span className="command-status">
          {packetLoading ? 'Rebuilding context packet…' : 'Packet updates automatically from prompt, search, preview, and pinned context.'}
        </span>
        {packetError ? <span className="provider-error">{packetError}</span> : null}
      </div>
    </section>
  )
}
