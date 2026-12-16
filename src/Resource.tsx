import { lazy, Suspense, useEffect, useRef, useState } from 'react'
import { convertFileSrc } from '@tauri-apps/api/core'
import type { PDFDocumentProxy, PDFPageProxy, RenderTask, TextLayer } from 'pdfjs-dist'
import worker from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'
import DOMPurify from 'dompurify'
import { ChevronLeft, ChevronRight, Minus, Plus, Search, SquarePen } from 'lucide-react'
import type { Item } from './types'
import { useDraft } from './useDraft'
import './resource.css'

const Ocr = lazy(() => import('./Ocr'))

type Props = {
  onTranscript: (doc: Partial<Item>) => Promise<void>
  item: Item
  onCopy: (version: number) => Promise<void>
  onExercise: (page: number, selection?: string) => void
  onSave: (patch: Partial<Item>) => Promise<Item>
  initialPage?: number
}

const normalize = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').replace(/\s+/g, '').toLowerCase()
const loadPdf = () => import('pdfjs-dist/legacy/build/pdf.mjs')

export function PdfPage({
  pdf,
  number,
  scale,
  selectable,
  query,
}: {
  pdf: PDFDocumentProxy
  number: number
  scale: number
  selectable: boolean
  query: string
}) {
  const box = useRef<HTMLDivElement>(null)
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    const container = box.current!
    let disposed = false
    let current: PDFPageProxy | undefined
    let render: RenderTask | undefined
    let layer: TextLayer | undefined
    const stop = new AbortController()
    async function paint() {
      const [page, api] = await Promise.all([pdf.getPage(number), loadPdf()])
      if (disposed) return
      current = page
      const natural = page.getViewport({ scale: 1 })
      const viewport = page.getViewport({
        scale: scale * Math.min(1.4, 800 / natural.width, 1400 / natural.height),
      })
      const ratio = Math.min(
        2,
        window.devicePixelRatio || 1,
        Math.sqrt(10000000 / (viewport.width * viewport.height)),
      )
      const canvas = document.createElement('canvas')
      canvas.width = Math.ceil(viewport.width * ratio)
      canvas.height = Math.ceil(viewport.height * ratio)
      container.style.width = viewport.width + 'px'
      container.style.height = viewport.height + 'px'
      container.replaceChildren(canvas)
      render = page.render({ canvas, viewport, transform: [ratio, 0, 0, ratio, 0, 0] })
      await render.promise
      if (disposed || !selectable) return
      const text = document.createElement('div')
      text.className = 'sd-text-layer'
      text.style.setProperty('--total-scale-factor', String(viewport.scale * viewport.userUnit))
      container.append(text)
      layer = new api.TextLayer({ textContentSource: page.streamTextContent(), container: text, viewport })
      await layer.render()
      // Same guard as PDF.js TextLayerBuilder: without it, a drag crossing the
      // gap between two lines snaps the selection back to the top of the page.
      const end = document.createElement('div')
      end.className = 'endOfContent'
      text.append(end)
      text.addEventListener('mousedown', () => text.classList.add('selecting'), { signal: stop.signal })
      document.addEventListener('mouseup', () => text.classList.remove('selecting'), { signal: stop.signal })
      if (query && !disposed) {
        for (const span of layer.textDivs) {
          if (normalize(span.textContent ?? '').includes(query)) span.classList.add('sd-match')
        }
      }
    }
    setFailed(false)
    paint().catch(() => {
      if (!disposed) setFailed(true)
    })
    return () => {
      disposed = true
      stop.abort()
      render?.cancel()
      layer?.cancel()
      current?.cleanup()
      container.replaceChildren()
    }
  }, [pdf, number, scale, selectable, query])
  return (
    <>
      {failed && <p role="alert">Impossible d’afficher cette page ou son texte.</p>}
      <div ref={box} className="sd-paper" aria-label={'Page ' + number} />
    </>
  )
}

export default function Resource({ item, onTranscript, onCopy, onExercise, onSave, initialPage = 1 }: Props) {
  const { draft, doc, edit, flush, failure, status } = useDraft(item, onSave)
  const name = item.meta.pdf || item.meta.asset || ''
  const isPdf = /\.pdf$/i.test(name)
  const isImage = /\.(png|jpe?g)$/i.test(name)
  const [ocrPage, setOcrPage] = useState<number>()
  const [source, setSource] = useState('')
  const [error, setError] = useState('')
  const [pdf, setPdf] = useState<PDFDocumentProxy>()
  const [selectable, setSelectable] = useState(false)
  const [page, setPage] = useState(1)
  const [zoom, setZoom] = useState(100)
  const [search, setSearch] = useState('')
  const [query, setQuery] = useState('')
  const [matches, setMatches] = useState<number[]>([])
  const [progress, setProgress] = useState(0)
  const selection = useRef('')
  const body = useRef<HTMLDivElement>(null)
  const count = pdf?.numPages ?? 1
  const [text] = useState(() =>
    isPdf || isImage
      ? ''
      : DOMPurify.sanitize(item.content, {
          ALLOWED_TAGS: [
            'p',
            'div',
            'span',
            'strong',
            'b',
            'em',
            'i',
            'u',
            's',
            'ol',
            'ul',
            'li',
            'pre',
            'code',
            'blockquote',
            'h1',
            'h2',
            'h3',
            'h4',
            'h5',
            'h6',
            'br',
            'hr',
            'table',
            'thead',
            'tbody',
            'tr',
            'th',
            'td',
          ],
          ALLOWED_ATTR: ['colspan', 'rowspan'],
          ALLOW_DATA_ATTR: false,
          ALLOW_ARIA_ATTR: false,
        }),
  )
  useEffect(() => {
    if (!isPdf && !isImage) return
    let stopped = false
    let destroy: (() => void) | undefined
    async function open() {
      const url = convertFileSrc(await window.desk.call('asset', { name }))
      if (stopped) return
      if (isImage) {
        setSource(url)
        return
      }
      const api = await loadPdf()
      if (stopped) return
      api.GlobalWorkerOptions.workerSrc = worker
      const task = api.getDocument({ url, useWasm: false, maxImageSize: 40000000 })
      destroy = () => {
        void task.destroy()
      }
      const file = await task.promise
      const permissions = await file.getPermissions()
      if (stopped) return
      setSelectable(!permissions || permissions.has(api.PermissionFlag.COPY))
      setPage(Math.min(file.numPages, Math.max(1, initialPage)))
      setPdf(file)
    }
    open().catch(() => {
      if (!stopped) setError('Document indisponible, protégé ou illisible.')
    })
    return () => {
      stopped = true
      destroy?.()
    }
  }, [name, isPdf, isImage, initialPage])

  useEffect(() => {
    if (!pdf || !query || !selectable) return
    let stopped = false
    const file = pdf
    async function scan() {
      const hits: number[] = []
      for (let i = 1; i <= file.numPages && !stopped; i++) {
        const p = await file.getPage(i)
        const tokens = (await p.getTextContent()).items
        if (stopped) return
        if (normalize(tokens.map((t) => ('str' in t ? t.str : '')).join('')).includes(query)) {
          hits.push(i)
          if (hits.length === 1) setPage(i)
          setMatches(hits.slice())
        }
        setProgress(i)
      }
    }
    scan().catch(() => {
      if (!stopped) setError('La recherche a été interrompue sur une page illisible.')
    })
    return () => {
      stopped = true
    }
  }, [pdf, query, selectable])

  useEffect(() => {
    selection.current = ''
    body.current?.scrollTo(0, 0)
  }, [page])

  function capture() {
    const sel = window.getSelection()
    if (sel && body.current?.contains(sel.anchorNode) && body.current.contains(sel.focusNode)) {
      selection.current = sel.toString().trim()
    } else selection.current = ''
  }
  async function create() {
    const statement = selection.current
    if (await flush()) onExercise(page, statement)
  }
  const annotations = draft.meta.annotations ?? {}
  return (
    <section className="sd-reader">
      {ocrPage !== undefined && (
        <Suspense fallback={<p role="status">Ouverture de la reconnaissance…</p>}>
          <Ocr
            item={item}
            page={ocrPage}
            pdf={pdf}
            source={source}
            save={onTranscript}
            close={() => setOcrPage(undefined)}
          />
        </Suspense>
      )}
      {typeof item.meta.warning === 'string' && <p role="status">{item.meta.warning}</p>}
      {/\.(docx|odt|rtf)$/i.test(item.meta.asset ?? '') && (
        <div className="sd-reader-tools">
          <button onClick={async () => { if (await flush()) await onCopy(doc.current.version) }}>
            <SquarePen size={16} /> Modifier une copie
          </button>
          <small>
            L’original reste intact. La copie reprend le texte et les tableaux simples.
            Les images, révisions et styles complexes ne sont pas repris fidèlement.
          </small>
        </div>
      )}
      <div className="sd-reader-tools">
        {pdf && (
          <>
            <button aria-label="Page précédente" disabled={page <= 1} onClick={() => setPage(page - 1)}>
              <ChevronLeft size={17} />
            </button>
            <input
              key={page}
              aria-label="Page du PDF"
              type="number"
              min={1}
              max={count}
              defaultValue={page}
              onKeyDown={(e) => {
                if (e.key === 'Enter') e.currentTarget.blur()
              }}
              onBlur={(e) => {
                const n = Math.round(Number(e.target.value))
                if (n >= 1 && n <= count) setPage(n)
                else e.target.value = String(page)
              }}
            />{' '}
            / {count}
            <button aria-label="Page suivante" disabled={page >= count} onClick={() => setPage(page + 1)}>
              <ChevronRight size={17} />
            </button>
          </>
        )}
        <button aria-label="Réduire" disabled={zoom <= 50} onClick={() => setZoom(zoom - 25)}>
          <Minus size={16} />
        </button>
        <button aria-label="Réinitialiser le zoom" onClick={() => setZoom(100)}>
          {zoom} %
        </button>
        <button aria-label="Agrandir" disabled={zoom >= 250} onClick={() => setZoom(zoom + 25)}>
          <Plus size={16} />
        </button>
        {((pdf && selectable) || (isImage && source && !error)) && (
          <button
            onClick={async () => {
              if (await flush()) setOcrPage(page)
            }}
          >
            Reconnaître le texte
          </button>
        )}
        <button
          className="sd-create"
          onClick={create}
          disabled={isPdf && !pdf}
          title="Utiliser la sélection comme énoncé"
        >
          <SquarePen size={16} />
          Créer un exercice
        </button>
      </div>
      {pdf && selectable && (
        <form
          className="sd-reader-tools"
          onSubmit={(e) => {
            e.preventDefault()
            const key = normalize(search)
            if (key !== query) {
              setMatches([])
              setProgress(0)
              setQuery(key)
            } else if (matches.length) setPage(matches.find((n) => n > page) ?? matches[0])
          }}
        >
          <input
            type="search"
            aria-label="Recherche dans le PDF"
            placeholder="Rechercher dans le manuel…"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
          <button aria-label="Rechercher ou passer au résultat suivant">
            <Search size={16} />
            Rechercher
          </button>
          {query && (
            <>
              <span role="status">
                {matches.length} page(s) · {progress}/{count}
              </span>
              {!!matches.length && (
                <select
                  aria-label="Pages trouvées"
                  value={matches.includes(page) ? page : ''}
                  onChange={(e) => setPage(Number(e.target.value))}
                >
                  <option value="" disabled>
                    Résultats
                  </option>
                  {matches.map((n) => (
                    <option key={n} value={n}>
                      Page {n}
                    </option>
                  ))}
                </select>
              )}
              <button
                type="button"
                onClick={() => {
                  setQuery('')
                  setSearch('')
                }}
              >
                Effacer
              </button>
            </>
          )}
        </form>
      )}
      {error && <p role="alert">{error}</p>}
      {isPdf && !error && !pdf && <p>Ouverture du PDF…</p>}
      <div className="sd-reader-body" ref={body} onMouseUp={capture} onKeyUp={capture}>
        {pdf && <PdfPage pdf={pdf} number={page} scale={zoom / 100} selectable={selectable} query={query} />}
        {source && (
          <img
            alt={item.title}
            src={source}
            style={{ width: zoom + '%' }}
            onError={() => setError('Image illisible.')}
          />
        )}
        {!isPdf &&
          !isImage &&
          (text ? (
            <article style={{ fontSize: zoom + '%' }} dangerouslySetInnerHTML={{ __html: text }} />
          ) : (
            <p>Aucun aperçu disponible.</p>
          ))}
      </div>
      <label>
        Notes de lecture {pdf && '· page ' + page} <small>{status}</small>
        <textarea
          value={typeof annotations[page] === 'string' ? annotations[page] : ''}
          onChange={(e) =>
            edit({ meta: { ...draft.meta, annotations: { ...annotations, [page]: e.target.value } } })
          }
        />
      </label>
      {failure && (
        <p role="alert">
          {failure}
          <button onClick={flush}>Réessayer</button>
        </p>
      )}
    </section>
  )
}
