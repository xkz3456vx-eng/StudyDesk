#!/bin/bash
# Préparer une image Finder à partir du bundle complet, après ajout de Writer.
set -euo pipefail
cd "$(dirname "$0")/.."
fail() { printf '%s\n' "$1" >&2; exit 1; }
[[ "$(uname -s)-$(uname -m)" == Darwin-arm64 ]] ||
  fail "La fabrication du DMG exige un Mac Apple Silicon."

# Ces deux noms désignent des entrées déjà configurées dans le Trousseau.
identity="${STUDYDESK_SIGNING_IDENTITY:-}"
profile="${STUDYDESK_NOTARY_PROFILE:-}"
if [[ -n "$identity" || -n "$profile" ]]; then
  [[ "$identity" == "Developer ID Application: "* && -n "$profile" ]] ||
    fail "Renseignez ensemble l’identité Developer ID Application et le nom du profil de notarisation."
  xcrun --find notarytool >/dev/null
fi

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/Library/Caches/studydesk-target}"
npm run mac
app="StudyDesk AI.app"
built="$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bundle/macos/$app"
version=$(node -p "require('./package.json').version")
mkdir -p release
work=$(mktemp -d "$PWD/release/dmg.XXXXXXXX")
mounted=false
cleanup() {
  if $mounted; then hdiutil detach "$work/volume" || return; fi
  rm -rf -- "$work"
}
trap cleanup EXIT
mkdir "$work/root" "$work/volume" "$work/copied"
ditto "$built" "$work/root/$app"
ln -s /Applications "$work/root/Applications"
bundle="$work/root/$app"
name="StudyDesk-AI-$version-arm64"
if [[ -n "$identity" ]]; then
  # Signer de l’intérieur vers l’extérieur. LibreOffice conserve sa signature.
  for target in "$bundle/Contents/MacOS/studydesk-writer" "$bundle"; do
    codesign --force --options runtime --timestamp --sign "$identity" "$target"
  done
  codesign --verify --deep --strict "$bundle"
  "$bundle/Contents/MacOS/studydesk" --check-writer
else
  name="$name-test"
  echo "Image de test sans signature Developer ID ni notarisation. Gatekeeper peut la refuser."
fi
image="$work/$name.dmg"
hdiutil create -volname "StudyDesk AI" -fs HFS+ -format UDZO -srcfolder "$work/root" "$image"
if [[ -n "$identity" ]]; then
  codesign --timestamp --sign "$identity" "$image"
  xcrun notarytool submit "$image" --keychain-profile "$profile" --wait
  xcrun stapler staple "$image"
  xcrun stapler validate "$image"
  spctl --assess --type open --context context:primary-signature "$image"
fi
hdiutil verify "$image"
hdiutil attach -readonly -nobrowse -mountpoint "$work/volume" "$image"
mounted=true
[[ "$(readlink "$work/volume/Applications")" == /Applications ]] ||
  fail "Raccourci Applications absent de l’image."
ditto "$work/volume/$app" "$work/copied/$app"
hdiutil detach "$work/volume"
mounted=false

# Contrôler une copie autonome après éjection, comme lors d’un glisser-déposer.
bundle="$work/copied/$app"
for binary in studydesk studydesk-writer; do
  [[ -x "$bundle/Contents/MacOS/$binary" ]] || fail "Exécutable absent du DMG."
  lipo "$bundle/Contents/MacOS/$binary" -verify_arch arm64
done
[[ -d "$bundle/Contents/Helpers/LibreOffice.app" ]] || fail "Writer absent du DMG."
codesign --verify --deep --strict "$bundle"
if [[ -n "$identity" ]]; then
  spctl --assess --type execute "$bundle"
fi
unset STUDYDESK_OFFICE_DIR
"$bundle/Contents/MacOS/studydesk" --check-writer
mv "$image" "release/$name.dmg"
shasum -a 256 "release/$name.dmg"
