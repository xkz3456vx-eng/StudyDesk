#!/bin/bash
set -euo pipefail
if ! command -v rustup >/dev/null; then
  url=https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
  temp=$(mktemp -d)
  (cd "$temp"; curl -fLsS "$url" -o rustup-init; curl -fLsS "$url.sha256" | sha256sum -c -; chmod +x rustup-init; ./rustup-init -y --no-modify-path --profile minimal --default-toolchain stable)
fi
rustc -V
rustup component add rustfmt
