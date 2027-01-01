#!/usr/bin/env bash
# Fetches the sources of the packs into sources/ (git-ignored). Which files, and from where, is written in src/recipes.rs.
# They are data: nothing here is run. The builder compares every hash before it uses a file.
set -euo pipefail
cd "$(dirname "$0")"
cargo run --quiet --locked -- list | while IFS=$'\t' read -r address path; do
  mkdir -p "sources/$(dirname "$path")"
  curl -fsS --proto '=https' --max-filesize 20000000 "$address" -o "sources/$path"
done
