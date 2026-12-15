#!/bin/bash
set -euo pipefail
cd /workspace/StudyDesk
source scripts/cloud-env.sh
export npm_config_cache=/tmp/npm-cache
bash scripts/rust.sh
bash scripts/install-office.sh
bash scripts/install-webkit.sh
source scripts/gtk-env.sh
npm ci --no-fund --no-audit
npm run build
cargo build --locked --manifest-path src-tauri/Cargo.toml
