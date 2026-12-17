// Exerce le binaire installé dans une bibliothèque temporaire, sans requête aux fournisseurs.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')

const library = fs.mkdtempSync(path.join(os.tmpdir(), 'studydesk-models-'))
function call(op, args) {
  const output = execFileSync(process.argv[2], ['--engine', '--library', library], {
    input: JSON.stringify({ op, args }) + '\n',
    encoding: 'utf8',
  })
  const response = JSON.parse(output)
  assert.ok('Ok' in response, response.Err)
  return response.Ok
}

try {
  const exercise = call('save', {
    kind: 'exercise', title: 'Test',
    meta: { statement: 'Comparer deux triangles', private: false },
  })
  for (const name of ['codex', 'claude']) {
    const choice = { name, scope: 'math', model: 'test-' + name, effort: 'high' }
    call('ai.setRouting', { primary: 'cli:' + name, choice })
    const preview = call('ai.preview', { id: exercise.id, subject: 'math', approach: 'Observer' })
    assert.equal(preview.targets[0].model, choice.model)
    assert.equal(preview.targets[0].effort, choice.effort)
  }
} finally {
  fs.rmSync(library, { recursive: true, force: true })
}
