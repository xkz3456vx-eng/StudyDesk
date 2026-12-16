// Après npm run build et npm test. Chromium local et bibliothèque temporaire du moteur.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { chromium } = require('playwright-core')
const { spawn } = require('node:child_process')
const { createInterface } = require('node:readline')
const { createServer } = require('node:http')
const { once } = require('node:events')
const { join } = require('node:path')

test('Profil et tutorat avec accord par envoi (85, 86, 87 et 97)', async (t) => {
  const calls = []
  const server = createServer(async (req, res) => {
    let body = ''
    for await (const chunk of req) body += chunk
    const prompt = JSON.parse(body).messages[0].content
    const data = JSON.parse(prompt.slice(prompt.indexOf('\n') + 1))
    calls.push(data)
    const result = data.demande
      ? { text: data.demande }
      : data.objectifs
        ? { text: 'Réviser pour ' + data.objectifs[0].texte }
        : data.travail
          ? { text: 'Démarche possible en ' + data.type, extrait: data.travail }
          : [data.profil ? 'Pour ' + data.profil[0].texte : 'Observer', 'Comparer', 'Vérifier']
    res.end(JSON.stringify({ choices: [{ message: { content: JSON.stringify(result) } }] }))
  })
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  t.after(() => server.close())
  const target = process.env.CARGO_TARGET_DIR || join(__dirname, '../src-tauri/target')
  const engine = spawn(join(target, 'debug/studydesk'), ['--engine'])
  t.after(() => engine.stdin.end())
  const lines = createInterface({ input: engine.stdout })[Symbol.asyncIterator]()
  async function call(op, args = {}) {
    engine.stdin.write(JSON.stringify({ op, args }) + '\n')
    const response = JSON.parse((await lines.next()).value)
    if (response.Err) throw Error(response.Err)
    return response.Ok
  }
  const conn = await call('ai.save', {
    kind: 'openai',
    label: 'Test',
    model: 'test',
    baseUrl: 'http://127.0.0.1:' + server.address().port,
  })
  await call('ai.setRouting', { primary: conn.id })
  await call('profile.add', { section: 'preferences', text: 'Information exclue' })
  await call('profile.configure', { shared: ['goals', 'methods'] })
  for (const kind of ['exercise', 'exam'])
    await call('save', {
      kind,
      title: 'Document ' + kind,
      content: '<p>Je trace un schéma</p>',
      meta: { statement: 'Comparer ces figures' },
    })
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || '/usr/bin/chromium' })
  t.after(() => browser.close())
  const page = await browser.newPage()
  page.setDefaultTimeout(4000)
  await page.exposeFunction('engineCall', call)
  await page.addInitScript(() => {
    window.desk = { call: window.engineCall, beforeClose: () => () => {} }
  })
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url())
    if (url.origin !== 'http://localhost') return route.abort()
    return route.fulfill({
      path: join(__dirname, '../dist', url.pathname === '/' ? 'index.html' : url.pathname),
    })
  })
  await page.goto('http://localhost/')
  const click = (text) => page.getByText(text, { exact: true }).filter({visible:true}).first().click()
  async function send() {
    const count = calls.length
    await click('Voir avant envoi')
    await page.getByText('J’autorise cet envoi').waitFor()
    assert.equal(calls.length, count)
    await click('J’autorise cet envoi')
  }
  await click('Mon profil étudiant')
  await click('Modifier avec l’IA')
  await page.locator('.sd-tutor textarea').fill('Préparer le BTS')
  await send()
  await page.getByText('Confirmer dans mon profil').waitFor()
  assert.equal((await call('profile.list')).entries.length, 1)
  await click('Refuser')
  assert.equal((await call('profile.list')).entries.length, 1)
  await send()
  await click('Confirmer dans mon profil')
  await page.getByText('Préparer le BTS', { exact: true }).first().waitFor({ state: 'attached' })
  await page.locator('.sd-tutor select').first().selectOption('recommend')
  await send()
  await page.getByText(/Réviser pour Préparer le BTS/).waitFor()
  assert.equal(calls.at(-1).objectifs.length, 1)
  for (const kind of ['exercise', 'exam']) {
    await page.locator('.find').click()
    await click('Document ' + kind)
    if (kind === 'exercise') {
      await click('Aide guidée avec l’IA')
      await page.locator('.sd-tutor textarea').fill('Je trace')
      await send()
      await page.getByText('Observer', { exact: true }).waitFor()
      assert.equal(await page.getByText('Comparer', { exact: true }).count(), 0)
      await click('Indice suivant')
      await page.getByText('Comparer', { exact: true }).waitFor()
      await page.getByLabel('Adapter les indices').check()
      await send()
      await page.getByText('Pour Préparer le BTS', { exact: true }).waitFor()
      assert.equal(calls.at(-1).profil[0].texte, 'Préparer le BTS')
      assert.ok(!JSON.stringify(calls).includes('Information exclue'))
      await click('Aide guidée avec l’IA')
    }
    await click('Proposer une observation pour mon profil')
    await send()
    await click('Confirmer dans mon profil')
    await page.getByText('Information confirmée dans le profil.').waitFor()
  }
  const observations = (await call('profile.list')).entries.filter((e) => e.origin === 'observed')
  assert.equal(observations.length, 2)
  assert.ok(observations.every((e) => e.status === 'active' && e.evidence[0] === 'Je trace un schéma'))
  await call('profile.configure', { learning: false })
  await click('Voir avant envoi')
  await page.getByText(/Apprentissage automatique désactivé/).waitFor()
  assert.equal(calls.length, 7)
})
