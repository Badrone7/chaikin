use crate::chaikin::{Point, chaikin};

/// Number of Chaikin iterations played before the animation restarts.
pub const STEPS: usize = 7;
/// Seconds each step stays on screen.
pub const STEP_SECONDS: f32 = 0.7;

pub struct Animation {
    /// `frames[i]` is the line to draw after `i` iterations.
    frames: Vec<Vec<Point>>,
    step: usize,
    elapsed: f32,
}

impl Animation {
    /// Returns `None` when there is nothing to draw a line with (< 2 points).
    pub fn new(control: &[Point]) -> Option<Self> {
        if control.len() < 2 {
            return None;
        }

        // Two points are just a straight line: a single frame, no cycling.
        let iterations = if control.len() == 2 { 0 } else { STEPS };

        let (first, last) = (control[0], control[control.len() - 1]);
        let mut frames = vec![control.to_vec()];
        let mut cut = control.to_vec();
        for _ in 0..iterations {
            cut = chaikin(&cut);
            // The ends are not corners: join the cut line back to them with a
            // straight piece. They are never fed into the next iteration.
            let mut frame = Vec::with_capacity(cut.len() + 2);
            frame.push(first);
            frame.extend_from_slice(&cut);
            frame.push(last);
            frames.push(frame);
        }

        Some(Self {
            frames,
            step: 0,
            elapsed: 0.0,
        })
    }

    /// Advances the clock by `dt` seconds, wrapping after the last step.
    pub fn update(&mut self, dt: f32) {
        self.elapsed += dt;
        // At most one step per call, so a stalled frame never skips a step.
        if self.elapsed >= STEP_SECONDS {
            self.elapsed = (self.elapsed - STEP_SECONDS).min(STEP_SECONDS);
            self.step = (self.step + 1) % self.frames.len();
        }
    }

    pub fn step(&self) -> usize {
        self.step
    }

    pub fn is_cycling(&self) -> bool {
        self.frames.len() > 1
    }

    pub fn curve(&self) -> &[Point] {
        &self.frames[self.step]
    }
}
