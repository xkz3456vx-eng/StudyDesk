const { test } = require('node:test')
const assert = require('node:assert/strict')
const katex = require('katex')
const { palette, preview } = require('../src/mathPalette.ts')

// Mêmes réglages que l'affichage des équations dans l'éditeur.
const render = (latex) =>
  katex.renderToString(latex, { trust: false, maxExpand: 500, maxSize: 20, throwOnError: true })

test('Chaque symbole de la palette s’affiche, cases remplies', () => {
  const labels = new Set()
  for (const category of palette) {
    assert.ok(category.symbols.length > 0, category.label)
    for (const symbol of category.symbols) {
      assert.ok(!labels.has(symbol.label), 'libellé en double : ' + symbol.label)
      labels.add(symbol.label)
      const filled = preview(symbol.insert).replaceAll('\\square', '1')
      assert.doesNotThrow(() => render('y' + filled), symbol.label)
    }
  }
})

test('Les structures telles que MathLive les écrit restent affichables', () => {
  // Valeurs relevées dans le champ MathLive après un clic sur la palette.
  for (const latex of [
    '\\frac{y}{\\placeholder{}}',
    'y\\sqrt[\\placeholder{}]{\\placeholder{}}',
    'y\\int_{\\placeholder{}}^{\\placeholder{}}\\placeholder{}\\,\\mathrm{d}x',
    'y\\lim_{\\placeholder{}\\to\\placeholder{}}\\placeholder{}',
    'y\\begin{cases}\\placeholder{}\\\\ \\placeholder{}\\end{cases}',
    'y\\begin{pmatrix}\\placeholder{} & \\placeholder{}\\\\ \\placeholder{} & \\placeholder{}\\end{pmatrix}',
    'y\\overset{\\frown}{\\placeholder{}}',
    'y^{\\prime}',
    'x+\\frac12\\times3',
  ]) {
    assert.doesNotThrow(() => render(latex.replaceAll('\\placeholder{}', '{a}')), latex)
  }
})

const { parseHTML } = require('linkedom')
const { officeMath } = require('../src/officeMath.ts')

function writer(latex) {
  const { document } = parseHTML('<html><body></body></html>')
  document.body.innerHTML = katex.renderToString(latex, { output: 'mathml', throwOnError: false })
  return officeMath(document.body)
}

test('Writer reçoit la fraction, les racines, indices et exposants sans annotation', () => {
  const result = writer('\\frac{x_1^2}{\\sqrt{9}}+\\pi')
  assert.equal(result.innerHTML, '(x<sub>1</sub><sup>2</sup>) / (√(9))+π')
  assert.equal(writer('\\binom{n}{k}').textContent, '((k parmi n))')
  assert.equal(writer('\\inconnue').textContent, '[Formule illisible]')
  for (const { symbols } of palette) {
    for (const { insert, label } of symbols) {
      const output = writer('y' + preview(insert).replaceAll('\\square', '1'))
      assert.doesNotMatch(output.innerHTML, /\\|annotation|illisible/, label)
    }
  }
})
