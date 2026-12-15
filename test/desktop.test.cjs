// Garde-fous des défauts trouvés sur le .app macOS le 15/12/2026.
// La fenêtre native ne peut pas être pilotée par node --test : ces tests
// vérifient les invariants du code qui ont corrigé chaque défaut. Le parcours
// réel reste à refaire dans le .app (voir TESTING.md).
const assert = require('node:assert/strict')
const test = require('node:test')
const { readFileSync } = require('node:fs')
const { join } = require('node:path')
const read = (p) => readFileSync(join(__dirname, '..', p), 'utf8')

test('Quitter passe par la fermeture de fenêtre qui enregistre le brouillon', () => {
  const main = read('src-tauri/src/main.rs')
  // tao termine le processus sans événement avec l’élément Quitter prédéfini.
  assert.doesNotMatch(main, /P::quit\(|PredefinedMenuItem::quit\(/)
  assert.match(main, /MenuItem::with_id\([^)]*"quit"[\s\S]*?CmdOrCtrl\+Q/)
  assert.match(main, /event\.id\(\) == "quit"[\s\S]*?window\.close\(\)/)
  assert.match(main, /RunEvent::ExitRequested[\s\S]*?prevent_exit\(\)[\s\S]*?window\.close\(\)/)
  // La fermeture de fenêtre doit toujours vider le brouillon avant destruction.
  assert.match(read('src/bridge.ts'), /onCloseRequested\(async e=>\{e\.preventDefault\(\);if\(await fn\(\)\) await w\.destroy\(\)\}\)/)
})

test('La conversion LibreOffice à l’import ne bloque pas la bibliothèque', () => {
  const main = read('src-tauri/src/main.rs')
  const block = main.slice(main.indexOf('"import" =>'), main.indexOf('"exportHtml"'))
  // Le verrou n'est pris qu'après import_file, jamais pendant la conversion.
  assert.match(block, /let dir = locked\(\)\?\.dir\.clone\(\);\s*let mut item = office::import_file/)
  assert.ok(block.indexOf('let lib = locked()?') > block.indexOf('office::import_file'))
})

test('Les menus et dialogues natifs sont en français', () => {
  const main = read('src-tauri/src/main.rs')
  for (const label of ['Édition', 'Fenêtre', 'Copier', 'Coller', 'Annuler']) assert.ok(main.includes(`"${label}"`), label)
  const plist = read('src-tauri/Info.plist')
  assert.match(plist, /<key>CFBundleDevelopmentRegion<\/key>\s*<string>fr<\/string>/)
})

test('La sélection PDF ne saute pas en haut de page entre deux lignes', () => {
  const tsx = read('src/Resource.tsx')
  assert.match(tsx, /className = 'endOfContent'/)
  assert.match(tsx, /classList\.add\('selecting'\)/)
  assert.match(tsx, /classList\.remove\('selecting'\)/)
  const css = read('src/resource.css')
  assert.match(css, /\.sd-text-layer :is\(span, br\) \{[^}]*z-index: 1;/)
  assert.match(css, /\.sd-text-layer \.endOfContent \{[^}]*inset: 100% 0 0;[^}]*z-index: 0;/)
  assert.match(css, /\.sd-text-layer\.selecting \.endOfContent \{\s*top: 0;/)
})
