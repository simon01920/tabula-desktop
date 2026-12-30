# eSpeak NG copies the voice (1.4 KB) for its own sound generator each time a voice is set, and only that generator
# frees the copy. libpiper sets the voice for every sentence and never runs the generator, so every sentence leaked
# one copy. Nothing in libpiper reads it: do not make it. setup.sh puts this into the patch script of libpiper.
set(path "${ESPEAKNG_SOURCE_DIR}/src/libespeak-ng/synthesize.c")
file(READ "${path}" content)
string(FIND "${content}" "Tabula: no copy" patched)
if(patched EQUAL -1)
    set(anchor "	// allocate memory for a copy of the voice data, and free it in wavegenfill()\n")
    string(FIND "${content}" "${anchor}" anchor_pos)
    if(anchor_pos EQUAL -1)
        message(FATAL_ERROR "${path}: DoVoiceChange has changed")
    endif()
    string(REPLACE "${anchor}" "	(void)v; return ENS_OK; // Tabula: no copy, libpiper never runs wavegenfill()\n${anchor}" content "${content}")
    file(WRITE "${path}" "${content}")
endif()

