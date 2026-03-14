import { formatDateTime } from '../lib/format'
import type { ContextPacket, ContextPacketItem } from '../types'

interface ContextTrayProps {
  packet: ContextPacket | null
  loading: boolean
  error: string | null
  onRemovePinnedItem: (itemId: string) => void
}

export function ContextTray({ packet, loading, error, onRemovePinnedItem }: ContextTrayProps) {
  return (
    <aside className="context-tray">
      <div className="section-heading">
        <div>
          <p className="workspace-label">What the model will see</p>
          <h2>Context Tray</h2>
        </div>
        {packet ? <span className="workspace-pill">{packet.items.length} items</span> : null}
      </div>

      {loading ? (
        <p className="summary-empty">Building packet from scan state, pinned search hits, and file previews…</p>
      ) : error ? (
        <p className="summary-empty">{error}</p>
      ) : packet ? (
        <>
          <div className="context-meta-grid">
            <div>
              <span>Mode</span>
              <strong>{packet.mode.replaceAll('_', ' ')}</strong>
            </div>
            <div>
              <span>Estimated input</span>
              <strong>{packet.estimatedTokens} tokens</strong>
            </div>
            <div>
              <span>Context budget</span>
              <strong>{packet.budget.contextTokens} tokens</strong>
            </div>
            <div>
              <span>Built</span>
              <strong>{formatDateTime(packet.createdAt)}</strong>
            </div>
          </div>

          <p className="context-truncation">{packet.truncationReport.summary}</p>

          <div className="context-item-list">
            {packet.items.map((item) => (
              <ContextTrayItem item={item} key={item.id} onRemovePinnedItem={onRemovePinnedItem} />
            ))}
          </div>

          <div className="packet-preview-block">
            <div className="section-heading">
              <h3>Rendered packet</h3>
              <span>{packet.prompt ? 'Prompt attached' : 'Prompt empty'}</span>
            </div>
            <pre className="packet-preview-copy">{packet.renderedText}</pre>
          </div>
        </>
      ) : (
        <p className="summary-empty">Choose a workspace to assemble the first local-model packet.</p>
      )}
    </aside>
  )
}

function ContextTrayItem({
  item,
  onRemovePinnedItem,
}: {
  item: ContextPacketItem
  onRemovePinnedItem: (itemId: string) => void
}) {
  return (
    <details className="context-item-card" open={item.autoAdded}>
      <summary className="context-item-summary">
        <div>
          <p className="context-item-kicker">{item.sourceType.replaceAll('_', ' ')}</p>
          <h3>{item.title}</h3>
          {item.path ? <p className="context-item-path">{item.path}</p> : null}
        </div>
        <div className="context-item-meta">
          {item.autoAdded ? <span className="marker-pill">Auto-added</span> : null}
          <span className="workspace-pill">{item.estimatedTokens} tok</span>
          {item.pinned ? (
            <button className="link-button" onClick={() => onRemovePinnedItem(item.id)} type="button">
              Remove
            </button>
          ) : null}
        </div>
      </summary>
      <pre className="context-item-snippet">{item.snippet}</pre>
    </details>
  )
}
