#!/bin/bash
# Lancer sous Debian cloud après install-webkit.sh et install-office.sh.
# Utiliser STUDYDESK_GTK_HOME="$(mktemp -d)" pour une bibliothèque de test séparée.
set -euo pipefail
source "$(dirname "$0")/gtk-env.sh"
tools=/workspace/.studydesk-tools
export PATH="$tools/lo/bin:$PATH"
HOME=$(realpath -m -- "${STUDYDESK_GTK_HOME:-$tools/gtk-state}")
export HOME
if [[ "$HOME" != "$tools/gtk-state" && "$HOME" != /tmp/* ]]; then
  echo 'STUDYDESK_GTK_HOME doit désigner un dossier privé sous /tmp.' >&2
  exit 1
fi
export XDG_DATA_HOME="$HOME/.local/share" XDG_CONFIG_HOME="$HOME/.config" XDG_CACHE_HOME="$HOME/.cache"
mkdir -p -m 700 "$HOME"
[[ -O "$HOME" ]] || exit 1
mkdir -p -m 700 "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
# Le paquet Debian recherche WebKitNetworkProcess à un emplacement fixe.
# Exposer les .so et les exécutables dans un montage privé en lecture seule.
lib=/usr/lib/x86_64-linux-gnu
display=()
if [[ -z "${DISPLAY:-}" ]]; then display=(xvfb-run -a); fi
exec "${display[@]}" bwrap --die-with-parent --ro-bind / / --dev /dev --proc /proc \
  --bind /tmp /tmp --bind "$HOME" "$HOME" \
  --overlay-src "$lib" --overlay-src "$tools/gtk$lib" --ro-overlay "$lib" "$@"
