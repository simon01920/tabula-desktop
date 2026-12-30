#!/usr/bin/env bash
# Speaks every voice in a process of its own, then all in one process, and prints sizes. After setup.sh.
# SPEECH_RUNS = repetitions of the text (default 5).
set -uo pipefail
cd "$(dirname "$0")/.."
runs=${SPEECH_RUNS:-5} models=${SPEECH_MODELS:-target/models} failed=0
[[ $runs =~ ^[1-9][0-9]?$ ]] || { echo "SPEECH_RUNS must be 1 to 99" >&2; exit 2; }
voices=(supertonic-{sk,cs,en}-{F1,M1}) piper=no
if ls target/stage/*piper.* >/dev/null 2>&1; then piper=yes voices=(sk_SK-lili-medium cs_CZ-jirka-medium en_GB-cori-high "${voices[@]}"); fi
spike() { target/stage/speech-spike "$models" "$1" texts "$2" "$3" "${@:4}"; }

case $(uname -s) in
  Darwin) cpu=$(sysctl -n machdep.cpu.brand_string) ;;
  *) cpu=$(powershell -NoProfile -Command '(Get-CimInstance Win32_Processor).Name' | tr -d '\r') ;;
esac
echo "=== CPU $cpu"
echo "=== TARGET $(rustc -vV | sed -n 's/^host: //p'), $(getconf _NPROCESSORS_ONLN 2>/dev/null || nproc) logical processors, $runs runs"
if [ $piper = no ]; then
  echo "=== NO PIPER ON THIS TARGET, see the build log above"
  [ "${SPEECH_WITHOUT_PIPER:-}" = 1 ] || { echo "EXIT CODE - | Piper is missing and SPEECH_WITHOUT_PIPER is not set"; failed=1; }
fi
echo "=== ONE VOICE PER PROCESS"
for v in "${voices[@]}"; do spike target/stage/espeak-ng-data target/wav "$runs" "$v" || { echo "EXIT CODE $? | $v"; failed=1; }; done
if [ $piper = yes ]; then
echo "=== SOUND SYMBOLS OF LIBPIPER AGAINST piper-tts 1.9.3 (Python)"
for v in "${voices[@]:0:3}"; do
  if diff --strip-trailing-cr -q "expected/$v.ids.txt" "target/wav/$v.ids.txt" >/dev/null; then echo "SYMBOLS| $v | identical"
  else echo "SYMBOLS| $v | DIFFERENT"; diff --strip-trailing-cr "expected/$v.ids.txt" "target/wav/$v.ids.txt" | head -8; failed=1; fi
done
echo "=== BOTH ENGINES IN ONE PROCESS, LOADED AND RELEASED IN TURN"
spike target/stage/espeak-ng-data target/wav-together 1 sk_SK-lili-medium supertonic-sk-M1 cs_CZ-jirka-medium supertonic-cs-F1 en_GB-cori-high supertonic-en-F1 sk_SK-lili-medium \
  || { echo "EXIT CODE $? | together"; failed=1; }
fi
echo "=== FOLDER NAMES OUTSIDE ENGLISH (a user name can contain them)"
odd="target/odd/Žiačka Ľ 学"; mkdir -p "$odd/sk_SK-lili-medium" "$odd/supertonic-3-int8"
cp "$models"/sk_SK-lili-medium/* "$odd/sk_SK-lili-medium/"; cp "$models"/supertonic-3-int8/* "$odd/supertonic-3-int8/"
[ $piper = no ] || cp -R target/stage/espeak-ng-data "$odd/"
for v in sk_SK-lili-medium supertonic-sk-M1; do
  [ $piper = yes ] || [ $v = supertonic-sk-M1 ] || continue
  if target/stage/speech-spike "$odd" "$odd/espeak-ng-data" texts target/wav-odd 1 "$v" >target/odd.log 2>&1; then echo "PATHS  | $v | works"
  else echo "PATHS  | $v | FAILS, exit code $?: $(grep -v '^$' target/odd.log | tail -1)"; fi
done
rm -rf target/odd
echo "=== SIZES (bytes, unpacked)"
size() { wc -c | tr -d ' '; }
for f in target/stage/*; do
  if [ -d "$f" ]; then n=$(find "$f" -type f -exec cat {} + | size); else n=$(size <"$f"); fi
  echo "SIZE   | $(basename "$f") | $n"
done
echo "SIZE   | everything except the test program, xz -9 | $(tar -C target/stage --exclude 'speech-spike*' -cf - . | xz -9 | size)"
[ $piper = no ] || echo "SIZE   | Piper part only (piper library, eSpeak data), xz -9 | $(cd target/stage && tar -cf - espeak-ng-data *piper.* | xz -9 | size)"
echo "=== WHAT THE LIBRARIES NEED FROM THE SYSTEM"
case $(uname -s) in
  Darwin) for f in target/stage/*.dylib target/stage/speech-spike; do otool -L "$f" | grep -v ':$' | awk -v f="$(basename "$f")" '{print "NEEDS  | " f " | " $1}'; done ;;
  *) dumpbin=$("/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -find '**\Hostx64\x64\dumpbin.exe' | head -1 | tr -d '\r')
    for f in target/stage/*.dll target/stage/*.exe; do
      MSYS_NO_PATHCONV=1 "$dumpbin" /dependents "$f" | tr -d '\r' | awk -v f="$(basename "$f")" '/^ .*\.dll$/ && !/api-ms-win/ {n = n " " $1} END {print "NEEDS  | " f " |" n}'
    done ;;
esac
[ $failed = 0 ] && echo "=== RESULT: every voice of this build spoke (Piper: $piper)" || echo "=== RESULT: SOMETHING FAILED, see above"
exit $failed
