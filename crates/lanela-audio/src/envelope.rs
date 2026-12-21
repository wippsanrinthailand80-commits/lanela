//! ADSR amplitude envelopes.

/// A classic attack/decay/sustain/release envelope, all times in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope {
    pub attack: f32,
    pub decay: f32,
    /// Sustain level in `[0, 1]`.
    pub sustain: f32,
    pub release: f32,
}

impl Default for Envelope {
    fn default() -> Self {
        Self { attack: 0.005, decay: 0.05, sustain: 0.7, release: 0.08 }
    }
}

impl Envelope {
    pub fn new(attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self {
            attack: attack.max(0.0),
            decay: decay.max(0.0),
            sustain: sustain.clamp(0.0, 1.0),
            release: release.max(0.0),
        }
    }

    /// A short percussive envelope: near-instant attack, quick decay to silence.
    pub fn percussive() -> Self {
        Self::new(0.001, 0.12, 0.0, 0.05)
    }

    /// A flat gate envelope with tiny anti-click ramps.
    pub fn gate() -> Self {
        Self::new(0.002, 0.0, 1.0, 0.01)
    }

    /// Evaluates the envelope at time `t`, where the note is held for `hold`
    /// seconds and then released.
    pub fn sample(&self, t: f32, hold: f32) -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        // Attack ramp.
        if t < self.attack {
            return if self.attack > 0.0 { t / self.attack } else { 1.0 };
        }
        // Decay toward the sustain level.
        let decay_end = self.attack + self.decay;
        if t < decay_end {
            if self.decay <= 0.0 {
                return self.sustain;
            }
            let k = (t - self.attack) / self.decay;
            return 1.0 + (self.sustain - 1.0) * k;
        }
        // Sustain while the note is held.
        if t < hold {
            return self.sustain;
        }
        // Release.
        let r = t - hold;
        if r < self.release {
            if self.release <= 0.0 {
                return 0.0;
            }
            return self.sustain * (1.0 - r / self.release);
        }
        0.0
    }

    /// Total time from note start until the envelope reaches silence.
    pub fn total_duration(&self, hold: f32) -> f32 {
        hold.max(0.0) + self.release
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_ramps_up() {
        let env = Envelope::new(0.1, 0.0, 1.0, 0.0);
        assert!((env.sample(0.0, 1.0) - 0.0).abs() < 1e-6);
        assert!((env.sample(0.05, 1.0) - 0.5).abs() < 1e-6);
        assert!((env.sample(0.1, 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn sustain_holds_level() {
        let env = Envelope::new(0.01, 0.05, 0.6, 0.1);
        assert!((env.sample(0.3, 1.0) - 0.6).abs() < 1e-6);
    }

    #[test]
    fn release_fades_to_silence() {
        let env = Envelope::new(0.001, 0.001, 0.8, 0.2);
        let held = 0.5;
        let at_release_start = env.sample(held - 0.001, held);
        assert!((at_release_start - 0.8).abs() < 0.02);
        assert!(env.sample(held + 0.1, held) < 0.45);
        assert_eq!(env.sample(held + 0.25, held), 0.0);
    }

    #[test]
    fn zero_length_phases_are_safe() {
        let env = Envelope::new(0.0, 0.0, 0.5, 0.0);
        assert_eq!(env.sample(0.0, 1.0), 0.5);
        assert_eq!(env.sample(2.0, 1.0), 0.0);
    }

    #[test]
    fn total_duration_includes_release() {
        let env = Envelope::new(0.0, 0.0, 1.0, 0.25);
        assert!((env.total_duration(0.5) - 0.75).abs() < 1e-6);
    }
}