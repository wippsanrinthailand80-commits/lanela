//! One-shot sound effects: an oscillator with an envelope and optional pitch
//! slide, rendered to PCM samples.

use crate::envelope::Envelope;
use crate::waveform::Waveform;

/// A single rendered sound effect.
#[derive(Clone, Debug)]
pub struct Sfx {
    pub waveform: Waveform,
    pub frequency: f32,
    /// How long the note is held, in seconds.
    pub duration: f32,
    /// Linear volume in `[0, 1]`.
    pub volume: f32,
    pub envelope: Envelope,
    /// Optional frequency glide target, reached at the end of the hold.
    pub slide_to: Option<f32>,
}

impl Sfx {
    /// A plain tone with the default envelope.
    pub fn new(waveform: Waveform, frequency: f32, duration: f32) -> Self {
        Self {
            waveform,
            frequency,
            duration,
            volume: 0.5,
            envelope: Envelope::default(),
            slide_to: None,
        }
    }

    /// A square-wave blip, the classic chiptune default.
    pub fn tone(frequency: f32, duration: f32) -> Self {
        Self::new(Waveform::Square, frequency, duration)
    }

    /// A soft sine tone.
    pub fn sine(frequency: f32, duration: f32) -> Self {
        Self::new(Waveform::Sine, frequency, duration)
    }

    /// A noise burst, good for impacts and explosions.
    pub fn noise(duration: f32) -> Self {
        Self::new(Waveform::Noise, 1000.0, duration)
    }

    pub fn with_volume(mut self, volume: f32) -> Self {
        self.volume = volume.clamp(0.0, 1.0);
        self
    }

    pub fn with_envelope(mut self, envelope: Envelope) -> Self {
        self.envelope = envelope;
        self
    }

    pub fn with_slide(mut self, target_hz: f32) -> Self {
        self.slide_to = Some(target_hz.max(0.0));
        self
    }

    /// Time until the effect is completely silent.
    pub fn total_duration(&self) -> f32 {
        self.envelope.total_duration(self.duration)
    }

    /// Renders the effect to mono `f32` samples in `[-1, 1]`.
    pub fn render(&self, sample_rate: u32) -> Vec<f32> {
        let sample_rate = sample_rate.max(1);
        let total = self.total_duration().max(0.0);
        let frames = (total * sample_rate as f32).ceil() as usize;
        let mut out = Vec::with_capacity(frames);
        let mut rng: u32 = 0x1234_5678;
        let mut phase: f32 = 0.0;

        for i in 0..frames {
            let t = i as f32 / sample_rate as f32;
            let env = self.envelope.sample(t, self.duration);
            let freq = match self.slide_to {
                Some(target) if self.duration > 0.0 => {
                    let k = (t / self.duration).clamp(0.0, 1.0);
                    self.frequency + (target - self.frequency) * k
                }
                _ => self.frequency,
            };
            let sample = self.waveform.sample(phase, &mut rng) * env * self.volume;
            out.push(sample.clamp(-1.0, 1.0));
            phase = (phase + freq / sample_rate as f32).rem_euclid(1.0);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_length_covers_duration_plus_release() {
        let sfx = Sfx::tone(440.0, 0.1).with_envelope(Envelope::new(0.0, 0.0, 1.0, 0.1));
        let samples = sfx.render(8000);
        assert_eq!(samples.len(), 1600); // (0.1 + 0.1) * 8000
        assert!(samples.iter().all(|s| (-1.0..=1.0).contains(s)));
    }

    #[test]
    fn volume_scales_amplitude() {
        let loud = Sfx::tone(440.0, 0.05).with_volume(1.0).render(8000);
        let quiet = Sfx::tone(440.0, 0.05).with_volume(0.25).render(8000);
        let peak = |v: &[f32]| v.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak(&loud) > peak(&quiet) * 3.0);
    }

    #[test]
    fn envelope_shapes_the_tail() {
        let sfx = Sfx::tone(440.0, 0.05).with_envelope(Envelope::new(0.001, 0.0, 1.0, 0.05));
        let samples = sfx.render(8000);
        let last = samples.last().copied().unwrap_or(0.0);
        assert!(last.abs() < 0.05, "tail should be released, got {}", last);
    }

    #[test]
    fn render_is_deterministic() {
        let sfx = Sfx::noise(0.02);
        assert_eq!(sfx.render(8000), sfx.render(8000));
    }

    #[test]
    fn slide_ends_near_target() {
        // A square at 100 Hz sliding to 200 Hz: the second half should cross
        // zero twice as often. Count sign changes in both halves.
        let sfx = Sfx::tone(100.0, 0.2)
            .with_slide(200.0)
            .with_envelope(Envelope::new(0.0, 0.0, 1.0, 0.0));
        let samples = sfx.render(8000);
        let half = samples.len() / 2;
        let changes = |v: &[f32]| v.windows(2).filter(|w| (w[0] > 0.0) != (w[1] > 0.0)).count();
        assert!(changes(&samples[half..]) > changes(&samples[..half]));
    }
}