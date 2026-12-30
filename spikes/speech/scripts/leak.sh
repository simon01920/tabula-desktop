#!/usr/bin/env bash
# Does memory come back when a voice is released? After setup.sh. SPEECH_ROUNDS = loads per test (default 30).
# Read the LEAK lines. "in use" = blocks allocated and not freed: only this proves or excludes a leak.
# "held" = private memory (Windows) or physical footprint (macOS), with the pages the allocator keeps.
set -uo pipefail
cd "$(dirname "$0")/.."
rounds=${SPEECH_ROUNDS:-30} models=${SPEECH_MODELS:-target/models} failed=0
[[ $rounds =~ ^[1-9][0-9]{1,2}$ ]] || { echo "SPEECH_ROUNDS must be 10 to 999" >&2; exit 2; }
leak() { target/stage/speech-spike "$models" target/stage/espeak-ng-data texts leak "$@" || failed=1; }
quiet() { target/stage/speech-spike "$models" target/stage/espeak-ng-data texts leak "$@"; }
piper=(sk_SK-lili-medium cs_CZ-jirka-medium en_GB-cori-high) super=(supertonic-{sk,cs,en}-{F1,M1})
turns=(sk_SK-lili-medium supertonic-sk-M1 cs_CZ-jirka-medium supertonic-cs-F1 en_GB-cori-high supertonic-en-F1)
cfg=no-arena.txt

echo "=== LEAK TEST ON $(rustc -vV | sed -n 's/^host: //p'), $rounds rounds of load, speak one sentence, release"
echo "=== 1. AS BEFORE, each voice in its own process"
for v in "${piper[@]}" "${super[@]}"; do quiet "$rounds" "$v"; done
echo "=== 2. AS BEFORE, six voices in turn in one process"
quiet "$rounds" "${turns[@]}"
echo "=== 3. SUPERTONIC WITHOUT THE ARENA OF ONNX RUNTIME (libpiper never uses it)"
SPEECH_NO_ARENA=$cfg quiet "$rounds" supertonic-sk-F1
echo "=== 4. PRESSURE RELIEF AFTER EACH RELEASE"
for v in sk_SK-lili-medium en_GB-cori-high supertonic-sk-F1; do SPEECH_RELIEF=1 quiet "$rounds" "$v"; done
if [ "$(uname -s)" = Darwin ]; then
  echo "=== 5. WITHOUT THE CACHE FOR LARGE BLOCKS OF THE macOS ALLOCATOR (diagnosis only)"
  for v in sk_SK-lili-medium supertonic-sk-F1; do MallocLargeCache=0 quiet "$rounds" "$v"; done
fi
echo "=== 6. THE FIX: no arena and pressure relief; every voice, then all in turn. These lines decide."
for v in "${piper[@]}" "${super[@]}"; do SPEECH_NO_ARENA=$cfg SPEECH_RELIEF=1 leak "$rounds" "$v"; done
SPEECH_NO_ARENA=$cfg SPEECH_RELIEF=1 leak "$rounds" "${turns[@]}"
if [ "$(uname -s)" = Darwin ]; then
  echo "=== 7. WHAT IS LEFT AFTER 10 ROUNDS (vmmap, leaks)"
  for v in sk_SK-lili-medium supertonic-sk-F1; do
    MallocStackLogging=lite SPEECH_INSPECT=1 quiet 10 "$v" 2>&1 | grep -v '^$' | head -170
  done
fi
[ $failed = 0 ] && echo "=== RESULT: with the fix, no leak and memory given back for every voice" || echo "=== RESULT: NOT FIXED, see section 6"
exit $failed
