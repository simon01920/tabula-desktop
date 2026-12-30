#!/usr/bin/env bash
# Regenerates tests/fixtures/merge-vectors/ and checks tests/fixtures/scenarios.json. Run inside WSL/Linux.
# Usage: bash tools/merge-vectors/generate.sh [output-dir]
# Also writes tests/fixtures/desktop/ (with an output dir: <output-dir>/desktop).
# Env: TABULA_MOBILE_REPO (default ../school_timetable), TABULA_SCRATCH (ext4 path).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MOBILE="$(cd "${TABULA_MOBILE_REPO:-$ROOT/../school_timetable}" && pwd)"
# Always the core of the repository checked below; a caller cannot point the build elsewhere.
export TIMETABLE_CORE_PATH="$MOBILE/Packages/TimetableCore"
# shellcheck source=/dev/null
. "$MOBILE/scripts/lib/toolchain.sh"
tabula_load_toolchain
tabula_require swift

# Vectors are only meaningful for a committed state of the mobile repository.
REVISION="$(git -C "$MOBILE" rev-parse --short HEAD)"
CHANGES="$(git --no-optional-locks -C "$MOBILE" status --porcelain)"
if [ -n "$CHANGES" ]; then
  echo "error: the mobile repository has uncommitted changes:" >&2
  echo "$CHANGES" | head >&2
  exit 1
fi
echo "mobile revision $REVISION (clean)"

OUT="${1:-$ROOT/tests/fixtures/merge-vectors}"
DESKTOP="${1:+$1/desktop}"
DESKTOP="${DESKTOP:-$ROOT/tests/fixtures/desktop}"
# Build output goes to ext4: never into the mobile repository or onto the Windows drive mount.
SCRATCH="${TABULA_SCRATCH:-$HOME/.cache/tabula}/merge-vectors"
mkdir -p "$OUT" "$DESKTOP"
swift run --package-path "$ROOT/tools/merge-vectors" --scratch-path "$SCRATCH" MergeVectors \
  "$ROOT/tests/fixtures" "$OUT" "$DESKTOP"
# The committed README records the revision; a run into another folder leaves it alone.
if [ $# -eq 0 ]; then
  sed -i "s/mobile revision \`[0-9a-f]*\`/mobile revision \`$REVISION\`/" "$OUT/README.md"
fi
