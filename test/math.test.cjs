const { test } = require('node:test')
const assert = require('node:assert/strict')
const { formula, frame, root, integral, slope } = require('../src/math.ts')

test('Calcul en radians, paramètre, statistiques et notation scolaire', () => {
  assert.equal(formula('a sin(π / 2) + 2x^2')(3, 2), 20)
  assert.equal(formula('sqrt(16) × 5! ÷ 4')(), 120)
  assert.equal(formula('mean(1,2,3) + std(1,3)')(), 3)
  assert.equal(formula('−2^2')(), -4)
  assert.ok(Number.isNaN(formula('171!')()))
})

test('Seules les opérations scalaires prévues sont interprétées', () => {
  for (const expression of [
    '3;4',
    'x=4',
    'mean()',
    'sqrt(1,2)',
    'import(3)',
    'x.y',
    'sin.constructor(3)',
    '1:999999',
    'eval(1)',
    'constructor(1)',
    '2+'.repeat(100) + '1',
  ]) {
    assert.throws(() => formula(expression), expression)
  }
  assert.throws(() => formula('a + x', false))
})

test('Estimation numérique et cas sans solution garantie', () => {
  assert.ok(Math.abs(root((x) => x * x - 2, 0, 3) - Math.SQRT2) < 1e-10)
  assert.ok(Number.isNaN(root((x) => 1 / x, -1, 1)))
  assert.ok(Number.isNaN(root((x) => x * x + 1, -1, 1)))
  assert.ok(Math.abs(slope((x) => x * x, 4) - 8) < 1e-8)
  assert.ok(Number.isNaN(slope(Math.abs, 0)))
  assert.ok(Math.abs(integral(Math.sin, Math.PI, 0) + 2) < 1e-8)
})

test('Repère réversible, sans segment à travers le pôle de 1/x', () => {
  const view = frame({ center: { x: 1, y: 2 }, scale: 40 }, 800, 600)
  const p = { x: -4, y: 3 }
  assert.deepEqual(view.world(view.screen(p)), p)
  assert.equal(view.curve((x) => 1 / x).split('M').length, 3)
  assert.equal(view.curve((x) => Math.sqrt(x)).includes('NaN'), false)
})

test('Le tracé manuel suit les points dans leur ordre de création', () => {
  const { joinPoints } = require('../src/math.ts')
  const points = [
    { x: 1, y: 1 },
    { x: 1, y: 8 },
    { x: -2, y: 4 },
  ]
  assert.equal(joinPoints(points, 'Polygone'), 'M1,1L1,8L-2,4Z')
  assert.match(joinPoints(points, 'Courbe'), /^M1,1C.+ 1,8C.+ -2,4$/)
  assert.equal(joinPoints(points, 'Ligne brisée'), 'M1,1L1,8L-2,4')
})

test('Polynômes, développement, dérivation et résolution en degré deux', () => {
  const { polynomial, showPolynomial } = require('../src/math.ts')
  const result = polynomial('a(x-2)^2 - 8', 2)
  assert.deepEqual(result.expanded, [0, -8, 2])
  assert.deepEqual(result.derivative, [-8, 4])
  assert.deepEqual(result.primitive, [0, 0, -4, 2 / 3])
  assert.deepEqual(result.roots, [0, 4])
  assert.equal(showPolynomial(result.derivative), '4x − 8')
  assert.deepEqual(polynomial('x^2 + 1', 1).roots, [])
  assert.deepEqual(polynomial('(x + 2)^2', 1).roots, [-2])
  assert.deepEqual(polynomial('−x + 2', 1).roots, [2])
  for (const expression of ['x^-2', 'x^2000', '(x^16)^2', '1/x', 'x/0', 'sin(x)']) {
    assert.throws(() => polynomial(expression, 1), expression)
  }
})
