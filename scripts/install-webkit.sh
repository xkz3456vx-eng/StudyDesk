#!/bin/bash
# Paquets de test pour la machine cloud Debian trixie amd64, sans installation système.
set -euo pipefail
export LC_ALL=C
root=/workspace/.studydesk-tools/gtk
source "$(dirname "$0")/gtk-env.sh"
verify() { pkg-config --modversion gtk+-3.0 webkit2gtk-4.1 ayatana-appindicator3-0.1 librsvg-2.0; }
if [[ -f "$root/.ready" ]] && verify; then exit; fi
[[ "$(dpkg --print-architecture)" == amd64 ]] && grep -qx VERSION_CODENAME=trixie /etc/os-release || {
  echo "Ce script est réservé à Debian 13 amd64." >&2
  exit 1
}
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cd "$tmp"
mkdir -p lists/partial cache deb "$root/bin"
key=/usr/share/keyrings/debian-archive-keyring.pgp
repo=https://deb.debian.org/debian
echo "deb [signed-by=$key] $repo trixie main" >sources.list
# N'utiliser ni le cache APT partagé ni les hooks de mise à jour système.
base=lists/deb.debian.org_debian_dists_trixie
curl -fsSL "$repo/dists/trixie/InRelease" -o "${base}_InRelease"
sqv --keyring "$key" --cleartext --output Release "${base}_InRelease"
curl -fsSL "$repo/dists/trixie/main/binary-amd64/Packages.xz" -o Packages.xz
awk 'length($1)==64 && $3=="main/binary-amd64/Packages.xz" {print $1, " Packages.xz"}' Release | sha256sum -c -
xz -dc Packages.xz > "${base}_main_binary-amd64_Packages"
apt_local() {
  apt-get -o Dir::State::Lists="$tmp/lists" -o Dir::Etc::SourceList="$tmp/sources.list" \
    -o Dir::Etc::SourceParts=- -o Dir::Cache="$tmp/cache" "$@"
}
apt_local --simulate install --no-install-recommends libgtk-3-dev libwebkit2gtk-4.1-dev build-essential librsvg2-dev libayatana-appindicator3-dev |
  awk '/^Inst / {print $2}' > packages
mapfile -t packages < packages
cd deb
if (( ${#packages[@]} )); then
  apt_local download "${packages[@]}"
  for package in *.deb; do dpkg-deb -x "$package" "$root"; done
fi
# Certains fichiers .pc incluent le chemin absolu de la bibliothèque.
find "$root/usr" -type f -name '*.pc' -exec sed -i "s|=/usr|=$root/usr|g" {} +
# Les liens des paquets -dev visent les .so versionnés déjà présents sur la machine.
lib="$root/usr/lib/x86_64-linux-gnu"
for link in "$lib"/*.so; do
  if [[ -L "$link" && ! -e "$link" ]]; then
    system="/usr/lib/x86_64-linux-gnu/$(readlink "$link")"
    if [[ -f "$system" ]]; then ln -sfn "$system" "$link"; fi
  fi
done
verify
touch "$root/.ready"
