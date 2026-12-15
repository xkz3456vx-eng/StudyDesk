import { useEffect, useMemo, useRef, useState, type PointerEvent } from 'react'
import {
  Calculator,
  ChartSpline,
  Download,
  Grid2X2,
  Hand,
  Minus,
  Plus,
  Redo2,
  Ruler,
  Scan,
  Undo2,
  X,
} from 'lucide-react'
import { z } from 'zod'
import type { Item } from './types'
import {
  formula,
  frame,
  joinPoints,
  polynomial,
  showPolynomial,
  root,
  integral,
  slope,
  type Point,
  type Scalar,
} from './math'
import { useDraft } from './useDraft'
import './math.css'

const palette = ['#4359cf', '#d43961', '#008970', '#b95f00', '#8c44c7', '#0e799f']
const shapeNames = ['Segment', 'Droite', 'Vecteur', 'Cercle'] as const
const strokes = ['Aucune liaison', 'Ligne brisée', 'Courbe', 'Polygone'] as const
const coord = z.number().min(-1e6).max(1e6)
const color = z.string().regex(/^#[0-9a-f]{6}$/i)
const schema = z.object({
  stroke: z.enum(strokes).default('Aucune liaison'),
  strokeColor: color.default('#008970'),
  u: coord.default(0),
  v: coord.default(2),
  tangent: z.boolean().default(false),
  mode: z.enum(['Construction', 'Fonctions', 'Calcul']),
  center: z.object({ x: coord, y: coord }),
  scale: z.number().min(2).max(800),
  grid: z.boolean(),
  a: z.number().min(-10).max(10),
  curves: z
    .array(z.object({ value: z.string().max(180), color }))
    .min(1)
    .max(6),
  points: z.array(z.object({ x: coord, y: coord, label: z.string().max(24) })).max(150),
  shapes: z
    .array(
      z.object({ kind: z.enum(shapeNames), from: z.int().nonnegative(), to: z.int().nonnegative(), color }),
    )
    .max(300),
  history: z.array(z.object({ expr: z.string().max(180), value: z.number() })).max(20),
})
type Sheet = z.infer<typeof schema>
type Update = (patch: Partial<Sheet>) => void
const origin = { center: { x: 0, y: 0 }, scale: 52 }
const blank: Sheet = {
  ...origin,
  u: 0,
  v: 2,
  tangent: false,
  stroke: 'Aucune liaison',
  strokeColor: '#008970',
  grid: true,
  mode: 'Construction',
  a: 1,
  curves: [{ value: '', color: palette[0] }],
  points: [],
  shapes: [],
  history: [],
}
const fmt = (x: number) => (Number.isFinite(x) ? String(+x.toPrecision(9)) : '—')
const round = (p: Point) => ({ x: +p.x.toFixed(3), y: +p.y.toFixed(3) })
const valid = (p: Point) => Math.max(Math.abs(p.x), Math.abs(p.y)) <= 1e6
const without = <T,>(all: T[], i: number) => all.filter((_, k) => k !== i)
const replace = <T,>(all: T[], i: number, obj: Partial<T>) =>
  all.map((v, k) => (k === i ? { ...v, ...obj } : v))

function NumberBox({ value, label, change }: { value: number; label: string; change: (n: number) => void }) {
  const [text, setText] = useState(String(value))
  useEffect(() => setText(String(value)), [value])
  return (
    <input
      type="number"
      step="any"
      value={text}
      aria-label={label}
      onBlur={() => setText(String(value))}
      onChange={(e) => {
        setText(e.target.value)
        const n = e.target.valueAsNumber
        if (Number.isFinite(n) && Math.abs(n) <= 1e6) change(n)
      }}
    />
  )
}

function CalculatorPane({ sheet, update }: { sheet: Sheet; update: Update }) {
  const [expr, setExpr] = useState('')
  const [error, setError] = useState(false)
  const field = useRef<HTMLInputElement>(null)
  return (
    <>
      <h3>Calcul scientifique</h3>
      <form
        onSubmit={(e) => {
          e.preventDefault()
          try {
            const value = formula(expr, false)(0, 0)
            if (!Number.isFinite(value)) throw new Error()
            update({ history: [{ expr, value }, ...sheet.history].slice(0, 20) })
            setError(false)
            setExpr('')
          } catch {
            setError(true)
          }
        }}
      >
        <input
          ref={field}
          aria-label="Expression"
          value={expr}
          maxLength={180}
          placeholder="sqrt(2) + cos(pi)"
          onChange={(e) => setExpr(e.target.value)}
        />
        <div className="lab-keys">
          {[
            'sin(',
            'cos(',
            'tan(',
            'sqrt(',
            'ln(',
            'log(',
            'π',
            '^',
            '7',
            '8',
            '9',
            '÷',
            '4',
            '5',
            '6',
            '×',
            '1',
            '2',
            '3',
            '−',
            '0',
            '.',
            '(',
            ')',
            '!',
            '+',
            'AC',
          ].map((v) => (
            <button
              type="button"
              key={v}
              onClick={() => {
                const input = field.current!
                if (v === 'AC') setExpr('')
                else if (expr.length + v.length <= 180) {
                  input.setRangeText(v, input.selectionStart!, input.selectionEnd!, 'end')
                  setExpr(input.value)
                }
                input.focus()
              }}
            >
              {v}
            </button>
          ))}
          <button className="lab-primary" type="submit">
            =
          </button>
        </div>
      </form>
      {error && <p role="alert">Expression invalide ou résultat non réel ou infini.</p>}
      <p>
        Angles en radians. Utilisez le point décimal. Statistiques avec mean(1,2,3) et std(1,2,3) pour la
        population.
      </p>
      {sheet.history.map(({ expr, value }, i) => (
        <button className="lab-result" key={i} onClick={() => setExpr(String(value))}>
          {expr}
          <strong>{fmt(value)}</strong>
        </button>
      ))}
    </>
  )
}

function PolynomialPane({ value, a }: { value: string; a: number }) {
  const result = useMemo(() => {
    try {
      return polynomial(value, a)
    } catch {
      return null
    }
  }, [value, a])
  if (!result) return null
  const { expanded, derivative, primitive, roots } = result
  const leading = expanded.at(-1)!
  return (
    <details>
      <summary>Calcul polynomial</summary>
      <p>Pour a = {fmt(a)}, coefficients arrondis</p>
      <div>f(x) = {showPolynomial(expanded)}</div>
      <div>f′(x) = {showPolynomial(derivative)}</div>
      <div>F(x) = {showPolynomial(primitive)} + C</div>
      {roots &&
        roots.every(Number.isFinite) &&
        (roots.length ? (
          <>
            <div>Zéros réels ≈ {roots.map(fmt).join(' et ')}</div>
            {expanded.length === 3 && (
              <div>
                f(x) ≈ {leading === 1 ? '' : fmt(leading)}
                {roots.map((r) => '(x ' + (r < 0 ? '+' : '−') + ' ' + fmt(Math.abs(r)) + ')').join('')}
                {roots.length === 1 && '²'}
              </div>
            )}
          </>
        ) : (
          <div>Aucun zéro réel</div>
        ))}
    </details>
  )
}

function Analysis({
  f,
  second,
  sheet,
  update,
}: {
  f: Scalar
  second?: Scalar
  sheet: Sheet
  update: Update
}) {
  const { u: x, v: r, tangent } = sheet
  const rows = [
    ['f(u)', f(x)],
    ['Pente en u', slope(f, x)],
    ['Intégrale de u à v', integral(f, x, r)],
    ['Zéro entre u et v', root(f, x, r)],
  ] as const
  return (
    <>
      <h3>Étudier la première courbe</h3>
      <div className="lab-row">
        u <NumberBox label="u" value={x} change={(u) => update({ u })} /> v{' '}
        <NumberBox label="v" value={r} change={(v) => update({ v })} />
      </div>
      <label>
        <input type="checkbox" checked={tangent} onChange={(e) => update({ tangent: e.target.checked })} />{' '}
        Tangente en u
      </label>
      {rows.map(([label, val]) => (
        <div key={label} className="lab-stat">
          {label}
          <b>{fmt(val)}</b>
        </div>
      ))}
      {second && (
        <div className="lab-stat">
          Intersection f, g (x)<b>{fmt(root((t) => f(t) - second(t), x, r))}</b>
        </div>
      )}
      <p>
        Estimations numériques sur un intervalle continu. Zéro et intersection par changement de signe. Un
        tiret indique un résultat indéterminé.
      </p>
      <PolynomialPane value={sheet.curves[0].value} a={sheet.a} />
      <details>
        <summary>Tableau de valeurs</summary>
        <table>
          <thead>
            <tr>
              <th>x</th>
              <th>f(x)</th>
            </tr>
          </thead>
          <tbody>
            {Array.from({ length: 11 }, (_, i) => x + ((r - x) * i) / 10).map((v, i) => (
              <tr key={i}>
                <td>{fmt(v)}</td>
                <td>{fmt(f(v))}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
    </>
  )
}

function Geometry({
  sheet,
  update,
  addPoint,
}: {
  sheet: Sheet
  update: Update
  addPoint: (p: Point) => void
}) {
  const [kind, setKind] = useState<Sheet['shapes'][number]['kind']>('Segment')
  const [from, setFrom] = useState(0),
    [to, setTo] = useState(1)
  const { points, shapes } = sheet
  function select(index: number, set: (n: number) => void, title: string) {
    return (
      <select value={index} aria-label={title} onChange={(e) => set(+e.target.value)}>
        {points.map((p, i) => (
          <option value={i} key={i}>
            {p.label || i + 1}
          </option>
        ))}
      </select>
    )
  }
  return (
    <>
      <h3>Points</h3>
      <p>
        Cliquez dans le repère ou saisissez les coordonnées. Faites glisser les points pour ajuster la figure.
      </p>
      {points.length > 0 && (
        <div className="lab-coords">
          <b>Nom</b>
          <b>x</b>
          <b>y</b>
        </div>
      )}
      {points.map((p, i) => {
        const change = (patch: Partial<typeof p>) => update({ points: replace(points, i, patch) })
        return (
          <div key={i} className="lab-coords">
            <input
              aria-label={'Nom du point ' + (i + 1)}
              maxLength={24}
              value={p.label}
              onChange={(e) => change({ label: e.target.value })}
            />
            <NumberBox value={p.x} label={'Abscisse ' + p.label} change={(x) => change({ x })} />
            <NumberBox value={p.y} label={'Ordonnée ' + p.label} change={(y) => change({ y })} />
            <button
              title="Supprimer le point et ses tracés"
              onClick={() => {
                const shift = (n: number) => (n > i ? n - 1 : n)
                update({
                  points: without(points, i),
                  shapes: shapes
                    .filter((s) => s.from !== i && s.to !== i)
                    .map((s) => ({ ...s, from: shift(s.from), to: shift(s.to) })),
                })
                setFrom(0)
                setTo(1)
              }}
            >
              <X size={14} />
            </button>
          </div>
        )
      })}
      <button disabled={points.length >= 150} onClick={() => addPoint(sheet.center)}>
        <Plus size={15} />
        Ajouter un point
      </button>
      {points.length >= 2 && (
        <>
          <h3>Relier tous les points dans l’ordre</h3>
          <div className="lab-row">
            <input
              type="color"
              aria-label="Couleur de la liaison"
              value={sheet.strokeColor}
              onChange={(e) => update({ strokeColor: e.target.value })}
            />
            <select
              value={sheet.stroke}
              aria-label="Liaison des points"
              onChange={(e) => update({ stroke: e.target.value as Sheet['stroke'] })}
            >
              {strokes.map((name) => (
                <option key={name}>{name}</option>
              ))}
            </select>
          </div>
          <h3>Construire</h3>
          <select
            value={kind}
            aria-label="Type de figure"
            onChange={(e) => setKind(e.target.value as typeof kind)}
          >
            {shapeNames.map((name) => (
              <option key={name}>{name}</option>
            ))}
          </select>
          <div className="lab-row">
            {select(from, setFrom, 'Départ ou centre')}
            {select(to, setTo, 'Arrivée ou point du cercle')}
            <button
              className="lab-primary"
              disabled={from === to || shapes.length >= 300 || !points[from] || !points[to]}
              onClick={() =>
                update({
                  shapes: [...shapes, { kind, from, to, color: palette[shapes.length % palette.length] }],
                })
              }
            >
              Tracer
            </button>
          </div>
          {kind === 'Cercle' && <p>Le premier point est le centre, le second fixe le rayon.</p>}
        </>
      )}
      {shapes.map((s, i) => (
        <div className="lab-row" key={i}>
          <input
            type="color"
            aria-label="Couleur du tracé"
            value={s.color}
            onChange={(e) => update({ shapes: replace(shapes, i, { color: e.target.value }) })}
          />
          <span>
            {s.kind} {points[s.from].label} → {points[s.to].label}
          </span>
          <button title="Retirer ce tracé" onClick={() => update({ shapes: without(shapes, i) })}>
            <X size={14} />
          </button>
        </div>
      ))}
    </>
  )
}

export default function MathLab({
  item,
  onSave,
}: {
  item: Item
  onSave: (patch: Partial<Item>) => Promise<Item>
}) {
  const { draft, edit, status, failure, flush } = useDraft(item, onSave)
  const sheet: Sheet = useMemo(() => {
    const saved = schema.safeParse(draft.meta.graph)
    if (!saved.success) return blank
    return {
      ...saved.data,
      shapes: saved.data.shapes.filter(
        (s) => s.from < saved.data.points.length && s.to < saved.data.points.length,
      ),
    }
  }, [draft.meta])
  const [past, setPast] = useState<Sheet[]>([]),
    [future, setFuture] = useState<Sheet[]>([])
  const [hand, setHand] = useState(false)
  const { u: x, tangent } = sheet
  const svg = useRef<SVGSVGElement>(null)
  const drag = useRef<{ start: Sheet; pos: Point; point?: number; moved: boolean } | null>(null)
  const [{ width, height }, resize] = useState({ width: 750, height: 600 })
  const { center, scale, points, curves, mode, a } = sheet
  const manual = mode === 'Construction'
  const pane = !manual || hand
  const setSheet = (graph: Sheet) => edit({ meta: { ...draft.meta, graph } })
  function update(patch: Partial<Sheet>) {
    setPast([...past.slice(-49), sheet])
    setFuture([])
    setSheet({ ...sheet, ...patch })
  }
  function addPoint(p: Point) {
    if (!valid(p) || points.length >= 150) return
    let n = 0
    const name = () => String.fromCharCode(65 + (n % 26)) + (n >= 26 ? String(Math.floor(n / 26)) : '')
    while (points.some((p) => p.label === name())) n++
    update({
      points: [
        ...points,
        {
          ...round(p),
          label: name(),
        },
      ],
    })
  }
  const zoom = (factor: number) => update({ scale: Math.min(800, Math.max(2, scale * factor)) })
  useEffect(() => {
    if (!svg.current) return
    const observer = new ResizeObserver(([entry]) =>
      resize({ width: entry.contentRect.width, height: entry.contentRect.height }),
    )
    observer.observe(svg.current)
    return () => observer.disconnect()
  }, [])
  const { screen, world, curve, xTicks, yTicks } = useMemo(
    () => frame({ center, scale }, width, height),
    [center, scale, width, height],
  )
  const o = screen({ x: 0, y: 0 })
  const functions = useMemo(
    () =>
      curves.map(({ value }) => {
        if (!value || manual) return
        try {
          const f = formula(value)
          return (t: number) => f(t, a)
        } catch {
          return
        }
      }),
    [curves, a, manual],
  )
  const paths = useMemo(() => functions.map((f) => f && curve(f)), [curve, functions])
  const f = functions[0]
  const m = f && tangent ? slope(f, x) : NaN
  const intercept = f && tangent ? f(x) : NaN
  const position = (e: PointerEvent<SVGSVGElement>) => {
    const rect = svg.current!.getBoundingClientRect()
    return { x: e.clientX - rect.left, y: e.clientY - rect.top }
  }
  const [exportError, setExportError] = useState('')
  async function download() {
    const drawing = svg.current!.cloneNode(true) as SVGSVGElement
    drawing.setAttribute('width', String(width))
    drawing.setAttribute('height', String(height))
    const markup = new XMLSerializer().serializeToString(drawing)
    setExportError('')
    try {
      await window.desk.call('exportSvg', { svg: markup, title: draft.title })
    } catch (e) {
      setExportError(e instanceof Error ? e.message : typeof e === 'string' ? e : 'Échec de l’export SVG.')
    }
  }
  if (sheet === blank && draft.meta.graph !== undefined) {
    return (
      <p role="alert">
        Impossible d’ouvrir cette figure sans risquer de perdre des données. Vérifiez la version du fichier.
      </p>
    )
  }
  return (
    <section className="math-lab">
      <div className="lab-top">
        <input
          aria-label="Titre du graphique"
          value={draft.title}
          maxLength={160}
          onChange={(e) => edit({ title: e.target.value })}
        />
        <small aria-live="polite">{status}</small>
        <button
          title="Annuler"
          disabled={!past.length}
          onClick={() => {
            setFuture([...future, sheet])
            setSheet(past.at(-1)!)
            setPast(past.slice(0, -1))
          }}
        >
          <Undo2 size={16} />
        </button>
        <button
          title="Rétablir"
          disabled={!future.length}
          onClick={() => {
            setPast([...past, sheet])
            setSheet(future.at(-1)!)
            setFuture(future.slice(0, -1))
          }}
        >
          <Redo2 size={16} />
        </button>
        <button onClick={download}>
          <Download size={16} />
          SVG
        </button>
      </div>
      {exportError && <div role="alert">{exportError}</div>}
      {failure && (
        <div role="alert">
          {failure} <button onClick={() => void flush()}>Réessayer</button>
        </div>
      )}
      <div className="lab-body">
        <div className="lab-controls">
          <div className="lab-modes">
            {(
              [
                ['Construction', Ruler],
                ['Fonctions', ChartSpline],
                ['Calcul', Calculator],
              ] as const
            ).map(([v, Icon]) => (
              <button
                key={v}
                aria-pressed={mode === v}
                onClick={() => {
                  setHand(false)
                  update({ mode: v })
                }}
              >
                <Icon size={16} />
                {v}
              </button>
            ))}
          </div>
          {manual ? (
            <Geometry {...{ sheet, update, addPoint }} />
          ) : mode === 'Calcul' ? (
            <CalculatorPane {...{ sheet, update }} />
          ) : (
            <>
              <h3>Courbes</h3>
              {curves.map((c, i) => {
                const label = 'fghijk'[i] + '(x)'
                return (
                  <div key={i}>
                    <div className="lab-row">
                      <input
                        aria-label={'Couleur ' + label}
                        type="color"
                        value={c.color}
                        onChange={(e) => update({ curves: replace(curves, i, { color: e.target.value }) })}
                      />
                      {label} =
                      <input
                        aria-label={label}
                        value={c.value}
                        maxLength={180}
                        placeholder="a sin(x)"
                        onChange={(e) => update({ curves: replace(curves, i, { value: e.target.value }) })}
                      />
                      {curves.length > 1 && (
                        <button
                          title="Retirer la courbe"
                          onClick={() => update({ curves: without(curves, i) })}
                        >
                          <X size={14} />
                        </button>
                      )}
                    </div>
                    {c.value && !functions[i] && <small role="alert">Expression invalide</small>}
                  </div>
                )
              })}
              <button
                disabled={curves.length >= 6}
                onClick={() => update({ curves: [...curves, { value: '', color: palette[curves.length] }] })}
              >
                <Plus size={15} />
                Ajouter une fonction
              </button>
              <div className="lab-row">
                a = {a}
                <input
                  aria-label="Paramètre a"
                  type="range"
                  min="-10"
                  max="10"
                  step=".1"
                  value={a}
                  onChange={(e) => update({ a: +e.target.value })}
                />
              </div>
              <p>
                Exemples en radians
                <br />
                x^2 − 3 &nbsp;·&nbsp; sqrt(x) &nbsp;·&nbsp; a cos(x)
              </p>
              {f && <Analysis {...{ f, second: functions[1], sheet, update }} />}
            </>
          )}
        </div>
        <div className="lab-plane">
          <div className="lab-float">
            {manual && (
              <button title="Déplacer le repère" aria-pressed={hand} onClick={() => setHand(!hand)}>
                <Hand size={17} />
              </button>
            )}
            <button
              title="Quadrillage"
              aria-pressed={sheet.grid}
              onClick={() => update({ grid: !sheet.grid })}
            >
              <Grid2X2 size={17} />
            </button>
            <button title="Réduire" onClick={() => zoom(1 / 1.35)}>
              <Minus size={17} />
            </button>
            <button title="Agrandir" onClick={() => zoom(1.35)}>
              <Plus size={17} />
            </button>
            <button title="Recentrer" onClick={() => update(origin)}>
              <Scan size={17} />
            </button>
          </div>
          <svg
            ref={svg}
            aria-label="Repère cartésien"
            role="img"
            style={{ cursor: pane ? 'grab' : 'crosshair' }}
            fontFamily="system-ui"
            fontSize="11"
            onPointerDown={(e) => {
              if (e.button !== 0 || !e.isPrimary) return
              svg.current!.setPointerCapture(e.pointerId)
              const pos = position(e)
              const index = points.findIndex((p) => Math.hypot(screen(p).x - pos.x, screen(p).y - pos.y) < 12)
              if (!pane && index === -1) addPoint(world(pos))
              else drag.current = { pos, start: sheet, point: pane ? undefined : index, moved: false }
            }}
            onPointerMove={(e) => {
              const d = drag.current
              if (!d || !e.isPrimary) return
              const p = position(e)
              const dx = (p.x - d.pos.x) / scale,
                dy = (p.y - d.pos.y) / scale
              const old = d.point === undefined ? d.start.center : d.start.points[d.point]
              const dest =
                d.point === undefined
                  ? { x: old.x - dx, y: old.y + dy }
                  : round({ x: old.x + dx, y: old.y - dy })
              if (!valid(dest)) return
              if (!d.moved) {
                setPast([...past.slice(-49), d.start])
                setFuture([])
                d.moved = true
              }
              setSheet(
                d.point === undefined
                  ? { ...sheet, center: dest }
                  : { ...sheet, points: replace(points, d.point, dest) },
              )
            }}
            onLostPointerCapture={() => {
              drag.current = null
            }}
          >
            <rect width="100%" height="100%" fill="#fff" />
            {xTicks.map((t) => (
              <g key={t} transform={'translate(' + screen({ x: t, y: 0 }).x + ',0)'}>
                {sheet.grid && <line y2={height} stroke="#e5e9f1" />}
                <text y={Math.max(14, Math.min(height - 8, o.y + 16))} fill="#606d7f" textAnchor="middle">
                  {fmt(t)}
                </text>
              </g>
            ))}
            {yTicks.map(
              (t) =>
                t !== 0 && (
                  <g key={t} transform={'translate(0,' + screen({ x: 0, y: t }).y + ')'}>
                    {sheet.grid && <line x2={width} stroke="#e5e9f1" />}
                    <text
                      x={Math.max(38, Math.min(width - 8, o.x - 7))}
                      y="4"
                      fill="#606d7f"
                      textAnchor="end"
                    >
                      {fmt(t)}
                    </text>
                  </g>
                ),
            )}
            <path d={'M0 ' + o.y + 'H' + width + ' M' + o.x + ' 0V' + height} stroke="#8190a4" />
            {paths.map(
              (d, i) => d && <path key={i} d={d} stroke={curves[i].color} strokeWidth={2.5} fill="none" />,
            )}
            {f && Number.isFinite(m) && (
              <path
                d={curve((u) => intercept + m * (u - x))}
                stroke="#405064"
                strokeDasharray="6 4"
                strokeWidth={2}
                fill="none"
              />
            )}
            {sheet.stroke !== 'Aucune liaison' && (
              <path
                d={joinPoints(points.map(screen), sheet.stroke)}
                stroke={sheet.strokeColor}
                strokeWidth={2}
                fill="none"
              />
            )}
            {sheet.shapes.map(({ from, to, kind, color }, i) => {
              const s = screen(points[from]),
                t = screen(points[to]),
                dx = t.x - s.x,
                dy = t.y - s.y
              const len = Math.hypot(dx, dy)
              if (!len) return null
              const r = kind === 'Droite' ? (Math.hypot(width, height) + Math.hypot(s.x, s.y)) / len : 0
              return (
                <g key={i} stroke={color} fill="none" strokeWidth={2}>
                  {kind === 'Cercle' ? (
                    <circle cx={s.x} cy={s.y} r={len} />
                  ) : (
                    <line x1={s.x - r * dx} y1={s.y - r * dy} x2={t.x + r * dx} y2={t.y + r * dy} />
                  )}
                  {kind === 'Vecteur' && (
                    <path
                      d="M-14 -5L-4 0L-14 5"
                      transform={
                        'translate(' +
                        t.x +
                        ' ' +
                        t.y +
                        ') rotate(' +
                        (Math.atan2(dy, dx) * 180) / Math.PI +
                        ')'
                      }
                    />
                  )}
                </g>
              )
            })}
            {points.map((p, i) => (
              <g key={i} transform={'translate(' + screen(p).x + ',' + screen(p).y + ')'} fill="#243f8c">
                <circle r={5} stroke="white" strokeWidth={1.5} />
                <text x={7} y={-7} fontSize={13} fontWeight={600}>
                  {p.label}
                </text>
              </g>
            ))}
            {paths.some(Boolean) && (
              <g transform={'translate(12,' + Math.max(12, height - 12 - 20 * paths.length) + ')'}>
                {paths.map(
                  (d, i) =>
                    d && (
                      <g key={i} transform={'translate(0,' + i * 20 + ')'}>
                        <rect
                          width={Math.min(width - 24, 24 + curves[i].value.length * 8 + 48)}
                          height={20}
                          fill="#ffffff"
                          fillOpacity={0.88}
                          rx={4}
                        />
                        <text x={8} y={14} fill={curves[i].color} fontSize={12}>
                          {'fghijk'[i]}(x) = {curves[i].value}
                        </text>
                      </g>
                    ),
                )}
              </g>
            )}
          </svg>
        </div>
      </div>
    </section>
  )
}
