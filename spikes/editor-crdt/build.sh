#!/usr/bin/env bash
# Builds the page and the app; the page is embedded in the executable.
set -euo pipefail
cd "$(dirname "$0")"
pnpm run build
touch src-tauri/src/main.rs
(cd src-tauri && cargo build --release --features tauri/custom-protocol)
