export function formatDateTime(timestamp: number | null) {
  if (!timestamp) {
    return 'Not scanned yet'
  }

  return new Intl.DateTimeFormat(undefined, {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(new Date(timestamp * 1000))
}

export function formatRelativeTime(timestamp: number) {
  const diffSeconds = Math.round(timestamp - Date.now() / 1000)
  const absSeconds = Math.abs(diffSeconds)

  if (absSeconds < 60) {
    return diffSeconds >= 0 ? 'in a few seconds' : 'just now'
  }

  const formatter = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' })

  if (absSeconds < 3600) {
    return formatter.format(Math.round(diffSeconds / 60), 'minute')
  }

  if (absSeconds < 86_400) {
    return formatter.format(Math.round(diffSeconds / 3600), 'hour')
  }

  return formatter.format(Math.round(diffSeconds / 86_400), 'day')
}

export function formatBytes(sizeBytes: number) {
  if (sizeBytes < 1024) {
    return `${sizeBytes} B`
  }

  const units = ['KB', 'MB', 'GB']
  let value = sizeBytes / 1024
  let unitIndex = 0

  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024
    unitIndex += 1
  }

  return `${value.toFixed(value >= 10 ? 0 : 1)} ${units[unitIndex]}`
}
