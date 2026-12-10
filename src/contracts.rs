//! Run contracts: optional objectives that add a second decision layer to every run.
//! Contract state is ephemeral and is never serialized into the meta save.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractKind {
    Exterminator,
    EliteHunter,
    BossBreaker,
    Quartermaster,
    Evolutionist,
    Endurance,
}

#[derive(Debug, Clone)]
pub struct RunContract {
    pub kind: ContractKind,
    pub progress: f32,
    pub target: f32,
    pub reward: u64,
    pub completed: bool,
}

impl RunContract {
    /// Seeded selection keeps replays deterministic without consuming combat RNG.
    pub fn for_seed(seed: u64) -> Self {
        let kind = match seed % 6 {
            0 => ContractKind::Exterminator,
            1 => ContractKind::EliteHunter,
            2 => ContractKind::BossBreaker,
            3 => ContractKind::Quartermaster,
            4 => ContractKind::Evolutionist,
            _ => ContractKind::Endurance,
        };
        let (target, reward) = match kind {
            ContractKind::Exterminator => (100.0, 70),
            ContractKind::EliteHunter => (3.0, 90),
            ContractKind::BossBreaker => (2.0, 110),
            ContractKind::Quartermaster => (350.0, 85),
            ContractKind::Evolutionist => (1.0, 100),
            ContractKind::Endurance => (180.0, 80),
        };
        Self {
            kind,
            progress: 0.0,
            target,
            reward,
            completed: false,
        }
    }

    pub fn title(&self) -> &'static str {
        match self.kind {
            ContractKind::Exterminator => "Зачистка",
            ContractKind::EliteHunter => "Охота на элиту",
            ContractKind::BossBreaker => "Палач боссов",
            ContractKind::Quartermaster => "Сбор ресурсов",
            ContractKind::Evolutionist => "Высшая форма",
            ContractKind::Endurance => "Испытание выносливости",
        }
    }

    pub fn description(&self) -> &'static str {
        match self.kind {
            ContractKind::Exterminator => "Уничтожьте 100 противников",
            ContractKind::EliteHunter => "Победите 3 элитных врагов",
            ContractKind::BossBreaker => "Победите 2 боссов",
            ContractKind::Quartermaster => "Соберите 350 единиц опыта",
            ContractKind::Evolutionist => "Эволюционируйте любое оружие",
            ContractKind::Endurance => "Продержитесь 180 секунд",
        }
    }

    /// Returns true only on the frame the contract is completed.
    pub fn update(
        &mut self,
        kills: u32,
        elite_kills: u32,
        boss_kills: u32,
        xp_collected: f64,
        elapsed: f32,
        evolved: bool,
    ) -> bool {
        if self.completed {
            return false;
        }
        self.progress = match self.kind {
            ContractKind::Exterminator => kills as f32,
            ContractKind::EliteHunter => elite_kills as f32,
            ContractKind::BossBreaker => boss_kills as f32,
            ContractKind::Quartermaster => xp_collected as f32,
            ContractKind::Evolutionist => {
                if evolved {
                    1.0
                } else {
                    0.0
                }
            }
            ContractKind::Endurance => elapsed,
        }
        .min(self.target);
        if self.progress >= self.target {
            self.completed = true;
            true
        } else {
            false
        }
    }

    pub fn fraction(&self) -> f32 {
        if self.target <= 0.0 {
            0.0
        } else {
            (self.progress / self.target).clamp(0.0, 1.0)
        }
    }

    pub fn progress_text(&self) -> String {
        match self.kind {
            ContractKind::Quartermaster => format!("{:.0}/{:.0} XP", self.progress, self.target),
            ContractKind::Endurance => format!("{:.0}/{:.0} сек", self.progress, self.target),
            _ => format!("{:.0}/{:.0}", self.progress, self.target),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_selection_is_deterministic() {
        assert_eq!(
            RunContract::for_seed(42).kind,
            RunContract::for_seed(42).kind
        );
        assert_ne!(RunContract::for_seed(1).kind, RunContract::for_seed(2).kind);
    }

    #[test]
    fn reward_is_claimed_only_once() {
        let mut contract = RunContract::for_seed(0);
        assert!(contract.update(100, 0, 0, 0.0, 0.0, false));
        assert!(!contract.update(120, 0, 0, 0.0, 0.0, false));
        assert!(contract.completed);
    }

    #[test]
    fn endurance_contract_tracks_elapsed_time() {
        let mut contract = RunContract::for_seed(5);
        assert!(!contract.update(0, 0, 0, 0.0, 179.0, false));
        assert!(contract.update(0, 0, 0, 0.0, 180.0, false));
    }
}
