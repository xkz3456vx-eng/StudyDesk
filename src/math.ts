import {
  parse,
  isConstantNode,
  isFunctionNode,
  isOperatorNode,
  isParenthesisNode,
  isSymbolNode,
  type MathNode,
} from 'mathjs'

export type Formula = (x: number, a: number) => number

function factorial(n: number) {
  if (!Number.isInteger(n) || n < 0 || n > 170) return NaN
  let value = 1
  for (let k = 2; k <= n; k++) value *= k
  return value
}

const mean = (...xs: number[]) => xs.reduce((sum, x) => sum + x, 0) / xs.length
const functions = new Map<string, (...v: number[]) => number>([
  ['abs', Math.abs],
  ['sin', Math.sin],
  ['cos', Math.cos],
  ['tan', Math.tan],
  ['asin', Math.asin],
  ['acos', Math.acos],
  ['atan', Math.atan],
  ['exp', Math.exp],
  ['sqrt', Math.sqrt],
  ['ln', Math.log],
  ['log', Math.log10],
  ['floor', Math.floor],
  ['ceil', Math.ceil],
  ['round', Math.round],
  ['mean', mean],
  ['min', Math.min],
  ['max', Math.max],
  [
    'std',
    (...xs) => {
      const m = mean(...xs)
      return Math.sqrt(mean(...xs.map((x) => (x - m) ** 2)))
    },
  ],
])
const operators = new Map<string, (l: number, r: number) => number>([
  ['+', (l, r) => l + r],
  ['-', (l, r) => l - r],
  ['*', (l, r) => l * r],
  ['/', (l, r) => l / r],
  ['^', Math.pow],
])

// mathjs provides the grammar only. Never compile or evaluate arbitrary ASTs.
// Keep computation bounded even for expressions coming from a restored notebook.
function expression(input: string) {
  if (!input.trim() || input.length > 180 || !/^[a-zA-Zπ0-9., +\-−*/×÷^!()]+$/.test(input)) {
    throw new Error('Expression invalide ou trop longue.')
  }
  const normalized = input
    .replaceAll('×', '*')
    .replaceAll('÷', '/')
    .replaceAll('−', '-')
    .replace(/(^|[^a-zA-Z])([ax]) *\(/g, '$1$2*(')
  return parse(normalized)
}

export function formula(input: string, variables = true): Formula {
  let remaining = 120
  function visit(node: MathNode): Formula {
    if (--remaining < 0) throw new Error('Expression trop complexe.')
    if (isParenthesisNode(node)) return visit(node.content)
    if (isConstantNode(node) && Number.isFinite(node.value)) return () => Number(node.value)
    if (isSymbolNode(node)) {
      if (node.name === 'pi' || node.name === 'π') return () => Math.PI
      if (node.name === 'e') return () => Math.E
      if (variables && node.name === 'x') return (x) => x
      if (variables && node.name === 'a') return (_, a) => a
    }
    if (isOperatorNode(node)) {
      const [left, right] = node.args.map(visit)
      if (node.args.length === 1) {
        if (node.op === '-') return (x, a) => -left(x, a)
        if (node.op === '+') return left
        if (node.op === '!') return (x, a) => factorial(left(x, a))
      }
      const op = operators.get(node.op)
      if (op && node.args.length === 2) return (x, a) => op(left(x, a), right(x, a))
    }
    if (isFunctionNode(node) && isSymbolNode(node.fn)) {
      const f = functions.get(node.fn.name)
      const args: Formula[] = node.args.map(visit)
      if (f && (args.length === 1 || (args.length && ['min', 'max', 'mean', 'std'].includes(node.fn.name)))) {
        return (x, a) => f(...args.map((arg) => arg(x, a)))
      }
    }
    throw new Error('Opération ou variable non prise en charge.')
  }
  return visit(expression(input))
}

export type Scalar = (x: number) => number

// Numerical estimates. Return NaN if no sign change or if a pole was bisected.
export function root(f: Scalar, l: number, r: number) {
  const fl = f(l),
    fr = f(r)
  if (!Number.isFinite(fl) || !Number.isFinite(fr)) return NaN
  if (fl === 0) return l
  if (fr === 0) return r
  if (Math.sign(fl) === Math.sign(fr)) return NaN
  for (let i = 0; i < 60; i++) {
    const x = (l + r) / 2,
      y = f(x)
    if (!Number.isFinite(y)) return NaN
    if (y === 0) return x
    if (Math.sign(y) === Math.sign(fl)) l = x
    else r = x
  }
  const result = (l + r) / 2
  return Math.abs(f(result)) < 1e-8 ? result : NaN
}

export function integral(f: Scalar, l: number, r: number) {
  const h = (r - l) / 512
  let sum = f(l) + f(r)
  for (let i = 1; i < 512; i++) sum += f(l + i * h) * (i % 2 ? 4 : 2)
  return (sum * h) / 3
}

export function slope(f: Scalar, x: number) {
  const h = 1e-5 * Math.max(1, Math.abs(x))
  const left = (f(x) - f(x - h)) / h,
    right = (f(x + h) - f(x)) / h
  if (Math.abs(left - right) > 1e-3 * Math.max(1, Math.abs(left), Math.abs(right))) return NaN
  return (left + right) / 2
}

export type Point = { x: number; y: number }
export type View = { center: Point; scale: number }
export function frame(view: View, width: number, height: number) {
  const { center, scale } = view
  const screen = ({ x, y }: Point) => ({
    x: width / 2 + (x - center.x) * scale,
    y: height / 2 - (y - center.y) * scale,
  })
  const world = ({ x, y }: Point) => ({
    x: center.x + (x - width / 2) / scale,
    y: center.y - (y - height / 2) / scale,
  })
  function curve(f: Scalar) {
    let path = '',
      lastY = NaN
    const step = Math.max(1, width / 1600)
    for (let px = 0; px <= width; px += step) {
      const { x } = world({ x: px, y: 0 })
      const { y } = screen({ x, y: f(x) })
      if (Number.isFinite(y) && Math.abs(y) < height * 4) {
        const jump = Math.max(y, lastY) > height && Math.min(y, lastY) < 0
        path += (Number.isFinite(lastY) && !jump ? 'L' : 'M') + px.toFixed(2) + ',' + y.toFixed(2)
        lastY = y
      } else lastY = NaN
    }
    return path
  }
  const exponent = 10 ** Math.floor(Math.log10(44 / scale))
  const tick = [1, 2, 5, 10].find((n) => n * exponent * scale >= 44)! * exponent
  function ticks(start: number, end: number) {
    const count = Math.ceil((end - start) / tick) + 1
    return Array.from({ length: count }, (_, i) => (Math.ceil(start / tick) + i) * tick)
  }
  const start = world({ x: 0, y: height }),
    end = world({ x: width, y: 0 })
  return { screen, world, curve, xTicks: ticks(start.x, end.x), yTicks: ticks(start.y, end.y) }
}

// Catmull–Rom interpolation follows the given order, including vertical runs.
export function joinPoints(points: Point[], style: 'Ligne brisée' | 'Courbe' | 'Polygone') {
  if (points.length < 2) return ''
  let d = 'M' + points[0].x + ',' + points[0].y
  for (let i = 1; i < points.length; i++) {
    const p = points[i - 1],
      q = points[i]
    if (style === 'Courbe') {
      const prev = points[i - 2] ?? p,
        next = points[i + 1] ?? q
      d +=
        'C' +
        (p.x + (q.x - prev.x) / 6) +
        ',' +
        (p.y + (q.y - prev.y) / 6) +
        ' ' +
        (q.x - (next.x - p.x) / 6) +
        ',' +
        (q.y - (next.y - p.y) / 6) +
        ' '
    } else d += 'L'
    d += q.x + ',' + q.y
  }
  return style === 'Polygone' ? d + 'Z' : d
}

// Ascending powers of x. Coefficients use the same floating-point domain
// as plotted expressions. Cap every intermediate degree, not only the result.
export function polynomial(input: string, a: number) {
  function check(p: number[]) {
    if (p.length > 17 || !p.every(Number.isFinite))
      throw new Error('Dépassement du degré ou de la précision.')
    while (p.length > 1 && p.at(-1) === 0) p.pop()
    return p
  }
  function multiply(l: number[], r: number[]) {
    const p = Array(l.length + r.length - 1).fill(0)
    for (let i = 0; i < l.length; i++) for (let j = 0; j < r.length; j++) p[i + j] += l[i] * r[j]
    return check(p)
  }
  function visit(node: MathNode): number[] {
    if (isParenthesisNode(node)) return visit(node.content)
    if (isConstantNode(node) && Number.isFinite(node.value)) return [Number(node.value)]
    if (isSymbolNode(node)) {
      if (node.name === 'x') return [0, 1]
      if (node.name === 'a') return [a]
      if (node.name === 'pi' || node.name === 'π') return [Math.PI]
      if (node.name === 'e') return [Math.E]
    }
    if (isOperatorNode(node)) {
      const [l, r] = node.args.map(visit)
      if (node.op === '+' || node.op === '-') {
        const sign = node.op === '+' ? 1 : -1
        if (!r) return l.map((c) => sign * c)
        return check(
          Array.from({ length: Math.max(l.length, r.length) }, (_, i) => (l[i] ?? 0) + sign * (r[i] ?? 0)),
        )
      }
      if (node.op === '*') return multiply(l, r)
      if (node.op === '/' && r.length === 1 && r[0] !== 0) return check(l.map((c) => c / r[0]))
      if (node.op === '^' && r.length === 1 && Number.isInteger(r[0]) && r[0] >= 0 && r[0] <= 16) {
        let p = [1]
        for (let i = 0; i < r[0]; i++) p = multiply(p, l)
        return p
      }
    }
    throw new Error('Expression hors du domaine polynomial.')
  }
  const expanded = visit(expression(input))
  const derivative = expanded.length === 1 ? [0] : check(expanded.slice(1).map((c, i) => c * (i + 1)))
  const primitive = [0, ...expanded.map((c, i) => c / (i + 1))]
  const [c, b, q] = expanded
  let roots: number[] | undefined
  if (expanded.length === 2) roots = [-c / b]
  if (expanded.length === 3) {
    const delta = b * b - 4 * q * c
    if (Number.isFinite(delta)) {
      const z = -(b + (b < 0 ? -1 : 1) * Math.sqrt(delta)) / 2
      roots = delta < 0 ? [] : delta === 0 ? [-b / (2 * q)] : [z / q, c / z].sort((l, r) => l - r)
    }
  }
  return { expanded, derivative, primitive, roots }
}

export function showPolynomial(coefficients: number[]) {
  return (
    coefficients
      .map((coefficient, i) => {
        if (!coefficient) return ''
        const magnitude = Math.abs(coefficient)
        const scalar = i && magnitude === 1 ? '' : String(+magnitude.toPrecision(10))
        return (coefficient < 0 ? ' − ' : ' + ') + scalar + (i > 0 ? 'x' : '') + (i > 1 ? '^' + i : '')
      })
      .reverse()
      .join('')
      .trim()
      .replace(/^\+ /, '') || '0'
  )
}
