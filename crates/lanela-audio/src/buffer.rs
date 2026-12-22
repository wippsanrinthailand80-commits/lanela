//! Sample buffers: decoded audio clips the mixer can play (and loop).
//!
//! Load a clip from a WAV file with [`AudioBuffer::load_wav`], render a
//! synthesized [`Sfx`](crate::Sfx) into one with
//! [`AudioBuffer::from_sfx`], then hand it to
//! [`AudioContext::play_buffer`](crate::AudioContext::play_buffer) —
//! sound effects, voice lines and looping music all go through here.

use crate::wav;

/// Errors from loading an [`AudioBuffer`] from disk.
#[derive(Debug)]
pub enum AudioLoadError {
    Io(std::io::Error),
    Wav(wav::WavError),
}

impl std::fmt::Display for AudioLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AudioLoadError::Io(e) => write!(f, "audio file error: {e}"),
            AudioLoadError::Wav(e) => write!(f, "audio decode error: {e}"),
        }
    }
}

impl std::error::Error for AudioLoadError {}

impl From<std::io::Error> for AudioLoadError {
    fn from(e: std::io::Error) -> Self {
        AudioLoadError::Io(e)
    }
}

impl From<wav::WavError> for AudioLoadError {
    fn from(e: wav::WavError) -> Self {
        AudioLoadError::Wav(e)
    }
}

/// A mono sample buffer at a fixed sample rate.
#[derive(Clone, Debug)]
pub struct AudioBuffer {
    samples: Vec<f32>,
    sample_rate: u32,
}

impl AudioBuffer {
    pub fn new(samples: Vec<f32>, sample_rate: u32) -> Self {
        Self { samples, sample_rate: sample_rate.max(1) }
    }

    /// Renders a synthesized effect into a buffer at `sample_rate`.
    pub fn from_sfx(sfx: &crate::Sfx, sample_rate: u32) -> Self {
        Self::new(sfx.render(sample_rate.max(1)), sample_rate)
    }

    /// Decodes a WAV file (8/16/24-bit PCM or 32-bit float, mono or
    /// stereo) from disk into a mono buffer.
    pub fn load_wav(path: &std::path::Path) -> Result<Self, AudioLoadError> {
        let bytes = std::fs::read(path)?;
        Self::from_wav_bytes(&bytes)
    }

    /// Decodes a WAV file held in memory.
    pub fn from_wav_bytes(bytes: &[u8]) -> Result<Self, AudioLoadError> {
        let data = wav::decode_wav(bytes)?;
        Ok(Self { samples: data.samples, sample_rate: data.sample_rate.max(1) })
    }

    /// Number of samples (frames) in the buffer.
    pub fn frames(&self) -> usize {
        self.samples.len()
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Length in seconds.
    pub fn duration(&self) -> f32 {
        self.samples.len() as f32 / self.sample_rate as f32
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Returns a copy resampled to `target_rate` (linear interpolation,
    /// endpoints preserved). Same-rate returns an identical copy.
    pub fn resampled_to(&self, target_rate: u32) -> Self {
        let target_rate = target_rate.max(1);
        if target_rate == self.sample_rate || self.samples.len() <= 1 {
            return self.clone();
        }
        let ratio = target_rate as f64 / self.sample_rate as f64;
        let out_len = (((self.samples.len() - 1) as f64 * ratio).round() as usize) + 1;
        let mut out = Vec::with_capacity(out_len);
        for i in 0..out_len {
            let pos = i as f64 / ratio;
            let lo = pos.floor() as usize;
            let hi = (lo + 1).min(self.samples.len() - 1);
            let frac = (pos - lo as f64) as f32;
            out.push(self.samples[lo] * (1.0 - frac) + self.samples[hi] * frac);
        }
        Self { samples: out, sample_rate: target_rate }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_roundtrip_through_buffer() {
        let bytes = crate::wav::wav_bytes(&[0.0, 0.25, -0.25], 11_025);
        let buf = AudioBuffer::from_wav_bytes(&bytes).unwrap();
        assert_eq!(buf.sample_rate(), 11_025);
        assert_eq!(buf.frames(), 3);
        assert!((buf.duration() - 3.0 / 11_025.0).abs() < 1e-9);
    }

    #[test]
    fn load_wav_missing_file_errors() {
        assert!(matches!(
            AudioBuffer::load_wav(std::path::Path::new("/nonexistent/nope.wav")),
            Err(AudioLoadError::Io(_))
        ));
    }

    #[test]
    fn resample_interpolates_midpoints() {
        let buf = AudioBuffer::new(vec![0.0, 1.0], 8000);
        let up = buf.resampled_to(16_000);
        assert_eq!(up.sample_rate(), 16_000);
        assert_eq!(up.samples(), &[0.0, 0.5, 1.0]);
        let same = buf.resampled_to(8000);
        assert_eq!(same.samples(), buf.samples());
    }

    #[test]
    fn from_sfx_renders_audible_buffer() {
        // Flat envelope (no release tail): exactly duration * rate frames.
        let sfx = crate::Sfx::tone(440.0, 0.05)
            .with_envelope(crate::Envelope::new(0.0, 0.0, 1.0, 0.0));
        let buf = AudioBuffer::from_sfx(&sfx, 8000);
        assert_eq!(buf.frames(), 400);
        assert!(buf.samples().iter().any(|s| s.abs() > 0.1));
    }
}
