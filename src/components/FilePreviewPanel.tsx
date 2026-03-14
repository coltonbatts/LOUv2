import { useEffect, useRef } from 'react'
import { formatBytes, formatDateTime } from '../lib/format'
import type { FilePreview } from '../types'

interface FilePreviewPanelProps {
  preview: FilePreview | null
  loading: boolean
  error: string | null
  hasResults: boolean
  isPinned: boolean
  onPin: () => void
}

export function FilePreviewPanel({ preview, loading, error, hasResults, isPinned, onPin }: FilePreviewPanelProps) {
  const matchRef = useRef<HTMLElement | null>(null)

  useEffect(() => {
    matchRef.current?.scrollIntoView({ block: 'center', behavior: 'smooth' })
  }, [preview?.absolutePath, preview?.matchContext?.startOffset, preview?.matchContext?.endOffset])

  const content = renderPreviewContent(preview)

  return (
    <aside className="preview-panel">
      <div className="section-heading">
        <div>
          <p className="workspace-label">Read result</p>
          <h2>File Preview</h2>
        </div>
        {preview ? (
          <div className="preview-actions">
            <span className="workspace-pill">
              {preview.contentKind === 'full' ? 'Full text' : 'Excerpt'}
            </span>
            <button className="secondary-button" onClick={onPin} type="button">
              {isPinned ? 'Unpin from tray' : 'Pin to tray'}
            </button>
          </div>
        ) : null}
      </div>

      {loading ? (
        <p className="summary-empty">Reading trusted file preview…</p>
      ) : error ? (
        <p className="summary-empty">{error}</p>
      ) : preview ? (
        <>
          <div className="preview-header">
            <h3>{preview.fileName}</h3>
            <p className="preview-path">{preview.relativePath}</p>
            <p className="preview-absolute-path">{preview.absolutePath}</p>
          </div>

          <dl className="preview-meta">
            <div>
              <dt>Modified</dt>
              <dd>{formatDateTime(preview.modifiedAt)}</dd>
            </div>
            <div>
              <dt>Size</dt>
              <dd>{formatBytes(preview.sizeBytes)}</dd>
            </div>
            <div>
              <dt>Workspace</dt>
              <dd>#{preview.workspaceId}</dd>
            </div>
          </dl>

          {preview.matchContext ? (
            <p className="preview-match-meta">
              Match near line {preview.matchContext.lineNumber}, column {preview.matchContext.columnNumber}
            </p>
          ) : null}

          <pre className="preview-copy">
            {content.before}
            {content.match ? (
              <mark className="preview-mark" ref={matchRef}>
                {content.match}
              </mark>
            ) : null}
            {content.after}
          </pre>
        </>
      ) : hasResults ? (
        <p className="summary-empty">Select a search result to inspect it locally before opening it externally.</p>
      ) : (
        <p className="summary-empty">Run a local search to preview matched files in place.</p>
      )}
    </aside>
  )
}

function renderPreviewContent(preview: FilePreview | null) {
  if (!preview) {
    return { before: '', match: '', after: '' }
  }

  const matchedText = preview.matchContext?.matchedText
  if (!matchedText) {
    return { before: preview.content, match: '', after: '' }
  }

  const matchIndex = preview.content.indexOf(matchedText)
  if (matchIndex === -1) {
    return { before: preview.content, match: '', after: '' }
  }

  return {
    before: preview.content.slice(0, matchIndex),
    match: preview.content.slice(matchIndex, matchIndex + matchedText.length),
    after: preview.content.slice(matchIndex + matchedText.length),
  }
}
