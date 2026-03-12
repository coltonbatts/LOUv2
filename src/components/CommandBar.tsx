import { useMemo } from 'react'
import type { RefObject } from 'react'

interface CommandBarProps {
  value: string
  onValueChange: (value: string) => void
  onSubmit: () => void
  onAddWorkspace: () => void
  inputRef?: RefObject<HTMLInputElement | null>
  disabled?: boolean
}

const AVAILABLE_ACTIONS = ['Summarize this workspace', 'what changed']

export function CommandBar({
  value,
  onValueChange,
  onSubmit,
  onAddWorkspace,
  inputRef,
  disabled = false,
}: CommandBarProps) {
  const matchedActions = useMemo(() => {
    const normalized = value.trim().toLowerCase()
    if (normalized.length === 0) return AVAILABLE_ACTIONS
    return AVAILABLE_ACTIONS.filter((action) => action.toLowerCase().startsWith(normalized))
  }, [value])

  const hasMatch = matchedActions.length > 0

  return (
    <header className="command-shell">
      <div className="brand-block">
        <span className="eyebrow">LOU</span>
        <h1>Trusted Workspace</h1>
      </div>

      <div className="command-bar" role="search">
        <button className="secondary-button" onClick={onAddWorkspace} type="button">
          Add Workspace
        </button>

        <div className="command-input-wrap">
          <input
            aria-label="Command bar"
            className="command-input"
            disabled={disabled}
            onChange={(event) => onValueChange(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault()
                onSubmit()
              }
            }}
            placeholder="Type “Summarize this workspace”"
            ref={inputRef}
            value={value}
          />

          <div className="command-hint-row">
            <div style={{ display: 'flex', gap: '8px' }}>
              {matchedActions.map((action) => (
                <button
                  className="command-suggestion"
                  disabled={disabled}
                  key={action}
                  onClick={() => {
                    onValueChange(action)
                    onSubmit()
                  }}
                  type="button"
                >
                  {action}
                </button>
              ))}
            </div>
            <span className={`command-status${hasMatch ? ' is-ready' : ''}`}>
              {disabled ? 'Add a workspace first' : hasMatch ? 'Press Enter to run' : 'Unknown command'}
            </span>
          </div>
        </div>
      </div>
    </header>
  )
}
