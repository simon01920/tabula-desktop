# Sound symbols of the official Python package, to compare with libpiper. Needs piper-tts 1.9.3.
# usage: python -I expected_ids.py <models dir> <texts dir> <output dir>
import sys
from pathlib import Path
from piper_tts.voice import PiperVoice

models, texts, out = map(Path, sys.argv[1:])
for name in ("sk_SK-lili-medium", "cs_CZ-jirka-medium", "en_GB-cori-high"):
    voice = PiperVoice.load(models / name / f"{name}.onnx")
    lines = (texts / f"{name[:2]}.txt").read_text(encoding="utf-8").splitlines()
    ids = [[i for s in voice.phonemize(line) for i in voice.phonemes_to_ids(s)] for line in lines]
    (out / f"{name}.ids.txt").write_text("".join(f"{i}\n" for i in ids), encoding="utf-8", newline="\n")
