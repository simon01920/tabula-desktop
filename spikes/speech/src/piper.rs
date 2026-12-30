//! Piper through the C API of libpiper 1.9.3 (`libpiper/include/piper.h`).
use crate::Voice;
use std::ffi::{CString, c_char, c_float, c_int, c_void};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{path::Path, ptr, slice, sync::Arc};

#[repr(C)]
struct Chunk {
    samples: *const c_float,
    num_samples: usize,
    sample_rate: c_int,
    is_last: bool,
    phonemes: *const u32,
    num_phonemes: usize,
    phoneme_ids: *const c_int,
    num_phoneme_ids: usize,
    alignments: *const c_int,
    num_alignments: usize,
}

unsafe extern "C" {
    fn piper_create(
        model: *const c_char,
        config: *const c_char,
        espeak: *const c_char,
    ) -> *mut c_void;
    fn piper_free(synth: *mut c_void);
    fn piper_synthesize_start(
        synth: *mut c_void,
        text: *const c_char,
        options: *const c_void,
    ) -> c_int;
    fn piper_synthesize_next(synth: *mut c_void, chunk: *mut Chunk) -> c_int;
}

const DONE: c_int = 1; // PIPER_DONE: comes together with the last chunk

pub struct Piper {
    synth: *mut c_void,
    rate: u32,
    ids: Vec<i32>,
}

impl Piper {
    pub fn load(model: &Path, espeak: &Path) -> Result<Self, String> {
        // libpiper throws a C++ exception through the C boundary for a missing file
        if !model.is_file() || !espeak.join("phontab").is_file() {
            return Err(format!(
                "missing {} or eSpeak data {}",
                model.display(),
                espeak.display()
            ));
        }
        let c = |p: &Path| {
            CString::new(p.to_str().ok_or("path is not Unicode")?).map_err(|e| e.to_string())
        };
        let (model, espeak) = (c(model)?, c(espeak)?);
        // SAFETY: both strings live through the call; a null config means "<model>.json"
        let synth = unsafe { piper_create(model.as_ptr(), ptr::null(), espeak.as_ptr()) };
        if synth.is_null() {
            Err("piper_create failed".into())
        } else {
            Ok(Self {
                synth,
                rate: 0,
                ids: vec![],
            })
        }
    }
}

impl Voice for Piper {
    fn speak(&mut self, text: &str, stop: &Arc<AtomicBool>) -> Result<Vec<f32>, String> {
        let text = CString::new(text).map_err(|e| e.to_string())?;
        let mut pcm = Vec::new();
        self.ids.clear();
        // SAFETY: `synth` is valid until drop; null options mean the defaults of the voice
        if unsafe { piper_synthesize_start(self.synth, text.as_ptr(), ptr::null()) } != 0 {
            return Err("piper_synthesize_start failed".into());
        }
        while !stop.load(Ordering::Relaxed) {
            // SAFETY: an all-zero Chunk is valid (null pointers, zero lengths, false)
            let mut chunk: Chunk = unsafe { std::mem::zeroed() };
            // SAFETY: as above
            let status = unsafe { piper_synthesize_next(self.synth, &mut chunk) };
            if status < 0 {
                return Err(format!("piper_synthesize_next: {status}"));
            }
            self.rate = chunk.sample_rate as u32;
            // SAFETY: libpiper keeps these arrays alive until its next call
            unsafe {
                if !chunk.samples.is_null() {
                    pcm.extend_from_slice(slice::from_raw_parts(chunk.samples, chunk.num_samples));
                }
                if !chunk.phoneme_ids.is_null() {
                    self.ids.extend_from_slice(slice::from_raw_parts(
                        chunk.phoneme_ids,
                        chunk.num_phoneme_ids,
                    ));
                }
            }
            if status == DONE {
                break;
            }
        }
        Ok(pcm)
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn phoneme_ids(&self) -> &[i32] {
        &self.ids
    }
}

impl Drop for Piper {
    fn drop(&mut self) {
        // SAFETY: created by piper_create, freed once
        unsafe { piper_free(self.synth) }
    }
}
