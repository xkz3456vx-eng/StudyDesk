import { useCallback, useEffect, useRef, useState } from 'react'
import type { Item } from './types'

declare global {
  interface Window {
    flushDocument?: () => Promise<boolean>
  }
}

// Serialize all writes, including edits made while a save is in flight.
// A stale revision must fail visibly instead of overwriting newer work.
export function useDraft(item: Item, onSave: (patch: Partial<Item>) => Promise<Item>) {
  const [draft, setDraft] = useState(item)
  const [status, setStatus] = useState('Enregistré')
  const [failure, setFailure] = useState('')
  const doc = useRef(item)
  const dirty = useRef(false)
  const pendingContent = useRef<((item: Item) => Partial<Item>) | null>(null)
  const timer = useRef<number | undefined>(undefined)
  const saving = useRef<Promise<boolean> | null>(null)
  const write = useRef(onSave)
  write.current = onSave
  const flush = useCallback((): Promise<boolean> => {
    window.clearTimeout(timer.current)
    if (saving.current) return saving.current
    if (!dirty.current) return Promise.resolve(true)
    async function commit() {
      while (dirty.current) {
        try {
          // Serialize large rich-text documents once per save, not on every keystroke.
          if (pendingContent.current) {
            doc.current = { ...doc.current, ...pendingContent.current(doc.current) }
            pendingContent.current = null
            setDraft(doc.current)
          }
          const { id, version, title, content, done, due, meta } = doc.current
          if (!title.trim()) throw new Error('Donnez un titre au document avant de le quitter.')
          setStatus('Enregistrement…')
          dirty.current = false
          const saved = await write.current({ id, version, title: title.trim(), content, due, done, meta })
          doc.current = { ...doc.current, version: saved.version }
          setFailure('')
        } catch (e) {
          dirty.current = true
          setStatus('Non enregistré')
          setFailure(e instanceof Error ? e.message : String(e || 'Échec de la sauvegarde.'))
          return false
        }
      }
      setStatus('Enregistré')
      return true
    }
    saving.current = commit().finally(() => {
      saving.current = null
    })
    return saving.current
  }, [])

  const edit = (patch: Partial<Item> | ((item: Item) => Partial<Item>)) => {
    if (typeof patch === 'function') pendingContent.current = patch
    else {
      doc.current = { ...doc.current, ...patch }
      setDraft(doc.current)
    }
    dirty.current = true
    setStatus('Modifié')
    window.clearTimeout(timer.current)
    timer.current = window.setTimeout(flush, 650)
  }
  useEffect(() => {
    window.flushDocument = flush
    function shortcut(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
        e.preventDefault()
        void flush()
      }
    }
    window.addEventListener('keydown', shortcut)
    return () => {
      window.removeEventListener('keydown', shortcut)
      if (window.flushDocument === flush) delete window.flushDocument
      void flush()
    }
  }, [flush])
  return { draft, doc, edit, flush, failure, status }
}
