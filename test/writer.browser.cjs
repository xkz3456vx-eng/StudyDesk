const { test } = require('node:test')
const assert = require('node:assert/strict')
const { createHash } = require('node:crypto')
const { mkdir, writeFile, readFile } = require('node:fs/promises')
const { dirname, join } = require('node:path')
const { app, engine } = require('./browser.cjs')

test('Modifier une copie RTF et retrouver l’original', {
  skip: !process.env.STUDYDESK_OFFICE_DIR,
}, async (t) => {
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
})
