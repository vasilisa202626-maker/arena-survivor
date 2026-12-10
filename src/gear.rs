//! Run-only equipment: two slots with distinct stat hooks and build affinities.
use crate::game::{PassiveKind, Stats, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ItemRarity {
    Common = 0,
    Rare = 1,
    Epic = 2,
    Legendary = 3,
}
impl ItemRarity {
    pub fn from_tier(tier: u8) -> Self {
        match tier {
            1 => Self::Rare,
            2 => Self::Epic,
            3.. => Self::Legendary,
            _ => Self::Common,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "Обычный",
            Self::Rare => "Редкий",
            Self::Epic => "Эпический",
            Self::Legendary => "Легендарный",
        }
    }
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Rare => 1.25,
            Self::Epic => 1.6,
            Self::Legendary => 2.1,
        }
    }
    pub fn roll(luck: f32, roll: f32) -> Self {
        let luck_bonus = ((luck - 1.0).max(0.0) * 0.035).min(0.12);
        let legendary = 0.015 + luck_bonus * 0.18;
        let epic = 0.085 + luck_bonus * 0.35;
        let rare = 0.28 + luck_bonus * 0.55;
        if roll < legendary {
            Self::Legendary
        } else if roll < legendary + epic {
            Self::Epic
        } else if roll < legendary + epic + rare {
            Self::Rare
        } else {
            Self::Common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind {
    WarDrum,
    AegisCoil,
    PhaseBoots,
    PrismLens,
    ChronoSpindle,
    GreedEngine,
}

impl GearKind {
    pub const ALL: [Self; 6] = [
        Self::WarDrum,
        Self::AegisCoil,
        Self::PhaseBoots,
        Self::PrismLens,
        Self::ChronoSpindle,
        Self::GreedEngine,
    ];
    pub const MAX_SLOTS: usize = 2;
    pub fn name(self) -> &'static str {
        match self {
            Self::WarDrum => "Боевой барабан",
            Self::AegisCoil => "Катушка эгиды",
            Self::PhaseBoots => "Фазовые сапоги",
            Self::PrismLens => "Призматическая линза",
            Self::ChronoSpindle => "Хроно-веретено",
            Self::GreedEngine => "Двигатель наживы",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::WarDrum => "+8% мощи; дробовик и бумеранг получают резонанс",
            Self::AegisCoil => "+1 броня и +10 максимального HP; орбиты и аура усиливают защиту",
            Self::PhaseBoots => "+22 скорости; ножи и бумеранг ускоряют темп",
            Self::PrismLens => "+10% площади и +4% крит. шанса; точное оружие получает крит-бонус",
            Self::ChronoSpindle => {
                "-6% перезарядки; молния с удачей получает дополнительный импульс"
            }
            Self::GreedEngine => "+14% жадности и +6% удачи; магнит усиливает добычу",
        }
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|item| *item == self).unwrap_or(0)
    }
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::WarDrum => stats.might += 0.08,
            Self::AegisCoil => {
                stats.armor += 1.0;
                stats.max_hp += 10.0;
            }
            Self::PhaseBoots => stats.move_speed += 22.0,
            Self::PrismLens => {
                stats.area += 0.10;
                stats.crit_chance += 0.04;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06).max(0.45),
            Self::GreedEngine => {
                stats.greed += 0.14;
                stats.luck += 0.06;
            }
        }
    }
    pub fn apply_quality(self, rarity: ItemRarity, stats: &mut Stats) {
        let extra = rarity.multiplier() - 1.0;
        match self {
            Self::WarDrum => stats.might += 0.08 * extra,
            Self::AegisCoil => {
                stats.armor += extra;
                stats.max_hp += 10.0 * extra;
            }
            Self::PhaseBoots => stats.move_speed += 22.0 * extra,
            Self::PrismLens => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.04 * extra;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06 * extra).max(0.40),
            Self::GreedEngine => {
                stats.greed += 0.14 * extra;
                stats.luck += 0.06 * extra;
            }
        }
    }
}

pub fn apply_gear_set(gear: &[GearKind], stats: &mut Stats) -> Option<&'static str> {
    if gear.len() < 2 {
        return None;
    }
    let has = |kind| gear.contains(&kind);
    if has(GearKind::WarDrum) && has(GearKind::PrismLens) {
        stats.might += 0.08;
        stats.crit_chance += 0.06;
        Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::AegisCoil) && has(GearKind::PhaseBoots) {
        stats.armor += 1.0;
        stats.move_speed += 16.0;
        stats.max_hp += 12.0;
        Some("НЕПРОБИВАЕМЫЙ КОМПЛЕКТ")
    } else if has(GearKind::ChronoSpindle) && has(GearKind::GreedEngine) {
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        stats.greed += 0.12;
        Some("ХРОНО-ЭКОНОМИЧЕСКИЙ КОМПЛЕКТ")
    } else {
        None
    }
}

pub fn apply_gear_affinities(
    gear: &[GearKind],
    weapons: &[WeaponKind],
    passives: &[PassiveKind],
    stats: &mut Stats,
) {
    for item in gear {
        match item {
            GearKind::WarDrum
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Shotgun | WeaponKind::Boomerang)) =>
            {
                stats.might += 0.05
            }
            GearKind::AegisCoil
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.armor += 1.0
            }
            GearKind::PhaseBoots
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Knife | WeaponKind::Boomerang)) =>
            {
                stats.cooldown = (stats.cooldown - 0.04).max(0.42)
            }
            GearKind::PrismLens
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.crit_chance += 0.05
            }
            GearKind::ChronoSpindle
                if weapons.contains(&WeaponKind::Lightning)
                    && passives.contains(&PassiveKind::Luck) =>
            {
                stats.luck += 0.10
            }
            GearKind::GreedEngine if passives.contains(&PassiveKind::Magnet) => stats.greed += 0.10,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gear_catalog_is_unique_and_slot_limited() {
        for (index, item) in GearKind::ALL.iter().enumerate() {
            assert!(!GearKind::ALL[index + 1..].contains(item));
        }
        assert_eq!(GearKind::ALL.len(), 6);
        assert_eq!(GearKind::MAX_SLOTS, 2);
    }
    #[test]
    fn gear_affinity_requires_the_matching_build_piece() {
        let mut plain = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Pistol], &[], &mut plain);
        assert_eq!(plain.might, 1.0);
        let mut matched = Stats::default();
        apply_gear_affinities(
            &[GearKind::WarDrum],
            &[WeaponKind::Shotgun],
            &[],
            &mut matched,
        );
        assert!(matched.might > 1.0);
    }
    #[test]
    fn rarity_rolls_and_quality_scale_item_effects() {
        assert_eq!(ItemRarity::roll(1.0, 0.0), ItemRarity::Legendary);
        assert_eq!(ItemRarity::roll(1.0, 0.99), ItemRarity::Common);
        let mut common = Stats::default();
        GearKind::WarDrum.apply(&mut common);
        GearKind::WarDrum.apply_quality(ItemRarity::Common, &mut common);
        let mut legendary = Stats::default();
        GearKind::WarDrum.apply(&mut legendary);
        GearKind::WarDrum.apply_quality(ItemRarity::Legendary, &mut legendary);
        assert!(legendary.might > common.might);
    }

    #[test]
    fn matching_two_piece_gear_set_grants_a_distinct_bonus() {
        let mut stats = Stats::default();
        assert!(apply_gear_set(&[GearKind::WarDrum], &mut stats).is_none());
        let name = apply_gear_set(&[GearKind::WarDrum, GearKind::PrismLens], &mut stats);
        assert_eq!(name, Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ"));
        assert!(stats.crit_chance > Stats::default().crit_chance);
    }
}
