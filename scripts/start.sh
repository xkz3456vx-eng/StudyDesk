#!/bin/bash
set -eu
if [[ "$(uname -s)" == Darwin ]]; then
  exec bash scripts/mac-office.sh dev
fi
cargo build --manifest-path src-tauri/Cargo.toml --locked --bin studydesk-writer
exec npx --no-install tauri dev
