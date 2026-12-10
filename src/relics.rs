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
}
impl RelicKind {
    pub const ALL: [RelicKind; 16] = [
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
    ];
    pub const MAX_SLOTS: usize = 3;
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
        assert_eq!(RelicKind::ALL.len(), 16);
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
