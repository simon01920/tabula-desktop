#!/usr/bin/env bash
# Fetches the pinned engines and voices, checks every hash, builds libpiper and the spike.
# Result: target/stage (what an installer would contain) and target/models.
# SPEECH_MODELS = a folder that already holds the voices: nothing is downloaded, the hashes are still checked.
# SPEECH_WITHOUT_PIPER=1 = go on with Supertonic only if libpiper does not build (otherwise that is an error).
# CMAKE = the CMake to use. Needs: Rust, a C++ compiler, CMake, git, curl.
set -euo pipefail
cd "$(dirname "$0")/.."
SHERPA=2.0.4 ORT=1.28.2 PIPER_REV=1b1c60ceee4f1c861f1159aaae03d05050c2999c
CMAKE=${CMAKE:-cmake}
host=$(rustc -vV | sed -n 's/^host: //p')
case $host in
  x86_64-pc-windows-msvc) archive=win-x64-shared-MT-Release-lib sha=895a0160132486804490370626028fc97eac9c2fa3fcf6284b838ebbe4d15050 platform=(-A x64) ;;
  aarch64-pc-windows-msvc) archive=win-arm64-shared-MT-Release-lib sha=e8da283ed187faa322fe2037822e1cb91f37a78d83e31adb1d1961b8ab52a528 platform=(-A ARM64) ;;
  aarch64-apple-darwin) archive=osx-arm64-shared-lib sha=9a4eed2cc5315d1de1edd5bba8c826605f1c2e319410c50c900f1b5df172751c platform=()
    export MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET:-11.0} ;;
  *) echo "no pinned engine for $host" >&2; exit 1 ;;
esac
hash() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -c1-64; }
verify() { [ "$(hash "$1")" = "$2" ] || { echo "WRONG HASH: $1" >&2; return 1; }; }
fetch() { # address hash file
  if [ ! -f "$3" ]; then
    mkdir -p "$(dirname "$3")"
    curl -fsSL --retry 3 --proto '=https' --proto-redir '=https' -o "$3.part" "$1"
    verify "$3.part" "$2"
    mv "$3.part" "$3"
  fi
  verify "$3" "$2"
}
mkdir -p target/dl target/src
root=$PWD; case $host in *windows*) root=$(cygpath -m "$PWD") ;; esac

echo "== engines for $host"
s=sherpa-onnx-v$SHERPA-$archive
fetch "https://github.com/k2-fsa/sherpa-onnx/releases/download/v$SHERPA/$s.tar.bz2" $sha target/dl/$s.tar.bz2
fetch "https://github.com/OHF-Voice/piper1-gpl/archive/$PIPER_REV.tar.gz" b682a42cfe39648c572d0d0d2532e2f969b1aff508f2919734b4f2f7880d130c target/dl/piper1-gpl.tar.gz
# only headers and licence texts are used, and they are the same in every package of this version
o=onnxruntime-linux-x64-$ORT
fetch "https://github.com/microsoft/onnxruntime/releases/download/v$ORT/$o.tgz" d7209b8751b27b862b0c76332c2e20e203396edb5dab700ecf4bb485cf147415 target/dl/$o.tgz
[ -d target/src/$s ] || tar -xjf target/dl/$s.tar.bz2 -C target/src
rm -rf target/src/piper1-gpl-$PIPER_REV; tar -xzf target/dl/piper1-gpl.tar.gz -C target/src
[ -d target/src/$o/include ] || tar -xzf target/dl/$o.tgz -C target/src $o/include $o/LICENSE $o/ThirdPartyNotices.txt
# one ONNX Runtime for both engines: the one that sherpa-onnx ships
mkdir -p target/ort/lib
cp -R target/src/$o/include target/ort/
cp target/src/$s/lib/*onnxruntime.* target/ort/lib/

echo "== libpiper"
src=target/src/piper1-gpl-$PIPER_REV/libpiper
have=$("$CMAKE" --version | sed -n '1s/[^0-9]*\([0-9]*\)\.\([0-9]*\).*/\1 \2/p'); read -r major minor <<<"$have"
if [ "$major" -eq 3 ] && [ "$minor" -lt 26 ]; then
  echo "NOTE: CMake $major.$minor is older than the 3.26 that libpiper asks for; the local copy is changed: lower minimum, no command line tool"
  sed -i.bak -e "s/^cmake_minimum_required(VERSION 3.26)/cmake_minimum_required(VERSION $major.$minor)/" -e 's/^add_subdirectory(src\/main)//' $src/CMakeLists.txt
fi
case $root in *' '*)
  # libpiper hands this include folder to eSpeak NG without quotes; the short Windows name has no space
  short=$(cygpath -m "$(cygpath -d "$PWD")")
  echo "NOTE: the path contains a space; the local copy of CMakeLists.txt uses $(basename "$short") (short names)"
  sed -i.bak "s|-I\${ESPEAKNG_BUILD_DIR}|-I$short/target/pb/espeak_ng|" $src/CMakeLists.txt ;;
esac
# the leak fix goes into the patches that libpiper applies to eSpeak NG
sed -i.bak '/^file(WRITE ${ESPEAKNG_PATCH_SCRIPT} /r espeak-voice-copy.cmake' $src/CMakeLists.txt
grep -q 'Tabula: no copy' $src/CMakeLists.txt || { echo "ERROR: the Tabula leak fix does not fit into the patch script of this libpiper" >&2; exit 1; }
b=$root/target/pb
# an old build folder does not apply a changed patch again
patch=$(hash espeak-voice-copy.cmake)
[ "$(cat target/pb/tabula-patch 2>/dev/null)" = "$patch" ] || rm -rf target/pb
mkdir -p target/pb; echo "$patch" >target/pb/tabula-patch
piper=yes
rm -f target/cmake-*.log
"$CMAKE" -S "$root/$src" -B "$b" ${platform[@]+"${platform[@]}"} -DCMAKE_BUILD_TYPE=Release -DONNXRUNTIME_DIR="$root/target/ort" >target/cmake-configure.log 2>&1 \
  && "$CMAKE" --build "$b" --config Release --target piper >target/cmake-build.log 2>&1 \
  || piper=no
case $host in *windows*) out=target/pb/Release lib=piper.dll ;; *) out=target/pb lib=libpiper.dylib ;; esac
features=()
if [ $piper = yes ]; then
  grep -q 'Tabula: no copy' target/pb/espeak_ng/src/espeak_ng_external/src/libespeak-ng/synthesize.c \
    || { echo "ERROR: libpiper was built WITHOUT the Tabula leak fix" >&2; exit 1; }
  echo "built $out/$lib, with the leak fix"
else
  tail -40 target/cmake-configure.log
  [ ! -f target/cmake-build.log ] || { grep -E 'error|fatal' target/cmake-build.log | head -40 || true; tail -30 target/cmake-build.log; }
  if grep -q 'Tabula leak fix' target/cmake-*.log; then
    echo "ERROR: the leak fix no longer applies to eSpeak NG. Look at espeak-voice-copy.cmake; do not go on without it." >&2; exit 1
  fi
  # Piper has been built on all three targets, so its absence is an error. The fallback rule of READ_ALOUD 5.2 needs a decision.
  [ "${SPEECH_WITHOUT_PIPER:-}" = 1 ] || { echo "ERROR: libpiper did not build for $host (SPEECH_WITHOUT_PIPER=1 goes on with Supertonic only)" >&2; exit 1; }
  echo "FALLBACK: SPEECH_WITHOUT_PIPER=1, the spike goes on with Supertonic only"
  features=(--no-default-features --features supertonic)
fi

echo "== the spike"
cargo test --quiet --locked --no-default-features # the WAV checks, without an engine
export SHERPA_ONNX_LIB_DIR=$root/target/src/$s/lib PIPER_LIB_DIR=$root/$out
cargo build --release --locked ${features[@]+"${features[@]}"}

echo "== stage"
rm -rf target/stage; mkdir -p target/stage
case $host in
  *windows*) cp target/release/speech-spike.exe target/src/$s/lib/{onnxruntime,sherpa-onnx-c-api}.dll target/stage/ ;;
  *) cp target/release/speech-spike target/src/$s/lib/lib{onnxruntime,sherpa-onnx-c-api}.dylib target/stage/ ;;
esac
if [ $piper = yes ]; then
  cp $out/$lib target/stage/
  # only the files that Slovak, Czech and English need
  e=target/pb/espeak_ng-install/share/espeak-ng-data d=target/stage/espeak-ng-data
  mkdir -p $d/lang/{zlw,gmw}
  cp $e/{phondata,phonindex,phontab,intonations,sk_dict,cs_dict,en_dict} $d/
  cp $e/lang/zlw/{sk,cs} $d/lang/zlw/
  cp $e/lang/gmw/en $d/lang/gmw/
fi

echo "== voices"
models=${SPEECH_MODELS:-target/models}
grep -v '^#' models.txt | while read -r h bytes path url; do
  if [ -n "${SPEECH_MODELS:-}" ]; then verify "$models/$path" "$h"; else fetch "$url" "$h" "$models/$path"; fi
  echo "ok $bytes $path"
done
