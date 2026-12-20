//! Time and frame pacing.

/// A simple game clock.
#[derive(Clone, Debug, Default)]
pub struct Time {
    pub total: f32,
    pub delta: f32,
    pub frame_count: u64,
    pub fps: f32,
}

impl Time {
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances the clock by `delta` seconds.
    pub fn tick(&mut self, delta: f32) {
        self.delta = delta;
        self.total += delta;
        self.frame_count += 1;
        // Rough rolling FPS estimate.
        self.fps = if delta > 0.0 { 1.0 / delta } else { 0.0 };
    }

    /// Returns the time in seconds since start.
    pub fn elapsed(&self) -> f32 {
        self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_accumulates() {
        let mut t = Time::new();
        t.tick(0.016);
        t.tick(0.016);
        assert!((t.elapsed() - 0.032).abs() < 1e-6);
        assert_eq!(t.frame_count, 2);
    }
}
