//! Kill-chain momentum: rewards clean combat without permanent progression or save changes.

#[derive(Debug, Clone)]
pub struct KillMomentum {
    pub streak: u32,
    pub best_streak: u32,
    pub grace: f32,
    pub overdrive: f32,
    pub tier: u8,
}

impl Default for KillMomentum {
    fn default() -> Self {
        Self {
            streak: 0,
            best_streak: 0,
            grace: 0.0,
            overdrive: 0.0,
            tier: 0,
        }
    }
}

impl KillMomentum {
    pub fn update(&mut self, dt: f32) {
        self.grace = (self.grace - dt).max(0.0);
        self.overdrive = (self.overdrive - dt).max(0.0);
        if self.grace <= 0.0 {
            self.streak = 0;
        }
        if self.overdrive <= 0.0 {
            self.tier = 0;
        }
    }

    /// Returns true only when a new overdrive tier is reached.
    pub fn on_kill(&mut self) -> bool {
        self.streak = self.streak.saturating_add(1);
        self.best_streak = self.best_streak.max(self.streak);
        self.grace = 4.5;
        let next_tier = if self.streak >= 35 {
            4
        } else if self.streak >= 20 {
            3
        } else if self.streak >= 10 {
            2
        } else if self.streak >= 5 {
            1
        } else {
            0
        };
        if next_tier > self.tier {
            self.tier = next_tier;
            self.overdrive = match self.tier {
                1 => 5.0,
                2 => 7.0,
                3 => 9.0,
                _ => 12.0,
            };
            true
        } else {
            false
        }
    }

    pub fn damage_multiplier(&self) -> f32 {
        if self.overdrive <= 0.0 {
            return 1.0;
        }
        match self.tier {
            1 => 1.08,
            2 => 1.12,
            3 => 1.16,
            _ => 1.20,
        }
    }

    pub fn cooldown_multiplier(&self) -> f32 {
        if self.overdrive <= 0.0 {
            return 1.0;
        }
        match self.tier {
            1 => 0.97,
            2 => 0.93,
            3 => 0.90,
            _ => 0.86,
        }
    }

    pub fn label(&self) -> Option<&'static str> {
        if self.overdrive <= 0.0 {
            return None;
        }
        Some(match self.tier {
            1 => "РАЗГОН",
            2 => "НАТИСК",
            3 => "ЯРОСТЬ",
            _ => "КАТАКЛИЗМ",
        })
    }

    pub fn progress_to_next(&self) -> u32 {
        match self.streak {
            0..=4 => 5 - self.streak,
            5..=9 => 10 - self.streak,
            10..=19 => 20 - self.streak,
            20..=34 => 35 - self.streak,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_kills_trigger_first_overdrive() {
        let mut momentum = KillMomentum::default();
        for _ in 0..4 {
            assert!(!momentum.on_kill());
        }
        assert!(momentum.on_kill());
        assert_eq!(momentum.damage_multiplier(), 1.08);
    }

    #[test]
    fn chain_expires_after_grace_period() {
        let mut momentum = KillMomentum::default();
        for _ in 0..10 {
            momentum.on_kill();
        }
        momentum.update(5.0);
        assert_eq!(momentum.streak, 0);
        assert_eq!(momentum.overdrive, 2.0);
    }
}
