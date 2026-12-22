//! lanela audio: a dependency-free software synthesizer and mixer.
//!
//! The engine targets headless and embedded environments, so audio is
//! synthesized in software and delivered as PCM buffers or WAV files — no
//! system audio device is required to run, test or record a game.
//!
//! - [`Waveform`] — sine, square, triangle, saw and noise oscillators
//! - [`Envelope`] — ADSR amplitude shaping
//! - [`Sfx`] — a one-shot effect (oscillator + envelope + optional pitch slide)
//! - [`AudioContext`] — schedules voices on a playhead and renders mixed PCM
//! - [`AudioBuffer`] — a decoded clip (WAV file/bytes, or a rendered `Sfx`)
//!   played once or looped (music) through the mixer, with stop/position
//! - [`wav`] — mono 16-bit WAV encoding and 8/16/24-bit PCM + float decoding
//!
//! ```
//! use lanela_audio::{AudioContext, Sfx, Waveform};
//!
//! let mut audio = AudioContext::new(44_100);
//! audio.play(Sfx::tone(880.0, 0.08));
//! audio.play(Sfx::new(Waveform::Noise, 1000.0, 0.05).with_volume(0.3));
//!
//! // In a game loop: advance the clock, then pull the next buffer.
//! audio.tick(1.0 / 60.0);
//! let pcm: Vec<f32> = audio.render(735);
//! assert_eq!(pcm.len(), 735);
//! ```

pub mod buffer;
pub mod envelope;
pub mod mixer;
pub mod sfx;
pub mod waveform;
pub mod wav;

pub use buffer::{AudioBuffer, AudioLoadError};
pub use envelope::Envelope;
pub use mixer::AudioContext;
pub use sfx::Sfx;
pub use waveform::Waveform;
pub use wav::{decode_wav, WavData, WavError};