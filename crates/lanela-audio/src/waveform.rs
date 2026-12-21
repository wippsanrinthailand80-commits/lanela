//! Oscillator waveforms.

/// A simple oscillator shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waveform {
    Sine,
    Square,
    Triangle,
    Saw,
    Noise,
}

impl Waveform {
    /// Evaluates the waveform at `phase` (in `[0, 1)`), returning `[-1, 1]`.
    ///
    /// `rng` is the noise generator state; it is only advanced for
    /// [`Waveform::Noise`], so the other shapes stay deterministic.
    pub fn sample(&self, phase: f32, rng: &mut u32) -> f32 {
        let p = phase.rem_euclid(1.0);
        match self {
            Waveform::Sine => (p * std::f32::consts::TAU).sin(),
            Waveform::Square => {
                if p < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Waveform::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
            Waveform::Saw => 2.0 * p - 1.0,
            Waveform::Noise => {
                // xorshift32 -> [-1, 1)
                let mut x = *rng;
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                *rng = x;
                (x as f32 / u32::MAX as f32) * 2.0 - 1.0
            }
        }
    }

    /// Human-readable name, useful for UI and debugging.
    pub fn name(&self) -> &'static str {
        match self {
            Waveform::Sine => "sine",
            Waveform::Square => "square",
            Waveform::Triangle => "triangle",
            Waveform::Saw => "saw",
            Waveform::Noise => "noise",
        }
    }

    /// Maps a numeric index (as used by the C ABI) to a waveform.
    pub fn from_index(index: u32) -> Waveform {
        match index {
            1 => Waveform::Square,
            2 => Waveform::Triangle,
            3 => Waveform::Saw,
            4 => Waveform::Noise,
            _ => Waveform::Sine,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_alternates() {
        let mut rng = 1;
        assert_eq!(Waveform::Square.sample(0.0, &mut rng), 1.0);
        assert_eq!(Waveform::Square.sample(0.25, &mut rng), 1.0);
        assert_eq!(Waveform::Square.sample(0.75, &mut rng), -1.0);
    }

    #[test]
    fn triangle_and_saw_endpoints() {
        let mut rng = 1;
        assert!((Waveform::Triangle.sample(0.0, &mut rng) - (-1.0)).abs() < 1e-6);
        assert!((Waveform::Triangle.sample(0.5, &mut rng) - 1.0).abs() < 1e-6);
        assert!((Waveform::Saw.sample(0.0, &mut rng) - (-1.0)).abs() < 1e-6);
        assert!((Waveform::Saw.sample(0.5, &mut rng) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn sine_has_unit_amplitude() {
        let mut rng = 1;
        assert!((Waveform::Sine.sample(0.25, &mut rng) - 1.0).abs() < 1e-6);
        assert!((Waveform::Sine.sample(0.75, &mut rng) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn noise_is_deterministic_per_seed() {
        let mut a = 42;
        let mut b = 42;
        let first: Vec<f32> = (0..8).map(|_| Waveform::Noise.sample(0.0, &mut a)).collect();
        let second: Vec<f32> = (0..8).map(|_| Waveform::Noise.sample(0.0, &mut b)).collect();
        assert_eq!(first, second);
        assert!(first.iter().any(|s| *s != first[0]), "noise should vary");
        assert!(first.iter().all(|s| (-1.0..=1.0).contains(s)));
    }

    #[test]
    fn index_mapping() {
        assert_eq!(Waveform::from_index(0), Waveform::Sine);
        assert_eq!(Waveform::from_index(4), Waveform::Noise);
        assert_eq!(Waveform::from_index(99), Waveform::Sine);
    }
}