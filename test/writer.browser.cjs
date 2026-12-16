const { test } = require('node:test')
const assert = require('node:assert/strict')
const { createHash } = require('node:crypto')
const { mkdir, writeFile, readFile } = require('node:fs/promises')
const { dirname, join } = require('node:path')
const { app, engine } = require('./browser.cjs')

test(
  'Modifier une copie RTF et retrouver l’original',
  {
    skip: !process.env.STUDYDESK_OFFICE_DIR,
  },
  async (t) => {
    const call = engine(t)
    const data = String.raw`{\rtf1\ansi Texte original x{\super 2}}`
    const asset = createHash('sha256').update(data).digest('hex') + '.rtf'
    const dir = dirname(await call('asset', { name: '0'.repeat(64) + '.pdf' }))
    await mkdir(dir, { recursive: true })
    await writeFile(join(dir, asset), data)
    await call('save', { kind: 'resource', title: 'Cours importé', meta: { asset } })
    const page = await app(t, call)
    const button = (name) => page.getByRole('button', { name, exact: true })
    await button('Nouveau cahier').waitFor()
    await page.keyboard.press('Control+k')
    await page.getByLabel('Recherche', { exact: true }).fill('importé')
    await page.getByRole('dialog').getByText('Cours importé').click()
    await button('Modifier une copie').click()
    await page.locator('.tiptap').getByText('Texte original').waitFor()
    assert.equal(await page.locator('.tiptap sup').textContent(), '2')
    await page.locator('.tiptap').fill('Texte corrigé')
    await button('Consulter l’original').click()
    await button('Modifier une copie').waitFor()
    const copy = (await call('list')).find((i) => i.kind === 'lesson')
    assert.match((await call('read', { id: copy.id })).content, /Texte corrigé/)
    assert.equal(await readFile(join(dir, asset), 'utf8'), data)
  },
)

test(
  'Mise en page et navigation dans l’aperçu Writer',
  {
    skip: !process.env.STUDYDESK_OFFICE_DIR,
  },
  async (t) => {
    const call = engine(t)
    const lesson = await call('save', {
      title: 'Cours paginé',
      kind: 'lesson',
      content: '<p><span style="line-height: 1.5; color: #235fad"><mark>Important</mark></span></p>' +
        '<p>Calculs et résultats</p>'.repeat(85),
    })
    let fragment
    const page = await app(t, (op, args) => {
      if (op === 'officePreview') fragment = args.officeHtml
      return call(op, args)
    })
    await page.setViewportSize({ width: 860, height: 590 })
    const button = (name) => page.getByRole('button', { name, exact: true })
    await button('Nouveau cahier').waitFor()
    await page.keyboard.press('Control+k')
    await page.getByLabel('Recherche', { exact: true }).fill('paginé')
    await page.getByRole('dialog').getByText('Cours paginé').click()
    await button('Mise en page').click()
    await page.getByLabel('Orientation').selectOption('landscape')
    await page.getByLabel('Colonnes').selectOption('2')
    await page.getByLabel('Marges').selectOption('25')
    await page.getByLabel('En-tête').fill('Sciences')
    await page.getByLabel('Pied de page').fill('Année scolaire')
    await page.getByLabel('Numéro de page et total').check()
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 860)
    await button('Aperçu PDF').click()
    const modal = page.getByRole('dialog', { name: 'Aperçu PDF' })
    await modal.locator('canvas').waitFor({ timeout: 15000 })
    assert.match(fragment, /<p style="line-height: 1.5;/)
    assert.match(fragment, /color: rgb\(35, 95, 173\)/)
    assert.match(fragment, /background-color: rgb\(255, 229, 153\)/)
    assert.ok((await modal.boundingBox()).height > 440)
    assert.ok(await modal.locator('canvas').evaluate((c) => c.width > c.height))
    await button('Page suivante').click()
    await modal.getByLabel('Page 2', { exact: true }).locator('canvas').waitFor()
    await button('Page précédente').click()
    await button('Fermer').click()
    await modal.waitFor({ state: 'detached' })
    const saved = await call('read', { id: lesson.id })
    assert.deepEqual(saved.meta.layout, {
      landscape: true,
      numbers: true,
      columns: 2,
      margin: 25,
      header: 'Sciences',
      footer: 'Année scolaire',
    })
  },
)
