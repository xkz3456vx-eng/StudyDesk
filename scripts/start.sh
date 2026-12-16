#!/bin/bash
set -eu
if [[ "$(uname -s)" == Darwin ]]; then
  exec bash scripts/mac-office.sh dev
fi
exec npx --no-install tauri dev
