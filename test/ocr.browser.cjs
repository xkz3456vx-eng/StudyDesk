const { test } = require('node:test')
const assert = require('node:assert/strict')
const { app, engine } = require('./browser.cjs')

async function openResource(page, pdf) {
  await page.evaluate((pdf) => {
    const canvas = document.createElement('canvas')
    canvas.width = 700
    canvas.height = 300
    const ctx = canvas.getContext('2d')
    ctx.fillStyle = 'white'
    ctx.fillRect(0, 0, canvas.width, canvas.height)
    ctx.fillStyle = 'black'
    ctx.font = '44px sans-serif'
    ctx.fillText('Bonjour StudyDesk', 60, 110)
    window.__TAURI_INTERNALS__ = {
      convertFileSrc: () => (pdf ? 'data:application/pdf;base64,' + pdf : canvas.toDataURL()),
    }
  }, pdf)
  await page.getByRole('button', { name: 'Nouveau cahier' }).waitFor()
  await page.keyboard.press('Control+k')
  await page.getByLabel('Recherche', { exact: true }).fill('numérisé')
  await page.getByRole('dialog').getByText('Cours numérisé').click()
}

test('Photo, rotation, accord unique, relecture puis note privée', async (t) => {
  const call = engine(t)
  const item = await call('save', {
    title: 'Cours numérisé',
    kind: 'resource',
    meta: { asset: 'a'.repeat(64) + '.jpg' },
  })
  const requests = []
  const page = await app(t, (op, args) => {
    if (op !== 'ocrPage') return call(op, args)
    requests.push(args)
    return [
      { kind: 'text', text: 'Bonjour' },
      { kind: 'display_formula', text: '\\frac{1}{2}' },
      { kind: 'table', text: '<table><tr><td>A</td><td>B</td></tr></table>' },
    ]
  })
  const button = (name) => page.getByRole('button', { name, exact: true })
  await openResource(page)
  await button('Reconnaître le texte').click()
  const modal = page.getByRole('dialog')
  await modal.getByRole('img').waitFor()
  await button('Pivoter de 90°').click()
  await page.waitForFunction(() => document.querySelector('dialog img')?.naturalWidth === 300)
  assert.equal(requests.length, 0)
  const image = await modal.getByRole('img').getAttribute('src')
  await button('Autoriser l’analyse locale de cette page').click()
  const text = modal.getByLabel('Texte à vérifier')
  await text.waitFor()
  assert.deepEqual(requests, [{ consent: true, model: 'PaddleOCR-VL-1.8', jpeg: image.split(',')[1] }])
  assert.equal(await text.inputValue(), 'Bonjour\n\n(1) / (2)\n\nA\tB')
  assert.equal((await call('list')).length, 1)
  await text.fill('Correction <b>relue</b>')
  await button('Créer une note privée').click()
  await page.locator('.tiptap').getByText('Correction <b>relue</b>').waitFor()
  const note = (await call('list')).find((entry) => entry.kind === 'note')
  assert.equal(note.meta.private, true)
  assert.equal(note.meta.sourceId, item.id)
  assert.equal(note.meta.page, 1)
  assert.equal(requests.length, 1)
})

test(
  'PDF, seule la page choisie est soumise et un échec ne crée aucune note',
  {
    skip: !process.env.STUDYDESK_OFFICE_DIR,
  },
  async (t) => {
    // Un HOME sans installation force l’erreur Rust réelle, même sur un Mac équipé.
    const call = engine(t, { ...process.env, HOME: require('node:path').join(__dirname, 'sans-modeles') })
    const pdf = await call('officePreview', { officeHtml: '<p>Document</p>'.repeat(120) })
    const name = 'b'.repeat(64) + '.pdf'
    await call('save', { title: 'Cours numérisé', kind: 'resource', meta: { asset: name, pdf: name } })
    const images = []
    const page = await app(t, (op, args) => {
      if (op !== 'ocrPage') return call(op, args)
      images.push(args.jpeg)
      return call(op, args)
    })
    const button = (name) => page.getByRole('button', { name, exact: true })
    await openResource(page, pdf)
    await button('Page suivante').click()
    await button('Reconnaître le texte').click()
    const modal = page.getByRole('dialog')
    await modal.getByText(/Page 2/).waitFor()
    await modal.getByRole('img').waitFor()
    assert.equal(images.length, 0)
    await button('Autoriser l’analyse locale de cette page').click()
    await modal.getByRole('alert').waitFor()
    assert.match(await modal.getByRole('alert').textContent(), /ocr:prepare/)
    assert.equal(images.length, 1)
    assert.equal(Buffer.from(images[0], 'base64').subarray(0, 3).toString('hex'), 'ffd8ff')
    assert.equal((await call('list')).length, 1)
  },
)

test(
  'PaddleOCR-VL réel sur une page synthétique, sans document scolaire',
  {
    skip: process.env.STUDYDESK_TEST_OCR !== '1',
  },
  async (t) => {
    const call = engine(t)
    await call('save', {
      title: 'Cours numérisé',
      kind: 'resource',
      meta: { asset: 'a'.repeat(64) + '.jpg' },
    })
    const page = await app(t, call)
    await openResource(page)
    const button = (name) => page.getByRole('button', { name, exact: true })
    await button('Reconnaître le texte').click()
    await button('Autoriser l’analyse locale de cette page').click()
    const modal = page.getByRole('dialog')
    await modal.locator('textarea, [role=alert]').waitFor({ timeout: 315000 })
    const error = modal.getByRole('alert')
    if (await error.count()) throw Error(await error.textContent())
    assert.match(await modal.getByLabel('Texte à vérifier').inputValue(), /Bonjour/i)
  },
)
