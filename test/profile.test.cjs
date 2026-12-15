'use strict';

// Profil étudiant (V7.2) à travers le vrai serveur MCP et le vrai moteur Rust,
// sur une bibliothèque temporaire. Données fictives uniquement.
const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const { spawn, spawnSync } = require('node:child_process');
const { mkdtempSync, readFileSync, rmSync } = require('node:fs');
const { tmpdir } = require('node:os');
const { join } = require('node:path');
const { createInterface } = require('node:readline');
const { Client } = require('@modelcontextprotocol/sdk/client/index.js');
const { StdioClientTransport } = require('@modelcontextprotocol/sdk/client/stdio.js');

const manifest = join(__dirname, '../src-tauri/Cargo.toml');
const target = process.env.CARGO_TARGET_DIR || join(__dirname, '../src-tauri/target');
const engine = join(target, 'debug', 'studydesk');
const library = mkdtempSync(join(tmpdir(), 'studydesk-profil-'));
let student, lines;

// The student acts through the engine as the app does (author "user").
async function app(op, args = {}) {
  student.stdin.write(JSON.stringify({ op: 'profile.' + op, args }) + '\n');
  const reply = JSON.parse((await lines.next()).value);
  assert.ok('Ok' in reply, reply.Err);
  return reply.Ok;
}

async function agent(name, mode = 'write') {
  const client = new Client({ name, version: '1' });
  await client.connect(new StdioClientTransport({
    command: process.execPath,
    args: [join(__dirname, '../desktop/mcp.cjs'), '--profile', mode, '--agent', name, '--engine', engine, '--library', library],
  }));
  const call = async (tool, args = {}) => client.callTool({ name: tool, arguments: args });
  return { client, call, ok: async (tool, args) => {
    const r = await call(tool, args);
    assert.ok(!r.isError, r.content?.[0]?.text);
    return r.structuredContent;
  } };
}

before(() => {
  const build = spawnSync('cargo', ['build', '--quiet', '--locked', '--no-default-features', '--manifest-path', manifest], { stdio: 'inherit' });
  assert.equal(build.status, 0);
  student = spawn(engine, ['--engine', '--library', library], { stdio: ['pipe', 'pipe', 'inherit'] });
  lines = createInterface({ input: student.stdout })[Symbol.asyncIterator]();
});

after(() => {
  student.stdin.end();
  rmSync(library, { recursive: true, force: true });
});

test('Claude et Codex partagent un seul profil et respectent les règles de l’élève', async () => {
  const goal = await app('add', { section: 'goals', label: 'Projet', text: 'Intégrer un BTS CIEL' });
  const claude = await agent('claude');
  const codex = await agent('codex');
  try {
    const { tools } = await claude.client.listTools();
    const names = tools.map(t => t.name);
    assert.equal(names.filter(n => n.startsWith('student_profile_')).length, 18);
    assert.equal(tools.find(t => t.name === 'student_profile_read').annotations.readOnlyHint, true);
    assert.equal(tools.find(t => t.name === 'student_profile_add_fact').annotations.readOnlyHint, false);

    // Claude enregistre une observation ; Codex la voit immédiatement, comme proposée.
    const seen = await claude.ok('student_profile_add_observation', {
      section: 'difficulties', text: 'Oublie souvent le signe dans les tableaux de signes',
      confidence: 0.6, source: 'exercice 24', evidence: ['Signe de x - 2 inversé'],
    });
    assert.equal(seen.status, 'proposed');
    const context = await codex.ok('student_profile_get_context', { task: 'tableau de signes de la dérivée' });
    assert.equal(context.entries[0].id, seen.id);
    assert.ok(context.entries.some(e => e.id === goal.id));
    assert.equal((await codex.ok('student_profile_get_evidence', { id: seen.id })).source, 'exercice 24');

    // Codex ne peut pas réécrire l’objectif saisi par l’élève.
    const refused = await codex.call('student_profile_update', { id: goal.id, version: 1, text: 'Médecine' });
    assert.ok(refused.isError && /saisie par l’élève/.test(refused.content[0].text));

    // L’élève verrouille l’observation : aucun agent ne peut la corriger ni l’oublier.
    const locked = await app('lock', { id: seen.id, version: 1, locked: true });
    assert.ok((await claude.call('student_profile_correct_observation', { id: seen.id, version: locked.version, text: 'x' })).isError);
    await app('lock', { id: seen.id, version: locked.version, locked: false });

    // « Oublie cette information » : effacée pour les deux agents, réintroduction refusée.
    await claude.ok('student_profile_remove_observation', { id: seen.id, version: locked.version + 1 });
    assert.equal((await codex.ok('student_profile_search', { query: 'tableaux de signes' })).entries.length, 0);
    const again = await codex.call('student_profile_add_observation', {
      section: 'difficulties', text: 'oublie souvent le signe dans les tableaux de signes', confidence: 0.9, source: 'quiz',
    });
    assert.ok(again.isError && /réintroduite/.test(again.content[0].text));

    // Une préférence dite à Codex est aussitôt connue de Claude.
    await codex.ok('student_profile_update_preferences', { text: 'Préfère les explications avec des graphiques' });
    assert.equal((await claude.ok('student_profile_get_preferences')).entries.length, 1);

    // Le fichier STUDENT_PROFILE.md suit la base, sans le texte oublié.
    const file = readFileSync(join(library, 'library', 'STUDENT_PROFILE.md'), 'utf8');
    assert.match(file, /Intégrer un BTS CIEL/);
    assert.match(file, /explications avec des graphiques/);
    assert.doesNotMatch(file, /tableaux de signes/);

    // Sections non partagées et apprentissage désactivé par l’élève.
    await app('configure', { learning: false, shared: ['preferences'] });
    assert.equal((await claude.ok('student_profile_read')).entries.length, 1);
    const off = await claude.call('student_profile_add_observation', { section: 'preferences', text: 'Aime les cartes mentales', confidence: 0.5, source: 'conversation' });
    assert.ok(off.isError && /désactivé/.test(off.content[0].text));
  } finally {
    await claude.client.close();
    await codex.client.close();
  }
});

test('Un accès en lecture seule n’expose aucun outil d’écriture', async () => {
  const reader = await agent('codex', 'read');
  try {
    const { tools } = await reader.client.listTools();
    assert.ok(tools.length > 0 && tools.every(t => t.annotations.readOnlyHint));
    assert.ok(!tools.some(t => t.name === 'student_profile_add_fact'));
  } finally {
    await reader.client.close();
  }
});
