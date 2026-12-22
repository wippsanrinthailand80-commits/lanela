//! A software mixer: schedules one-shot effects on a shared playhead and
//! renders mixed PCM buffers.

use crate::buffer::AudioBuffer;
use crate::sfx::Sfx;
use crate::wav;

struct Voice {
    id: u64,
    /// Playhead time (seconds) at which this voice starts.
    start: f64,
    samples: Vec<f32>,
    volume: f32,
    looping: bool,
}

impl Voice {
    fn end(&self, sample_rate: u32) -> f64 {
        if self.looping {
            return f64::INFINITY;
        }
        self.start + self.samples.len() as f64 / sample_rate.max(1) as f64
    }

    fn position(&self, playhead: f64, sample_rate: u32) -> Option<f32> {
        if playhead < self.start || self.samples.is_empty() {
            return None;
        }
        let elapsed = (playhead - self.start) * sample_rate.max(1) as f64;
        let at = if self.looping {
            elapsed.rem_euclid(self.samples.len() as f64)
        } else {
            elapsed
        };
        Some((at / sample_rate.max(1) as f64) as f32)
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
    next_voice_id: u64,
}

impl AudioContext {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate: sample_rate.max(1),
            master_volume: 0.8,
            playhead: 0.0,
            voices: Vec::new(),
            next_voice_id: 1,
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
        let id = self.alloc_id();
        self.voices.push(Voice {
            id,
            start: self.playhead + delay.max(0.0) as f64,
            samples,
            volume: 1.0,
            looping: false,
        });
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_voice_id;
        self.next_voice_id += 1;
        id
    }

    /// Plays a sample buffer (loaded WAV, rendered `Sfx`, …) starting now.
    /// `volume` scales the clip on top of the master volume; `looping`
    /// repeats it forever (e.g. music) until [`stop_voice`](Self::stop_voice).
    /// Buffers recorded at another sample rate are resampled.
    ///
    /// Returns the voice id, or 0 for an empty buffer.
    pub fn play_buffer(&mut self, buffer: &AudioBuffer, volume: f32, looping: bool) -> u64 {
        self.play_buffer_delayed(buffer, volume, looping, 0.0)
    }

    /// Like [`play_buffer`](Self::play_buffer), starting `delay` seconds out.
    pub fn play_buffer_delayed(
        &mut self,
        buffer: &AudioBuffer,
        volume: f32,
        looping: bool,
        delay: f32,
    ) -> u64 {
        if buffer.is_empty() {
            return 0;
        }
        let samples = if buffer.sample_rate() == self.sample_rate {
            buffer.samples().to_vec()
        } else {
            buffer.resampled_to(self.sample_rate).samples().to_vec()
        };
        let id = self.alloc_id();
        self.voices.push(Voice {
            id,
            start: self.playhead + delay.max(0.0) as f64,
            samples,
            volume: volume.clamp(0.0, 2.0),
            looping,
        });
        id
    }

    /// Stops the voice with `id`. Returns true if the voice existed.
    pub fn stop_voice(&mut self, id: u64) -> bool {
        let before = self.voices.len();
        self.voices.retain(|v| v.id != id);
        self.voices.len() != before
    }

    /// Seconds into the voice `id` (modulo its length when looping), or
    /// `None` if no such voice is active.
    pub fn voice_position(&self, id: u64) -> Option<f32> {
        self.voices.iter().find(|v| v.id == id).and_then(|v| v.position(self.playhead, self.sample_rate))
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
            let gain = self.master_volume * voice.volume;
            if voice.looping {
                // Sample (with wraparound) across the whole output window.
                // Index into the voice for output frame i is
                // (window start + i) - voice start, wrapped by the length.
                let len = voice.samples.len() as i64;
                for i in 0..frames as i64 {
                    let idx = start + i - voice_start;
                    if idx >= 0 {
                        out[i as usize] += voice.samples[(idx % len) as usize] * gain;
                    }
                }
            } else {
                for (i, s) in voice.samples.iter().enumerate() {
                    let at = voice_start + i as i64 - start;
                    if at >= 0 && (at as usize) < frames {
                        out[at as usize] += s * gain;
                    }
                }
            }
        }
        for s in &mut out {
            *s = s.clamp(-1.0, 1.0);
        }
        out
    }

    /// Renders every remaining sample until the last non-looping voice
    /// finishes (looping voices render until that point too).
    pub fn render_to_end(&self) -> Vec<f32> {
        let end = self
            .voices
            .iter()
            .filter(|v| !v.looping)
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
    fn buffer_voice_plays_volume_and_stops() {
        use crate::AudioBuffer;
        let mut audio = AudioContext::new(8000);
        audio.master_volume = 1.0;
        let buf = AudioBuffer::new(vec![0.5; 80], 8000); // 10 ms tone
        let id = audio.play_buffer(&buf, 0.5, false);
        assert!(id > 0);
        assert!(audio.render(80).iter().all(|s| (s - 0.25).abs() < 1e-6));
        assert!(audio.stop_voice(id));
        assert!(!audio.stop_voice(id));
        assert_eq!(audio.active_voices(), 0);
        // Empty buffers are a no-op returning 0.
        assert_eq!(audio.play_buffer(&AudioBuffer::new(vec![], 8000), 1.0, false), 0);
    }

    #[test]
    fn looping_buffer_wraps_and_survives_tick() {
        use crate::AudioBuffer;
        let mut audio = AudioContext::new(8000);
        audio.master_volume = 1.0;
        let buf = AudioBuffer::new(vec![1.0, -1.0], 8000);
        let id = audio.play_buffer(&buf, 1.0, true);
        audio.tick(1.0); // a full second: loop must survive
        assert_eq!(audio.active_voices(), 1);
        let pos = audio.voice_position(id).expect("looping voice position");
        assert!(pos >= 0.0 && pos < buf.duration());
        let pcm = audio.render(4);
        assert!(pcm.iter().all(|s| s.abs() == 1.0), "wrapped alternating samples: {pcm:?}");
    }

    #[test]
    fn buffer_at_other_rate_is_resampled_on_play() {
        use crate::AudioBuffer;
        let mut audio = AudioContext::new(16_000);
        audio.master_volume = 1.0;
        let buf = AudioBuffer::new(vec![1.0; 8], 8000);
        audio.play_buffer(&buf, 1.0, false);
        // 8 frames at 8 kHz resample to 15 frames at 16 kHz (endpoints kept).
        assert!(audio.render(15).iter().all(|s| (s - 1.0).abs() < 1e-6));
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