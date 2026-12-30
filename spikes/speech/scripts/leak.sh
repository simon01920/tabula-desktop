#!/usr/bin/env bash
# Does memory come back when a voice is released? After setup.sh.
# SPEECH_ROUNDS = loads per test (default 100), SPEECH_LONG = loads in the long tests (default 200).
# Section 0 finds small leaks per sentence of Piper; the rest finds leaks per load from about 4 KB (REPORT.md, 2.4).
# Read the SYMBOL and LEAK lines. The rule (src/leak.rs): "allocated" may grow by at most 0.001 MB (1 KB) per round over the last two thirds
# of the rounds (and must grow in both halves of them to count as a leak), and stay under 20 MB; "held" (private memory on Windows, physical footprint on macOS) stays under 40 MB
# after every release.
set -uo pipefail
cd "$(dirname "$0")/.."
rounds=${SPEECH_ROUNDS:-100} long=${SPEECH_LONG:-200} models=${SPEECH_MODELS:-target/models} failed=0
for n in "$rounds" "$long"; do [[ $n =~ ^[1-9][0-9]{1,2}$ ]] || { echo "rounds must be 10 to 999" >&2; exit 2; }; done
quiet() { target/stage/speech-spike "$models" target/stage/espeak-ng-data texts leak "$@"; }
leak() {
  quiet "$@" && return
  failed=1
  [ "$(uname -s)" = Darwin ] || return
  echo "--- who allocated what is left (most frequent first)"
  MallocStackLogging=1 SPEECH_INSPECT=1 quiet 30 "${@:2}" 2>&1 | sed -n '/INSPECT.*malloc_history/,$p' | cut -c1-900 | head -60
}
turns=(sk_SK-lili-medium supertonic-sk-M1 cs_CZ-jirka-medium supertonic-cs-F1 en_GB-cori-high supertonic-en-F1)

echo "=== LEAK TEST ON $(rustc -vV | sed -n 's/^host: //p'): load, speak one sentence, release"
ls target/stage/*piper.* >/dev/null 2>&1 || { echo "=== RESULT: FAILED, there is no Piper to test"; exit 1; }
echo "=== 0. SOUND SYMBOLS ONLY, 6000 + 12000 sentences without a reload: at most 100 bytes per sentence. Control: 1000 bytes."
symbols() { target/stage/speech-spike "$models" target/stage/espeak-ng-data texts symbols 6000 "$@"; }
control=$(SPEECH_LEAK=1 symbols sk_SK-lili-medium); echo "$control"
if grep -q '^SYMBOL.*| LEAKS |' <<<"$control"; then echo "CONTROL| found, as it must"; else echo "CONTROL| NOT FOUND: the test is blind"; failed=1; fi
for v in sk_SK-lili-medium cs_CZ-jirka-medium en_GB-cori-high; do symbols "$v" || failed=1; done
echo "=== 1. CONTROL: 4 KB per round are leaked on purpose. The test must say LEAKS."
control=$(SPEECH_LEAK=1 SPEECH_RELIEF=1 quiet "$rounds" sk_SK-lili-medium); echo "$control"
if grep -q '^LEAK .*| LEAKS,' <<<"$control"; then echo "CONTROL| found, as it must"; else echo "CONTROL| NOT FOUND: the test is blind"; failed=1; fi

echo "=== 2. LONG TESTS WITHOUT RELIEF, $long rounds (for comparison; a leak fails the job, kept memory does not)"
for v in en_GB-cori-high "${turns[*]}"; do
  # shellcheck disable=SC2086 # several voices in one string
  before=$(quiet "$long" $v); echo "$before"
  grep -q '^LEAK .*| no leak,' <<<"$before" || failed=1
done

export SPEECH_RELIEF=1
# Windows holds about 90 MB less while a voice is loaded without the arena; macOS gains little and gets slower.
[ "$(uname -s)" = Darwin ] || export SPEECH_NO_ARENA=no-arena.txt
echo "=== 3. THE CHOSEN SETTINGS, long tests, $long rounds"
leak "$long" en_GB-cori-high
leak "$long" "${turns[@]}"
echo "=== 4. THE CHOSEN SETTINGS, every voice, $rounds rounds"
for v in sk_SK-lili-medium cs_CZ-jirka-medium supertonic-{sk,cs,en}-{F1,M1}; do leak "$rounds" "$v"; done
if [ "$(uname -s)" = Darwin ]; then
  echo "=== 5. WHAT THE RESIDENT SIZE CONSISTS OF (vmmap)"
  SPEECH_INSPECT=1 quiet 30 sk_SK-lili-medium 2>&1 | grep -E '^(INSPECT|LEAK|Physical|REGION|MALLOC|__TEXT|TOTAL)|VIRTUAL'
fi
[ $failed = 0 ] && echo "=== RESULT: the control leak was found, no voice leaks, memory is given back" || echo "=== RESULT: FAILED, see the LEAK and CONTROL lines"
exit $failed
