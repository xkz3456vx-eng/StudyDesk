// Après npm run build et npm test. Chromium local et bibliothèque temporaire du moteur.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { createServer } = require('node:http')
const { once } = require('node:events')
const { app, engine } = require('./browser.cjs')

test('Profil et tutorat avec accord par envoi (85, 86, 87 et 97)', async (t) => {
  const calls = []
  const server = createServer(async (req, res) => {
    let body = ''
    for await (const chunk of req) body += chunk
    const prompt = JSON.parse(body).messages[0].content
    const data = JSON.parse(prompt.slice(prompt.indexOf('\n') + 1))
    calls.push(data)
    const result = data.réponse ? {text:"Vérification terminée"} : data.demande
      ? { text: data.demande }
      : data.objectifs
        ? { text: 'Réviser pour ' + data.objectifs[0].texte }
        : data.travail
          ? { text: 'Démarche possible en ' + data.type, extrait: data.travail }
          : [data.profil ? 'Pour ' + data.profil[0].texte : 'Observer', 'Comparer', 'Vérifier']
    res.end(JSON.stringify({ model: "modele-annonce", choices: [{ message: { content: JSON.stringify(result) } }] }))
  })
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  t.after(() => server.close())
  const call = engine(t)
  const conn = await call('ai.save', {
    kind: 'openai',
    label: 'Test',
    model: 'test',
    baseUrl: 'http://127.0.0.1:' + server.address().port,
  })
  const verifier = await call('ai.save', {
    kind: 'openai', label: 'Second', model: 'relecture',
    baseUrl: 'http://127.0.0.1:' + server.address().port,
  })
  await call('ai.setRouting', { primary: conn.id, verifier: verifier.id })
  await call('profile.add', { section: 'preferences', text: 'Information exclue' })
  await call('profile.configure', { shared: ['goals', 'methods'] })
  for (const kind of ['exercise', 'exam'])
    await call('save', {
      kind,
      title: 'Document ' + kind,
      content: '<p>Je trace un schéma</p>',
      meta: { statement: 'Comparer ces figures' },
    })
  const page = await app(t, call)
  const click = (text) => page.getByText(text, { exact: true }).filter({ visible: true }).first().click()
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
      assert.equal(await page.getByText('Préparer une relecture').count(), 0)
      await click('Indice suivant')
      const before = calls.length
      await click('Préparer une relecture')
      await page.getByText('J’autorise cet envoi').waitFor()
      await click('Annuler')
      assert.equal(calls.length, before)
      await click('Préparer une relecture')
      await click('J’autorise cet envoi')
      await page.getByText(/Relecture de Second/).waitFor()
      assert.equal(calls.length, before + 1)
      assert.equal(calls.at(-1).réponse, 'Observer\nComparer\nVérifier')
      assert.equal(await page.getByText(/Modèle communiqué par le fournisseur · modele-annonce/).count(), 2)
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
  assert.equal(calls.length, 8)
})

test('Enregistrer un modèle Codex pour les mathématiques sans envoyer de demande', async (t) => {
  const fs = require('node:fs')
  const dir = fs.mkdtempSync(require('node:path').join(require('node:os').tmpdir(), 'agents-'))
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }))
  for (const name of ['codex', 'claude'])
    fs.writeFileSync(dir + '/' + name, '#!/bin/sh\necho 1.0.0\n', { mode: 0o700 })
  const call = engine(t, { ...process.env, PATH: dir + ':' + process.env.PATH })
  const page = await app(t, call)
  await page.getByText('Agents IA', { exact: true }).first().click()
  for (const name of ['Claude Code', 'Codex']) {
    await page.getByRole('button', { name: 'Modèle de ' + name, exact: true }).click()
    const field = page.locator('article').filter({ hasText: name }).getByLabel('Identifiant du modèle')
    assert.ok(await field.evaluate(input => input === document.activeElement))
  }
  const card = page.locator('article').filter({ hasText: 'Codex' })
  await card.getByRole('combobox', { name: 'Tâche' }).selectOption('math')
  await card.getByLabel('Identifiant du modèle').fill('calcul')
  await card.getByLabel('Effort de raisonnement').selectOption('high')
  await card.getByText('Enregistrer pour cette tâche').click()
  await card.getByText('Réglage enregistré.').waitFor()
  await card.getByRole('combobox', { name: 'Tâche' }).selectOption('default')
  assert.equal(await card.getByLabel('Identifiant du modèle').inputValue(), '')
  await card.getByRole('combobox', { name: 'Tâche' }).selectOption('math')
  assert.equal(await card.getByLabel('Identifiant du modèle').inputValue(), 'calcul')
  assert.equal(await card.getByLabel('Effort de raisonnement').inputValue(), 'high')
})
