import { useMemo } from 'react'

interface ModelResponseBlockProps {
  content: string
}

type ResponseSegment =
  | {
      kind: 'content'
      text: string
    }
  | {
      kind: 'reasoning'
      text: string
    }

const THINK_TAG_PATTERN = /<think>([\s\S]*?)<\/think>/gi

export function ModelResponseBlock({ content }: ModelResponseBlockProps) {
  const segments = useMemo(() => splitResponseSegments(content), [content])

  return (
    <div className="model-response">
      {segments.map((segment, index) =>
        segment.kind === 'reasoning' ? (
          <details className="reasoning-block" key={`reasoning-${index}`}>
            <summary className="reasoning-summary">
              <span>Reasoning</span>
              <span className="reasoning-summary-hint">Expand</span>
            </summary>
            <pre className="reasoning-copy">{segment.text}</pre>
          </details>
        ) : (
          <pre className="summary-copy" key={`content-${index}`}>
            {segment.text}
          </pre>
        ),
      )}
    </div>
  )
}

function splitResponseSegments(content: string): ResponseSegment[] {
  const segments: ResponseSegment[] = []
  let cursor = 0

  for (const match of content.matchAll(THINK_TAG_PATTERN)) {
    const start = match.index ?? 0
    const fullMatch = match[0]
    const reasoning = match[1] ?? ''

    pushContentSegment(segments, content.slice(cursor, start))
    pushReasoningSegment(segments, reasoning)
    cursor = start + fullMatch.length
  }

  pushContentSegment(segments, content.slice(cursor))

  return segments.length > 0 ? segments : [{ kind: 'content', text: content }]
}

function pushContentSegment(segments: ResponseSegment[], text: string) {
  const normalized = text.trim()
  if (!normalized) {
    return
  }

  segments.push({
    kind: 'content',
    text: normalized,
  })
}

function pushReasoningSegment(segments: ResponseSegment[], text: string) {
  const normalized = text.trim()
  if (!normalized) {
    return
  }

  segments.push({
    kind: 'reasoning',
    text: normalized,
  })
}
