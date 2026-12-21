//! A software mixer: schedules one-shot effects on a shared playhead and
//! renders mixed PCM buffers.

use crate::sfx::Sfx;
use crate::wav;

struct Voice {
    /// Playhead time (seconds) at which this voice starts.
    start: f64,
    samples: Vec<f32>,
}

impl Voice {
    fn end(&self, sample_rate: u32) -> f64 {
        self.start + self.samples.len() as f64 / sample_rate.max(1) as f64
    }
}

/// Owns the playhead, scheduled voices and master volume.
///
/// Typical use inside a game loop:
///
/// ```no_run
/// use lanela_audio::{AudioContext, Sfx};
///
/// let mut audio = AudioContext::new(44_100);
/// audio.play(Sfx::tone(880.0, 0.08));
/// audio.tick(1.0 / 60.0);
/// let pcm = audio.render(735); // 1/60 s at 44.1 kHz
/// ```
pub struct AudioContext {
    pub sample_rate: u32,
    pub master_volume: f32,
    playhead: f64,
    voices: Vec<Voice>,
}

impl AudioContext {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate: sample_rate.max(1),
            master_volume: 0.8,
            playhead: 0.0,
            voices: Vec::new(),
        }
    }

    /// Schedules an effect to start at the current playhead.
    pub fn play(&mut self, sfx: Sfx) {
        self.play_delayed(sfx, 0.0);
    }

    /// Schedules an effect to start `delay` seconds from now.
    pub fn play_delayed(&mut self, sfx: Sfx, delay: f32) {
        let samples = sfx.render(self.sample_rate);
        if samples.is_empty() {
            return;
        }
        self.voices.push(Voice {
            start: self.playhead + delay.max(0.0) as f64,
            samples,
        });
    }

    /// Advances time by `dt` seconds and drops finished voices.
    pub fn tick(&mut self, dt: f32) {
        self.playhead += dt.max(0.0) as f64;
        let playhead = self.playhead;
        let sample_rate = self.sample_rate;
        self.voices.retain(|v| v.end(sample_rate) > playhead);
    }

    /// Number of effects still playing or scheduled.
    pub fn active_voices(&self) -> usize {
        self.voices.len()
    }

    /// Whether any effect is still playing or scheduled.
    pub fn is_playing(&self) -> bool {
        !self.voices.is_empty()
    }

    /// Current playback time in seconds.
    pub fn playhead(&self) -> f64 {
        self.playhead
    }

    /// Stops and drops every scheduled voice.
    pub fn stop_all(&mut self) {
        self.voices.clear();
    }

    /// Renders the next `frames` samples from the current playhead, mixing
    /// all active voices and clamping to `[-1, 1]`.
    pub fn render(&self, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; frames];
        let start = (self.playhead * self.sample_rate as f64) as i64;
        for voice in &self.voices {
            let voice_start = (voice.start * self.sample_rate as f64).round() as i64;
            for (i, s) in voice.samples.iter().enumerate() {
                let at = voice_start + i as i64 - start;
                if at >= 0 && (at as usize) < frames {
                    out[at as usize] += s * self.master_volume;
                }
            }
        }
        for s in &mut out {
            *s = s.clamp(-1.0, 1.0);
        }
        out
    }

    /// Renders every remaining sample until the last voice finishes.
    pub fn render_to_end(&self) -> Vec<f32> {
        let end = self
            .voices
            .iter()
            .map(|v| v.end(self.sample_rate))
            .fold(self.playhead, f64::max);
        let frames = ((end - self.playhead) * self.sample_rate as f64).ceil() as usize;
        self.render(frames)
    }

    /// Renders all remaining audio and writes it to a mono 16-bit WAV file.
    pub fn export_wav(&self, path: &std::path::Path) -> std::io::Result<()> {
        wav::write_wav(&self.render_to_end(), self.sample_rate, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::Envelope;

    fn short_blip() -> Sfx {
        Sfx::tone(440.0, 0.05).with_envelope(Envelope::new(0.0, 0.0, 1.0, 0.0))
    }

    #[test]
    fn render_produces_audio_after_play() {
        let mut audio = AudioContext::new(8000);
        audio.play(short_blip());
        let pcm = audio.render(400);
        assert_eq!(pcm.len(), 400);
        assert!(pcm.iter().any(|s| s.abs() > 0.1), "expected audible samples");
    }

    #[test]
    fn finished_voices_are_dropped() {
        let mut audio = AudioContext::new(8000);
        audio.play(short_blip()); // 0.05 s
        assert_eq!(audio.active_voices(), 1);
        audio.tick(0.06);
        assert_eq!(audio.active_voices(), 0);
        assert!(!audio.is_playing());
    }

    #[test]
    fn delayed_voice_starts_later() {
        let mut audio = AudioContext::new(8000);
        audio.play_delayed(short_blip(), 0.1);
        let first = audio.render(400); // first 0.05 s
        assert!(first.iter().all(|s| *s == 0.0), "voice should not have started");
        let second = audio.render(1200); // 0.05..0.2 s
        assert!(second.iter().any(|s| s.abs() > 0.1));
    }

    #[test]
    fn mixing_two_voices_clamps() {
        let mut audio = AudioContext::new(8000);
        audio.master_volume = 1.0;
        let loud = Sfx::tone(440.0, 0.05)
            .with_volume(1.0)
            .with_envelope(Envelope::new(0.0, 0.0, 1.0, 0.0));
        audio.play(loud.clone());
        audio.play(loud);
        let pcm = audio.render(400);
        assert!(pcm.iter().all(|s| (-1.0..=1.0).contains(s)));
        assert!(pcm.iter().any(|s| *s > 0.9), "two voices should saturate");
    }

    #[test]
    fn render_to_end_covers_all_voices() {
        let mut audio = AudioContext::new(8000);
        audio.play(short_blip());
        audio.play_delayed(short_blip(), 0.1);
        let pcm = audio.render_to_end();
        // 0.15 s * 8000 = 1200 frames (+1 possible from f32 delay rounding).
        assert!((1200..=1201).contains(&pcm.len()), "got {} frames", pcm.len());
        assert!(pcm.iter().any(|s| s.abs() > 0.1));
    }

    #[test]
    fn stop_all_clears() {
        let mut audio = AudioContext::new(8000);
        audio.play(short_blip());
        audio.stop_all();
        assert_eq!(audio.active_voices(), 0);
        assert!(audio.render(100).iter().all(|s| *s == 0.0));
    }
}