//! Meta-прогрессия: золото за забеги, постоянные улучшения, рекорды, сохранение.
//!
//! Формат сохранения — маленький `key=value` текст: переживает правку руками и
//! обновления версий. Ключи остаются английскими для совместимости, отображаемые
//! названия — русские.

use std::fs;
use std::path::{Path, PathBuf};

use crate::game::{Stats, WeaponKind};
use crate::gear::GearKind;

/// Постоянные улучшения и экономика между волнами.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaUpgrade {
    Might,
    Armor,
    MaxHp,
    MoveSpeed,
    Greed,
    Growth,
    Luck,
    Magnet,
    ShopDiscount,
    RerollDiscount,
}

impl MetaUpgrade {
    pub const ALL: [MetaUpgrade; 10] = [
        MetaUpgrade::Might,
        MetaUpgrade::Armor,
        MetaUpgrade::MaxHp,
        MetaUpgrade::MoveSpeed,
        MetaUpgrade::Greed,
        MetaUpgrade::Growth,
        MetaUpgrade::Luck,
        MetaUpgrade::Magnet,
        MetaUpgrade::ShopDiscount,
        MetaUpgrade::RerollDiscount,
    ];

    pub const MAX_LEVEL: u32 = 10;

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "Мощь",
            MetaUpgrade::Armor => "Броня",
            MetaUpgrade::MaxHp => "Живучесть",
            MetaUpgrade::MoveSpeed => "Ловкость",
            MetaUpgrade::Greed => "Жадность",
            MetaUpgrade::Growth => "Рост",
            MetaUpgrade::Luck => "Удача",
            MetaUpgrade::Magnet => "Магнит",
            MetaUpgrade::ShopDiscount => "Торговый талант",
            MetaUpgrade::RerollDiscount => "Переброс",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "+5% урона за уровень",
            MetaUpgrade::Armor => "+1 брони за уровень",
            MetaUpgrade::MaxHp => "+15 HP за уровень",
            MetaUpgrade::MoveSpeed => "+6 скорости за уровень",
            MetaUpgrade::Greed => "+10% золота за уровень",
            MetaUpgrade::Growth => "+8% опыта за уровень",
            MetaUpgrade::Luck => "+8% удачи за уровень",
            MetaUpgrade::Magnet => "+15% радиуса сбора за уровень",
            MetaUpgrade::ShopDiscount => "-2% цены магазина за уровень",
            MetaUpgrade::RerollDiscount => "-3% цены переброса за уровень",
        }
    }

    /// Цена следующего уровня.
    pub fn cost(self, current_level: u32) -> u64 {
        30 + current_level as u64 * 25
    }

    pub fn apply(self, level: u32, stats: &mut Stats) {
        let level = level as f32;
        match self {
            MetaUpgrade::Might => stats.might += 0.05 * level,
            MetaUpgrade::Armor => stats.armor += level,
            MetaUpgrade::MaxHp => stats.max_hp += 15.0 * level,
            MetaUpgrade::MoveSpeed => stats.move_speed += 6.0 * level,
            MetaUpgrade::Greed => stats.greed += 0.10 * level,
            MetaUpgrade::Growth => stats.growth += 0.08 * level,
            MetaUpgrade::Luck => stats.luck += 0.08 * level,
            MetaUpgrade::Magnet => stats.magnet += 0.15 * level,
            MetaUpgrade::ShopDiscount => stats.shop_discount += 0.02 * level,
            MetaUpgrade::RerollDiscount => stats.reroll_discount += 0.03 * level,
        }
    }

    fn key(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "might",
            MetaUpgrade::Armor => "armor",
            MetaUpgrade::MaxHp => "vitality",
            MetaUpgrade::MoveSpeed => "agility",
            MetaUpgrade::Greed => "greed",
            MetaUpgrade::Growth => "growth",
            MetaUpgrade::Luck => "luck",
            MetaUpgrade::Magnet => "magnet",
            MetaUpgrade::ShopDiscount => "shop_discount",
            MetaUpgrade::RerollDiscount => "reroll_discount",
        }
    }

    fn from_key(key: &str) -> Option<MetaUpgrade> {
        MetaUpgrade::ALL
            .into_iter()
            .find(|upgrade| upgrade.key() == key)
    }
}

/// Достижения, которые открываются за забеги.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Achievement {
    FirstVictory,
    Wave10,
    Kills100,
    Kills500,
    Evolved,
    Rich,
    BossSlayer,
    RelicMaster,
    FirstFusion,
    FusionCollector,
    LegendaryFind,
    NightmareVictor,
    ApexHunter,
    VeteranTen,
    DailyHero,
    ArsenalMaster,
    MutatorChallenger,
    ChronoMaster,
    Wave20,
    RelicCollector,
    Wave25,
    Kills1000,
    BossMaster6,
    Rich1000,
    Wave30,
    Wave40,
    Kills2000,
    BossMaster10,
    RelicHoard7,
    Rich2500,
    Veteran25,
    DailyMaster10,
    MilestoneV2_1,
    MilestoneV2_2,
    MilestoneV2_3,
    MilestoneV2_4,
    MilestoneV2_5,
    MilestoneV2_6,
    MilestoneV2_7,
    MilestoneV2_8,
    MilestoneV2_9,
    MilestoneV2_10,
    MilestoneV2_11,
    MilestoneV2_12,
    MilestoneV2_13,
    MilestoneV2_14,
    MilestoneV2_15,
    MilestoneV2_16,
    MilestoneV2_17,
    MilestoneV2_18,
    MilestoneV2_19,
    MilestoneV2_20,
    MilestoneV2_21,
    MilestoneV2_22,
    MilestoneV2_23,
    MilestoneV2_24,
    MilestoneV2_25,
    MilestoneV2_26,
    MilestoneV2_27,
    MilestoneV2_28,
    MilestoneV2_29,
    MilestoneV2_30,
    MilestoneV2_31,
    MilestoneV2_32,
    MilestoneV2_33,
    MilestoneV2_34,
    MilestoneV2_35,
    MilestoneV2_36,
    MilestoneV2_37,
    MilestoneV2_38,
    MilestoneV2_39,
    MilestoneV2_40,
    MilestoneV2_41,
    MilestoneV2_42,
    MilestoneV2_43,
    MilestoneV2_44,
    MilestoneV2_45,
    MilestoneV2_46,
    MilestoneV2_47,
    MilestoneV2_48,
}

impl Achievement {
    pub const ALL: [Achievement; 80] = [
        Achievement::FirstVictory,
        Achievement::Wave10,
        Achievement::Kills100,
        Achievement::Kills500,
        Achievement::Evolved,
        Achievement::Rich,
        Achievement::BossSlayer,
        Achievement::RelicMaster,
        Achievement::FirstFusion,
        Achievement::FusionCollector,
        Achievement::LegendaryFind,
        Achievement::NightmareVictor,
        Achievement::ApexHunter,
        Achievement::VeteranTen,
        Achievement::DailyHero,
        Achievement::ArsenalMaster,
        Achievement::MutatorChallenger,
        Achievement::ChronoMaster,
        Achievement::Wave20,
        Achievement::RelicCollector,
        Achievement::Wave25,
        Achievement::Kills1000,
        Achievement::BossMaster6,
        Achievement::Rich1000,
        Achievement::Wave30,
        Achievement::Wave40,
        Achievement::Kills2000,
        Achievement::BossMaster10,
        Achievement::RelicHoard7,
        Achievement::Rich2500,
        Achievement::Veteran25,
        Achievement::DailyMaster10,
        Achievement::MilestoneV2_1,
        Achievement::MilestoneV2_2,
        Achievement::MilestoneV2_3,
        Achievement::MilestoneV2_4,
        Achievement::MilestoneV2_5,
        Achievement::MilestoneV2_6,
        Achievement::MilestoneV2_7,
        Achievement::MilestoneV2_8,
        Achievement::MilestoneV2_9,
        Achievement::MilestoneV2_10,
        Achievement::MilestoneV2_11,
        Achievement::MilestoneV2_12,
        Achievement::MilestoneV2_13,
        Achievement::MilestoneV2_14,
        Achievement::MilestoneV2_15,
        Achievement::MilestoneV2_16,
        Achievement::MilestoneV2_17,
        Achievement::MilestoneV2_18,
        Achievement::MilestoneV2_19,
        Achievement::MilestoneV2_20,
        Achievement::MilestoneV2_21,
        Achievement::MilestoneV2_22,
        Achievement::MilestoneV2_23,
        Achievement::MilestoneV2_24,
        Achievement::MilestoneV2_25,
        Achievement::MilestoneV2_26,
        Achievement::MilestoneV2_27,
        Achievement::MilestoneV2_28,
        Achievement::MilestoneV2_29,
        Achievement::MilestoneV2_30,
        Achievement::MilestoneV2_31,
        Achievement::MilestoneV2_32,
        Achievement::MilestoneV2_33,
        Achievement::MilestoneV2_34,
        Achievement::MilestoneV2_35,
        Achievement::MilestoneV2_36,
        Achievement::MilestoneV2_37,
        Achievement::MilestoneV2_38,
        Achievement::MilestoneV2_39,
        Achievement::MilestoneV2_40,
        Achievement::MilestoneV2_41,
        Achievement::MilestoneV2_42,
        Achievement::MilestoneV2_43,
        Achievement::MilestoneV2_44,
        Achievement::MilestoneV2_45,
        Achievement::MilestoneV2_46,
        Achievement::MilestoneV2_47,
        Achievement::MilestoneV2_48,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Achievement::FirstVictory => "Первая победа",
            Achievement::Wave10 => "До волны 10",
            Achievement::Kills100 => "100 убийств",
            Achievement::Kills500 => "500 убийств",
            Achievement::Evolved => "Первая эволюция",
            Achievement::Rich => "500 золота",
            Achievement::BossSlayer => "Охотник на боссов",
            Achievement::RelicMaster => "Коллекционер реликвий",
            Achievement::FirstFusion => "Слияние стихий",
            Achievement::FusionCollector => "Архитектор билдов",
            Achievement::LegendaryFind => "Легендарная добыча",
            Achievement::NightmareVictor => "Покоритель кошмара",
            Achievement::ApexHunter => "Вершина охоты",
            Achievement::VeteranTen => "Ветеран арены",
            Achievement::DailyHero => "Герой дня",
            Achievement::ArsenalMaster => "Мастер арсенала",
            Achievement::MutatorChallenger => "Исказитель правил",
            Achievement::ChronoMaster => "Властелин времени",
            Achievement::Wave20 => "До волны 20",
            Achievement::RelicCollector => "Хранитель реликвий",
            Achievement::Wave25 => "До волны 25",
            Achievement::Kills1000 => "1000 убийств",
            Achievement::BossMaster6 => "Повелитель боссов",
            Achievement::Rich1000 => "Золотой магнат",
            Achievement::Wave30 => "До волны 30",
            Achievement::Wave40 => "До волны 40",
            Achievement::Kills2000 => "2000 убийств",
            Achievement::BossMaster10 => "Легенда боссов",
            Achievement::RelicHoard7 => "Сокровищница",
            Achievement::Rich2500 => "Император золота",
            Achievement::Veteran25 => "Бессмертный ветеран",
            Achievement::DailyMaster10 => "Повелитель дня",
            Achievement::MilestoneV2_1 => "Веха #1",
            Achievement::MilestoneV2_2 => "Веха #2",
            Achievement::MilestoneV2_3 => "Веха #3",
            Achievement::MilestoneV2_4 => "Веха #4",
            Achievement::MilestoneV2_5 => "Веха #5",
            Achievement::MilestoneV2_6 => "Веха #6",
            Achievement::MilestoneV2_7 => "Веха #7",
            Achievement::MilestoneV2_8 => "Веха #8",
            Achievement::MilestoneV2_9 => "Веха #9",
            Achievement::MilestoneV2_10 => "Веха #10",
            Achievement::MilestoneV2_11 => "Веха #11",
            Achievement::MilestoneV2_12 => "Веха #12",
            Achievement::MilestoneV2_13 => "Веха #13",
            Achievement::MilestoneV2_14 => "Веха #14",
            Achievement::MilestoneV2_15 => "Веха #15",
            Achievement::MilestoneV2_16 => "Веха #16",
            Achievement::MilestoneV2_17 => "Веха #17",
            Achievement::MilestoneV2_18 => "Веха #18",
            Achievement::MilestoneV2_19 => "Веха #19",
            Achievement::MilestoneV2_20 => "Веха #20",
            Achievement::MilestoneV2_21 => "Веха #21",
            Achievement::MilestoneV2_22 => "Веха #22",
            Achievement::MilestoneV2_23 => "Веха #23",
            Achievement::MilestoneV2_24 => "Веха #24",
            Achievement::MilestoneV2_25 => "Веха #25",
            Achievement::MilestoneV2_26 => "Веха #26",
            Achievement::MilestoneV2_27 => "Веха #27",
            Achievement::MilestoneV2_28 => "Веха #28",
            Achievement::MilestoneV2_29 => "Веха #29",
            Achievement::MilestoneV2_30 => "Веха #30",
            Achievement::MilestoneV2_31 => "Веха #31",
            Achievement::MilestoneV2_32 => "Веха #32",
            Achievement::MilestoneV2_33 => "Веха #33",
            Achievement::MilestoneV2_34 => "Веха #34",
            Achievement::MilestoneV2_35 => "Веха #35",
            Achievement::MilestoneV2_36 => "Веха #36",
            Achievement::MilestoneV2_37 => "Веха #37",
            Achievement::MilestoneV2_38 => "Веха #38",
            Achievement::MilestoneV2_39 => "Веха #39",
            Achievement::MilestoneV2_40 => "Веха #40",
            Achievement::MilestoneV2_41 => "Веха #41",
            Achievement::MilestoneV2_42 => "Веха #42",
            Achievement::MilestoneV2_43 => "Веха #43",
            Achievement::MilestoneV2_44 => "Веха #44",
            Achievement::MilestoneV2_45 => "Веха #45",
            Achievement::MilestoneV2_46 => "Веха #46",
            Achievement::MilestoneV2_47 => "Веха #47",
            Achievement::MilestoneV2_48 => "Веха #48",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Achievement::FirstVictory => "победите финального босса",
            Achievement::Wave10 => "дойдите до 10-й волны",
            Achievement::Kills100 => "убейте 100 врагов за забег",
            Achievement::Kills500 => "убейте 500 врагов за забег",
            Achievement::Evolved => "эволюционируйте оружие",
            Achievement::Rich => "накопите 500 золота",
            Achievement::BossSlayer => "победите трёх боссов за забег",
            Achievement::RelicMaster => "соберите три реликвии за забег",
            Achievement::FirstFusion => "соберите первую комбинированную эволюцию",
            Achievement::FusionCollector => "активируйте три разных слияния за забег",
            Achievement::LegendaryFind => "получите легендарную экипировку",
            Achievement::NightmareVictor => "победите финального босса на Кошмаре",
            Achievement::ApexHunter => "победите шесть боссов за один забег",
            Achievement::VeteranTen => "завершите десять забегов",
            Achievement::DailyHero => "пройдите 5 волн в ежедневном забеге",
            Achievement::ArsenalMaster => "улучшите любое оружие до 5-го уровня в кузнице",
            Achievement::MutatorChallenger => "победите с активным мутатором забега",
            Achievement::ChronoMaster => "дойдите до 15-й волны или победите за Хрономанта",
            Achievement::Wave20 => "дойдите до 20-й волны в любом режиме",
            Achievement::RelicCollector => "соберите 5 реликвий за один забег",
            Achievement::Wave25 => "дойдите до 25-й волны в бесконечном режиме",
            Achievement::Kills1000 => "уничтожьте 1000 врагов за один забег",
            Achievement::BossMaster6 => "победите 8 боссов за один забег",
            Achievement::Rich1000 => "накопите 1000 золота в казне",
            Achievement::Wave30 => "дойдите до 30-й волны в бесконечном режиме",
            Achievement::Wave40 => "дойдите до 40-й волны в бесконечном режиме",
            Achievement::Kills2000 => "уничтожьте 2000 врагов за один забег",
            Achievement::BossMaster10 => "победите 10 боссов за один забег",
            Achievement::RelicHoard7 => "соберите 7 реликвий за один забег",
            Achievement::Rich2500 => "накопите 2500 золота в казне",
            Achievement::Veteran25 => "завершите 25 забегов",
            Achievement::DailyMaster10 => "пройдите 10 волн в ежедневном забеге",
            Achievement::MilestoneV2_1 => "дойдите до 35-й волны",
            Achievement::MilestoneV2_2 => "победите 1250 врагов за забег",
            Achievement::MilestoneV2_3 => "накопите 4000 золота в казне",
            Achievement::MilestoneV2_4 => "завершите 36 забегов",
            Achievement::MilestoneV2_5 => "дойдите до 43-й волны",
            Achievement::MilestoneV2_6 => "победите 2250 врагов за забег",
            Achievement::MilestoneV2_7 => "накопите 6000 золота в казне",
            Achievement::MilestoneV2_8 => "завершите 44 забегов",
            Achievement::MilestoneV2_9 => "дойдите до 51-й волны",
            Achievement::MilestoneV2_10 => "победите 3250 врагов за забег",
            Achievement::MilestoneV2_11 => "накопите 8000 золота в казне",
            Achievement::MilestoneV2_12 => "завершите 52 забегов",
            Achievement::MilestoneV2_13 => "дойдите до 59-й волны",
            Achievement::MilestoneV2_14 => "победите 4250 врагов за забег",
            Achievement::MilestoneV2_15 => "накопите 10000 золота в казне",
            Achievement::MilestoneV2_16 => "завершите 60 забегов",
            Achievement::MilestoneV2_17 => "дойдите до 67-й волны",
            Achievement::MilestoneV2_18 => "победите 5250 врагов за забег",
            Achievement::MilestoneV2_19 => "накопите 12000 золота в казне",
            Achievement::MilestoneV2_20 => "завершите 68 забегов",
            Achievement::MilestoneV2_21 => "дойдите до 75-й волны",
            Achievement::MilestoneV2_22 => "победите 6250 врагов за забег",
            Achievement::MilestoneV2_23 => "накопите 14000 золота в казне",
            Achievement::MilestoneV2_24 => "завершите 76 забегов",
            Achievement::MilestoneV2_25 => "дойдите до 83-й волны",
            Achievement::MilestoneV2_26 => "победите 7250 врагов за забег",
            Achievement::MilestoneV2_27 => "накопите 16000 золота в казне",
            Achievement::MilestoneV2_28 => "завершите 84 забегов",
            Achievement::MilestoneV2_29 => "дойдите до 91-й волны",
            Achievement::MilestoneV2_30 => "победите 8250 врагов за забег",
            Achievement::MilestoneV2_31 => "накопите 18000 золота в казне",
            Achievement::MilestoneV2_32 => "завершите 92 забегов",
            Achievement::MilestoneV2_33 => "дойдите до 99-й волны",
            Achievement::MilestoneV2_34 => "победите 9250 врагов за забег",
            Achievement::MilestoneV2_35 => "накопите 20000 золота в казне",
            Achievement::MilestoneV2_36 => "завершите 100 забегов",
            Achievement::MilestoneV2_37 => "дойдите до 107-й волны",
            Achievement::MilestoneV2_38 => "победите 10250 врагов за забег",
            Achievement::MilestoneV2_39 => "накопите 22000 золота в казне",
            Achievement::MilestoneV2_40 => "завершите 108 забегов",
            Achievement::MilestoneV2_41 => "дойдите до 115-й волны",
            Achievement::MilestoneV2_42 => "победите 11250 врагов за забег",
            Achievement::MilestoneV2_43 => "накопите 24000 золота в казне",
            Achievement::MilestoneV2_44 => "завершите 116 забегов",
            Achievement::MilestoneV2_45 => "дойдите до 123-й волны",
            Achievement::MilestoneV2_46 => "победите 12250 врагов за забег",
            Achievement::MilestoneV2_47 => "накопите 26000 золота в казне",
            Achievement::MilestoneV2_48 => "завершите 124 забегов",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Achievement::FirstVictory => "ach_victory",
            Achievement::Wave10 => "ach_wave10",
            Achievement::Kills100 => "ach_kills100",
            Achievement::Kills500 => "ach_kills500",
            Achievement::Evolved => "ach_evolved",
            Achievement::Rich => "ach_rich",
            Achievement::BossSlayer => "ach_boss_slayer",
            Achievement::RelicMaster => "ach_relic_master",
            Achievement::FirstFusion => "ach_first_fusion",
            Achievement::FusionCollector => "ach_fusion_collector",
            Achievement::LegendaryFind => "ach_legendary_find",
            Achievement::NightmareVictor => "ach_nightmare_victor",
            Achievement::ApexHunter => "ach_apex_hunter",
            Achievement::VeteranTen => "ach_veteran_ten",
            Achievement::DailyHero => "ach_daily_hero",
            Achievement::ArsenalMaster => "ach_arsenal_master",
            Achievement::MutatorChallenger => "ach_mutator_challenger",
            Achievement::ChronoMaster => "ach_chrono_master",
            Achievement::Wave20 => "ach_wave20",
            Achievement::RelicCollector => "ach_relic_collector",
            Achievement::Wave25 => "ach_wave25",
            Achievement::Kills1000 => "ach_kills1000",
            Achievement::BossMaster6 => "ach_boss_master8",
            Achievement::Rich1000 => "ach_rich1000",
            Achievement::Wave30 => "ach_wave30",
            Achievement::Wave40 => "ach_wave40",
            Achievement::Kills2000 => "ach_kills2000",
            Achievement::BossMaster10 => "ach_boss_master10",
            Achievement::RelicHoard7 => "ach_relic_hoard7",
            Achievement::Rich2500 => "ach_rich2500",
            Achievement::Veteran25 => "ach_veteran25",
            Achievement::DailyMaster10 => "ach_daily_master10",
            Achievement::MilestoneV2_1 => "ach_m2_1",
            Achievement::MilestoneV2_2 => "ach_m2_2",
            Achievement::MilestoneV2_3 => "ach_m2_3",
            Achievement::MilestoneV2_4 => "ach_m2_4",
            Achievement::MilestoneV2_5 => "ach_m2_5",
            Achievement::MilestoneV2_6 => "ach_m2_6",
            Achievement::MilestoneV2_7 => "ach_m2_7",
            Achievement::MilestoneV2_8 => "ach_m2_8",
            Achievement::MilestoneV2_9 => "ach_m2_9",
            Achievement::MilestoneV2_10 => "ach_m2_10",
            Achievement::MilestoneV2_11 => "ach_m2_11",
            Achievement::MilestoneV2_12 => "ach_m2_12",
            Achievement::MilestoneV2_13 => "ach_m2_13",
            Achievement::MilestoneV2_14 => "ach_m2_14",
            Achievement::MilestoneV2_15 => "ach_m2_15",
            Achievement::MilestoneV2_16 => "ach_m2_16",
            Achievement::MilestoneV2_17 => "ach_m2_17",
            Achievement::MilestoneV2_18 => "ach_m2_18",
            Achievement::MilestoneV2_19 => "ach_m2_19",
            Achievement::MilestoneV2_20 => "ach_m2_20",
            Achievement::MilestoneV2_21 => "ach_m2_21",
            Achievement::MilestoneV2_22 => "ach_m2_22",
            Achievement::MilestoneV2_23 => "ach_m2_23",
            Achievement::MilestoneV2_24 => "ach_m2_24",
            Achievement::MilestoneV2_25 => "ach_m2_25",
            Achievement::MilestoneV2_26 => "ach_m2_26",
            Achievement::MilestoneV2_27 => "ach_m2_27",
            Achievement::MilestoneV2_28 => "ach_m2_28",
            Achievement::MilestoneV2_29 => "ach_m2_29",
            Achievement::MilestoneV2_30 => "ach_m2_30",
            Achievement::MilestoneV2_31 => "ach_m2_31",
            Achievement::MilestoneV2_32 => "ach_m2_32",
            Achievement::MilestoneV2_33 => "ach_m2_33",
            Achievement::MilestoneV2_34 => "ach_m2_34",
            Achievement::MilestoneV2_35 => "ach_m2_35",
            Achievement::MilestoneV2_36 => "ach_m2_36",
            Achievement::MilestoneV2_37 => "ach_m2_37",
            Achievement::MilestoneV2_38 => "ach_m2_38",
            Achievement::MilestoneV2_39 => "ach_m2_39",
            Achievement::MilestoneV2_40 => "ach_m2_40",
            Achievement::MilestoneV2_41 => "ach_m2_41",
            Achievement::MilestoneV2_42 => "ach_m2_42",
            Achievement::MilestoneV2_43 => "ach_m2_43",
            Achievement::MilestoneV2_44 => "ach_m2_44",
            Achievement::MilestoneV2_45 => "ach_m2_45",
            Achievement::MilestoneV2_46 => "ach_m2_46",
            Achievement::MilestoneV2_47 => "ach_m2_47",
            Achievement::MilestoneV2_48 => "ach_m2_48",
        }
    }

    fn from_key(key: &str) -> Option<Achievement> {
        Achievement::ALL
            .into_iter()
            .find(|achievement| achievement.key() == key)
    }
}

/// Лучший результат и общее число забегов.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Records {
    pub best_wave: u32,
    pub best_kills: u32,
    pub best_seconds: u32,
    pub best_level: u32,
    pub best_gold: u64,
    pub runs: u32,
}

impl Records {
    /// Учесть новый забег; возвращает `true`, если побит хоть один рекорд.
    pub fn consider(&mut self, wave: u32, kills: u32, seconds: u32, level: u32, gold: u64) -> bool {
        self.runs += 1;
        let mut improved = false;
        if wave > self.best_wave {
            self.best_wave = wave;
            improved = true;
        }
        if kills > self.best_kills {
            self.best_kills = kills;
            improved = true;
        }
        if seconds > self.best_seconds {
            self.best_seconds = seconds;
            improved = true;
        }
        if level > self.best_level {
            self.best_level = level;
            improved = true;
        }
        if gold > self.best_gold {
            self.best_gold = gold;
            improved = true;
        }
        improved
    }
}

/// Состояние между забегами.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaProgress {
    pub gold: u64,
    pub levels: [u32; 10],
    pub records: Records,
    /// Последняя выбранная сложность (индекс в `Difficulty::ALL`).
    pub difficulty: u8,
    pub achievements: [bool; 80],
    /// Звук выключен игроком.
    pub muted: bool,
    /// Permanent trophies from the two hidden bosses (bits 0 and 1).
    pub secret_boss_mask: u8,
    /// Постоянное мастерство оружия (0..WEAPON_MAX_LEVEL).
    pub weapon_levels: [u8; 8],
    /// Накопленные убийства/фраги для глубины мастерства (опционально).
    pub weapon_kills: [u64; 8],
    /// UTC-день последнего полученного бонуса ежедневного забега.
    pub last_daily_day: u32,
    /// Лучшая волна в ежедневных забегах.
    pub best_daily_wave: u32,
    /// Серия последовательных побед в ежедневных забегах.
    pub daily_streak: u32,
    /// Битовая маска открытых биомов (24 бита).
    pub codex_biomes: u32,
    /// Битовая маска открытых боссов (30 бит).
    pub codex_bosses: u32,
    /// Битовая маска открытых реликвий (48 бит).
    pub codex_relics: u64,
    /// Битовая маска открытого снаряжения (40 бит).
    pub codex_gear: u64,
    /// Флаг пройденного/пропущенного туториала первого забега.
    pub tutorial_seen: bool,
    /// Two persistent pre-run gear slots for each hero. 255 means empty.
    /// The field is optional in the text save, preserving legacy meta.sav files.
    pub loadouts: [[u8; 2]; 7],
    /// Graphics quality preset index (0..3), optional for legacy saves.
    pub visual_quality: u8,
    /// Optional V10 presentation settings; missing keys keep legacy defaults.
    pub music_enabled: bool,
    pub fullscreen: bool,
    /// Window preset: 0=1080p, 1=1440p, 2=4K.
    pub resolution_index: u8,
    pub reduced_motion: bool,
    pub camera_shake: bool,
}

/// Максимальный постоянный уровень мастерства оружия.
pub const WEAPON_MAX_LEVEL: u8 = 5;

impl Default for MetaProgress {
    fn default() -> Self {
        Self {
            gold: 0,
            levels: [0; 10],
            records: Records::default(),
            difficulty: 0,
            achievements: [false; 80],
            muted: false,
            secret_boss_mask: 0,
            weapon_levels: [0; 8],
            weapon_kills: [0; 8],
            last_daily_day: 0,
            best_daily_wave: 0,
            daily_streak: 0,
            codex_biomes: 0,
            codex_bosses: 0,
            codex_relics: 0,
            codex_gear: 0,
            tutorial_seen: false,
            loadouts: [[u8::MAX; 2]; 7],
            visual_quality: 2,
            music_enabled: true,
            fullscreen: false,
            resolution_index: 0,
            reduced_motion: false,
            camera_shake: true,
        }
    }
}

/// Снимок эндшпиля для проверки эндшпильных достижений.
#[derive(Debug, Clone, Copy, Default)]
pub struct EndgameStats {
    pub victory: bool,
    pub wave: u32,
    pub mutator_active: bool,
    pub is_chronomancer: bool,
    pub relic_count: usize,
    pub kills: u32,
    pub boss_kills: u32,
}

impl MetaProgress {
    /// Returns the saved two-slot loadout for a hero. Invalid/legacy indices are empty.
    pub fn loadout(&self, character: crate::characters::CharacterKind) -> [Option<GearKind>; 2] {
        let saved = self.loadouts[character.index()];
        std::array::from_fn(|slot| GearKind::from_index(saved[slot] as usize))
    }

    /// Equip or remove one persistent slot. Duplicate gear is rejected.
    pub fn set_loadout_slot(
        &mut self,
        character: crate::characters::CharacterKind,
        slot: usize,
        gear: Option<GearKind>,
    ) -> Result<(), &'static str> {
        if slot >= GearKind::MAX_SLOTS {
            return Err("недопустимый слот экипировки");
        }
        if let Some(item) = gear {
            if !self.is_gear_discovered(item) {
                return Err("предмет ещё не открыт в кодексе");
            }
            if self
                .loadout(character)
                .iter()
                .enumerate()
                .any(|(index, equipped)| index != slot && *equipped == Some(item))
            {
                return Err("этот предмет уже надет");
            }
            self.loadouts[character.index()][slot] = item.index() as u8;
        } else {
            self.loadouts[character.index()][slot] = u8::MAX;
        }
        Ok(())
    }

    pub fn level(&self, upgrade: MetaUpgrade) -> u32 {
        self.levels[upgrade.index()]
    }

    pub fn maxed(&self, upgrade: MetaUpgrade) -> bool {
        self.level(upgrade) >= MetaUpgrade::MAX_LEVEL
    }

    pub fn next_cost(&self, upgrade: MetaUpgrade) -> Option<u64> {
        if self.maxed(upgrade) {
            None
        } else {
            Some(upgrade.cost(self.level(upgrade)))
        }
    }

    /// Купить уровень; возвращает сообщение об ошибке, если нельзя.
    pub fn buy(&mut self, upgrade: MetaUpgrade) -> Result<(), String> {
        let Some(cost) = self.next_cost(upgrade) else {
            return Err(format!("{} уже максимальна", upgrade.name()));
        };
        if self.gold < cost {
            return Err(format!("нужно {cost} золота, есть {}", self.gold));
        }
        self.gold -= cost;
        self.levels[upgrade.index()] += 1;
        Ok(())
    }

    pub fn weapon_level(&self, kind: WeaponKind) -> u8 {
        self.weapon_levels[kind.index()]
    }

    /// Стоимость следующего уровня мастерства оружия (None — максимум).
    /// Накопленный боевой опыт (`weapon_kills`) снижает цену до 40%.
    pub fn weapon_upgrade_cost(&self, kind: WeaponKind) -> Option<u64> {
        let level = self.weapon_level(kind);
        if level >= WEAPON_MAX_LEVEL {
            None
        } else {
            let base = 120 + level as u64 * 180;
            let discount_pct = (self.weapon_kills[kind.index()] / 2).min(40);
            Some((base * (100 - discount_pct) / 100).max(1))
        }
    }

    /// Купить уровень мастерства оружия за золото профиля.
    pub fn upgrade_weapon(&mut self, kind: WeaponKind) -> Result<(), String> {
        let Some(cost) = self.weapon_upgrade_cost(kind) else {
            return Err(format!("{} уже максимального уровня", kind.name()));
        };
        if self.gold < cost {
            return Err(format!("нужно {cost} золота, есть {}", self.gold));
        }
        self.gold -= cost;
        self.weapon_levels[kind.index()] += 1;
        Ok(())
    }

    pub fn record_weapon_damage(&mut self, weapon_damage: &[f64; 8]) {
        for (index, dmg) in weapon_damage.iter().enumerate() {
            if *dmg > 0.0 {
                self.weapon_kills[index] =
                    self.weapon_kills[index].saturating_add((*dmg / 100.0) as u64);
            }
        }
    }

    pub fn complete_daily(&mut self, day_key: u32, wave: u32, victory: bool) -> u64 {
        self.best_daily_wave = self.best_daily_wave.max(wave);
        if victory && self.last_daily_day != day_key {
            self.daily_streak = if self.last_daily_day.saturating_add(1) == day_key {
                self.daily_streak.saturating_add(1)
            } else {
                1
            };
            self.last_daily_day = day_key;
            let streak_bonus = (self.daily_streak.saturating_sub(1).min(4) as u64) * 25;
            let bonus = 150 + streak_bonus;
            self.gold += bonus;
            bonus
        } else {
            0
        }
    }

    /// Применить все купленные уровни к статам нового персонажа.
    pub fn apply(&self, stats: &mut Stats) {
        for upgrade in MetaUpgrade::ALL {
            upgrade.apply(self.level(upgrade), stats);
        }
        let trophies = (self.secret_boss_mask & 0b11).count_ones() as f32;
        stats.might += trophies * 0.015;
        stats.luck += trophies * 0.015;
    }

    /// Persist newly earned hidden-boss trophies; returns the number of new ones.
    pub fn discover_biome(&mut self, biome: crate::biomes::BiomeKind) {
        let idx = biome.index();
        if idx < 32 {
            self.codex_biomes |= 1_u32 << idx;
        }
    }

    pub fn discover_boss(&mut self, boss: crate::bosses::BossArchetype) {
        let idx = boss.index();
        if idx < 32 {
            self.codex_bosses |= 1_u32 << idx;
        }
    }

    pub fn discover_relic(&mut self, relic: crate::relics::RelicKind) {
        let idx = relic.index();
        if idx < 64 {
            self.codex_relics |= 1_u64 << idx;
        }
    }

    pub fn discover_gear(&mut self, gear: crate::gear::GearKind) {
        let idx = gear.index();
        if idx < 64 {
            self.codex_gear |= 1_u64 << idx;
        }
    }

    pub fn is_biome_discovered(&self, biome: crate::biomes::BiomeKind) -> bool {
        (self.codex_biomes & (1_u32 << biome.index())) != 0
    }

    pub fn is_boss_discovered(&self, boss: crate::bosses::BossArchetype) -> bool {
        (self.codex_bosses & (1_u32 << boss.index())) != 0
    }

    pub fn is_relic_discovered(&self, relic: crate::relics::RelicKind) -> bool {
        (self.codex_relics & (1_u64 << relic.index())) != 0
    }

    pub fn is_gear_discovered(&self, gear: crate::gear::GearKind) -> bool {
        (self.codex_gear & (1_u64 << gear.index())) != 0
    }

    pub fn codex_counts(&self) -> (usize, usize, usize, usize) {
        (
            (self.codex_biomes & ((1_u32 << 24) - 1)).count_ones() as usize,
            (self.codex_bosses & ((1_u32 << 30) - 1)).count_ones() as usize,
            (self.codex_relics & ((1_u64 << 48) - 1)).count_ones() as usize,
            (self.codex_gear & ((1_u64 << 40) - 1)).count_ones() as usize,
        )
    }

    pub fn unlock_secret_bosses(&mut self, mask: u8) -> u32 {
        let before = self.secret_boss_mask & 0b11;
        self.secret_boss_mask |= mask & 0b11;
        (self.secret_boss_mask & 0b11 & !before).count_ones()
    }

    pub fn unlocked(&self, achievement: Achievement) -> bool {
        self.achievements[achievement.index()]
    }

    pub fn unlocked_count(&self) -> usize {
        self.achievements
            .iter()
            .filter(|unlocked| **unlocked)
            .count()
    }

    /// Проверить условия достижений; вернуть только новые.
    pub fn evaluate_achievements(
        &mut self,
        victory: bool,
        wave: u32,
        kills: u32,
        evolved: bool,
        boss_kills: u32,
        relic_count: usize,
    ) -> Vec<Achievement> {
        let conditions = [
            (Achievement::FirstVictory, victory),
            (Achievement::Wave10, wave >= 10),
            (Achievement::Kills100, kills >= 100),
            (Achievement::Kills500, kills >= 500),
            (Achievement::Evolved, evolved),
            (Achievement::Rich, self.gold >= 500),
            (Achievement::BossSlayer, boss_kills >= 3),
            (Achievement::RelicMaster, relic_count >= 3),
        ];
        let mut unlocked = Vec::new();
        for (achievement, reached) in conditions {
            if reached && !self.unlocked(achievement) {
                self.achievements[achievement.index()] = true;
                unlocked.push(achievement);
            }
        }
        unlocked
    }

    pub fn evaluate_endgame_achievements(&mut self, stats: &EndgameStats) -> Vec<Achievement> {
        let &EndgameStats {
            victory,
            wave,
            mutator_active,
            is_chronomancer,
            relic_count,
            kills,
            boss_kills,
        } = stats;
        let conditions = [
            (Achievement::MutatorChallenger, victory && mutator_active),
            (
                Achievement::ChronoMaster,
                wave >= 15 || (victory && is_chronomancer),
            ),
            (Achievement::Wave20, wave >= 20),
            (Achievement::RelicCollector, relic_count >= 5),
            (Achievement::Wave25, wave >= 25),
            (Achievement::Kills1000, kills >= 1000),
            (Achievement::BossMaster6, boss_kills >= 8),
            (Achievement::Rich1000, self.gold >= 1000),
            (Achievement::Wave30, wave >= 30),
            (Achievement::Wave40, wave >= 40),
            (Achievement::Kills2000, kills >= 2000),
            (Achievement::BossMaster10, boss_kills >= 10),
            (Achievement::RelicHoard7, relic_count >= 7),
            (Achievement::Rich2500, self.gold >= 2500),
            (Achievement::Veteran25, self.records.runs >= 25),
            (Achievement::DailyMaster10, self.best_daily_wave >= 10),
            (Achievement::MilestoneV2_1, self.records.best_wave >= 35),
            (Achievement::MilestoneV2_2, self.records.best_kills >= 1250),
            (Achievement::MilestoneV2_3, self.gold >= 4000),
            (Achievement::MilestoneV2_4, self.records.runs >= 36),
            (Achievement::MilestoneV2_5, self.records.best_wave >= 43),
            (Achievement::MilestoneV2_6, self.records.best_kills >= 2250),
            (Achievement::MilestoneV2_7, self.gold >= 6000),
            (Achievement::MilestoneV2_8, self.records.runs >= 44),
            (Achievement::MilestoneV2_9, self.records.best_wave >= 51),
            (Achievement::MilestoneV2_10, self.records.best_kills >= 3250),
            (Achievement::MilestoneV2_11, self.gold >= 8000),
            (Achievement::MilestoneV2_12, self.records.runs >= 52),
            (Achievement::MilestoneV2_13, self.records.best_wave >= 59),
            (Achievement::MilestoneV2_14, self.records.best_kills >= 4250),
            (Achievement::MilestoneV2_15, self.gold >= 10000),
            (Achievement::MilestoneV2_16, self.records.runs >= 60),
            (Achievement::MilestoneV2_17, self.records.best_wave >= 67),
            (Achievement::MilestoneV2_18, self.records.best_kills >= 5250),
            (Achievement::MilestoneV2_19, self.gold >= 12000),
            (Achievement::MilestoneV2_20, self.records.runs >= 68),
            (Achievement::MilestoneV2_21, self.records.best_wave >= 75),
            (Achievement::MilestoneV2_22, self.records.best_kills >= 6250),
            (Achievement::MilestoneV2_23, self.gold >= 14000),
            (Achievement::MilestoneV2_24, self.records.runs >= 76),
            (Achievement::MilestoneV2_25, self.records.best_wave >= 83),
            (Achievement::MilestoneV2_26, self.records.best_kills >= 7250),
            (Achievement::MilestoneV2_27, self.gold >= 16000),
            (Achievement::MilestoneV2_28, self.records.runs >= 84),
            (Achievement::MilestoneV2_29, self.records.best_wave >= 91),
            (Achievement::MilestoneV2_30, self.records.best_kills >= 8250),
            (Achievement::MilestoneV2_31, self.gold >= 18000),
            (Achievement::MilestoneV2_32, self.records.runs >= 92),
            (Achievement::MilestoneV2_33, self.records.best_wave >= 99),
            (Achievement::MilestoneV2_34, self.records.best_kills >= 9250),
            (Achievement::MilestoneV2_35, self.gold >= 20000),
            (Achievement::MilestoneV2_36, self.records.runs >= 100),
            (Achievement::MilestoneV2_37, self.records.best_wave >= 107),
            (
                Achievement::MilestoneV2_38,
                self.records.best_kills >= 10250,
            ),
            (Achievement::MilestoneV2_39, self.gold >= 22000),
            (Achievement::MilestoneV2_40, self.records.runs >= 108),
            (Achievement::MilestoneV2_41, self.records.best_wave >= 115),
            (
                Achievement::MilestoneV2_42,
                self.records.best_kills >= 11250,
            ),
            (Achievement::MilestoneV2_43, self.gold >= 24000),
            (Achievement::MilestoneV2_44, self.records.runs >= 116),
            (Achievement::MilestoneV2_45, self.records.best_wave >= 123),
            (
                Achievement::MilestoneV2_46,
                self.records.best_kills >= 12250,
            ),
            (Achievement::MilestoneV2_47, self.gold >= 26000),
            (Achievement::MilestoneV2_48, self.records.runs >= 124),
        ];
        let mut unlocked = Vec::new();
        for (achievement, reached) in conditions {
            if reached && !self.unlocked(achievement) {
                self.achievements[achievement.index()] = true;
                unlocked.push(achievement);
            }
        }
        unlocked
    }

    pub fn evaluate_long_term_achievements(
        &mut self,
        victory: bool,
        difficulty: u8,
        boss_kills: u32,
        fusion_count: usize,
        legendary_gear: bool,
    ) -> Vec<Achievement> {
        let conditions = [
            (Achievement::FirstFusion, fusion_count >= 1),
            (Achievement::FusionCollector, fusion_count >= 3),
            (Achievement::LegendaryFind, legendary_gear),
            (Achievement::NightmareVictor, victory && difficulty == 2),
            (Achievement::ApexHunter, boss_kills >= 6),
            (Achievement::VeteranTen, self.records.runs >= 10),
            (Achievement::DailyHero, self.best_daily_wave >= 5),
            (
                Achievement::ArsenalMaster,
                self.weapon_levels
                    .iter()
                    .any(|&lvl| lvl >= WEAPON_MAX_LEVEL),
            ),
        ];
        let mut unlocked = Vec::new();
        for (achievement, reached) in conditions {
            if reached && !self.unlocked(achievement) {
                self.achievements[achievement.index()] = true;
                unlocked.push(achievement);
            }
        }
        unlocked
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("save_version=2\ngold={}\n", self.gold);
        text.push_str(&format!("difficulty={}\n", self.difficulty));
        text.push_str(&format!(
            "secret_boss_mask={}\n",
            self.secret_boss_mask & 0b11
        ));
        text.push_str(&format!("muted={}\n", u8::from(self.muted)));
        for upgrade in MetaUpgrade::ALL {
            text.push_str(&format!("{}={}\n", upgrade.key(), self.level(upgrade)));
        }
        for kind in WeaponKind::ALL {
            text.push_str(&format!(
                "weapon_{}={}\n",
                kind.index(),
                self.weapon_level(kind)
            ));
        }
        for achievement in Achievement::ALL {
            text.push_str(&format!(
                "{}={}\n",
                achievement.key(),
                u8::from(self.achievements[achievement.index()])
            ));
        }
        text.push_str(&format!("runs={}\n", self.records.runs));
        text.push_str(&format!("best_wave={}\n", self.records.best_wave));
        text.push_str(&format!("best_kills={}\n", self.records.best_kills));
        text.push_str(&format!("best_seconds={}\n", self.records.best_seconds));
        text.push_str(&format!("best_level={}\n", self.records.best_level));
        text.push_str(&format!("best_gold={}\n", self.records.best_gold));
        if self.last_daily_day > 0 {
            text.push_str(&format!("last_daily_day={}\n", self.last_daily_day));
        }
        if self.best_daily_wave > 0 {
            text.push_str(&format!("best_daily_wave={}\n", self.best_daily_wave));
        }
        if self.daily_streak > 0 {
            text.push_str(&format!("daily_streak={}\n", self.daily_streak));
        }
        if self.codex_biomes > 0 {
            text.push_str(&format!("codex_biomes={}\n", self.codex_biomes));
        }
        if self.codex_bosses > 0 {
            text.push_str(&format!("codex_bosses={}\n", self.codex_bosses));
        }
        if self.codex_relics > 0 {
            text.push_str(&format!("codex_relics={}\n", self.codex_relics));
        }
        if self.codex_gear > 0 {
            text.push_str(&format!("codex_gear={}\n", self.codex_gear));
        }
        if self.tutorial_seen {
            text.push_str("tutorial_seen=1\n");
        }
        if self.visual_quality != 2 {
            text.push_str(&format!("visual_quality={}\n", self.visual_quality.min(3)));
        }
        if !self.music_enabled {
            text.push_str("music_enabled=0\n");
        }
        if self.fullscreen {
            text.push_str("fullscreen=1\n");
        }
        if self.resolution_index != 0 {
            text.push_str(&format!(
                "resolution_index={}\n",
                self.resolution_index.min(2)
            ));
        }
        if self.reduced_motion {
            text.push_str("reduced_motion=1\n");
        }
        if !self.camera_shake {
            text.push_str("camera_shake=0\n");
        }
        for (hero, slots) in self.loadouts.iter().enumerate() {
            for (slot, gear_index) in slots.iter().copied().enumerate() {
                if gear_index < GearKind::ALL.len() as u8 {
                    text.push_str(&format!("loadout_{hero}_{slot}={gear_index}\n"));
                }
            }
        }
        for (index, kills) in self.weapon_kills.iter().enumerate() {
            if *kills > 0 {
                text.push_str(&format!("weapon_kills_{index}={kills}\n"));
            }
        }
        text
    }

    pub fn from_text(text: &str) -> MetaProgress {
        let mut progress = MetaProgress::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "gold" => progress.gold = value.parse().unwrap_or(0),
                "difficulty" => progress.difficulty = value.parse().unwrap_or(0).min(2),
                "secret_boss_mask" => {
                    progress.secret_boss_mask = value.parse::<u8>().unwrap_or(0) & 0b11
                }
                "muted" => progress.muted = value.parse::<u8>().unwrap_or(0) != 0,
                "runs" => progress.records.runs = value.parse().unwrap_or(0),
                "best_wave" => progress.records.best_wave = value.parse().unwrap_or(0),
                "best_kills" => progress.records.best_kills = value.parse().unwrap_or(0),
                "best_seconds" => progress.records.best_seconds = value.parse().unwrap_or(0),
                "best_level" => progress.records.best_level = value.parse().unwrap_or(0),
                "best_gold" => progress.records.best_gold = value.parse().unwrap_or(0),
                "last_daily_day" => progress.last_daily_day = value.parse().unwrap_or(0),
                "best_daily_wave" => progress.best_daily_wave = value.parse().unwrap_or(0),
                "daily_streak" => progress.daily_streak = value.parse().unwrap_or(0),
                "codex_biomes" => progress.codex_biomes = value.parse().unwrap_or(0),
                "codex_bosses" => progress.codex_bosses = value.parse().unwrap_or(0),
                "codex_relics" => progress.codex_relics = value.parse().unwrap_or(0),
                "codex_gear" => progress.codex_gear = value.parse().unwrap_or(0),
                "tutorial_seen" => progress.tutorial_seen = value.parse::<u8>().unwrap_or(0) != 0,
                "visual_quality" => {
                    progress.visual_quality = value.parse::<u8>().unwrap_or(2).min(3)
                }
                "music_enabled" => progress.music_enabled = value.parse::<u8>().unwrap_or(1) != 0,
                "fullscreen" => progress.fullscreen = value.parse::<u8>().unwrap_or(0) != 0,
                "resolution_index" => {
                    progress.resolution_index = value.parse::<u8>().unwrap_or(0).min(2)
                }
                "reduced_motion" => progress.reduced_motion = value.parse::<u8>().unwrap_or(0) != 0,
                "camera_shake" => progress.camera_shake = value.parse::<u8>().unwrap_or(1) != 0,
                other => {
                    if let Some((hero, slot)) = other.strip_prefix("loadout_").and_then(|key| {
                        let (hero, slot) = key.split_once('_')?;
                        Some((hero.parse::<usize>().ok()?, slot.parse::<usize>().ok()?))
                    }) {
                        if hero < progress.loadouts.len() && slot < GearKind::MAX_SLOTS {
                            if let Ok(index) = value.parse::<u8>() {
                                if (index as usize) < GearKind::ALL.len() {
                                    progress.loadouts[hero][slot] = index;
                                }
                            }
                        }
                    } else if let Some(index) = other
                        .strip_prefix("weapon_kills_")
                        .and_then(|suffix| suffix.parse::<usize>().ok())
                    {
                        if index < WeaponKind::ALL.len() {
                            progress.weapon_kills[index] = value.parse().unwrap_or(0);
                        }
                    } else if let Some(index) = other
                        .strip_prefix("weapon_")
                        .and_then(|suffix| suffix.parse::<usize>().ok())
                    {
                        if index < WeaponKind::ALL.len() {
                            progress.weapon_levels[index] =
                                value.parse().unwrap_or(0).min(WEAPON_MAX_LEVEL);
                        }
                    } else if let Some(upgrade) = MetaUpgrade::from_key(other) {
                        progress.levels[upgrade.index()] =
                            value.parse().unwrap_or(0).min(MetaUpgrade::MAX_LEVEL);
                    } else if let Some(achievement) = Achievement::from_key(other) {
                        progress.achievements[achievement.index()] =
                            value.parse::<u8>().unwrap_or(0) != 0;
                    }
                }
            }
        }
        // A loadout can only reference gear already discovered in a run.
        // Old saves have no loadout keys and therefore keep both slots empty.
        for slots in &mut progress.loadouts {
            for gear_index in slots {
                if *gear_index != u8::MAX && (*gear_index as usize) >= GearKind::ALL.len()
                    || (*gear_index != u8::MAX && progress.codex_gear & (1_u64 << *gear_index) == 0)
                {
                    *gear_index = u8::MAX;
                }
            }
        }
        progress
    }

    pub fn load(path: &Path) -> MetaProgress {
        if let Ok(text) = fs::read_to_string(path) {
            if text.lines().any(|line| line.starts_with("gold=")) {
                return MetaProgress::from_text(&text);
            }
        }
        let backup = path.with_extension("txt.bak");
        fs::read_to_string(backup)
            .map(|text| MetaProgress::from_text(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        if path.exists() {
            let backup = path.with_extension("txt.bak");
            fs::copy(path, backup)?;
        }
        let temporary = path.with_extension("txt.tmp");
        fs::write(&temporary, self.to_text())?;
        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(temporary, path)
    }

    /// `%LOCALAPPDATA%\arena\save.txt`, если переменная окружения есть.
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|base| PathBuf::from(base).join("arena").join("save.txt"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stats;

    #[test]
    fn secret_boss_trophies_persist_and_grant_bounded_mastery() {
        let mut progress = MetaProgress::default();
        assert_eq!(progress.unlock_secret_bosses(1), 1);
        assert_eq!(progress.unlock_secret_bosses(3), 1);
        assert_eq!(progress.unlock_secret_bosses(3), 0);
        let restored = MetaProgress::from_text(&progress.to_text());
        assert_eq!(restored.secret_boss_mask, 3);
        let mut stats = Stats::default();
        restored.apply(&mut stats);
        assert!((stats.might - 1.03).abs() < 1e-6);
        assert!((stats.luck - 1.03).abs() < 1e-6);
    }

    #[test]
    fn buying_requires_gold_and_levels_up() {
        let mut progress = MetaProgress {
            gold: 30,
            ..Default::default()
        };
        assert_eq!(progress.next_cost(MetaUpgrade::Might), Some(30));
        progress.buy(MetaUpgrade::Might).unwrap();
        assert_eq!(progress.gold, 0);
        assert_eq!(progress.level(MetaUpgrade::Might), 1);
        assert!(
            progress.buy(MetaUpgrade::Might).is_err(),
            "золота больше нет"
        );
    }

    #[test]
    fn upgrades_stop_at_max_level() {
        let mut progress = MetaProgress {
            gold: u64::MAX,
            ..Default::default()
        };
        for _ in 0..MetaUpgrade::MAX_LEVEL {
            progress.buy(MetaUpgrade::Armor).unwrap();
        }
        assert!(progress.maxed(MetaUpgrade::Armor));
        assert!(progress.next_cost(MetaUpgrade::Armor).is_none());
        assert!(progress.buy(MetaUpgrade::Armor).is_err());
    }

    #[test]
    fn levels_apply_to_stats() {
        let mut progress = MetaProgress::default();
        progress.levels[MetaUpgrade::Might.index()] = 3;
        progress.levels[MetaUpgrade::Armor.index()] = 2;
        let mut stats = Stats::default();
        progress.apply(&mut stats);
        assert!((stats.might - 1.15).abs() < 1e-6);
        assert!((stats.armor - 2.0).abs() < 1e-6);
    }

    #[test]
    fn records_track_the_best_run() {
        let mut records = Records::default();
        assert!(records.consider(3, 20, 50, 2, 10));
        assert!(!records.consider(2, 10, 40, 1, 5), "слабый забег");
        assert_eq!(records.best_wave, 3);
        assert_eq!(records.best_kills, 20);
        assert_eq!(records.runs, 2);
        assert!(records.consider(1, 1, 1, 1, 100), "рекорд по золоту");
        assert_eq!(records.best_gold, 100);
    }

    #[test]
    fn boss_and_relic_milestones_unlock_once() {
        let mut progress = MetaProgress::default();
        let unlocked = progress.evaluate_achievements(false, 8, 200, false, 3, 3);
        assert!(unlocked.contains(&Achievement::BossSlayer));
        assert!(unlocked.contains(&Achievement::RelicMaster));
        assert!(progress.unlocked(Achievement::BossSlayer));
        assert!(progress.unlocked(Achievement::RelicMaster));
    }

    #[test]
    fn long_term_milestones_unlock_once_and_keep_legacy_achievements() {
        let mut progress = MetaProgress {
            gold: 777,
            ..Default::default()
        };
        progress.achievements[Achievement::FirstVictory.index()] = true;
        progress.records.runs = 10;
        let unlocked = progress.evaluate_long_term_achievements(true, 2, 6, 3, true);
        assert_eq!(unlocked.len(), 6);
        assert!(progress.unlocked(Achievement::FirstVictory));
        assert!(progress.unlocked(Achievement::VeteranTen));
        let restored = MetaProgress::from_text(&progress.to_text());
        assert_eq!(restored.gold, 777);
        assert!(restored.unlocked(Achievement::FirstVictory));
        assert!(restored.unlocked(Achievement::LegendaryFind));
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "arena-meta-test-{}-{:?}",
            std::process::id(),
            MetaUpgrade::Might as usize
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.txt");

        let mut progress = MetaProgress {
            gold: 1234,
            levels: [1, 2, 3, 4, 5, 6, 7, 8, 2, 1],
            ..Default::default()
        };
        progress.difficulty = 2;
        progress.records.best_wave = 11;
        progress.records.runs = 4;
        progress.muted = true;
        progress.achievements[Achievement::Evolved.index()] = true;
        progress.save(&path).unwrap();
        let loaded = MetaProgress::load(&path);
        assert_eq!(loaded, progress);

        let missing = MetaProgress::load(&dir.join("nope.txt"));
        assert_eq!(missing, MetaProgress::default());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn broken_text_is_tolerated() {
        let progress = MetaProgress::from_text("gold=99\nмусор\nmight=999\nunknown=5\n");
        assert_eq!(progress.gold, 99);
        assert_eq!(progress.level(MetaUpgrade::Might), MetaUpgrade::MAX_LEVEL);
    }

    #[test]
    fn achievements_unlock_once() {
        let mut progress = MetaProgress::default();
        let unlocked = progress.evaluate_achievements(false, 10, 120, false, 0, 0);
        assert_eq!(unlocked.len(), 2, "волна 10 и 100 убийств");
        assert!(progress.unlocked(Achievement::Wave10));
        assert!(progress.unlocked(Achievement::Kills100));
        assert_eq!(progress.unlocked_count(), 2);

        let again = progress.evaluate_achievements(false, 10, 120, false, 0, 0);
        assert!(again.is_empty(), "повторно не выдаются");

        let evolved = progress.evaluate_achievements(true, 15, 600, true, 0, 0);
        assert_eq!(evolved.len(), 3, "победа, 500 убийств, эволюция");
        assert_eq!(progress.unlocked_count(), 5);
    }

    #[test]
    fn weapon_mastery_costs_and_caps() {
        let mut meta = MetaProgress::default();
        let kind = WeaponKind::Pistol;
        assert_eq!(meta.weapon_level(kind), 0);
        assert_eq!(meta.weapon_upgrade_cost(kind), Some(120));
        meta.gold = 10_000;
        meta.upgrade_weapon(kind).expect("первый уровень");
        assert_eq!(meta.weapon_level(kind), 1);
        assert_eq!(meta.weapon_upgrade_cost(kind), Some(300));
        for _ in 0..10 {
            let _ = meta.upgrade_weapon(kind);
        }
        assert_eq!(meta.weapon_level(kind), crate::meta::WEAPON_MAX_LEVEL);
        assert_eq!(meta.weapon_upgrade_cost(kind), None);
        assert!(meta.upgrade_weapon(kind).is_err());
    }

    #[test]
    fn weapon_mastery_is_saved_and_loaded() {
        let mut meta = MetaProgress {
            gold: 55,
            ..Default::default()
        };
        meta.weapon_levels[2] = 3;
        meta.weapon_levels[7] = 1;
        let restored = MetaProgress::from_text(&meta.to_text());
        assert_eq!(restored.weapon_levels[2], 3);
        assert_eq!(restored.weapon_levels[7], 1);
        assert_eq!(restored.gold, 55);
    }

    #[test]
    fn daily_streak_and_mastery_discount_work() {
        let mut meta = MetaProgress::default();
        assert_eq!(meta.complete_daily(20_000, 15, true), 150);
        assert_eq!(meta.daily_streak, 1);
        assert_eq!(meta.complete_daily(20_000, 15, true), 0);
        assert_eq!(meta.complete_daily(20_001, 15, true), 175);
        assert_eq!(meta.daily_streak, 2);

        meta.weapon_kills[0] = 80;
        assert_eq!(meta.weapon_upgrade_cost(WeaponKind::Pistol), Some(72));
    }

    #[test]
    fn tutorial_seen_persists_through_text_roundtrip() {
        let mut meta = MetaProgress::default();
        assert!(!meta.tutorial_seen);
        meta.tutorial_seen = true;
        let parsed = MetaProgress::from_text(&meta.to_text());
        assert!(parsed.tutorial_seen);
    }

    #[test]
    fn codex_bitmasks_survive_full_roundtrip_with_all_bits_set() {
        let mut meta = MetaProgress::default();
        for b in crate::biomes::BiomeKind::ALL {
            meta.discover_biome(b);
        }
        for b in crate::bosses::BossArchetype::ALL {
            meta.discover_boss(b);
        }
        for r in crate::relics::RelicKind::ALL {
            meta.discover_relic(r);
        }
        for g in crate::gear::GearKind::ALL {
            meta.discover_gear(g);
        }
        let parsed = MetaProgress::from_text(&meta.to_text());
        assert_eq!(parsed.codex_counts(), (24, 30, 48, 40));
    }

    #[test]
    fn persistent_loadout_roundtrips_and_rejects_duplicate_items() {
        let mut meta = MetaProgress::default();
        let hero = crate::characters::CharacterKind::Ranger;
        assert_eq!(meta.loadout(hero), [None, None]);
        meta.discover_gear(GearKind::WarDrum);
        meta.discover_gear(GearKind::PhaseBoots);
        meta.set_loadout_slot(hero, 0, Some(GearKind::WarDrum))
            .unwrap();
        meta.set_loadout_slot(hero, 1, Some(GearKind::PhaseBoots))
            .unwrap();
        assert!(meta
            .set_loadout_slot(hero, 1, Some(GearKind::WarDrum))
            .is_err());

        let restored = MetaProgress::from_text(&meta.to_text());
        assert_eq!(
            restored.loadout(hero),
            [Some(GearKind::WarDrum), Some(GearKind::PhaseBoots)]
        );
    }

    #[test]
    fn visual_quality_roundtrips_and_legacy_default_is_high() {
        let mut meta = MetaProgress::default();
        assert_eq!(meta.visual_quality, 2);
        meta.visual_quality = 3;
        let restored = MetaProgress::from_text(&meta.to_text());
        assert_eq!(restored.visual_quality, 3);
    }

    #[test]
    fn loadout_cannot_equip_undiscovered_items() {
        let mut meta = MetaProgress::default();
        assert!(meta
            .set_loadout_slot(
                crate::characters::CharacterKind::Ranger,
                0,
                Some(GearKind::WarDrum),
            )
            .is_err());
        assert_eq!(
            meta.loadout(crate::characters::CharacterKind::Ranger),
            [None, None]
        );
    }

    #[test]
    fn parser_drops_loadouts_without_matching_codex_unlocks() {
        let restored = MetaProgress::from_text("gold=10\nloadout_0_0=0\ncodex_gear=2\n");
        assert_eq!(
            restored.loadout(crate::characters::CharacterKind::Ranger),
            [None, None]
        );
    }

    #[test]
    fn old_meta_saves_keep_empty_loadouts() {
        let restored = MetaProgress::from_text("save_version=2\ngold=88\nruns=3\n");
        assert_eq!(restored.gold, 88);
        assert_eq!(restored.loadouts, [[u8::MAX; 2]; 7]);
    }

    #[test]
    fn loadout_parser_ignores_invalid_indices() {
        let restored =
            MetaProgress::from_text("gold=10\nloadout_0_0=999\nloadout_99_0=1\nloadout_0_8=2\n");
        assert_eq!(
            restored.loadout(crate::characters::CharacterKind::Ranger),
            [None, None]
        );
    }

    #[test]
    fn daily_streak_resets_if_a_day_is_skipped() {
        let mut meta = MetaProgress::default();
        meta.complete_daily(20_100, 15, true);
        assert_eq!(meta.daily_streak, 1);
        meta.complete_daily(20_102, 15, true);
        assert_eq!(meta.daily_streak, 1);
    }

    #[test]
    fn daily_loss_does_not_grant_first_win_reward() {
        let mut meta = MetaProgress::default();
        assert_eq!(meta.complete_daily(20_100, 8, false), 0);
        assert_eq!(meta.best_daily_wave, 8);
        assert_eq!(meta.daily_streak, 0);
    }

    #[test]
    fn meta_from_text_ignores_unknown_future_keys() {
        let parsed = MetaProgress::from_text(
            "save_version=2
gold=42
future_feature=999
",
        );
        assert_eq!(parsed.gold, 42);
    }

    #[test]
    fn weapon_mastery_caps_at_weapon_max_level() {
        let mut meta = MetaProgress {
            gold: 100_000,
            ..MetaProgress::default()
        };
        for _ in 0..WEAPON_MAX_LEVEL {
            assert!(meta.upgrade_weapon(WeaponKind::Pistol).is_ok());
        }
        assert!(meta.upgrade_weapon(WeaponKind::Pistol).is_err());
        assert_eq!(meta.weapon_level(WeaponKind::Pistol), WEAPON_MAX_LEVEL);
    }
    #[test]
    fn v10_ux_settings_roundtrip_and_legacy_defaults() {
        let legacy =
            MetaProgress::from_text("save_version=2\ngold=88\nruns=3\nbest_wave=12\nmuted=1\n");
        assert_eq!(legacy.gold, 88);
        assert!(legacy.muted);
        assert!(legacy.music_enabled);
        assert!(!legacy.fullscreen);
        assert_eq!(legacy.resolution_index, 0);
        assert_eq!(legacy.visual_quality, 2);
        assert!(!legacy.reduced_motion);
        assert!(legacy.camera_shake);

        let mut current = legacy.clone();
        current.music_enabled = false;
        current.fullscreen = true;
        current.resolution_index = 2;
        current.visual_quality = 3;
        current.reduced_motion = true;
        current.camera_shake = false;
        let restored = MetaProgress::from_text(&current.to_text());
        assert_eq!(restored, current);
    }
}
