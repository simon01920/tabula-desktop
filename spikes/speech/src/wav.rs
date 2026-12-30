//! 16-bit mono WAV and the checks a machine can make. They say nothing about how a voice sounds.
use std::{fmt, fs, io, path::Path};

pub fn write(path: &Path, pcm: &[f32], rate: u32) -> io::Result<()> {
    let size = pcm.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + size as usize);
    b.extend(b"RIFF");
    b.extend((36 + size).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    b.extend(rate.to_le_bytes());
    b.extend((rate * 2).to_le_bytes());
    b.extend(b"\x02\0\x10\0data");
    b.extend(size.to_le_bytes());
    b.extend(
        pcm.iter()
            .flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()),
    );
    fs::write(path, b)
}

pub struct Check {
    seconds: f64,
    chars_per_second: f64,
    rms: f64,
    peak: f32,
    clipped: usize,
    longest_silence: f64,
}

pub fn check(pcm: &[f32], rate: u32, chars: usize) -> Check {
    let seconds = pcm.len() as f64 / rate as f64;
    let (mut run, mut longest) = (0, 0);
    for s in pcm {
        run = if s.abs() < 0.002 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    Check {
        seconds,
        chars_per_second: chars as f64 / seconds,
        rms: (pcm.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / pcm.len() as f64).sqrt(),
        peak: pcm.iter().fold(0.0, |m, s| m.max(s.abs())),
        clipped: pcm.iter().filter(|s| s.abs() >= 1.0).count(),
        longest_silence: longest as f64 / rate as f64,
    }
}

impl Check {
    /// Same limits as the listening test, and no hole longer than two seconds.
    pub fn ok(&self) -> bool {
        self.rms > 0.01
            && self.clipped == 0
            && self.longest_silence < 2.0
            && (4.0..30.0).contains(&self.chars_per_second)
    }
}

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} | {:.1} s | {:.1} characters per second | RMS {:.3} | peak {:.2} | clipped samples {} | longest silence {:.2} s",
            if self.ok() { "plausible" } else { "SUSPICIOUS" },
            self.seconds,
            self.chars_per_second,
            self.rms,
            self.peak,
            self.clipped,
            self.longest_silence
        )
    }
}

#[test]
fn tone_passes_silence_and_clipping_do_not() {
    let tone: Vec<f32> = (0..8000).map(|i| (i as f32 * 0.3).sin() * 0.5).collect();
    assert!(check(&tone, 8000, 10).ok());
    assert!(!check(&[0.0; 8000], 8000, 10).ok());
    assert!(!check(&tone.iter().map(|s| s * 2.0).collect::<Vec<_>>(), 8000, 10).ok());
    let path = std::env::temp_dir().join("speech-spike-test.wav");
    write(&path, &tone, 8000).unwrap();
    let b = fs::read(&path).unwrap();
    assert_eq!(
        (b.len(), &b[36..40], &b[40..44]),
        (44 + 16000, &b"data"[..], &16000u32.to_le_bytes()[..])
    );
}
