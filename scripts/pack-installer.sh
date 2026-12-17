#!/bin/bash
# Produit le lanceur de compilation locale depuis les seuls fichiers suivis.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
out="$PWD/release"
mkdir -p "$out" "$work/StudyDesk"
git archive --prefix=sources/ --format=tar.gz HEAD -- src src-tauri scripts desktop test \
  index.html package.json package-lock.json tsconfig.json vite.config.mts docs \
  > "$work/StudyDesk/StudyDesk.tar.gz"
hash=$(shasum -a 256 "$work/StudyDesk/StudyDesk.tar.gz" | cut -d' ' -f1)
git show HEAD:scripts/installer-apple-silicon.command | sed "s/@SOURCE_SHA256@/$hash/" \
  > "$work/StudyDesk/Installer StudyDesk.command"
chmod 755 "$work/StudyDesk/Installer StudyDesk.command"
(cd "$work" && zip -q -X -r StudyDesk-Mac-Installer.zip StudyDesk)
unzip -tq "$work/StudyDesk-Mac-Installer.zip"
mv "$work/StudyDesk-Mac-Installer.zip" "$out/"
shasum -a 256 "$out/StudyDesk-Mac-Installer.zip"
