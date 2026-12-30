# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: 2026 the Tabula Desktop authors
# Changes one file of eSpeak NG (GPL-3.0-or-later), so this file and the changed code are under the same licence.
# Notice of change (GPL-3.0, section 5a): src/libespeak-ng/synthesize.c, function DoVoiceChange, changed on 2026-12-30.
#
# eSpeak NG copies the voice (1.3 KB) for its own sound generator each time a voice is set, and only that generator
# frees the copy. libpiper sets the voice for every sentence and never runs the generator, so every sentence leaked
# one copy. Nothing in libpiper reads it: do not make it. eSpeak's own speech (espeak_Synth) must not be used with it.
# setup.sh puts this into the patch script of libpiper; "Tabula leak fix" in a message tells it to stop.
set(path "${ESPEAKNG_SOURCE_DIR}/src/libespeak-ng/synthesize.c")
file(READ "${path}" content)
string(FIND "${content}" "Tabula: no copy" patched)
if(patched EQUAL -1)
    set(anchor "	// allocate memory for a copy of the voice data, and free it in wavegenfill()\n")
    string(FIND "${content}" "${anchor}" anchor_pos)
    if(anchor_pos EQUAL -1)
        message(FATAL_ERROR "Tabula leak fix does not apply: DoVoiceChange has changed in ${path}")
    endif()
    string(REPLACE "${anchor}" "	// Changed for Tabula Desktop on 2026-12-30 (GPL-3.0-or-later):\n	(void)v; return ENS_OK; // Tabula: no copy, libpiper never runs wavegenfill()\n${anchor}" content "${content}")
    file(WRITE "${path}" "${content}")
endif()

