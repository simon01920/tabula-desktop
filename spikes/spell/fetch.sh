#!/usr/bin/env bash
# Fetches the four dictionaries of the trial from the sources EDITOR.md §2.2 names and checks their SHA-256.
# They are data: nothing here is run. A file with a wrong hash is deleted.
set -euo pipefail
cd "$(dirname "$0")/dictionaries"
office=https://raw.githubusercontent.com/LibreOffice/dictionaries
failed=0
get() { # folder, base address, file, hash
  local to="$1/${3##*/}"
  curl -fsS --proto '=https' --max-filesize 20000000 "$2/$3" -o "$to"
  if ! echo "$4 *$to" | sha256sum -c -; then rm -f "$to"; failed=1; fi
}
sk=https://raw.githubusercontent.com/sk-spell/hunspell-sk/ee4ffc39c1955411293dc0cf6263daa344fd18a4
get sk $sk sk_SK.aff 7170b067475451eeb7d3667efb7329dc0384235fe8484aafeb251c3cb08a5931
get sk $sk sk_SK.dic 016ef83c107661d259e7c60989328952fabc0920a550388bd621fbfdc87d2bf8
get sk $sk LICENSE 1f256ecad192880510e84ad60474eab7589218784b9a50bc7ceee34c2b91f1d5
get sk $sk README.md 96b30f7f75d06de571f786bdaf396a8489c1eaf5e757954d0e5872793cc28df8
get sk $sk doc/Copyright 04903300e57a64a9967f85cdc65038470165b56bd34843e161f89d1fb9bcc0cd
get sk $sk doc/AUTHORS 1dac3e265cfe40f042e92ab151d68f2c1415c3e3c7dfea7529ef37532e1319e0
cs=$office/b3a1c0be50d1ad0b404070124463fb4af90bbe39/cs_CZ
get cs $cs cs_CZ.aff 7ecb20620ecd46ebd9c36f3f33e69dd4eda385cba5b2bb4e6bc396d910e297f7
get cs $cs cs_CZ.dic d8e8c88c006fdae72dac8c85df11b0c99a773e05a4ab0fcbe92244876668ca74
get cs $cs README_en.txt 0fe6d017aa91ffb58146d19160f8207900cc0c49d5fffef0b1a7d3a364cb29bd
get cs $cs README_cs.txt 24d1d07409b62e8e6f0ee114991d4749d3e97b05ea19feca835916af67312720
de=$office/31bc2a1104a1cd175f900902f994c76dea35c763/de
get de $de de_DE_frami.aff 646bf3333ac69c23e9d794533ee5241d6f755c359e8fe10a648f87613743d594
get de $de de_DE_frami.dic 4ca3c958b0e5545910999bc246f668840bf8ede3df8e5e6790d05edd5a586c38
get de $de README_de_DE_frami.txt c141f4f79c428b7348b5012836f4ad3db4d124f288f15effc22696dc876512ae
get de $de README_extension_owner.txt 7662cbc363fdee12bc03a5295148587bb76923c121792a401115e654fea37b5c
get de $de COPYING_GPLv2 e7431ac20e815b6797369e802f9e4bb1b0082485060d8b096235f035d741bd89
get de $de COPYING_GPLv3 8ceb4b9ee5adedde47b31e975c1d90c73ad27b6b165a1dcd80c7c545eb65b903
get de $de COPYING_OASIS.txt 2d9d81e88ecd0e837122f4688ca7a6a5bd7bb41bff6e21ff5d4663eb43372db3
hu=$office/74b6ae2a2df22fd9d6e253f0391ac3a67cb7b3f8/hu_HU
get hu $hu hu_HU.aff f3a2748dd535cfde2142ab17d0f7f8e4787b03fb25a60829c69ac8d493db4802
get hu $hu hu_HU.dic 97293d670ad4a3b8e7eebef7e25c6e8e939b914c64b6b4672b2bf416b768f990
get hu $hu README_hu_HU.txt 52b17fc3d53b6935eab747a71894507d702f7f0fde379c819c16cc803005fc84
exit $failed
