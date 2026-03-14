import type { LocalProviderStatus, WorkspaceSummary } from '../types'
import { formatDateTime } from '../lib/format'
import { ModelResponseBlock } from './ModelResponseBlock'

interface SummaryPanelProps {
  summary: WorkspaceSummary | null
  providerStatus: LocalProviderStatus | null
  loading?: boolean
}

export function SummaryPanel({ summary, providerStatus, loading = false }: SummaryPanelProps) {
  const connectionLabel = providerStatus
    ? providerStatus.enabled
      ? providerStatus.healthy
        ? 'Connected'
        : 'Unavailable'
      : 'Disabled'
    : 'Checking'
  const summarySourceLabel = summary
    ? summary.source === 'local_model'
      ? 'local model'
      : summary.source === 'fallback_after_error'
        ? 'fallback'
        : 'deterministic'
    : null

  return (
    <aside className="summary-panel">
      <div className="section-heading">
        <div>
          <p className="workspace-label">Resume card output</p>
          <h2>Workspace Summary</h2>
        </div>
        {summarySourceLabel ? <span className="workspace-pill">{summarySourceLabel}</span> : null}
      </div>

      <div className="provider-status-card">
        <div className="provider-status-row">
          <span className={`provider-pill provider-pill-${connectionLabel.toLowerCase()}`}>{connectionLabel}</span>
          <span className="provider-meta">{providerStatus?.providerLabel ?? 'local-openai-compatible'}</span>
        </div>
        <p className="provider-detail">
          Model:{' '}
          <strong>{providerStatus?.selectedModelId ?? providerStatus?.configuredModelId ?? 'auto-select first available'}</strong>
        </p>
        <p className="provider-detail">Endpoint: {providerStatus?.baseUrl ?? 'loading'}</p>
        {providerStatus?.lastError ? <p className="provider-error">{providerStatus.lastError}</p> : null}
      </div>

      {loading ? (
        <p className="summary-empty">Generating workspace summary…</p>
      ) : summary ? (
        <>
          <p className="summary-meta">Generated {formatDateTime(summary.generatedAt)}</p>
          {summary.modelId ? <p className="summary-meta">Model {summary.modelId}</p> : null}
          {summary.fallbackReason ? <p className="provider-error">{summary.fallbackReason}</p> : null}
          <ModelResponseBlock content={summary.content} />
        </>
      ) : (
        <p className="summary-empty">
          Run <strong>Summarize this workspace</strong> to generate a local summary with deterministic fallback.
        </p>
      )}
    </aside>
  )
}
