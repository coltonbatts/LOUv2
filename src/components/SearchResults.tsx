import { useEffect, useState } from 'react'
import type { SearchResult } from '../types'

interface SearchResultsProps {
  loading: boolean
  results: SearchResult[]
  query: string
  activeRelativePath: string | null
  isPinned: (result: SearchResult) => boolean
  onPreview: (result: SearchResult) => void
  onOpen: (result: SearchResult) => void
  onPin: (result: SearchResult) => void
  onReveal: (result: SearchResult) => void
}

export function SearchResults({
  loading,
  results,
  query,
  activeRelativePath,
  isPinned,
  onPreview,
  onOpen,
  onPin,
  onReveal,
}: SearchResultsProps) {
  const [selectedIndex, setSelectedIndex] = useState(0)

  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if (results.length === 0) return

      if (e.key === 'ArrowDown') {
        e.preventDefault()
        setSelectedIndex((prev) => Math.min(prev + 1, results.length - 1))
      } else if (e.key === 'ArrowUp') {
        e.preventDefault()
        setSelectedIndex((prev) => Math.max(prev - 1, 0))
      } else if (e.key === 'Enter') {
        e.preventDefault()
        if (selectedIndex >= 0 && selectedIndex < results.length) {
          onPreview(results[selectedIndex])
        }
      }
    }

    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [results, selectedIndex, onPreview])

  async function handleCopyPath(result: SearchResult, e: React.MouseEvent) {
    e.stopPropagation()
    try {
      await navigator.clipboard.writeText(result.relativePath)
    } catch (err) {
      console.error('Failed to copy path', err)
    }
  }
  if (loading) {
    return (
      <section className="search-results-panel">
        <header className="panel-header">
          <h3>Searching for &quot;{query}&quot;…</h3>
        </header>
        <div className="panel-content empty">
          <p>Running local lexical search…</p>
        </div>
      </section>
    )
  }

  return (
    <section className="search-results-panel">
      <header className="panel-header">
        <h3>Results for &quot;{query}&quot;</h3>
      </header>
      
      <div className="panel-content">
        {results.length === 0 ? (
          <div className="empty">
            <p>No matching files found.</p>
          </div>
        ) : (
          <ul className="search-list">
            {results.map((result, idx) => (
                <li 
                  key={`${result.relativePath}-${idx}`} 
                  className={`search-item ${idx === selectedIndex || result.relativePath === activeRelativePath ? 'is-selected' : ''}`}
                  onClick={() => onPreview(result)}
                  onMouseEnter={() => setSelectedIndex(idx)}
                >
                  <div className="search-item-header">
                    <div className="search-item-path">{result.relativePath}</div>
                    <div className="search-item-actions">
                      <button
                        className="action-button"
                        onClick={(e) => { e.stopPropagation(); onOpen(result) }}
                        type="button"
                      >
                        Open
                      </button>
                      <button 
                        className="action-button" 
                        onClick={(e) => { e.stopPropagation(); onReveal(result); }}
                        type="button"
                      >
                        Reveal
                      </button>
                      <button
                        className="action-button"
                        onClick={(e) => { e.stopPropagation(); onPin(result) }}
                        type="button"
                      >
                        {isPinned(result) ? 'Unpin' : 'Pin'}
                      </button>
                      <button 
                        className="action-button" 
                        onClick={(e) => handleCopyPath(result, e)}
                        type="button"
                      >
                        Copy Path
                      </button>
                    </div>
                  </div>
                  <div 
                    className="search-item-snippet" 
                    dangerouslySetInnerHTML={{ __html: result.snippet }} 
                  />
                </li>
            ))}
          </ul>
        )}
      </div>
    </section>
  )
}
