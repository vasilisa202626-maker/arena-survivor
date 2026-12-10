//! Fixed-timestep accumulator.
//!
//! Simulation always advances in equal steps, independent of the frame rate.
//! A long hitch (window drag, breakpoint) is clamped instead of fast-forwarding
//! the whole game.

#[derive(Debug, Clone)]
pub struct FixedTimestep {
    step: f64,
    accumulator: f64,
    max_steps: u32,
    /// Seconds of simulation time that were intentionally dropped.
    pub dropped: f64,
}

impl FixedTimestep {
    pub fn new(step: f64, max_steps: u32) -> FixedTimestep {
        assert!(step > 0.0, "step must be positive");
        FixedTimestep {
            step,
            accumulator: 0.0,
            max_steps: max_steps.max(1),
            dropped: 0.0,
        }
    }

    pub fn step(&self) -> f64 {
        self.step
    }

    /// Feed real (wall clock) time; returns how many fixed steps to run.
    pub fn advance(&mut self, real_dt: f64) -> u32 {
        if !real_dt.is_finite() || real_dt <= 0.0 {
            return 0;
        }
        // A single huge frame should not stall the game with hundreds of steps.
        let allowed = self.step * self.max_steps as f64;
        if real_dt > allowed {
            self.dropped += real_dt - allowed;
        }
        self.accumulator += real_dt.min(allowed);

        let mut steps = 0;
        while self.accumulator >= self.step && steps < self.max_steps {
            self.accumulator -= self.step;
            steps += 1;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_steps_pass_through() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 5);
        assert_eq!(clock.advance(1.0 / 60.0), 1);
        assert_eq!(clock.advance(3.0 / 60.0), 3);
    }

    #[test]
    fn leftovers_accumulate() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 5);
        assert_eq!(clock.advance(0.5 / 60.0), 0);
        assert_eq!(clock.advance(0.5 / 60.0), 1);
    }

    #[test]
    fn huge_dt_is_clamped_and_counted() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 4);
        assert_eq!(clock.advance(10.0), 4);
        assert!(clock.dropped > 0.0);
        assert_eq!(clock.advance(1.0 / 60.0), 1, "state must stay usable");
    }

    #[test]
    fn invalid_dt_is_ignored() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 5);
        assert_eq!(clock.advance(f64::NAN), 0);
        assert_eq!(clock.advance(-1.0), 0);
        assert_eq!(clock.advance(0.0), 0);
    }
}
