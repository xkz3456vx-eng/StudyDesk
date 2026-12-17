const { test } = require('node:test')
const assert = require('node:assert/strict')
const { app, engine } = require('./browser.cjs')

for (const connected of [false, true]) {
  const phase = connected ? 'synchronisation' : 'connexion finale'
  test('Une question consommée disparaît après un échec de ' + phase, async (t) => {
    const call = engine(t)
    const calls = []
    const message = 'Échec de ' + phase
    const page = await app(t, async (op, args) => {
      if (!op.startsWith('school.')) return call(op, args)
      if (op === 'school.status') {
        return { accounts: connected ? { ed: { name: 'Élève' } } : {}, data: {} }
      }
      calls.push(op)
      if (op === 'school.sync' || op === 'school.edLogin') {
        return { state: 'question', question: 'Sélection', choices: ['A', 'B'] }
      }
      if (op === 'school.edAnswer') {
        assert.equal(args.choice, 1)
        throw new Error(message)
      }
      throw new Error('Opération inattendue')
    })
    await page.getByText('Vie scolaire', { exact: true }).first().click()
    const card = page.locator('section[aria-labelledby="ed-title"]')
    if (!connected) {
      await card.locator('#ed-id').fill('exemple')
      await card.locator('#ed-pw').fill(require('node:crypto').randomUUID())
    }
    const start = card.getByRole('button', { name: connected ? 'Synchroniser' : 'Se connecter' })
    await start.click()
    await card.getByRole('radio', { name: 'B', exact: true }).check()
    assert.equal(await card.getByRole('button', {name:'Synchroniser'}).count(), 0)
    await card.locator('form').evaluate(form => {
      form.requestSubmit()
      form.requestSubmit()
    })
    await page.getByText(new RegExp(message)).waitFor()
    await start.waitFor()
    assert.equal(await card.getByRole('radio').count(), 0)
    assert.deepEqual(calls, [connected ? 'school.sync' : 'school.edLogin', 'school.edAnswer'])
  })
}
