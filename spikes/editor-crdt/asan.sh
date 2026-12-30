#!/usr/bin/env bash
# T12, address-sanitizer part. Run inside Linux (WSL) from the repository root:
#   bash spikes/editor-crdt/asan.sh [folder with recordings]
# The toolchain lives in /tmp only and changes nothing on the system.
set -euo pipefail
W=/tmp/tabula-asan
export RUSTUP_HOME=$W/rustup CARGO_HOME=$W/cargo PATH=$W/cargo/bin:$PATH
mkdir -p $W/src/crates
[ -x $W/cargo/bin/cargo ] || { curl -sSf --proto '=https' https://sh.rustup.rs -o $W/init.sh; sh $W/init.sh -y -q --no-modify-path --profile minimal --default-toolchain 1.101.0; }
cp -r crates/tabula-notes $W/src/crates/
[ -z "${1:-}" ] || { cp -r "$1" $W/recordings; export TABULA_NOTES_FIXTURES=$W/recordings; }
sed -e 's#^members.*#members = ["crates/*"]#' -e '/^default-members/d' Cargo.toml > $W/src/Cargo.toml
cd $W/src
# The sanitizer flag is unstable; RUSTC_BOOTSTRAP allows it on the pinned stable compiler.
export RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Zsanitizer=address -Cdebuginfo=1' ASAN_OPTIONS=detect_stack_use_after_return=1
export TABULA_NOTES_SHUFFLES=${TABULA_NOTES_SHUFFLES:-3}
cargo test -p tabula-notes --target x86_64-unknown-linux-gnu
