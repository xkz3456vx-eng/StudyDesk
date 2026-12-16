#!/bin/zsh
# Construit StudyDesk AI.app puis un installateur .pkg qui le place dans /Applications.
# Les données de l'élève ne sont pas dans l'installateur : l'application crée
# ~/Library/Application Support/fr.studydesk.app au premier lancement et les conserve
# lors des mises à jour.
set -euo pipefail
cd "$(dirname "$0")/.."
# Compilation hors des dossiers synchronisés (OneDrive, iCloud).
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/Library/Caches/studydesk-target}"
npm run mac
APP="$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bundle/macos/StudyDesk AI.app"
VERSION=$(node -p "require('./package.json').version")
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/root" release
ditto "$APP" "$WORK/root/StudyDesk AI.app"
"$WORK/root/StudyDesk AI.app/Contents/MacOS/studydesk" --check-writer
pkgbuild --analyze --root "$WORK/root" "$WORK/component.plist"
# Toujours /Applications : sans cela, l'installateur « met à jour » une copie trouvée
# ailleurs sur le disque, par exemple dans le dossier de compilation.
plutil -replace 0.BundleIsRelocatable -bool NO "$WORK/component.plist"
pkgbuild --root "$WORK/root" --component-plist "$WORK/component.plist" \
  --identifier fr.studydesk.app.pkg --version "$VERSION" --install-location /Applications \
  "$WORK/StudyDesk.pkg"
productbuild --package "$WORK/StudyDesk.pkg" "release/StudyDesk-AI-$VERSION.pkg"
echo "Installateur créé : release/StudyDesk-AI-$VERSION.pkg (non signé, non notarisé)"
