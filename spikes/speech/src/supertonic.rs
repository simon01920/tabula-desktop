//! Supertonic 3 (int8) through the official `sherpa-onnx` crate.
use crate::Voice;
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsModelConfig, OfflineTtsSupertonicModelConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{collections::HashMap, env, path::Path, sync::Arc};

pub struct Supertonic {
    tts: OfflineTts,
    config: GenerationConfig,
}

impl Supertonic {
    pub fn load(dir: &Path, sid: i32, lang: &str, threads: i32) -> Result<Self, String> {
        let file = |name: &str| dir.join(name).to_str().map(str::to_owned);
        // sherpa-onnx takes further settings of ONNX Runtime from a file: "cpu:<path>"
        let provider = match env::var("SPEECH_NO_ARENA") {
            Ok(file) => format!("cpu:{file}"),
            Err(_) => "cpu".into(),
        };
        let tts = OfflineTts::create(&OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                supertonic: OfflineTtsSupertonicModelConfig {
                    duration_predictor: file("duration_predictor.int8.onnx"),
                    text_encoder: file("text_encoder.int8.onnx"),
                    vector_estimator: file("vector_estimator.int8.onnx"),
                    vocoder: file("vocoder.int8.onnx"),
                    tts_json: file("tts.json"),
                    unicode_indexer: file("unicode_indexer.bin"),
                    voice_style: file("voice.bin"),
                },
                num_threads: threads,
                provider: Some(provider),
                ..Default::default()
            },
            max_num_sentences: 1,
            ..Default::default()
        })
        .ok_or("OfflineTts::create failed")?;
        let config = GenerationConfig {
            sid,
            num_steps: env::var("SPEECH_STEPS").ok().and_then(|n| n.parse().ok()).unwrap_or(8), // 8 = as in the listening tests
            extra: Some(HashMap::from([("lang".into(), lang.into())])),
            ..Default::default()
        };
        Ok(Self { tts, config })
    }
}

impl Voice for Supertonic {
    fn speak(&mut self, text: &str, stop: &Arc<AtomicBool>) -> Result<Vec<f32>, String> {
        let stop = stop.clone();
        let keep_going = move |_: &[f32], _: f32| !stop.load(Ordering::Relaxed);
        let audio = self.tts.generate_with_config(text, &self.config, Some(keep_going)).ok_or("generate failed")?;
        Ok(audio.samples().to_vec())
    }
    fn sample_rate(&self) -> u32 {
        self.tts.sample_rate() as u32
    }
}
