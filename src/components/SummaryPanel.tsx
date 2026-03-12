import type { WorkspaceSummary } from '../types'
import { formatDateTime } from '../lib/format'

interface SummaryPanelProps {
  summary: WorkspaceSummary | null
  loading?: boolean
}

export function SummaryPanel({ summary, loading = false }: SummaryPanelProps) {
  return (
    <aside className="summary-panel">
      <div className="section-heading">
        <div>
          <p className="workspace-label">Resume card output</p>
          <h2>Workspace Summary</h2>
        </div>
        {summary ? <span className="workspace-pill">{summary.providerLabel}</span> : null}
      </div>

      {loading ? (
        <p className="summary-empty">Generating deterministic summary…</p>
      ) : summary ? (
        <>
          <p className="summary-meta">Generated {formatDateTime(summary.generatedAt)}</p>
          <pre className="summary-copy">{summary.content}</pre>
        </>
      ) : (
        <p className="summary-empty">
          Run <strong>Summarize this workspace</strong> to generate a deterministic local resume card summary.
        </p>
      )}
    </aside>
  )
}
