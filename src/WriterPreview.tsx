import { useEffect, useRef, useState } from 'react'
import type { PDFDocumentProxy } from 'pdfjs-dist'
import worker from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'
import { PdfPage } from './Resource'

export default function WriterPreview({ request, close }: { request: Promise<string>; close: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null)
  const [pdf, setPdf] = useState<PDFDocumentProxy>()
  const [error, setError] = useState('')
  const [page, setPage] = useState(1)
  const [zoom, setZoom] = useState(100)
  useEffect(() => {
    const modal = dialog.current!
    modal.showModal()
    let stopped = false
    let destroy: (() => void) | undefined
    async function open() {
      const [encoded, api] = await Promise.all([request, import('pdfjs-dist/legacy/build/pdf.mjs')])
      if (stopped) return
      api.GlobalWorkerOptions.workerSrc = worker
      const data = Uint8Array.from(atob(encoded), (ch) => ch.charCodeAt(0))
      const task = api.getDocument({ data, useWasm: false, maxImageSize: 40000000 })
      destroy = () => {
        void task.destroy()
      }
      const file = await task.promise
      if (!stopped) setPdf(file)
    }
    open().catch((e) => {
      if (!stopped) setError(typeof e === 'string' ? e : 'Impossible d’afficher le PDF de Writer.')
    })
    return () => {
      stopped = true
      destroy?.()
      modal.close()
    }
  }, [request])
  return (
    <dialog
      className="sd-reader sd-writer-preview"
      ref={dialog}
      aria-label="Aperçu PDF"
      onKeyDown={(e) => e.stopPropagation()}
      onCancel={close}
    >
      <div className="sd-reader-tools">
        <strong>Aperçu PDF</strong>
        {pdf && (
          <>
            <button disabled={page === 1} onClick={() => setPage(page - 1)}>
              Page précédente
            </button>
            <span role="status">
              {page} / {pdf.numPages}
            </span>
            <button disabled={page === pdf.numPages} onClick={() => setPage(page + 1)}>
              Page suivante
            </button>
            <button disabled={zoom <= 50} onClick={() => setZoom(zoom - 25)} aria-label="Réduire">
              −
            </button>
            {zoom} %
            <button disabled={zoom >= 200} onClick={() => setZoom(zoom + 25)} aria-label="Agrandir">
              +
            </button>
          </>
        )}
        <button className="sd-create" onClick={close}>
          Fermer
        </button>
      </div>
      {error ? (
        <p role="alert">{error}</p>
      ) : pdf ? (
        <div className="sd-reader-body" key={page}>
          <PdfPage
            pdf={pdf}
            number={page}
            scale={(zoom / 100) * Math.min(1, (window.innerWidth - 112) / 800)}
            selectable={false}
            query=""
          />
        </div>
      ) : (
        <p role="status">Writer prépare les pages…</p>
      )}
    </dialog>
  )
}
