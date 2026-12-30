#!/usr/bin/env bash
# Compares tabula-core with the mobile Swift core on random databases. This part runs inside WSL/Linux and writes the
# cases and the Swift results to target/core-compare/ (git-ignored). The other part needs only cargo; see README.md.
# Usage: bash tools/core-compare/run.sh [cases] [seed]
# Env: TABULA_MOBILE_REPO (default ../school_timetable), TABULA_SCRATCH (ext4 path).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TABULA_MOBILE_REPO="$(cd "${TABULA_MOBILE_REPO:-$ROOT/../school_timetable}" && pwd)"
export TABULA_MOBILE_REPO
# shellcheck source=/dev/null
. "$TABULA_MOBILE_REPO/scripts/lib/toolchain.sh"
tabula_load_toolchain
tabula_require swift python3

# Results are only meaningful for a committed state of the mobile repository.
REVISION="$(git -C "$TABULA_MOBILE_REPO" rev-parse --short HEAD)"
CHANGES="$(git --no-optional-locks -C "$TABULA_MOBILE_REPO" status --porcelain)"
if [ -n "$CHANGES" ]; then
  echo "error: the mobile repository has uncommitted changes:" >&2
  echo "$CHANGES" | head >&2
  exit 1
fi
echo "mobile revision $REVISION (clean)"

OUT="$ROOT/target/core-compare"
rm -rf "$OUT"
python3 "$ROOT/tools/core-compare/generate.py" "$ROOT/tests/fixtures" "$OUT" "${1:-600}" "${2:-1}"
# Build output goes to ext4: never into the mobile repository or onto the Windows drive mount.
swift run -c release --package-path "$ROOT/tools/core-compare" \
  --scratch-path "${TABULA_SCRATCH:-$HOME/.cache/tabula}/core-compare" CoreCompare "$OUT"
echo "written to $OUT; now: cargo test -p tabula-core --test compare -- --ignored --nocapture"
