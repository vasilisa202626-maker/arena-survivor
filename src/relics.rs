//! Run-only relics: rare one-time picks with meaningful trade-offs.
use crate::game::Stats;
use crate::math::Rgba;

/// A relic can be selected once per run. Three slots keep choices meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicKind {
    EmberCore,
    BastionSigil,
    ChronoGear,
    BloodChalice,
    HuntersLens,
    WindFeather,
    FortuneDie,
    CollectorsBell,
    TitanHeart,
    VoidPrism,
    GoldScarab,
    EchoCrown,
    LeviathanScale,
    PhoenixAsh,
    RiftCompass,
    BloodMoonIdol,
    PrismaticShard,
    StormCapacitor,
    ChronoPendulum,
    SolarAegis,
    VoidHeart,
    ThunderEmblem,
    FrostCrystal,
    ObsidianShard,
    CrimsonFang,
    GaleBoots,
    StarlightOrb,
    VenomVial,
    AstralCompass,
    SunfireCore,
    ShadowCloak,
    ArcaneTome,
    TitanCrest,
    DawnPrism,
    DuskSigil,
    MagmaHeart,
    VoidKey,
    GoldenIdol,
    EmeraldLeaf,
    SapphireEye,
    ZephyrPlume,
    SolarCrown,
    RunicStone,
    StarlightShard,
    ArcaneChalice,
    ObsidianRing,
    ThunderCore,
    AstralHeart,
}
impl RelicKind {
    pub const ALL: [RelicKind; 48] = [
        Self::EmberCore,
        Self::BastionSigil,
        Self::ChronoGear,
        Self::BloodChalice,
        Self::HuntersLens,
        Self::WindFeather,
        Self::FortuneDie,
        Self::CollectorsBell,
        Self::TitanHeart,
        Self::VoidPrism,
        Self::GoldScarab,
        Self::EchoCrown,
        Self::LeviathanScale,
        Self::PhoenixAsh,
        Self::RiftCompass,
        Self::BloodMoonIdol,
        Self::PrismaticShard,
        Self::StormCapacitor,
        Self::ChronoPendulum,
        Self::SolarAegis,
        Self::VoidHeart,
        Self::ThunderEmblem,
        Self::FrostCrystal,
        Self::ObsidianShard,
        Self::CrimsonFang,
        Self::GaleBoots,
        Self::StarlightOrb,
        Self::VenomVial,
        Self::AstralCompass,
        Self::SunfireCore,
        Self::ShadowCloak,
        Self::ArcaneTome,
        Self::TitanCrest,
        Self::DawnPrism,
        Self::DuskSigil,
        Self::MagmaHeart,
        Self::VoidKey,
        Self::GoldenIdol,
        Self::EmeraldLeaf,
        Self::SapphireEye,
        Self::ZephyrPlume,
        Self::SolarCrown,
        Self::RunicStone,
        Self::StarlightShard,
        Self::ArcaneChalice,
        Self::ObsidianRing,
        Self::ThunderCore,
        Self::AstralHeart,
    ];
    pub const MAX_SLOTS: usize = 3;
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|r| *r == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::EmberCore => "Угольное сердце",
            Self::BastionSigil => "Печать бастиона",
            Self::ChronoGear => "Шестерня времени",
            Self::BloodChalice => "Кровавый кубок",
            Self::HuntersLens => "Линза охотника",
            Self::WindFeather => "Перо ветра",
            Self::FortuneDie => "Кость фортуны",
            Self::CollectorsBell => "Колокол сборщика",
            Self::TitanHeart => "Сердце титана",
            Self::VoidPrism => "Призма пустоты",
            Self::GoldScarab => "Золотой скарабей",
            Self::EchoCrown => "Корона эха",
            Self::LeviathanScale => "Чешуя левиафана",
            Self::PhoenixAsh => "Пепел феникса",
            Self::RiftCompass => "Компас разлома",
            Self::BloodMoonIdol => "Идол кровавой луны",
            Self::PrismaticShard => "Призматический осколок",
            Self::StormCapacitor => "Грозовой конденсатор",
            Self::ChronoPendulum => "Маятник времени",
            Self::SolarAegis => "Солнечная эгида",
            Self::VoidHeart => "Сердце пустоты",
            Self::ThunderEmblem => "Эмблема грома",
            Self::FrostCrystal => "Ледяной кристалл",
            Self::ObsidianShard => "Обсидиановый осколок",
            Self::CrimsonFang => "Багровый клык",
            Self::GaleBoots => "Сапоги шквала",
            Self::StarlightOrb => "Сфера звёзд",
            Self::VenomVial => "Сосуд яда",
            Self::AstralCompass => "Астральный компас",
            Self::SunfireCore => "Ядро солнечного огня",
            Self::ShadowCloak => "Плащ теней",
            Self::ArcaneTome => "Тайный фолиант",
            Self::TitanCrest => "Герб титана",
            Self::DawnPrism => "Призма рассвета",
            Self::DuskSigil => "Печать заката",
            Self::MagmaHeart => "Сердце магмы",
            Self::VoidKey => "Ключ пустоты",
            Self::GoldenIdol => "Золотой идол",
            Self::EmeraldLeaf => "Изумрудный лист",
            Self::SapphireEye => "Сапфировый глаз",
            Self::ZephyrPlume => "Перо зефира",
            Self::SolarCrown => "Солнечная корона",
            Self::RunicStone => "Рунический камень",
            Self::StarlightShard => "Звёздный осколок",
            Self::ArcaneChalice => "Тайный кубок",
            Self::ObsidianRing => "Обсидиановое кольцо",
            Self::ThunderCore => "Грозовое ядро",
            Self::AstralHeart => "Астральное сердце",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::EmberCore => "+14% мощи, но -8% максимального HP",
            Self::BastionSigil => "+2 брони, но -10% скорости",
            Self::ChronoGear => "-9% перезарядки, но -10% жадности",
            Self::BloodChalice => "+0.8 HP/с, но -10 максимального HP",
            Self::HuntersLens => "+8% крит. шанса, но -15% магнита",
            Self::WindFeather => "+28 скорости, но -1 брони",
            Self::FortuneDie => "+18% удачи, но -6% мощи",
            Self::CollectorsBell => "+35% магнита и +10% жадности, но +6% перезарядки",
            Self::TitanHeart => "+28 максимального HP, но -12 скорости",
            Self::VoidPrism => "+18% площади, но +8% перезарядки",
            Self::GoldScarab => "+28% жадности, но -8% мощи",
            Self::EchoCrown => "+5% мощи, +5% крит. шанса и +8% удачи",
            Self::LeviathanScale => "+24 максимального HP и +1 броня, но -8% скорости",
            Self::PhoenixAsh => "+1 HP/с и +12% мощи, но -12 максимального HP",
            Self::RiftCompass => "+16% площади и +12% магнита, но +6% перезарядки",
            Self::BloodMoonIdol => "+12% крит. шанса и +14% скорости, но -10% жадности",
            Self::PrismaticShard => "+10% площади и +6% крит. шанса, но -6% жадности",
            Self::StormCapacitor => "-8% перезарядки и +14 скорости, но -8 максимального HP",
            Self::ChronoPendulum => "-6% перезарядки и +8% удачи, но -5% мощи",
            Self::SolarAegis => "+1,5 брони, +0,5 HP/с и +12 HP, но -8 скорости",
            Self::VoidHeart => "+16% площади и +10% мощи, но -10 макс. HP",
            Self::ThunderEmblem => "+10% крит. шанса и -5% перезарядки, но -1 броня",
            Self::FrostCrystal => "+1,2 брони и +12% площади, но -6 скорости",
            Self::ObsidianShard => "+15% мощи и +0,8 брони, но -8% удачи",
            Self::CrimsonFang => "+14% мощи и +0,4 HP/с, но -12 макс. HP",
            Self::GaleBoots => "+24 скорости и -4% перезарядки, но -1 броня",
            Self::StarlightOrb => "+14% удачи и +10% площади, но -5% мощи",
            Self::VenomVial => "+10% крит. шанса и +8% мощи, но -10 макс. HP",
            Self::AstralCompass => "+25% магнита и +12% удачи, но +5% перезарядки",
            Self::SunfireCore => "+16% мощи и +10% площади, но -1 броня",
            Self::ShadowCloak => "+18 скорости и +8% крит. шанса, но -8 макс. HP",
            Self::ArcaneTome => "-8% перезарядки и +12% удачи, но -8% жадности",
            Self::TitanCrest => "+20 макс. HP, +1 броня и +6% мощи, но -10 скорости",
            Self::DawnPrism => "+10% мощи и +10% удачи, но -8 макс. HP",
            Self::DuskSigil => "+1,5 брони и +8% крита, но -10 скорости",
            Self::MagmaHeart => "+16% мощи и +0,5 HP/с, но -1 броня",
            Self::VoidKey => "+18% площади и +10% удачи, но +5% перезарядки",
            Self::GoldenIdol => "+24% жадности и +12% удачи, но -8% мощи",
            Self::EmeraldLeaf => "+0,9 HP/с и +20% магнита, но -6% мощи",
            Self::SapphireEye => "-6% перезарядки и +12% площади, но -8% жадности",
            Self::ZephyrPlume => "+28 скорости и +8% крита, но -1 броня",
            Self::SolarCrown => "+14% мощи и +14% жадности, но -10 макс. HP",
            Self::RunicStone => "+1,8 брони и +0,6 HP/с, но -8 скорости",
            Self::StarlightShard => "+14% удачи и +12% крита, но -10% жадности",
            Self::ArcaneChalice => "-8% перезарядки и +0,6 HP/с, но -8% мощи",
            Self::ObsidianRing => "+15% мощи и +1 броня, но -10 скорости",
            Self::ThunderCore => "-8% перезарядки и +12% мощи, но -12 макс. HP",
            Self::AstralHeart => "+28 макс. HP и -6% перезарядки, но -10 скорости",
        }
    }
    pub fn color(self) -> Rgba {
        match self {
            Self::EmberCore | Self::BloodChalice => Rgba::rgb(248, 113, 113),
            Self::BastionSigil | Self::TitanHeart => Rgba::rgb(148, 163, 184),
            Self::ChronoGear | Self::VoidPrism => Rgba::rgb(167, 139, 250),
            Self::HuntersLens | Self::WindFeather => Rgba::rgb(96, 165, 250),
            Self::FortuneDie | Self::GoldScarab => Rgba::rgb(250, 204, 21),
            Self::CollectorsBell | Self::EchoCrown | Self::PhoenixAsh => Rgba::rgb(74, 222, 128),
            Self::LeviathanScale => Rgba::rgb(34, 211, 238),
            Self::RiftCompass => Rgba::rgb(129, 140, 248),
            Self::BloodMoonIdol => Rgba::rgb(244, 63, 94),
            Self::PrismaticShard => Rgba::rgb(125, 211, 252),
            Self::StormCapacitor => Rgba::rgb(253, 224, 71),
            Self::ChronoPendulum => Rgba::rgb(129, 140, 248),
            Self::SolarAegis => Rgba::rgb(251, 191, 36),
            Self::VoidHeart => Rgba::rgb(168, 85, 247),
            Self::ThunderEmblem => Rgba::rgb(250, 204, 21),
            Self::FrostCrystal => Rgba::rgb(125, 211, 252),
            Self::ObsidianShard => Rgba::rgb(249, 115, 22),
            Self::CrimsonFang => Rgba::rgb(244, 63, 94),
            Self::GaleBoots => Rgba::rgb(56, 189, 248),
            Self::StarlightOrb => Rgba::rgb(192, 132, 252),
            Self::VenomVial => Rgba::rgb(74, 222, 128),
            Self::AstralCompass => Rgba::rgb(129, 140, 248),
            Self::SunfireCore => Rgba::rgb(251, 146, 60),
            Self::ShadowCloak => Rgba::rgb(100, 116, 139),
            Self::ArcaneTome => Rgba::rgb(167, 139, 250),
            Self::TitanCrest => Rgba::rgb(234, 179, 8),
            Self::DawnPrism => Rgba::rgb(253, 224, 71),
            Self::DuskSigil => Rgba::rgb(244, 114, 182),
            Self::MagmaHeart => Rgba::rgb(239, 68, 68),
            Self::VoidKey => Rgba::rgb(168, 85, 247),
            Self::GoldenIdol => Rgba::rgb(250, 204, 21),
            Self::EmeraldLeaf => Rgba::rgb(74, 222, 128),
            Self::SapphireEye => Rgba::rgb(59, 130, 246),
            Self::ZephyrPlume => Rgba::rgb(103, 232, 249),
            Self::SolarCrown => Rgba::rgb(251, 146, 60),
            Self::RunicStone => Rgba::rgb(156, 163, 175),
            Self::StarlightShard => Rgba::rgb(216, 180, 254),
            Self::ArcaneChalice => Rgba::rgb(167, 139, 250),
            Self::ObsidianRing => Rgba::rgb(220, 38, 38),
            Self::ThunderCore => Rgba::rgb(250, 204, 21),
            Self::AstralHeart => Rgba::rgb(129, 140, 248),
        }
    }
    /// Apply a relic after character, meta, passive and synergy bonuses.
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::EmberCore => {
                stats.might += 0.14;
                stats.max_hp *= 0.92;
            }
            Self::BastionSigil => {
                stats.armor += 2.0;
                stats.move_speed *= 0.90;
            }
            Self::ChronoGear => {
                stats.cooldown = (stats.cooldown - 0.09).max(0.42);
                stats.greed *= 0.90;
            }
            Self::BloodChalice => {
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::HuntersLens => {
                stats.crit_chance += 0.08;
                stats.magnet *= 0.85;
            }
            Self::WindFeather => {
                stats.move_speed += 28.0;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::FortuneDie => {
                stats.luck += 0.18;
                stats.might = (stats.might - 0.06).max(0.5);
            }
            Self::CollectorsBell => {
                stats.magnet += 0.35;
                stats.greed += 0.10;
                stats.cooldown += 0.06;
            }
            Self::TitanHeart => {
                stats.max_hp += 28.0;
                stats.move_speed = (stats.move_speed - 12.0).max(80.0);
            }
            Self::VoidPrism => {
                stats.area += 0.18;
                stats.cooldown += 0.08;
            }
            Self::GoldScarab => {
                stats.greed += 0.28;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::EchoCrown => {
                stats.might += 0.05;
                stats.crit_chance += 0.05;
                stats.luck += 0.08;
            }
            Self::LeviathanScale => {
                stats.max_hp += 24.0;
                stats.armor += 1.0;
                stats.move_speed *= 0.92;
            }
            Self::PhoenixAsh => {
                stats.regen += 1.0;
                stats.might += 0.12;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::RiftCompass => {
                stats.area += 0.16;
                stats.magnet += 0.12;
                stats.cooldown += 0.06;
            }
            Self::BloodMoonIdol => {
                stats.crit_chance += 0.12;
                stats.move_speed += 14.0;
                stats.greed *= 0.90;
            }
            Self::PrismaticShard => {
                stats.area += 0.10;
                stats.crit_chance += 0.06;
                stats.greed *= 0.94;
            }
            Self::StormCapacitor => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.move_speed += 14.0;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ChronoPendulum => {
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.luck += 0.08;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SolarAegis => {
                stats.armor += 1.5;
                stats.regen += 0.5;
                stats.max_hp += 12.0;
                stats.move_speed = (stats.move_speed - 8.0).max(80.0);
            }
            Self::VoidHeart => {
                stats.area += 0.16;
                stats.might += 0.10;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::ThunderEmblem => {
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
                stats.cooldown = (stats.cooldown - 0.05).max(0.42);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::FrostCrystal => {
                stats.armor += 1.2;
                stats.area += 0.12;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ObsidianShard => {
                stats.might += 0.15;
                stats.armor += 0.8;
                stats.luck = (stats.luck - 0.08).max(0.0);
            }
            Self::CrimsonFang => {
                stats.might += 0.14;
                stats.regen += 0.4;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::GaleBoots => {
                stats.move_speed += 24.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::StarlightOrb => {
                stats.luck += 0.14;
                stats.area += 0.10;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VenomVial => {
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
                stats.might += 0.08;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::AstralCompass => {
                stats.magnet += 0.25;
                stats.luck += 0.12;
                stats.cooldown += 0.05;
            }
            Self::SunfireCore => {
                stats.might += 0.16;
                stats.area += 0.10;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::ShadowCloak => {
                stats.move_speed += 18.0;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ArcaneTome => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.luck += 0.12;
                stats.greed *= 0.92;
            }
            Self::TitanCrest => {
                stats.max_hp += 20.0;
                stats.armor += 1.0;
                stats.might += 0.06;
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::DawnPrism => {
                stats.might += 0.10;
                stats.luck += 0.10;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::DuskSigil => {
                stats.armor += 1.5;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::MagmaHeart => {
                stats.might += 0.16;
                stats.regen += 0.5;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::VoidKey => {
                stats.area += 0.18;
                stats.luck += 0.10;
                stats.cooldown += 0.05;
            }
            Self::GoldenIdol => {
                stats.greed += 0.24;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::EmeraldLeaf => {
                stats.regen += 0.9;
                stats.magnet += 0.20;
                stats.might = (stats.might - 0.06).max(0.5);
            }
            Self::SapphireEye => {
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.area += 0.12;
                stats.greed *= 0.92;
            }
            Self::ZephyrPlume => {
                stats.move_speed += 28.0;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::SolarCrown => {
                stats.might += 0.14;
                stats.greed += 0.14;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::RunicStone => {
                stats.armor += 1.8;
                stats.regen += 0.6;
                stats.move_speed = (stats.move_speed - 8.0).max(80.0);
            }
            Self::StarlightShard => {
                stats.luck += 0.14;
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.greed *= 0.90;
            }
            Self::ArcaneChalice => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.regen += 0.6;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::ObsidianRing => {
                stats.might += 0.15;
                stats.armor += 1.0;
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::ThunderCore => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.might += 0.12;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::AstralHeart => {
                stats.max_hp += 28.0;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relic_catalog_has_sixteen_unique_choices() {
        for (index, relic) in RelicKind::ALL.iter().enumerate() {
            assert!(!RelicKind::ALL[index + 1..].contains(relic));
        }
        assert_eq!(RelicKind::ALL.len(), 48);
    }
    #[test]
    fn relics_have_names_and_descriptions() {
        for relic in RelicKind::ALL {
            assert!(!relic.name().is_empty());
            assert!(!relic.description().is_empty());
        }
    }
    #[test]
    fn offensive_relic_has_a_real_tradeoff() {
        let mut stats = Stats::default();
        RelicKind::EmberCore.apply(&mut stats);
        assert!(stats.might > 1.0);
        assert!(stats.max_hp < 100.0);
    }
    #[test]
    fn defensive_relic_changes_survivability() {
        let mut stats = Stats::default();
        RelicKind::BastionSigil.apply(&mut stats);
        assert_eq!(stats.armor, 2.0);
        assert!(stats.move_speed < 230.0);
    }
}

#[cfg(test)]
mod ascension_tests {
    use super::*;

    #[test]
    fn new_relics_apply_distinct_tradeoffs() {
        let base = Stats::default();
        let mut leviathan = base.clone();
        RelicKind::LeviathanScale.apply(&mut leviathan);
        assert!(leviathan.max_hp > base.max_hp && leviathan.armor > base.armor);
        assert!(leviathan.move_speed < base.move_speed);

        let mut phoenix = base.clone();
        RelicKind::PhoenixAsh.apply(&mut phoenix);
        assert!(phoenix.regen > base.regen && phoenix.might > base.might);
        assert!(phoenix.max_hp < base.max_hp);

        let mut compass = base.clone();
        RelicKind::RiftCompass.apply(&mut compass);
        assert!(compass.area > base.area && compass.magnet > base.magnet);
        assert!(compass.cooldown > base.cooldown);

        let mut idol = base.clone();
        RelicKind::BloodMoonIdol.apply(&mut idol);
        assert!(idol.crit_chance > base.crit_chance && idol.move_speed > base.move_speed);
        assert!(idol.greed < base.greed);
    }
}
