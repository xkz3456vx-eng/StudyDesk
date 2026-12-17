// Exerce les contrôles avec des outils de test. Seul hdiutil sur Mac produit un vrai DMG.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { spawnSync } = require('node:child_process')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')

function fixture(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'StudyDesk DMG '))
  t.after(() => fs.rmSync(root, { recursive: true, force: true }))
  const bin = path.join(root, 'scripts')
  fs.mkdirSync(bin)
  fs.copyFileSync(path.join(__dirname, '../scripts/make-dmg.sh'), path.join(bin, 'make-dmg.sh'))
  fs.writeFileSync(path.join(root, 'package.json'), '{"version":"1.0.0"}')
  const target = path.join(root, 'test target')
  const contents = path.join(target, 'aarch64-apple-darwin/release/bundle/macos/StudyDesk AI.app/Contents')
  const mac = path.join(contents, 'MacOS')
  fs.mkdirSync(mac, { recursive: true })
  fs.mkdirSync(path.join(contents, 'Helpers/LibreOffice.app'), { recursive: true })
  const executable = (file, code) => fs.writeFileSync(file, '#!/bin/bash\nset -eu\n' + code, { mode: 0o755 })
  executable(path.join(mac, 'studydesk'), 'test "$1" = --check-writer && test ! -e "$HOME/mounted"')
  executable(path.join(mac, 'studydesk-writer'), 'exit 1')
  executable(path.join(bin, 'uname'), 'if [[ "$1" == -s ]]; then echo Darwin; else echo arm64; fi')
  executable(path.join(bin, 'npm'), 'test "$*" = "run mac"')
  executable(path.join(bin, 'ditto'), 'cp -R "$1" "$2"')
  for (const name of ['codesign', 'lipo', 'xcrun', 'spctl']) {
    executable(path.join(bin, name), 'echo "$*" >> "$HOME/checks"')
  }
  executable(
    path.join(bin, 'hdiutil'),
    `
    case "$1" in
      create)
        test "$8" = -srcfolder
        cp -R "$9" "$HOME/stage"
        echo test > "\${10}" ;;
      verify) test -s "$2" ;;
      attach)
        touch "$HOME/mounted"
        cp -R "$HOME/stage/." "$5/"
        if [[ "$LOSE_WRITER" == 1 ]]; then
          mv "$5/StudyDesk AI.app/Contents/Helpers" "$HOME/absent"
        fi ;;
      detach) rm "$HOME/mounted" ;;
      *) exit 1 ;;
    esac
  `,
  )
  return {
    root,
    run(options = {}) {
      return spawnSync('bash', ['scripts/make-dmg.sh'], {
        cwd: root,
        encoding: 'utf8',
        env: {
          HOME: root,
          PATH: bin + ':' + process.env.PATH,
          CARGO_TARGET_DIR: target,
          LOSE_WRITER: '0',
          ...options,
        },
      })
    },
  }
}

test('Le disque contient uniquement l’application et le raccourci Applications', (t) => {
  const { root, run } = fixture(t)
  const result = run()
  assert.equal(result.status, 0, result.stderr)
  assert.deepEqual(fs.readdirSync(path.join(root, 'stage')).sort(), ['Applications', 'StudyDesk AI.app'])
  assert.equal(fs.readlinkSync(path.join(root, 'stage/Applications')), '/Applications')
  assert.deepEqual(fs.readdirSync(path.join(root, 'release')), ['StudyDesk-AI-1.0.0-arm64-test.dmg'])
})

test('Un moteur manquant après copie empêche la livraison', (t) => {
  const { root, run } = fixture(t)
  const result = run({ LOSE_WRITER: '1' })
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /Writer absent/)
  assert.deepEqual(fs.readdirSync(path.join(root, 'release')), [])
})

test('Une configuration de signature incomplète bloque la fabrication', (t) => {
  const { run } = fixture(t)
  const result = run({ STUDYDESK_NOTARY_PROFILE: 'profil' })
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /Developer ID/)
})

test('Le parcours public exige la notarisation et les deux évaluations Gatekeeper', (t) => {
  const { root, run } = fixture(t)
  const result = run({
    STUDYDESK_SIGNING_IDENTITY: 'Developer ID Application: Exemple',
    STUDYDESK_NOTARY_PROFILE: 'profil',
  })
  assert.equal(result.status, 0, result.stderr)
  const checks = fs.readFileSync(path.join(root, 'checks'), 'utf8')
  assert.match(checks, /notarytool submit .*--keychain-profile profil --wait/)
  assert.match(checks, /stapler staple .*\nstapler validate /)
  assert.match(checks, /--assess --type open /)
  assert.match(checks, /--assess --type execute /)
  assert.deepEqual(fs.readdirSync(path.join(root, 'release')), ['StudyDesk-AI-1.0.0-arm64.dmg'])
})
