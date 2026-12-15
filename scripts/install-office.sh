#!/bin/bash
# Paquets de test pour la machine cloud Debian trixie amd64, sans installation système.
set -euo pipefail
export LC_ALL=C
root=/workspace/.studydesk-tools/lo
[[ "$(dpkg --print-architecture)" == amd64 ]] && grep -qx VERSION_CODENAME=trixie /etc/os-release || {
  echo "Ce script est réservé à Debian 13 amd64." >&2
  exit 1
}
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
verify() {
  HOME="$tmp" "$root/bin/soffice" --version &&
    PATH="$root/bin:$PATH" xvfb-run -a xdpyinfo >/dev/null
}
if [[ -x "$root/bin/Xvfb" && -x "$root/bin/soffice" ]] && verify; then exit; fi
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
apt_local --simulate install --no-install-recommends libreoffice-{writer,calc,impress}-nogui xvfb xauth x11-xkb-utils |
  awk '/^Inst / {print $2}' > packages
mapfile -t packages < packages
cd deb
apt_local download "${packages[@]}"
for package in *.deb; do dpkg-deb -x "$package" "$root"; done
cd "$root"
# Chemins relatifs pour le paquet Debian décompressé hors de /usr.
ln -sfn ../.registry/main.xcd usr/lib/libreoffice/share/registry/main.xcd
ln -sfn ../../../share/liblangtag usr/lib/libreoffice/share/liblangtag
sed -i 's|^BRAND_BASE_DIR=.*|BRAND_BASE_DIR=${ORIGIN}/..|' usr/lib/libreoffice/program/fundamentalrc
for name in Xvfb xvfb-run xauth; do
  if [[ -x "usr/bin/$name" ]]; then ln -sfn "../usr/bin/$name" "bin/$name"; fi
done
cat >bin/soffice <<'EOF'
#!/bin/sh
root=$(cd "$(dirname "$0")/.." && pwd)
program="$root/usr/lib/libreoffice/program"
export LD_LIBRARY_PATH="$program:$root/usr/lib/x86_64-linux-gnu"
exec "$program/soffice" "$@"
EOF
chmod +x bin/soffice
verify
