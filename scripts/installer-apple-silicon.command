#!/bin/bash
# L’archive contient ce lanceur et les sources de la même révision.
set -euo pipefail
umask 077
export PATH="/usr/bin:/bin:/usr/sbin:/sbin"
cd "$(dirname "$0")"
fail() {
  printf '\n%s\n' "$1" >&2
  exit 1
}
[[ "$(uname -s)-$(uname -m)" == Darwin-arm64 ]] || fail "Il faut un Mac Apple Silicon en mode natif."
[[ "$(sw_vers -productVersion | cut -d. -f1)" -ge 14 ]] || fail "macOS 14 ou ultérieur est nécessaire."
[[ -s StudyDesk.tar.gz ]] || fail "Décompressez l’archive complète avant de lancer cet installateur."
check() {
  [[ "$(shasum -a 256 "$1" | cut -d' ' -f1)" == "$2" ]] || fail "Empreinte incorrecte pour $1. Installation arrêtée."
}
check StudyDesk.tar.gz '@SOURCE_SHA256@'
osascript -e 'display dialog "Préparer StudyDesk AI avec Writer sur ce Mac ? La première installation télécharge plusieurs Go d’outils et de bibliothèques et peut durer plusieurs dizaines de minutes. Prévoyez 15 Go libres. Le paquet de test ne possède pas de signature Developer ID." buttons {"Annuler", "Continuer"} default button "Continuer" cancel button "Annuler" with title "Installation de StudyDesk AI"' >/dev/null

echo "1/4 — Vérification des outils Apple"
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Acceptez l’installation des outils de développement dans la fenêtre Apple."
  xcode-select --install || fail "Terminez l’installation des outils Apple puis rouvrez le lanceur."
  for ((n=0; n<720; n++)); do
    if xcode-select -p >/dev/null 2>&1; then break; fi
    sleep 5
  done
fi
xcrun --find clang >/dev/null || fail "Outils Apple indisponibles. Terminez leur installation puis rouvrez le lanceur."

cache="$HOME/Library/Caches/StudyDesk"
mkdir -p "$cache"
work=$(mktemp -d "$cache/installation.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
# Le répertoire de travail est privé. Le paquet installé dans Applications
# doit rester lisible et exécutable par les comptes locaux.
umask 022
tar -xzf StudyDesk.tar.gz -C "$work"
cd "$work/sources"
download() {
  curl --proto '=https' --proto-redir '=https' -fL --retry 2 -o "$2" "$1"
  check "$2" "$3"
}

echo "2/4 — Préparation de Node.js et de Rust dans le cache de StudyDesk"
node=node-v24.24.0-darwin-arm64
download "https://nodejs.org/dist/v24.24.0/$node.tar.gz" "$work/node.tar.gz" \
  a729e07b7a04780eaf657544ab0a6d6c25a64a06f835cbc4caf50d9fe4126e14
tar -xzf "$work/node.tar.gz" -C "$work"
export CARGO_HOME="$cache/cargo" RUSTUP_HOME="$cache/rustup"
export PATH="$work/$node/bin:$CARGO_HOME/bin:$PATH"
export CARGO_TARGET_DIR="$cache/target" npm_config_cache="$cache/npm"
export RUSTUP_TOOLCHAIN=1.100.1-aarch64-apple-darwin
if [[ ! -x "$CARGO_HOME/bin/cargo" ]] || ! rustc --version >/dev/null 2>&1; then
  download 'https://static.rust-lang.org/rustup/archive/1.29.3/aarch64-apple-darwin/rustup-init' "$work/rustup-init" \
    63752a1919a3a4793173ec70f8f212621a7ce38ba6a246095984482f4de20f9f
  chmod 700 "$work/rustup-init"
  "$work/rustup-init" -y --no-modify-path --profile minimal --default-toolchain "$RUSTUP_TOOLCHAIN"
fi
echo "3/4 — Compilation et vérification de StudyDesk et du moteur Writer"
npm ci --no-fund --no-audit
npm run build
npm run installer
version=$(node -p "require('./package.json').version")
name="StudyDesk-AI-$version.pkg"
[[ -s "release/$name" ]] || fail "Le paquet attendu est absent."
echo "4/4 — Ouverture du programme d’installation Apple"
mkdir -p "$HOME/Downloads"
out=$(mktemp -d "$HOME/Downloads/StudyDesk.XXXXXXXX")
ditto "release/$name" "$out/$name"
printf '\nInstallateur créé dans %s\n' "$out/$name"
open "$out/$name"
