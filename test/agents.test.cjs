'use strict';

const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const { spawn, spawnSync } = require('node:child_process');
const { randomUUID } = require('node:crypto');
const { join } = require('node:path');
const { once } = require('node:events');
const { createInterface } = require('node:readline');
const { Client } = require('@modelcontextprotocol/sdk/client/index.js');
const { StdioClientTransport } = require('@modelcontextprotocol/sdk/client/stdio.js');

const serverFile = require.resolve('../desktop/mcp.cjs');

// Start the real Rust persistence layer. Without the desktop feature it
// creates an isolated library which disappears when the subprocess exits.
let backend, exit, lines, grant, subject, chapter, lesson;
async function request(op, args) {
  backend.stdin.write(JSON.stringify({ op, args }) + '\n');
  const line = await lines.next();
  assert.ok(!line.done, 'Moteur Rust interrompu');
  const response = JSON.parse(line.value);
  assert.ok('Ok' in response, response.Err);
  return response.Ok;
}

before(async () => {
  backend = spawn('cargo', [
    'run', '--quiet', '--locked', '--no-default-features',
    '--manifest-path', join(__dirname, '../src-tauri/Cargo.toml'),
  ], { stdio: ['pipe', 'pipe', 'inherit'] });
  exit = once(backend, 'close');
  lines = createInterface({ input: backend.stdout })[Symbol.asyncIterator]();
  subject = (await request('save', { kind:'subject', title:'Maths' })).id;
  chapter = (await request('save', { kind:'chapter', title:'Chapitre privé', parentId:subject })).id;
  lesson = (await request('save', {
    kind:'lesson', title:'Fonctions', parentId:chapter,
    content:'<p>Dérivée <a href="https://example.com">ici</a></p>' + 'a'.repeat(8100),
  })).id;
  grant = await request('access', { id:lesson });
  assert.equal(grant[3], lesson);
});

after(async () => {
  backend.stdin.end();
  assert.deepEqual(await exit, [0, null]);
});

test('MCP refuse une session sans autorisation ou avec un document inconnu', () => {
  const db = grant[1];
  for (const extra of [[], ['--allow', randomUUID()]]) {
    const result = spawnSync(process.execPath, [serverFile, '--db', db, ...extra], { encoding: 'utf8' });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Démarrage refusé/);
    assert.ok(!result.stderr.includes(db));
  }
});

test('MCP stdio limite la lecture à la sélection et à sa révision initiale', async () => {
  const client = new Client({ name: 'integration', version: '1' });
  try {
    await client.connect(new StdioClientTransport({
      command: process.execPath,
      args: [serverFile, ...grant, '--allow', subject],
    }));
    const call = (name, args = {}) => client.callTool({ name, arguments: args });
    const { tools } = await client.listTools();
    assert.ok(tools.length >= 5 && tools.every(tool => tool.annotations.readOnlyHint && tool.outputSchema));
    const context = (await call('agent_get_context')).structuredContent;
    assert.deepEqual(context.documents.map(row => row.id), [lesson, subject]);
    assert.equal(context.documents[0].parentId, null);
    assert.equal((await call('library_list_subjects')).structuredContent.documents.length, 1);
    assert.deepEqual((await call('library_list_chapters', { subjectId: subject })).structuredContent.documents, []);
    assert.deepEqual((await call('library_search', { query: 'privé' })).structuredContent.documents, []);
    assert.equal((await call('library_search', { query: 'derivee' })).structuredContent.documents[0].id, lesson);
    assert.ok((await call('library_search', { query: '' })).isError);
    assert.ok((await call('document_read', { id: lesson, offset: -1 })).isError);
    assert.ok((await call('document_read', { id: lesson, path: grant[1] })).isError);
    assert.ok((await call('document_read', { id: chapter })).isError);
    const page = (await call('document_read', { id: lesson })).structuredContent;
    assert.match(page.text, /^Dérivée ici/);
    assert.doesNotMatch(page.text, /example.com/);
    assert.equal(page.nextOffset, 8000);
    const last = await call('document_read', { id: lesson, offset: page.nextOffset });
    assert.equal(last.structuredContent.nextOffset, null);

    await request('save', { id: lesson, version: 1, content: 'Nouvelle version' });
    assert.ok((await call('document_read', { id: lesson })).isError);
    await request('trash', { id: subject, version: 1 });
    assert.deepEqual((await call('agent_get_context')).structuredContent.documents, []);
  } finally {
    await client.close();
  }
});
