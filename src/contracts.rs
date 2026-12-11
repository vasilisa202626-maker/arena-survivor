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
    GoldHoarder,
    WeaponCollector,
    ApexSlayer,
    GrandHoarder,
    Slayer250,
    BossDominator,
    XpHarvest,
    LongRun,
    FullArsenal,
    EliteBane,
    GoldBaron,
    Slayer500,
}

#[derive(Debug, Clone)]
pub struct RunContract {
    pub kind: ContractKind,
    pub progress: f32,
    pub target: f32,
    pub reward: u64,
    pub completed: bool,
}

/// Снимок метрик забега для проверки контракта.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContractStats {
    pub kills: u32,
    pub elite_kills: u32,
    pub boss_kills: u32,
    pub xp_collected: f64,
    pub elapsed: f32,
    pub evolved: bool,
    pub earned_gold: u64,
    pub weapon_count: usize,
}

impl RunContract {
    /// Seeded selection keeps replays deterministic without consuming combat RNG.
    pub fn for_seed(seed: u64) -> Self {
        let kind = match seed % 18 {
            0 => ContractKind::Exterminator,
            1 => ContractKind::EliteHunter,
            2 => ContractKind::BossBreaker,
            3 => ContractKind::Quartermaster,
            4 => ContractKind::Evolutionist,
            5 => ContractKind::Endurance,
            6 => ContractKind::GoldHoarder,
            7 => ContractKind::WeaponCollector,
            8 => ContractKind::ApexSlayer,
            9 => ContractKind::GrandHoarder,
            10 => ContractKind::Slayer250,
            11 => ContractKind::BossDominator,
            12 => ContractKind::XpHarvest,
            13 => ContractKind::LongRun,
            14 => ContractKind::FullArsenal,
            15 => ContractKind::EliteBane,
            16 => ContractKind::GoldBaron,
            _ => ContractKind::Slayer500,
        };
        let (target, reward) = match kind {
            ContractKind::Exterminator => (100.0, 70),
            ContractKind::EliteHunter => (3.0, 90),
            ContractKind::BossBreaker => (2.0, 110),
            ContractKind::Quartermaster => (350.0, 85),
            ContractKind::Evolutionist => (1.0, 100),
            ContractKind::Endurance => (180.0, 80),
            ContractKind::GoldHoarder => (180.0, 95),
            ContractKind::WeaponCollector => (4.0, 90),
            ContractKind::ApexSlayer => (6.0, 125),
            ContractKind::GrandHoarder => (350.0, 140),
            ContractKind::Slayer250 => (250.0, 130),
            ContractKind::BossDominator => (4.0, 160),
            ContractKind::XpHarvest => (700.0, 135),
            ContractKind::LongRun => (300.0, 145),
            ContractKind::FullArsenal => (6.0, 130),
            ContractKind::EliteBane => (10.0, 165),
            ContractKind::GoldBaron => (550.0, 175),
            ContractKind::Slayer500 => (500.0, 190),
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
            ContractKind::GoldHoarder => "Золотая лихорадка",
            ContractKind::WeaponCollector => "Арсенал арены",
            ContractKind::ApexSlayer => "Истребитель элиты",
            ContractKind::GrandHoarder => "Казначей арены",
            ContractKind::Slayer250 => "Каратель арены",
            ContractKind::BossDominator => "Гроза владык",
            ContractKind::XpHarvest => "Жатва знаний",
            ContractKind::LongRun => "Марафон выживания",
            ContractKind::FullArsenal => "Полный боекомплект",
            ContractKind::EliteBane => "Бич элиты",
            ContractKind::GoldBaron => "Золотой барон",
            ContractKind::Slayer500 => "Легенда зачистки",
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
            ContractKind::GoldHoarder => "Накопите 180 золота за забег",
            ContractKind::WeaponCollector => "Соберите 4 разных вида оружия",
            ContractKind::ApexSlayer => "Победите 6 элитных врагов",
            ContractKind::GrandHoarder => "Накопите 350 золота за забег",
            ContractKind::Slayer250 => "Уничтожьте 250 противников",
            ContractKind::BossDominator => "Победите 4 боссов",
            ContractKind::XpHarvest => "Соберите 700 единиц опыта",
            ContractKind::LongRun => "Продержитесь 300 секунд",
            ContractKind::FullArsenal => "Соберите 6 разных видов оружия",
            ContractKind::EliteBane => "Победите 10 элитных врагов",
            ContractKind::GoldBaron => "Накопите 550 золота за забег",
            ContractKind::Slayer500 => "Уничтожьте 500 противников",
        }
    }

    /// Returns true only on the frame the contract is completed.
    pub fn update(&mut self, stats: &ContractStats) -> bool {
        if self.completed {
            return false;
        }
        let ContractStats {
            kills,
            elite_kills,
            boss_kills,
            xp_collected,
            elapsed,
            evolved,
            earned_gold,
            weapon_count,
        } = *stats;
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
            ContractKind::GoldHoarder => earned_gold as f32,
            ContractKind::WeaponCollector => weapon_count as f32,
            ContractKind::ApexSlayer => elite_kills as f32,
            ContractKind::GrandHoarder => earned_gold as f32,
            ContractKind::Slayer250 => kills as f32,
            ContractKind::BossDominator => boss_kills as f32,
            ContractKind::XpHarvest => xp_collected as f32,
            ContractKind::LongRun => elapsed,
            ContractKind::FullArsenal => weapon_count as f32,
            ContractKind::EliteBane => elite_kills as f32,
            ContractKind::GoldBaron => earned_gold as f32,
            ContractKind::Slayer500 => kills as f32,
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
        assert!(contract.update(&crate::contracts::ContractStats {
            kills: 100,
            weapon_count: 1,
            ..Default::default()
        }));
        assert!(!contract.update(&crate::contracts::ContractStats {
            kills: 120,
            weapon_count: 1,
            ..Default::default()
        }));
        assert!(contract.completed);
    }

    #[test]
    fn endurance_contract_tracks_elapsed_time() {
        let mut contract = RunContract::for_seed(5);
        assert!(!contract.update(&crate::contracts::ContractStats {
            elapsed: 179.0,
            weapon_count: 1,
            ..Default::default()
        }));
        assert!(contract.update(&crate::contracts::ContractStats {
            elapsed: 180.0,
            weapon_count: 1,
            ..Default::default()
        }));
    }

    #[test]
    fn new_contracts_track_gold_and_weapons() {
        let mut gold_contract = RunContract::for_seed(6);
        assert_eq!(gold_contract.kind, ContractKind::GoldHoarder);
        assert!(!gold_contract.update(&crate::contracts::ContractStats {
            earned_gold: 150,
            weapon_count: 1,
            ..Default::default()
        }));
        assert!(gold_contract.update(&crate::contracts::ContractStats {
            earned_gold: 180,
            weapon_count: 1,
            ..Default::default()
        }));
        let mut weapon_contract = RunContract::for_seed(7);
        assert_eq!(weapon_contract.kind, ContractKind::WeaponCollector);
        assert!(!weapon_contract.update(&crate::contracts::ContractStats {
            weapon_count: 3,
            ..Default::default()
        }));
        assert!(weapon_contract.update(&crate::contracts::ContractStats {
            weapon_count: 4,
            ..Default::default()
        }));
    }
}
