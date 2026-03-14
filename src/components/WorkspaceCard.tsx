import type { WorkspaceSnapshot } from '../types'
import { formatBytes, formatDateTime, formatRelativeTime } from '../lib/format'
import { WorkspaceHealthBadge } from './WorkspaceHealthBadge'

interface WorkspaceCardProps {
  workspace: WorkspaceSnapshot
  isActive: boolean
  onSelect: () => void
  onScan: () => void
  onClose?: () => void
  scanning?: boolean
}

export function WorkspaceCard({
  workspace,
  isActive,
  onSelect,
  onScan,
  onClose,
  scanning = false,
}: WorkspaceCardProps) {
  return (
    <article className={`workspace-card${isActive ? ' is-active' : ''}`}>
      <button className="workspace-card-hitbox" onClick={onSelect} type="button">
        <div className="workspace-heading" style={{ alignItems: 'flex-start' }}>
          <div>
            <div style={{ display: 'flex', gap: '8px', alignItems: 'center', marginBottom: '6px' }}>
              <p className="workspace-label" style={{ margin: 0 }}>Trusted workspace</p>
              <WorkspaceHealthBadge health={scanning ? 'scanning' : workspace.healthState} />
            </div>
            <h2 style={{ marginBottom: 0 }}>{workspace.name}</h2>
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'flex-end', gap: '8px' }}>
            {isActive && onClose ? (
              <button
                className="secondary-button"
                onClick={(e) => {
                  e.stopPropagation()
                  onClose()
                }}
                type="button"
                style={{ padding: '4px 10px', fontSize: '0.75rem' }}
              >
                Close View
              </button>
            ) : null}
            <span className="workspace-pill">{workspace.fileCount} files</span>
          </div>
        </div>

        <p className="workspace-path">{workspace.rootPath}</p>

        <dl className="workspace-meta">
          <div>
            <dt>Last scan</dt>
            <dd>{formatDateTime(workspace.lastScanAt)}</dd>
          </div>
          <div>
            <dt>Folders</dt>
            <dd>{workspace.dirCount}</dd>
          </div>
          <div>
            <dt>Recent activity</dt>
            <dd>{workspace.recentFiles[0] ? formatRelativeTime(workspace.recentFiles[0].modifiedAt) : 'No files found'}</dd>
          </div>
        </dl>
      </button>

      <div className="marker-row">
        {workspace.detectedMarkers.length > 0 ? (
          workspace.detectedMarkers.map((marker) => (
            <span className="marker-pill" key={marker}>
              {marker}
            </span>
          ))
        ) : (
          <span className="marker-empty">No root markers detected</span>
        )}
      </div>

      <div style={{ display: 'flex', gap: '16px', marginBottom: '20px', flexWrap: 'wrap' }}>
        <div style={{ flex: 1, padding: '16px', background: 'rgba(255, 255, 255, 0.5)', borderRadius: '12px', border: '1px solid var(--border)' }}>
          <h3 style={{ margin: '0 0 12px 0', fontSize: '0.85rem', color: 'var(--muted)', textTransform: 'uppercase', letterSpacing: '0.05em' }}>Recent scan history</h3>
          
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            {workspace.recentScanHistory.length > 0 ? (
              workspace.recentScanHistory.map((history, idx) => (
                <div key={idx} style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', fontSize: '0.85rem' }}>
                  <span style={{ color: 'var(--muted)', width: '100px' }}>{formatRelativeTime(history.scannedAt)}</span>
                  
                  {history.scanStatus === 'success' ? (
                    <div style={{ display: 'flex', gap: '8px', fontFamily: 'var(--mono)' }}>
                      <span style={{ color: 'var(--accent)' }}>+{history.changeCounts.added}</span>
                      <span style={{ color: 'var(--warning)' }}>-{history.changeCounts.removed}</span>
                      <span style={{ color: '#d97706' }}>~{history.changeCounts.modified}</span>
                    </div>
                  ) : (
                    <span style={{ color: 'var(--warning)' }}>Failed</span>
                  )}
                </div>
              ))
            ) : (
              <div style={{ fontSize: '0.85rem', color: 'var(--muted)' }}>No history available</div>
            )}
          </div>
        </div>

        {workspace.resumeSuggestion && (
          <div style={{ flex: 1, padding: '16px', background: 'var(--accent-soft)', borderRadius: '12px', border: '1px solid var(--border)' }}>
            <h3 style={{ margin: '0 0 12px 0', fontSize: '0.85rem', color: 'var(--accent-strong)', fontWeight: 600, textTransform: 'uppercase', letterSpacing: '0.05em' }}>Resume suggestion</h3>
            <div style={{ fontSize: '0.9rem', color: 'var(--ink)', whiteSpace: 'pre-wrap', lineHeight: '1.5' }}>
              {workspace.resumeSuggestion}
            </div>
          </div>
        )}
      </div>

      <div className="card-grid">
        <section>
          <div className="section-heading">
            <h3>Recent files</h3>
            <button className="link-button" disabled={scanning} onClick={onScan} type="button">
              {scanning ? 'Scanning…' : 'Rescan'}
            </button>
          </div>

          <ul className="list-block">
            {workspace.recentFiles.length > 0 ? (
              workspace.recentFiles.map((file) => (
                <li key={file.relativePath}>
                  <div>
                    <strong>{file.relativePath}</strong>
                    <span>{formatRelativeTime(file.modifiedAt)}</span>
                  </div>
                  <small>{formatBytes(file.sizeBytes)}</small>
                </li>
              ))
            ) : (
              <li className="empty-row">No recent files captured yet.</li>
            )}
          </ul>
        </section>

        <section>
          <div className="section-heading">
            <h3>File tree snapshot</h3>
            <span>{workspace.fileTree.length} nodes shown</span>
          </div>

          <ul className="tree-block">
            {workspace.fileTree.length > 0 ? (
              workspace.fileTree.map((node) => (
                <li key={node.relativePath} style={{ paddingLeft: `${node.depth * 16}px` }}>
                  <span className="tree-icon">{node.isDir ? '▸' : '•'}</span>
                  <span>{node.relativePath}</span>
                </li>
              ))
            ) : (
              <li className="empty-row">No file tree available yet.</li>
            )}
          </ul>
        </section>
      </div>
    </article>
  )
}
