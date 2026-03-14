import type { RefObject } from 'react'
import type { LocalProviderStatus } from '../types'

interface CommandBarProps {
  value: string
  onValueChange: (value: string) => void
  onSubmit: () => void
  onAddWorkspace: () => void
  onRescan?: () => void
  providerStatus: LocalProviderStatus | null
  inputRef?: RefObject<HTMLInputElement | null>
  disabled?: boolean
}

export function CommandBar({
  value,
  onValueChange,
  onSubmit,
  onAddWorkspace,
  onRescan,
  providerStatus,
  inputRef,
  disabled = false,
}: CommandBarProps) {
  const connectionLabel = providerStatus
    ? providerStatus.enabled
      ? providerStatus.healthy
        ? 'Healthy'
        : 'Offline'
      : 'Disabled'
    : 'Checking'

  return (
    <header className="command-shell">
      <div className="brand-block">
        <span className="eyebrow">LOU</span>
        <h1>Operator Workspace</h1>
      </div>

      <div className="command-bar" role="search">
        <button className="secondary-button" onClick={onAddWorkspace} type="button">
          Add Workspace
        </button>

        <div className="command-input-wrap">
          <input
            aria-label="Workspace search"
            className="command-input"
            disabled={disabled}
            onChange={(event) => onValueChange(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault()
                onSubmit()
              }
            }}
            placeholder="Search indexed files, symbols, or topics in the active workspace"
            ref={inputRef}
            value={value}
          />

          <div className="command-hint-row">
            <div className="command-actions">
              <button className="command-suggestion" disabled={disabled || !value.trim()} onClick={onSubmit} type="button">
                Search
              </button>
              <button className="secondary-button" disabled={disabled || !onRescan} onClick={onRescan} type="button">
                Rescan
              </button>
            </div>
            <div className="command-provider-status">
              <span className={`provider-pill provider-pill-${connectionLabel.toLowerCase()}`}>{connectionLabel}</span>
              <span className="command-status">
                {providerStatus?.selectedModelId ?? providerStatus?.configuredModelId ?? 'auto-select first available'}
              </span>
            </div>
          </div>
        </div>
      </div>
    </header>
  )
}
