import { formatDateTime } from '../lib/format'
import { ModelResponseBlock } from './ModelResponseBlock'
import type { LocalModelConfig, LocalProviderStatus, OperatorMode, OperatorResponse } from '../types'

interface OperatorRunPanelProps {
  config: LocalModelConfig | null
  configDirty: boolean
  providerStatus: LocalProviderStatus | null
  output: OperatorResponse | null
  outputError: string | null
  saving: boolean
  running: boolean
  runDisabled: boolean
  mode: OperatorMode
  onModeChange: (next: OperatorMode) => void
  onConfigChange: (next: LocalModelConfig) => void
  onApplyLlamaPreset: () => void
  onApplyLiquidAiPreset: () => void
  onRefreshProvider: () => void
  onSaveConfig: () => void
  onRun: () => void
}

export function OperatorRunPanel({
  config,
  configDirty,
  providerStatus,
  output,
  outputError,
  saving,
  running,
  runDisabled,
  mode,
  onModeChange,
  onConfigChange,
  onApplyLlamaPreset,
  onApplyLiquidAiPreset,
  onRefreshProvider,
  onSaveConfig,
  onRun,
}: OperatorRunPanelProps) {
  const connectionLabel = providerStatus
    ? providerStatus.enabled
      ? providerStatus.healthy
        ? 'Healthy'
        : 'Offline'
      : 'Disabled'
    : 'Checking'

  return (
    <section className="runtime-panel">
      <div className="section-heading">
        <div>
          <p className="workspace-label">Local runtime</p>
          <h2>Model Console</h2>
        </div>
        <div className="composer-status">
          <span className={`provider-pill provider-pill-${connectionLabel.toLowerCase()}`}>{connectionLabel}</span>
          <span className="provider-meta">{providerStatus?.providerLabel ?? 'local-openai-compatible'}</span>
        </div>
      </div>

      <p className="composer-copy">
        Point the app at a local OpenAI-compatible runtime such as the LiquidAI MLX server or <code>llama-server</code>, then run the exact packet shown in the tray.
      </p>

      {config ? (
        <>
          <div className="runtime-grid">
            <label className="runtime-field">
              <span>Base URL</span>
              <input
                className="runtime-input"
                onChange={(event) => onConfigChange({ ...config, baseUrl: event.target.value })}
                placeholder="http://localhost:8080/v1"
                type="text"
                value={config.baseUrl}
              />
            </label>

            <label className="runtime-field">
              <span>Model ID</span>
              <input
                className="runtime-input"
                onChange={(event) =>
                  onConfigChange({
                    ...config,
                    modelId: event.target.value.trim() ? event.target.value : null,
                  })
                }
                placeholder="Leave blank to auto-select the first model"
                type="text"
                value={config.modelId ?? ''}
              />
            </label>

            <label className="runtime-field">
              <span>API flavor</span>
              <select
                className="runtime-input"
                onChange={(event) =>
                  onConfigChange({
                    ...config,
                    apiFlavor: event.target.value as LocalModelConfig['apiFlavor'],
                  })
                }
                value={config.apiFlavor}
              >
                <option value="chat_completions">chat_completions</option>
                <option value="responses">responses</option>
              </select>
            </label>

            <label className="runtime-field">
              <span>Timeout (ms)</span>
              <input
                className="runtime-input"
                min={1000}
                onChange={(event) =>
                  onConfigChange({
                    ...config,
                    timeoutMs: Number.parseInt(event.target.value, 10) || config.timeoutMs,
                  })
                }
                step={500}
                type="number"
                value={config.timeoutMs}
              />
            </label>

            <label className="runtime-field">
              <span>Temperature</span>
              <input
                className="runtime-input"
                max={2}
                min={0}
                onChange={(event) => {
                  const nextTemperature = Number.parseFloat(event.target.value)
                  onConfigChange({
                    ...config,
                    temperature: Number.isNaN(nextTemperature) ? config.temperature : nextTemperature,
                  })
                }}
                step={0.1}
                type="number"
                value={config.temperature}
              />
            </label>

            <label className="runtime-field">
              <span>Top-P</span>
              <input
                className="runtime-input"
                max={1}
                min={0.01}
                onChange={(event) => {
                  const nextTopP = Number.parseFloat(event.target.value)
                  onConfigChange({
                    ...config,
                    topP: Number.isNaN(nextTopP) ? config.topP : nextTopP,
                  })
                }}
                step={0.05}
                type="number"
                value={config.topP}
              />
            </label>

            <label className="runtime-field">
              <span>Top-K</span>
              <input
                className="runtime-input"
                min={0}
                onChange={(event) => {
                  const nextTopK = Number.parseInt(event.target.value, 10)
                  onConfigChange({
                    ...config,
                    topK: Number.isNaN(nextTopK) ? config.topK : nextTopK,
                  })
                }}
                step={1}
                type="number"
                value={config.topK}
              />
            </label>
          </div>

          <div className="runtime-toggle-row">
            <label className="runtime-toggle">
              <input
                checked={config.enabled}
                onChange={(event) => onConfigChange({ ...config, enabled: event.target.checked })}
                type="checkbox"
              />
              <span>Enable local runtime</span>
            </label>

            <label className="runtime-toggle">
              <input
                checked={config.allowDeterministicFallback}
                onChange={(event) =>
                  onConfigChange({
                    ...config,
                    allowDeterministicFallback: event.target.checked,
                  })
                }
                type="checkbox"
              />
              <span>Allow deterministic summary fallback</span>
            </label>
          </div>

          <div className="runtime-actions" style={{ justifyContent: 'space-between' }}>
            <label className="runtime-field" style={{ flexDirection: 'row', alignItems: 'center', gap: '10px' }}>
              <span style={{ whiteSpace: 'nowrap' }}>Execution Mode:</span>
              <select
                className="runtime-input"
                onChange={(event) => onModeChange(event.target.value as OperatorMode)}
                value={mode}
              >
                <option value="answer_question">Answer Question</option>
                <option value="generate_tags">Generate Tags</option>
                <option value="choose_tool_action">Choose Tool Action</option>
              </select>
            </label>

            <div style={{ display: 'flex', gap: '10px', flexWrap: 'wrap' }}>
              <button className="secondary-button" onClick={onApplyLiquidAiPreset} type="button">
                Use LiquidAI preset
              </button>
              <button className="secondary-button" onClick={onApplyLlamaPreset} type="button">
                Use llama.cpp preset
              </button>
              <button className="secondary-button" onClick={onRefreshProvider} type="button">
                Refresh status
              </button>
              <button className="primary-button" disabled={saving || !configDirty} onClick={onSaveConfig} type="button">
                {saving ? 'Saving…' : 'Save runtime'}
              </button>
              <button className="primary-button" disabled={runDisabled || running} onClick={onRun} type="button">
                {running ? 'Running packet…' : 'Run packet'}
              </button>
            </div>
          </div>
        </>
      ) : (
        <p className="summary-empty">Loading runtime settings…</p>
      )}

      <div className="provider-status-card">
        <p className="provider-detail">
          Active model:{' '}
          <strong>{providerStatus?.selectedModelId ?? providerStatus?.configuredModelId ?? 'auto-select first available'}</strong>
        </p>
        <p className="provider-detail">Endpoint: {providerStatus?.baseUrl ?? 'not loaded yet'}</p>
        <p className="provider-detail">Visible models: {providerStatus?.availableModels.length ?? 0}</p>
        {providerStatus?.lastError ? <p className="provider-error">{providerStatus.lastError}</p> : null}
      </div>

      <div className="runtime-output">
        <div className="section-heading">
          <h3>Last model response</h3>
          {output ? <span className="workspace-pill">{output.source.replaceAll('_', ' ')}</span> : null}
        </div>

        {outputError ? <p className="provider-error">{outputError}</p> : null}

        {output ? (
          <>
            <p className="summary-meta">Generated {formatDateTime(output.generatedAt)}</p>
            {output.modelId ? <p className="summary-meta">Model {output.modelId}</p> : null}
            <ModelResponseBlock content={output.content} />
          </>
        ) : (
          <p className="summary-empty">Run the packet to verify the local runtime path end to end.</p>
        )}
      </div>
    </section>
  )
}
