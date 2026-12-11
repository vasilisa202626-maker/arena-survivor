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
    Slayer750,
    Slayer1000,
    EliteSlayer15,
    EliteSlayer25,
    BossSlayer6,
    BossSlayer8,
    XpMaster1200,
    XpMaster2000,
    Survival420,
    Survival600,
    GoldTycoon800,
    GoldTycoon1200,
    Arsenal5,
    Arsenal7,
    Arsenal8,
    BossSlayer10,
    WaveV2_3,
    WaveV2_7,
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
        let kind = match seed % 36 {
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
            17 => ContractKind::Slayer500,
            18 => ContractKind::Slayer750,
            19 => ContractKind::Slayer1000,
            20 => ContractKind::EliteSlayer15,
            21 => ContractKind::EliteSlayer25,
            22 => ContractKind::BossSlayer6,
            23 => ContractKind::BossSlayer8,
            24 => ContractKind::XpMaster1200,
            25 => ContractKind::XpMaster2000,
            26 => ContractKind::Survival420,
            27 => ContractKind::Survival600,
            28 => ContractKind::GoldTycoon800,
            29 => ContractKind::GoldTycoon1200,
            30 => ContractKind::Arsenal5,
            31 => ContractKind::Arsenal7,
            32 => ContractKind::Arsenal8,
            33 => ContractKind::BossSlayer10,
            34 => ContractKind::WaveV2_3,
            _ => ContractKind::WaveV2_7,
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
            ContractKind::Slayer750 => (750.0, 220),
            ContractKind::Slayer1000 => (1000.0, 260),
            ContractKind::EliteSlayer15 => (15.0, 200),
            ContractKind::EliteSlayer25 => (25.0, 250),
            ContractKind::BossSlayer6 => (6.0, 240),
            ContractKind::BossSlayer8 => (8.0, 300),
            ContractKind::XpMaster1200 => (1200.0, 190),
            ContractKind::XpMaster2000 => (2000.0, 240),
            ContractKind::Survival420 => (420.0, 200),
            ContractKind::Survival600 => (600.0, 260),
            ContractKind::GoldTycoon800 => (800.0, 230),
            ContractKind::GoldTycoon1200 => (1200.0, 290),
            ContractKind::Arsenal5 => (5.0, 140),
            ContractKind::Arsenal7 => (7.0, 210),
            ContractKind::Arsenal8 => (8.0, 260),
            ContractKind::BossSlayer10 => (10.0, 360),
            ContractKind::WaveV2_3 => (22.0, 240),
            ContractKind::WaveV2_7 => (26.0, 340),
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
            ContractKind::Slayer750 => "Зачистка титана",
            ContractKind::Slayer1000 => "Тысяча поверженных",
            ContractKind::EliteSlayer15 => "Охотник на легенд",
            ContractKind::EliteSlayer25 => "Бич элитных орд",
            ContractKind::BossSlayer6 => "Повелитель боссов",
            ContractKind::BossSlayer8 => "Истребитель владык",
            ContractKind::XpMaster1200 => "Мудрец арены",
            ContractKind::XpMaster2000 => "Архивариус знаний",
            ContractKind::Survival420 => "Семь минут огня",
            ContractKind::Survival600 => "Десять минут славы",
            ContractKind::GoldTycoon800 => "Золотой магнат",
            ContractKind::GoldTycoon1200 => "Император казны",
            ContractKind::Arsenal5 => "Пять стволов",
            ContractKind::Arsenal7 => "Семь клинков",
            ContractKind::Arsenal8 => "Полная коллекция",
            ContractKind::BossSlayer10 => "Легенда арены",
            ContractKind::WaveV2_3 => "Покоритель #3",
            ContractKind::WaveV2_7 => "Покоритель #7",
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
            ContractKind::Slayer750 => "Уничтожьте 750 противников",
            ContractKind::Slayer1000 => "Уничтожьте 1000 противников",
            ContractKind::EliteSlayer15 => "Победите 15 элитных врагов",
            ContractKind::EliteSlayer25 => "Победите 25 элитных врагов",
            ContractKind::BossSlayer6 => "Победите 6 боссов",
            ContractKind::BossSlayer8 => "Победите 8 боссов",
            ContractKind::XpMaster1200 => "Соберите 1200 единиц опыта",
            ContractKind::XpMaster2000 => "Соберите 2000 единиц опыта",
            ContractKind::Survival420 => "Продержитесь 420 секунд",
            ContractKind::Survival600 => "Продержитесь 600 секунд",
            ContractKind::GoldTycoon800 => "Накопите 800 золота за забег",
            ContractKind::GoldTycoon1200 => "Накопите 1200 золота за забег",
            ContractKind::Arsenal5 => "Соберите 5 разных видов оружия",
            ContractKind::Arsenal7 => "Соберите 7 разных видов оружия",
            ContractKind::Arsenal8 => "Соберите все 8 видов оружия",
            ContractKind::BossSlayer10 => "Победите 10 боссов",
            ContractKind::WaveV2_3 => "Дойдите до волны 22",
            ContractKind::WaveV2_7 => "Дойдите до волны 26",
        }
    }

    /// Returns true only on the frame the contract is completed.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        kills: u32,
        elite_kills: u32,
        boss_kills: u32,
        xp_collected: f64,
        elapsed: f32,
        evolved: bool,
        earned_gold: u64,
        weapon_count: usize,
        wave: u32,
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
            ContractKind::Slayer750 => kills as f32,
            ContractKind::Slayer1000 => kills as f32,
            ContractKind::EliteSlayer15 => elite_kills as f32,
            ContractKind::EliteSlayer25 => elite_kills as f32,
            ContractKind::BossSlayer6 => boss_kills as f32,
            ContractKind::BossSlayer8 => boss_kills as f32,
            ContractKind::XpMaster1200 => xp_collected as f32,
            ContractKind::XpMaster2000 => xp_collected as f32,
            ContractKind::Survival420 => elapsed,
            ContractKind::Survival600 => elapsed,
            ContractKind::GoldTycoon800 => earned_gold as f32,
            ContractKind::GoldTycoon1200 => earned_gold as f32,
            ContractKind::Arsenal5 => weapon_count as f32,
            ContractKind::Arsenal7 => weapon_count as f32,
            ContractKind::Arsenal8 => weapon_count as f32,
            ContractKind::BossSlayer10 => boss_kills as f32,
            ContractKind::WaveV2_3 => wave as f32,
            ContractKind::WaveV2_7 => wave as f32,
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
        assert!(contract.update(100, 0, 0, 0.0, 0.0, false, 0, 1, 1));
        assert!(!contract.update(120, 0, 0, 0.0, 0.0, false, 0, 1, 1));
        assert!(contract.completed);
    }

    #[test]
    fn endurance_contract_tracks_elapsed_time() {
        let mut contract = RunContract::for_seed(5);
        assert!(!contract.update(0, 0, 0, 0.0, 179.0, false, 0, 1, 1));
        assert!(contract.update(0, 0, 0, 0.0, 180.0, false, 0, 1, 1));
    }

    #[test]
    fn new_contracts_track_gold_and_weapons() {
        let mut gold_contract = RunContract::for_seed(6);
        assert_eq!(gold_contract.kind, ContractKind::GoldHoarder);
        assert!(!gold_contract.update(0, 0, 0, 0.0, 0.0, false, 150, 1, 1));
        assert!(gold_contract.update(0, 0, 0, 0.0, 0.0, false, 180, 1, 1));
        let mut weapon_contract = RunContract::for_seed(7);
        assert_eq!(weapon_contract.kind, ContractKind::WeaponCollector);
        assert!(!weapon_contract.update(0, 0, 0, 0.0, 0.0, false, 0, 3, 1));
        assert!(weapon_contract.update(0, 0, 0, 0.0, 0.0, false, 0, 4, 1));
    }
}
