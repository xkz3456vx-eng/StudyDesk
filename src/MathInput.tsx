import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import { MathfieldElement, convertLatexToMarkup } from 'mathlive'
type MenuItem = MathfieldElement['menuItems'][number]
import DOMPurify from 'dompurify'
import 'mathlive/fonts.css'
import 'mathlive/static.css'
import { palette, preview, type Symbol } from './mathPalette'

// Tout reste dans l'application : polices groupées par Vite, aucun son, aucun CDN.
MathfieldElement.fontsDirectory = null
MathfieldElement.soundsDirectory = null
MathfieldElement.locale = 'fr'

// Retire du menu contextuel le mode LaTeX et les copies en code source.
function withoutCode(items: readonly MenuItem[]): MenuItem[] {
  return items
    .filter((i) => !('id' in i && /latex|ascii|math-ml|^mode/.test(i.id ?? '')))
    .map((i) => ('id' in i && i.id === 'insert' ? { ...i, label: 'Insérer' } : i)) // libellé absent de la traduction
    .map((i) => ('submenu' in i ? { ...i, submenu: withoutCode(i.submenu) } : i))
}

const native = 'focusGroup' in HTMLElement.prototype
const structures: Record<string, string> = { '/': '\\frac{#@}{#?}', '^': '#@^{#?}', '_': '#@_{#?}' }

type Props = { value: string; onChange: (value: string) => void }

export default function MathInput({ value, onChange }: Props) {
  const host = useRef<HTMLDivElement>(null)
  const field = useRef<MathfieldElement | null>(null)
  const changed = useRef(onChange)
  changed.current = onChange
  const [tab, setTab] = useState(0)
  const [active, setActive] = useState(0)
  const tabs = useRef<(HTMLButtonElement | null)[]>([])
  const keys = useRef<(HTMLButtonElement | null)[]>([])
  // Aperçu des boutons, calculé à partir des seules constantes de la palette.
  const rendered = useMemo(
    () =>
      new Map(
        palette
          .flatMap((c) => c.symbols)
          .map((s) => [s.insert, DOMPurify.sanitize(convertLatexToMarkup(preview(s.insert)))]),
      ),
    [],
  )

  useEffect(() => {
    const mf = new MathfieldElement()
    // MathLive ne permet de lire ses réglages qu'une fois le champ dans la page.
    host.current?.append(mf)
    mf.mathVirtualKeyboardPolicy = 'manual'
    mf.popoverPolicy = 'off'
    mf.letterShapeStyle = 'french'
    mf.smartFence = true
    mf.inlineShortcuts = { ...mf.inlineShortcuts, '*': '\\times' }
    mf.keybindings = mf.keybindings.filter(
      (k) => !(Array.isArray(k.command) && k.command[0] === 'switchMode' && k.command[1] === 'latex'),
    )
    mf.menuItems = withoutCode(mf.menuItems)
    mf.setAttribute('aria-label', 'Équation')
    mf.value = value
    const emit = () => changed.current(mf.getValue('latex-expanded'))
    mf.addEventListener('input', emit)
    mf.addEventListener(
      'keydown',
      (e) => {
        // Le caractère produit compte, pas la touche : ainsi « / » fait une fraction
        // même en AZERTY, où il se tape avec Maj et la touche deux-points.
        const structure = structures[e.key]
        if (structure && !e.metaKey && !e.ctrlKey && !e.isComposing && mf.mode === 'math') {
          e.preventDefault()
          e.stopPropagation()
          mf.insert(structure, { selectionMode: 'placeholder', format: 'latex' })
          emit()
          return
        }
        if (e.key !== 'Enter' || e.shiftKey || e.altKey || e.isComposing) return
        e.preventDefault()
        e.stopPropagation()
        emit()
        mf.closest('form')?.requestSubmit()
      },
      { capture: true },
    )
    field.current = mf
    requestAnimationFrame(() => mf.focus())
    return () => {
      mf.remove()
      field.current = null
    }
    // La valeur initiale suffit : le champ garde ensuite son propre état.
  }, [])

  function insert(symbol: Symbol) {
    const mf = field.current
    if (!mf) return
    mf.insert(symbol.insert, { focus: true, selectionMode: 'placeholder', format: 'latex' })
    changed.current(mf.getValue('latex-expanded'))
  }

  function moveTab(e: KeyboardEvent, i: number) {
    const keyMap: Record<string, number> = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: palette.length - 1 }
    const next = keyMap[e.key]
    if (next === undefined) return
    e.preventDefault()
    const j = (next + palette.length) % palette.length
    setTab(j)
    setActive(0)
    tabs.current[j]?.focus()
  }

  const category = palette[tab]
  function moveKey(e: KeyboardEvent) {
    if (native) return
    const last = category.symbols.length - 1
    const keyMap: Record<string, number> = { ArrowRight: active + 1, ArrowLeft: active - 1, Home: 0, End: last }
    const next = keyMap[e.key]
    if (next === undefined) return
    e.preventDefault()
    const j = next > last ? 0 : next < 0 ? last : next
    setActive(j)
    keys.current[j]?.focus()
  }

  return (
    <div className="sd-math">
      <div ref={host} className="sd-math-field" />
      <p className="sd-math-help">
        <kbd>/</kbd> fraction · <kbd>^</kbd> puissance · <kbd>_</kbd> indice · <kbd>*</kbd> × · « sqrt » √ · « pi » π
        · <kbd>Tab</kbd> case suivante
      </p>
      <div role="tablist" aria-label="Catégories de symboles" className="sd-math-tabs">
        {palette.map((c, i) => (
          <button
            key={c.id}
            type="button"
            role="tab"
            id={'math-tab-' + c.id}
            aria-controls="math-symbols"
            aria-selected={tab === i}
            tabIndex={tab === i ? 0 : -1}
            ref={(el) => {
              tabs.current[i] = el
            }}
            onClick={() => {
              setTab(i)
              setActive(0)
            }}
            onKeyDown={(e) => moveTab(e, i)}
          >
            {c.label}
          </button>
        ))}
      </div>
      <div role="tabpanel" id="math-symbols" aria-labelledby={'math-tab-' + category.id}>
        <div
          role="toolbar"
          aria-label={category.label}
          className="sd-math-symbols"
          {...({ focusgroup: 'toolbar wrap' } as object)}
          onKeyDown={moveKey}
        >
          {category.symbols.map((symbol, i) => (
            <button
              key={symbol.insert}
              type="button"
              aria-label={symbol.label}
              title={symbol.label}
              tabIndex={native ? undefined : i === active ? 0 : -1}
              ref={(el) => {
                keys.current[i] = el
              }}
              onFocus={() => setActive(i)}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => insert(symbol)}
              dangerouslySetInnerHTML={{ __html: rendered.get(symbol.insert) ?? '' }}
            />
          ))}
        </div>
      </div>
    </div>
  )
}
