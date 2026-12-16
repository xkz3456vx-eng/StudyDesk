import { useEffect, useState } from 'react'
import type { PDFDocumentProxy } from 'pdfjs-dist'
import katex from 'katex'
import { officeMath } from './officeMath'
import { Modal } from './Modal'
import type { Item } from './types'
import './ocr.css'

type Block = { kind: string; text: string }
const model = 'PaddleOCR-VL-1.8'

// Conserver la précision de la page indépendamment du zoom du lecteur.
// Le réencodage écarte les métadonnées EXIF et le reste du PDF.
async function raster(source: string, pdf: PDFDocumentProxy | undefined, number: number, turns: number) {
  const page = await pdf?.getPage(number)
  const image = new Image()
  if (!page) {
    image.crossOrigin = 'anonymous'
    image.src = source
    await image.decode()
  }
  const natural = page?.getViewport({ scale: 1 })
  const width = natural?.width ?? image.naturalWidth
  const height = natural?.height ?? image.naturalHeight
  const scale = Math.min(page ? 3 : 1, 2400 / Math.max(width, height))
  const canvas = document.createElement('canvas')
  canvas.width = Math.min(2400, Math.ceil((turns % 2 ? height : width) * scale))
  canvas.height = Math.min(2400, Math.ceil((turns % 2 ? width : height) * scale))
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = 'white'
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  if (page) {
    const viewport = page.getViewport({ scale, rotation: (page.rotate + turns * 90) % 360 })
    await page.render({ canvas, viewport }).promise
  } else {
    ctx.translate(canvas.width / 2, canvas.height / 2)
    ctx.rotate((turns * Math.PI) / 2)
    ctx.drawImage(image, (-width * scale) / 2, (-height * scale) / 2, width * scale, height * scale)
  }
  const jpeg = canvas.toDataURL('image/jpeg', 0.94)
  if (!jpeg.startsWith('data:image/jpeg;base64,')) throw Error()
  return jpeg
}

function formula(input: string) {
  const el = document.createElement('span')
  try {
    if (input.length > 4000) throw Error()
    katex.render(input, el, { output: 'mathml', trust: false, maxExpand: 500, maxSize: 20 })
    const result = officeMath(el)
    for (const script of [...result.querySelectorAll('sup,sub')].reverse()) {
      script.replaceWith(
        (script.localName === 'sup' ? ' exposant ' : ' indice ') + '(' + script.textContent + ')',
      )
    }
    return result.textContent ?? ''
  } catch {
    return '[Formule à vérifier]'
  }
}

function readable({ kind, text }: Block) {
  if (kind === 'table') {
    text = text
      .replace(/<\/tr>/gi, '\n')
      .replace(/<\/t[dh]>/gi, '\t')
      .replace(/<[^>]+>/g, '')
      .trim()
  }
  const plain = text.replace(
    /\$\$([\s\S]*?)\$\$|\\\[([\s\S]*?)\\\]|\\\(([\s\S]*?)\\\)|\$([^$\n]+)\$/g,
    (_, a, b, c, d) => formula(a ?? b ?? c ?? d),
  )
  if (plain === text && ['formula', 'inline_formula', 'display_formula'].includes(kind)) return formula(text)
  return plain
    .split('\n')
    .map((line) => (/\\[A-Za-z]+/.test(line) ? '[Formule à vérifier]' : line))
    .join('\n')
}

export default function Ocr({
  item,
  pdf,
  page,
  source,
  save,
  close,
}: {
  item: Item
  pdf?: PDFDocumentProxy
  page: number
  source: string
  save: (doc: Partial<Item>) => Promise<void>
  close: () => void
}) {
  const [turns, setTurns] = useState(0)
  const [jpeg, setJpeg] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState('')
  const [result, setResult] = useState<string>()
  useEffect(() => {
    let stopped = false
    setJpeg('')
    setError('')
    raster(source, pdf, page, turns)
      .then((value) => {
        if (!stopped) setJpeg(value)
      })
      .catch(() => {
        if (!stopped)
          setError('Impossible de préparer cette image. Essayez un JPEG, un PNG ou un PDF lisible.')
      })
    return () => {
      stopped = true
    }
  }, [source, pdf, page, turns])

  async function recognize() {
    setBusy('Lecture locale de la page…')
    setError('')
    try {
      const blocks: Block[] = await window.desk.call('ocrPage', {
        consent: true,
        model,
        jpeg: jpeg.split(',')[1],
      })
      const text = blocks.map(readable).filter(Boolean).join('\n\n')
      if (!text.trim()) throw Error('Aucun texte lisible.')
      setResult(text)
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy('')
    }
  }

  async function create() {
    if (!result?.trim()) return
    setBusy('Enregistrement…')
    setError('')
    try {
      const content = result
        .trim()
        .split(/\n+/)
        .map((text) => {
          const p = document.createElement('p')
          p.textContent = text
          return p.outerHTML
        })
        .join('')
      await save({
        kind: 'note',
        parentId: item.parentId,
        title: item.title.slice(0, 220) + ' · OCR · p. ' + page,
        content,
        meta: { private: true, sourceId: item.id, page, ocr: model },
      })
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy('')
    }
  }

  return (
    <Modal title="Reconnaissance du texte" close={close}>
      <div className="sd-ocr" onKeyDown={(e) => e.stopPropagation()}>
        <p>
          {item.title} · Page {page} · {model}
        </p>
        <div className="sd-ocr-review">
          {jpeg && <img src={jpeg} alt="Page à reconnaître" />}
          {!jpeg && !error && <p role="status">Préparation de la page…</p>}
          {result !== undefined && (
            <label>
              Texte à vérifier
              <textarea value={result} onChange={(e) => setResult(e.target.value)} />
            </label>
          )}
        </div>
        {error && <p role="alert">{error}</p>}
        {busy ? (
          <p role="status">{busy}</p>
        ) : result === undefined ? (
          <>
            <p>
              En autorisant l’analyse, vous confiez uniquement cette image au modèle local sur cet ordinateur.
              Vous pourrez corriger le texte avant de l’enregistrer.
            </p>
            <div className="buttons">
              <button className="btn" disabled={!jpeg} onClick={() => setTurns((turns + 1) % 4)}>
                Pivoter de 90°
              </button>
              <button className="btn primary" disabled={!jpeg} onClick={recognize}>
                Autoriser l’analyse locale de cette page
              </button>
            </div>
          </>
        ) : (
          <>
            <p>
              Vérifiez les mots, les chiffres et les formules. Fermer sans enregistrer abandonne cette
              transcription.
            </p>
            <button className="btn primary" disabled={!result.trim()} onClick={create}>
              Créer une note privée
            </button>
          </>
        )}
      </div>
    </Modal>
  )
}
