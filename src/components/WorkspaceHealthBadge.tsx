import type { WorkspaceHealth } from '../types'

interface WorkspaceHealthBadgeProps {
  health: WorkspaceHealth
}

export function WorkspaceHealthBadge({ health }: WorkspaceHealthBadgeProps) {
  const getBadgeConfig = (health: WorkspaceHealth) => {
    switch (health) {
      case 'ready':
        return { label: 'Ready', bg: 'var(--accent-soft)', color: 'var(--accent-strong)', icon: '✓' }
      case 'scanning':
        return { label: 'Scanning...', bg: 'rgba(59, 130, 246, 0.12)', color: 'rgb(37, 99, 235)', icon: '⟳' }
      case 'stale':
        return { label: 'Stale', bg: '#fff7ed', color: '#9a3412', icon: '⏱' }
      case 'scan_failed':
        return { label: 'Failed', bg: 'rgba(139, 30, 63, 0.08)', color: 'var(--warning)', icon: '⚠' }
      case 'never_scanned':
      default:
        return { label: 'Never scanned', bg: 'rgba(0,0,0,0.04)', color: 'var(--muted)', icon: '−' }
    }
  }

  const config = getBadgeConfig(health)

  return (
    <span style={{
      display: 'inline-flex',
      alignItems: 'center',
      gap: '6px',
      padding: '4px 10px',
      borderRadius: '999px',
      backgroundColor: config.bg,
      color: config.color,
      fontSize: '0.75rem',
      fontWeight: 600,
      letterSpacing: '0.02em',
      textTransform: 'uppercase'
    }}>
      <span style={{ fontSize: '0.85rem' }}>{config.icon}</span>
      {config.label}
    </span>
  )
}
