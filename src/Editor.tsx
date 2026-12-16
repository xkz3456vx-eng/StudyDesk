import { RequestForm, Tutor } from './Tutor'
import { PageSettings } from './PageSettings'
import { officeMath } from './officeMath'
import { useDraft } from './useDraft'
import { lazy, Suspense, useState } from 'react'
import { Mark, EditorContent, useEditor, type Editor as TipTap } from '@tiptap/react'
import StarterKit from '@tiptap/starter-kit'
import { TextStyleKit } from '@tiptap/extension-text-style'
import { TextAlign } from '@tiptap/extension-text-align'
import { TableKit } from '@tiptap/extension-table'
import { Mathematics } from '@tiptap/extension-mathematics'
import { Highlight } from '@tiptap/extension-highlight'
import { Placeholder } from '@tiptap/extension-placeholder'
import DOMPurify from 'dompurify'
import katex from 'katex'
import 'katex/dist/katex.min.css'
import {
  AlignCenter,
  AlignJustify,
  AlignLeft,
  AlignRight,
  Bold,
  Check,
  Clock,
  Download,
  FileSearch,
  PanelsTopLeft,
  Highlighter,
  History,
  Italic,
  Link2,
  List,
  ListOrdered,
  Quote,
  Redo2,
  RemoveFormatting,
  Replace,
  Sigma,
  Strikethrough,
  Table2,
  Underline,
  Undo2,
  X,
  type LucideIcon,
} from 'lucide-react'
import type { Item } from './types'
import './editor.css'

type Props = {
  item: Item
  items: Item[]
  onSave: (patch: Partial<Item>) => Promise<Item>
  onOpen: (id: string) => void
}

const mathOptions = { trust: false, maxExpand: 500, maxSize: 20 }
// Éditeur visuel chargé à la demande : l'utilisateur ne voit jamais de code.
const MathInput = lazy(() => import('./MathInput'))
const WriterPreview = lazy(() => import('./WriterPreview'))
const internal = '#item/'
const message = (e: unknown) => (e instanceof Error ? e.message : String(e || 'Opération impossible.'))

// The clipboard, version history and restored libraries are all untrusted.
function clean(html: string) {
  const box = document.createElement('div')
  box.innerHTML = DOMPurify.sanitize(html, {
    ALLOWED_TAGS: [
      'p',
      'div',
      'span',
      'sup',
      'sub',
      'strong',
      'b',
      'em',
      'i',
      's',
      'u',
      'strike',
      'del',
      'h1',
      'h2',
      'h3',
      'h4',
      'h5',
      'h6',
      'blockquote',
      'code',
      'pre',
      'br',
      'hr',
      'ol',
      'ul',
      'li',
      'a',
      'table',
      'tbody',
      'thead',
      'tr',
      'td',
      'th',
      'colgroup',
      'col',
      'mark',
    ],
    ALLOWED_ATTR: ['style', 'start', 'href', 'colspan', 'rowspan', 'colwidth', 'data-type', 'data-latex'],
    ALLOW_DATA_ATTR: false,
    ALLOW_ARIA_ATTR: false,
  })
  for (const link of box.querySelectorAll('a')) {
    if (!link.getAttribute('href')?.startsWith(internal)) link.removeAttribute('href')
  }
  for (const el of box.querySelectorAll<HTMLElement>('[style]')) {
    const { color, fontSize, fontFamily, textAlign, lineHeight, fontWeight, fontStyle, textDecoration } =
      el.style
    el.removeAttribute('style')
    Object.assign(el.style, {
      color,
      fontSize,
      fontFamily,
      textAlign,
      lineHeight,
      fontWeight,
      fontStyle,
      textDecoration,
    })
  }
  return box
}

function renderDocument(html: string) {
  const box = clean(html)
  for (const node of box.querySelectorAll<HTMLElement>('[data-latex]')) {
    katex.render(node.dataset.latex ?? '', node, {
      ...mathOptions,
      displayMode: node.dataset.type === 'block-math',
      output: 'mathml',
      throwOnError: false,
    })
  }
  return box
}

function exportData(doc: Item) {
  const title = document.createElement('h1')
  title.textContent = doc.title
  const body = renderDocument(doc.content)
  for (const a of body.querySelectorAll('a')) a.replaceWith(a.textContent ?? '')
  if (doc.kind === 'exercise' && typeof doc.meta.statement === 'string') {
    const statement = document.createElement('blockquote')
    statement.textContent = doc.meta.statement
    body.prepend(statement)
  }
  const html = `<!doctype html><html lang="fr"><meta charset="utf-8"><title>${title.innerHTML}</title>
    <style>body{font:17px/1.65 system-ui;max-width:45em;margin:4vw auto;padding:1em;overflow-wrap:anywhere}
    table{border-collapse:collapse;width:100%}td,th{border:1px solid #bbb;padding:.45em}
    blockquote{margin:1em 0;white-space:pre-wrap;background:#f2f4fa;padding:1em}pre{white-space:pre-wrap}</style>
    <body>${title.outerHTML}${body.innerHTML}</body></html>`
  for (const equation of body.querySelectorAll<HTMLElement>('[data-latex]')) {
    equation.replaceWith(officeMath(equation))
  }
  for (const mark of body.querySelectorAll('mark')) {
    const span = document.createElement('span')
    span.style.backgroundColor = '#ffe599'
    span.append(...mark.childNodes)
    mark.replaceWith(span)
  }
  // Writer applique l’interligne au paragraphe entier.
  for (const paragraph of body.querySelectorAll<HTMLElement>('p, h1, h2, h3')) {
    const line = paragraph.querySelector<HTMLElement>('span[style*="line-height"]')?.style.lineHeight
    if (line) paragraph.style.lineHeight = line
  }
  return {
    layout: doc.meta.layout,
    title: doc.title,
    html,
    officeHtml: title.outerHTML + body.innerHTML,
  }
}

function Tool({
  icon: Icon,
  label,
  active,
  run,
  disabled,
}: {
  icon: LucideIcon
  label: string
  active?: boolean
  run: () => void
  disabled?: boolean
}) {
  return (
    <button
      type="button"
      onMouseDown={(e) => e.preventDefault()}
      onClick={run}
      title={label}
      aria-label={label}
      aria-pressed={active}
      disabled={disabled}
    >
      <Icon size={16} />
    </button>
  )
}

type Pane = 'math' | 'links' | 'history' | 'replace'
function Toolbar({ ed, open }: { ed: TipTap; open: (s: Pane) => void }) {
  const chain = () => ed.chain().focus()
  const heading = ed.getAttributes('heading').level
  const style = ed.getAttributes('textStyle')
  return (
    <>
      <div className="sd-tools" role="group" aria-label="Mise en forme">
        <Tool icon={Undo2} label="Annuler" disabled={!ed.can().undo()} run={() => chain().undo().run()} />
        <Tool icon={Redo2} label="Rétablir" disabled={!ed.can().redo()} run={() => chain().redo().run()} />
        <select
          aria-label="Style du paragraphe"
          value={heading || 0}
          onChange={(e) => {
            const level = Number(e.target.value) as 1 | 2 | 3
            if (level) chain().setHeading({ level }).run()
            else chain().setParagraph().run()
          }}
        >
          <option value="0">Texte</option>
          <option value="1">Titre 1</option>
          <option value="2">Titre 2</option>
          <option value="3">Titre 3</option>
        </select>
        <select
          aria-label="Police"
          value={style.fontFamily ?? ''}
          onChange={(e) =>
            e.target.value ? chain().setFontFamily(e.target.value).run() : chain().unsetFontFamily().run()
          }
        >
          <option value="">Système</option>
          {['Arial', 'Georgia', 'Times New Roman', 'Verdana', 'monospace'].map((font) => (
            <option key={font}>{font}</option>
          ))}
        </select>
        <select
          aria-label="Taille du texte"
          value={style.fontSize ?? ''}
          onChange={(e) =>
            e.target.value ? chain().setFontSize(e.target.value).run() : chain().unsetFontSize().run()
          }
        >
          <option value="">Auto</option>
          {[10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48].map((n) => (
            <option key={n} value={n + 'pt'}>
              {n} pt
            </option>
          ))}
        </select>
        <select
          aria-label="Interligne"
          value={style.lineHeight ?? ''}
          onChange={(e) =>
            e.target.value ? chain().setLineHeight(e.target.value).run() : chain().unsetLineHeight().run()
          }
        >
          <option value="">Interligne</option>
          {[1, 1.25, 1.5, 1.75, 2].map((n) => (
            <option key={n} value={n}>
              {n.toLocaleString('fr-FR')}
            </option>
          ))}
        </select>
        <Tool icon={Bold} label="Gras" active={ed.isActive('bold')} run={() => chain().toggleBold().run()} />
        <Tool
          icon={Italic}
          label="Italique"
          active={ed.isActive('italic')}
          run={() => chain().toggleItalic().run()}
        />
        <Tool
          icon={Underline}
          label="Souligné"
          active={ed.isActive('underline')}
          run={() => chain().toggleUnderline().run()}
        />
        <Tool
          icon={Strikethrough}
          label="Barré"
          active={ed.isActive('strike')}
          run={() => chain().toggleStrike().run()}
        />
        <Tool
          icon={Highlighter}
          label="Surligner"
          active={ed.isActive('highlight')}
          run={() => chain().toggleHighlight().run()}
        />
        <input
          type="color"
          aria-label="Couleur du texte"
          title="Couleur du texte"
          defaultValue="#5268cd"
          onChange={(e) => chain().setColor(e.target.value).run()}
        />
        <Tool
          icon={RemoveFormatting}
          label="Effacer le format"
          run={() => chain().unsetAllMarks().clearNodes().run()}
        />
        <span className="sd-sep" />
        {(
          [
            ['left', AlignLeft, 'À gauche'],
            ['center', AlignCenter, 'Centrer'],
            ['right', AlignRight, 'À droite'],
            ['justify', AlignJustify, 'Justifier'],
          ] as const
        ).map(([align, icon, label]) => (
          <Tool
            key={align}
            icon={icon}
            label={label}
            active={ed.isActive({ textAlign: align })}
            run={() => chain().setTextAlign(align).run()}
          />
        ))}
        <Tool
          icon={List}
          label="Liste à puces"
          active={ed.isActive('bulletList')}
          run={() => chain().toggleBulletList().run()}
        />
        <Tool
          icon={ListOrdered}
          label="Liste numérotée"
          active={ed.isActive('orderedList')}
          run={() => chain().toggleOrderedList().run()}
        />
        <Tool
          icon={Quote}
          label="Encadré"
          active={ed.isActive('blockquote')}
          run={() => chain().toggleBlockquote().run()}
        />
        <span className="sd-sep" />
        <select
          aria-label="Insérer un encadré pédagogique"
          value=""
          onChange={(e) => {
            chain()
              .insertContent([
                {
                  type: 'blockquote',
                  content: [
                    {
                      type: 'paragraph',
                      content: [{ type: 'text', marks: [{ type: 'bold' }], text: e.target.value }],
                    },
                    { type: 'paragraph' },
                  ],
                },
                { type: 'paragraph' },
              ])
              .run()
          }}
        >
          <option value="" disabled>
            Encadré
          </option>
          {['Définition', 'Propriété', 'Théorème', 'Démonstration', 'Exemple'].map((label) => (
            <option key={label}>{label}</option>
          ))}
        </select>
        <Tool icon={Sigma} label="Équation" run={() => open('math')} />
        <Tool
          icon={Table2}
          label="Insérer un tableau"
          run={() => chain().insertTable({ rows: 3, cols: 3 }).run()}
        />
        <Tool icon={Link2} label="Lier un document" run={() => open('links')} />
        <Tool icon={Replace} label="Rechercher et remplacer" run={() => open('replace')} />
      </div>
      {ed.isActive('table') && (
        <div className="sd-tools">
          <button onClick={() => chain().addRowAfter().run()}>+ Ligne</button>
          <button onClick={() => chain().addColumnAfter().run()}>+ Colonne</button>
          <button onClick={() => chain().deleteRow().run()}>− Ligne</button>
          <button onClick={() => chain().deleteColumn().run()}>− Colonne</button>
          <button onClick={() => chain().mergeOrSplit().run()}>Fusionner / scinder</button>
          <button onClick={() => chain().deleteTable().run()}>Supprimer le tableau</button>
        </div>
      )}
    </>
  )
}

function replaceMatches(ed: TipTap, find: string, text: string) {
  const { tr, doc } = ed.state
  const matches: number[] = []
  doc.descendants((node, pos) => {
    if (!node.text) return
    for (let i = node.text.indexOf(find); i !== -1; i = node.text.indexOf(find, i + find.length)) {
      matches.push(pos + i)
    }
  })
  for (const start of matches.reverse()) tr.insertText(text, start, start + find.length)
  if (matches.length) ed.view.dispatch(tr)
  return matches.length
}

export default function Editor({ item, items, onSave, onOpen }: Props) {
  const { draft, doc, edit, flush, failure, status } = useDraft(item, onSave)
  const [settings, setSettings] = useState(false)
  const [pdfPreview, setPreview] = useState<Promise<string>>()
  const [pane, setPane] = useState<Pane | null>(null)
  const [notice, setNotice] = useState('')
  const [formula, setFormula] = useState<{ latex: string; block: boolean; pos?: number }>({
    latex: '',
    block: false,
  })
  const [versions, setVersions] = useState<Item[]>([])
  const [previous, setPrevious] = useState<Item | null>(null)
  const [query, setQuery] = useState('')
  const [replacement, setReplacement] = useState('')
  const exercise = draft.kind === 'exercise'
  const scheduled = exercise || draft.kind === 'exam'
  const note = draft.kind === 'note'

  function open(next: Pane | null) {
    setPane(next)
    setQuery('')
    setNotice('')
    setPrevious(null)
    if (next === 'math') setFormula({ latex: '', block: false })
  }

  const [extensions] = useState(() => [
    ...['sup', 'sub'].map((tag) =>
      Mark.create({
        name: tag,
        excludes: tag === 'sup' ? 'sub' : 'sup',
        parseHTML: () => [{ tag }],
        renderHTML: () => [tag, 0],
      }),
    ),
    StarterKit.configure({
      heading: { levels: [1, 2, 3] },
      link: {
        openOnClick: false,
        autolink: false,
        linkOnPaste: false,
        isAllowedUri: (href) => href.startsWith(internal),
      },
    }),
    TableKit.configure({ table: { resizable: true } }),
    TextStyleKit,
    Highlight,
    TextAlign.configure({ types: ['heading', 'paragraph'] }),
    Mathematics.configure({
      katexOptions: { ...mathOptions, throwOnError: false },
      inlineOptions: {
        onClick: (node, pos) => {
          open('math')
          setFormula({ block: false, pos, latex: node.attrs.latex })
        },
      },
      blockOptions: {
        onClick: (node, pos) => {
          open('math')
          setFormula({ block: true, pos, latex: node.attrs.latex })
        },
      },
    }),
    Placeholder.configure({
      placeholder: note ? 'Notez une idée…' : exercise ? 'Rédigez votre réponse…' : 'Commencez à écrire…',
    }),
  ])
  const [initial] = useState(() => clean(item.content).innerHTML)
  const editor = useEditor({
    content: initial,
    extensions,
    shouldRerenderOnTransaction: true,
    autofocus: note && !initial ? 'end' : false,
    editorProps: {
      attributes: {
        lang: 'fr',
        spellcheck: 'true',
        role: 'textbox',
        'aria-label': 'Contenu du document',
        'aria-multiline': 'true',
      },
      transformPastedHTML: (html) => clean(html).innerHTML,
      handleClick: (_view, _pos, e) => {
        const a = (e.target as Element).closest('a')
        if (!a) return false
        e.preventDefault()
        const id = a.getAttribute('href')?.slice(internal.length)
        if (!id || !items.some((i) => i.id === id && !i.deleted)) setNotice('Document lié introuvable.')
        else
          void flush().then((ok) => {
            if (ok) onOpen(id)
          })
        return true
      },
    },
    onUpdate({ editor: ed }) {
      edit((current) => {
        const links = new Set<string>()
        ed.state.doc.descendants((node) => {
          for (const mark of node.marks) {
            if (mark.type.name === 'link') links.add(mark.attrs.href.slice(internal.length))
          }
        })
        return { content: ed.getHTML(), meta: { ...current.meta, links: [...links] } }
      })
    },
  })
  if (!editor) return null
  const ed = editor

  async function history() {
    if (!(await flush())) return
    try {
      const result = await window.desk.call('history', { id: item.id })
      setVersions(result)
      open('history')
    } catch (e) {
      setNotice(message(e))
    }
  }
  async function preview(version: number) {
    try {
      const result = await window.desk.call('version', { id: item.id, version })
      setPrevious(result)
    } catch (e) {
      setNotice(message(e))
    }
  }
  async function restore(old: Item) {
    if (!(await flush())) return
    const { title, content, done, due, meta } = old
    ed.commands.setContent(clean(content).innerHTML, { emitUpdate: false })
    edit({ title, content: ed.getHTML(), done, due, meta })
    if (await flush()) open(null)
  }

  function applyMath() {
    const { latex, pos, block } = formula
    if (latex.includes('\\placeholder')) {
      setNotice('Il reste une case vide. Remplissez-la ou effacez-la.')
      return
    }
    try {
      katex.renderToString(latex, { ...mathOptions, throwOnError: true, displayMode: block })
    } catch {
      setNotice('Cette formule ne peut pas être affichée. Vérifiez-la ou simplifiez-la.')
      return
    }
    try {
      const chain = ed.chain().focus()
      if (pos !== undefined) {
        const node = ed.state.doc.nodeAt(pos)
        if (node?.type.name !== (block ? 'blockMath' : 'inlineMath')) {
          setNotice('La formule a changé de position. Sélectionnez-la à nouveau.')
          return
        }
        if (block) chain.updateBlockMath({ latex, pos }).run()
        else chain.updateInlineMath({ latex, pos }).run()
      } else if (block) chain.insertBlockMath({ latex }).run()
      else chain.insertInlineMath({ latex }).run()
      open(null)
    } catch (e) {
      setNotice(message(e))
    }
  }
  function link(target: Item) {
    ed.chain()
      .focus()
      .insertContent([
        {
          type: 'text',
          text: target.title,
          marks: [{ type: 'link', attrs: { href: internal + target.id } }],
        },
        { type: 'text', text: ' ' },
      ])
      .run()
    open(null)
  }
  const matches =
    pane !== 'links'
      ? []
      : items.filter(
          (i) =>
            !i.deleted && i.id !== item.id && i.title.toLocaleLowerCase().includes(query.toLocaleLowerCase()),
        )
  const linked = items.filter((i) => !i.deleted && i.parentId === item.id)
  const paneTitle = {
    math: 'Équation',
    history: 'Historique des versions',
    links: 'Lier un document',
    replace: 'Rechercher et remplacer',
  }
  return (
    <section className="sd-editor">
      <div className="sd-actions">
        {scheduled && (
          <>
            <label>
              Échéance <input type="date" value={draft.due} onChange={(e) => edit({ due: e.target.value })} />
            </label>
            <label>
              <input
                type="checkbox"
                checked={draft.done}
                onChange={(e) => edit({ done: e.target.checked })}
              />{' '}
              Terminé
            </label>
          </>
        )}
        {note && (
          <>
            <Tool
              icon={Clock}
              label="Insérer la date et l’heure"
              run={() =>
                ed
                  .chain()
                  .focus()
                  .insertContent(
                    new Date().toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' }) + ' · ',
                  )
                  .run()
              }
            />
            {['Important', 'À vérifier', 'À clarifier'].map((tag) => (
              <button
                key={tag}
                onClick={() =>
                  ed
                    .chain()
                    .focus()
                    .insertContent([
                      { type: 'text', text: tag, marks: [{ type: 'highlight' }] },
                      { type: 'text', text: ' ' },
                    ])
                    .run()
                }
              >
                {tag}
              </button>
            ))}
          </>
        )}
        <span className="sd-saved" role="status">
          {status === 'Enregistré' && <Check size={14} />}
          {status}
        </span>
        <Tool icon={PanelsTopLeft} label="Mise en page" active={settings} run={() => setSettings(!settings)} />
        <Tool icon={FileSearch} label="Aperçu PDF" run={async () => {
          if (!(await flush())) return
          try {
            const { officeHtml, layout } = exportData(doc.current)
            const request = window.desk.call('officePreview', { officeHtml, layout })
            // Le chargement du lecteur peut se terminer après une erreur du moteur.
            void request.catch(() => {})
            setPreview(request)
          } catch (e) {
            setNotice(message(e))
          }
        }} />
        <Tool icon={History} label="Historique des versions" run={history} />
        <Tool
          icon={Download}
          label="Exporter le document"
          run={async () => {
            if (!(await flush())) return
            try {
              if (await window.desk.call('exportHtml', exportData(doc.current))) setNotice('Document exporté.')
            } catch (e) {
              setNotice(message(e))
            }
          }}
        />
      </div>
      {settings && (
        <PageSettings value={draft.meta.layout} change={(layout) => edit({ meta: { ...doc.current.meta, layout } })} />
      )}
      {pdfPreview && (
        <Suspense fallback={<p role="status">Ouverture de l’aperçu…</p>}>
          <WriterPreview request={pdfPreview} close={() => setPreview(undefined)} />
        </Suspense>
      )}
      <Toolbar ed={ed} open={open} />
      {failure && (
        <div className="sd-alert" role="alert">
          {failure}
          <button onClick={flush}>Réessayer</button>
        </div>
      )}
      {notice && (
        <div className="sd-alert" role="status">
          {notice}
          <Tool icon={X} label="Compris" run={() => setNotice('')} />
        </div>
      )}
      {items.some((i) => i.id === draft.meta.originalId && i.kind === 'resource' && !i.deleted) && (
        <button className="btn" onClick={() => onOpen(draft.meta.originalId)}>Consulter l’original</button>
      )}
      <div className="sd-sheet">
        <input
          className="sd-title"
          maxLength={512}
          aria-label="Titre du document"
          placeholder="Sans titre"
          value={draft.title}
          onChange={(e) => edit({ title: e.target.value })}
          onKeyDown={(e) => {
            if (e.key === 'Enter') ed.commands.focus('start')
          }}
        />
        {exercise && (
          <details className="sd-statement" open>
            <summary>Énoncé et référence</summary>
            <textarea
              aria-label="Énoncé et référence"
              placeholder="Indiquez le manuel, la page et la consigne…"
              value={typeof draft.meta.statement === 'string' ? draft.meta.statement : ''}
              onChange={(e) => edit({ meta: { ...draft.meta, statement: e.target.value } })}
            />
          </details>
        )}
        {scheduled && <>
          <label>
            <input type="checkbox" checked={draft.meta.private !== false}
              onChange={e => edit({ meta: { ...draft.meta, private: e.target.checked } })} />
            Document privé · modèles locaux uniquement
          </label>
          {exercise && <Tutor key={JSON.stringify([draft.id, draft.meta.private, draft.meta.statement])} id={draft.id} flush={flush} />}
          <details className="sd-tutor" key={String(draft.meta.private)}>
            <summary>Proposer une observation pour mon profil</summary>
            <p>L’IA analysera le texte de votre travail pour proposer une méthode à retenir. Vérifiez le texte extrait avant envoi. Les images et les équations peuvent manquer.</p>
            <RequestForm args={{ id: draft.id, task: 'observe' }} flush={flush} />
          </details>
        </>}
        <EditorContent editor={ed} />
        {!!linked.length && (
          <div className="sd-related">
            <strong>Documents associés</strong>
            {linked.map((i) => (
              <button key={i.id} onClick={() => onOpen(i.id)}>
                {i.title}
              </button>
            ))}
          </div>
        )}
      </div>
      {pane && (
        <dialog
          className="sd-pane"
          ref={(node) => {
            if (node && !node.open) node.showModal()
          }}
          aria-label={paneTitle[pane]}
          onCancel={() => open(null)}
        >
          <div className="sd-pane-header">
            <strong>{paneTitle[pane]}</strong>
            <Tool icon={X} label="Fermer" run={() => open(null)} />
          </div>
          {(notice || failure) && <p role="alert">{failure || notice}</p>}
          {pane === 'history' &&
            (previous ? (
              <>
                <strong>
                  {previous.title} · v{previous.version}
                </strong>
                {exercise && typeof previous.meta.statement === 'string' && (
                  <blockquote>{previous.meta.statement}</blockquote>
                )}
                <div
                  className="sd-preview"
                  dangerouslySetInnerHTML={{ __html: renderDocument(previous.content).innerHTML }}
                />
                <button onClick={() => setPrevious(null)}>Retour</button>
                <button className="sd-primary" onClick={() => restore(previous)}>
                  Restaurer dans une nouvelle version
                </button>
              </>
            ) : (
              versions.map((v) => (
                <button className="sd-result" key={v.version} onClick={() => preview(v.version)}>
                  v{v.version} · {new Date(v.updatedAt).toLocaleString('fr-FR')} · {v.title}
                </button>
              ))
            ))}
          {pane === 'links' && (
            <>
              <input
                autoFocus
                aria-label="Titre à chercher"
                placeholder="Chercher un document…"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
              {!matches.length && <p>Aucun autre document trouvé.</p>}
              {matches.map((i) => (
                <button className="sd-result" key={i.id} onClick={() => link(i)}>
                  {i.title}
                </button>
              ))}
            </>
          )}
          {pane === 'math' && (
            <form
              onSubmit={(e) => {
                e.preventDefault()
                applyMath()
              }}
            >
              <Suspense fallback={<p>Chargement de l’éditeur…</p>}>
                <MathInput
                  key={formula.pos ?? 'new'}
                  value={formula.latex}
                  onChange={(latex) => setFormula((f) => ({ ...f, latex }))}
                />
              </Suspense>
              <footer>
                {formula.pos === undefined && (
                  <label>
                    <input
                      type="checkbox"
                      checked={formula.block}
                      onChange={(e) => setFormula({ ...formula, block: e.target.checked })}
                    />{' '}
                    Sur une ligne séparée
                  </label>
                )}
                <button className="sd-primary" disabled={!formula.latex.trim()}>
                  {formula.pos == null ? 'Insérer' : 'Modifier'}
                </button>
              </footer>
            </form>
          )}
          {pane === 'replace' && (
            <form
              onSubmit={(e) => {
                e.preventDefault()
                if (!query) return
                setNotice(`${replaceMatches(ed, query, replacement)} remplacement(s)`)
              }}
            >
              <input
                autoFocus
                placeholder="Rechercher"
                aria-label="Rechercher"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
              <input
                placeholder="Remplacer par"
                aria-label="Remplacer par"
                value={replacement}
                onChange={(e) => setReplacement(e.target.value)}
              />
              <p>Correspondance exacte dans un même style de texte.</p>
              <button className="sd-primary" disabled={!query}>
                Tout remplacer
              </button>
            </form>
          )}
        </dialog>
      )}
    </section>
  )
}
