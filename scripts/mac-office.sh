#!/bin/bash
# Préparation au développement ou à la fabrication du .app, jamais au démarrage
# d'une application distribuée. L'image officielle reste intacte dans le cache.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)-$(uname -m)" == Darwin-arm64 ]] || {
  echo "La préparation du moteur macOS nécessite un Mac Apple Silicon." >&2
  exit 1
}
# Version et empreinte ARM du cask Homebrew libreoffice 26.8.3.
version=26.8.3
digest=66524a2350123ab7dfd48c76be86f3e8e371fb2e2acb606cd0e734e9aa455454
name="LibreOffice_${version}_MacOS_aarch64.dmg"
cache="$HOME/Library/Caches/StudyDesk/Office"
mkdir -p "$cache"
work=$(mktemp -d "$cache/build.XXXXXXXX")
mounted=false
cleanup() {
  if $mounted; then hdiutil detach "$work/image" || return; fi
  rm -rf -- "$work"
}
trap cleanup EXIT
check() {
  [[ "$(shasum -a 256 "$1" | cut -d' ' -f1)" == "$digest" ]] || {
    echo "Empreinte de l’image LibreOffice incorrecte." >&2
    exit 1
  }
}
image="${STUDYDESK_OFFICE_DMG:-$cache/$name}"
if [[ ! -f "$image" && -z "${STUDYDESK_OFFICE_DMG:-}" ]]; then
  url="https://download.documentfoundation.org/libreoffice/stable/$version/mac/aarch64/$name"
  curl --proto '=https' --proto-redir '=https' -fL --retry 2 -o "$work/download" "$url"
  check "$work/download"
  mv "$work/download" "$image"
else
  check "$image"
fi
mkdir "$work/image"
hdiutil attach -readonly -nobrowse -mountpoint "$work/image" "$image"
mounted=true
office="$work/image/LibreOffice.app"
codesign --verify --deep --strict "$office"
lipo "$office/Contents/MacOS/soffice" -verify_arch arm64
case "${1:-}" in
  dev)
    export STUDYDESK_OFFICE_DIR="$office/Contents/MacOS"
    cargo build --manifest-path src-tauri/Cargo.toml --locked --bin studydesk-writer
    npx --no-install tauri dev
    ;;
  build)
    cargo build --manifest-path src-tauri/Cargo.toml --locked --bin studydesk-writer --target aarch64-apple-darwin --release
    npx --no-install tauri build --target aarch64-apple-darwin --bundles app
    target="${CARGO_TARGET_DIR:-$PWD/src-tauri/target}"
    app="$target/aarch64-apple-darwin/release/bundle/macos/StudyDesk AI.app"
    worker="$app/Contents/MacOS/studydesk-writer"
    ditto "$target/aarch64-apple-darwin/release/studydesk-writer" "$worker"
    codesign --force --sign - "$worker"
    helpers="$app/Contents/Helpers"
    mkdir -p "$helpers"
    ditto "$office" "$helpers/LibreOffice.app"
    # Signature locale de l'enveloppe après ajout du moteur. La signature
    # d'origine de l'application imbriquée reste inchangée.
    codesign --force --sign - "$app"
    codesign --verify --deep --strict "$app"
    hdiutil detach "$work/image"
    mounted=false
    # Le test s'exécute image démontée et sans chemin de développement.
    unset STUDYDESK_OFFICE_DIR
    "$app/Contents/MacOS/studydesk" --check-writer
    echo "Moteur Writer intégré et contrôlé dans $app"
    ;;
  *) exit 2 ;;
esac
