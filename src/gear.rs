//! Run-only equipment: two slots with distinct stat hooks and build affinities.
use crate::game::{PassiveKind, Stats, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind { WarDrum, AegisCoil, PhaseBoots, PrismLens, ChronoSpindle, GreedEngine }

impl GearKind {
    pub const ALL: [Self; 6] = [Self::WarDrum, Self::AegisCoil, Self::PhaseBoots, Self::PrismLens, Self::ChronoSpindle, Self::GreedEngine];
    pub const MAX_SLOTS: usize = 2;
    pub fn name(self) -> &'static str { match self {
        Self::WarDrum => "Боевой барабан", Self::AegisCoil => "Катушка эгиды",
        Self::PhaseBoots => "Фазовые сапоги", Self::PrismLens => "Призматическая линза",
        Self::ChronoSpindle => "Хроно-веретено", Self::GreedEngine => "Двигатель наживы",
    }}
    pub fn description(self) -> &'static str { match self {
        Self::WarDrum => "+8% мощи; дробовик и бумеранг получают резонанс",
        Self::AegisCoil => "+1 броня и +10 максимального HP; орбиты и аура усиливают защиту",
        Self::PhaseBoots => "+22 скорости; ножи и бумеранг ускоряют темп",
        Self::PrismLens => "+10% площади и +4% крит. шанса; точное оружие получает крит-бонус",
        Self::ChronoSpindle => "-6% перезарядки; молния с удачей получает дополнительный импульс",
        Self::GreedEngine => "+14% жадности и +6% удачи; магнит усиливает добычу",
    }}
    pub fn index(self) -> usize { Self::ALL.iter().position(|item| *item == self).unwrap_or(0) }
    pub fn from_index(index: usize) -> Option<Self> { Self::ALL.get(index).copied() }
    pub fn apply(self, stats: &mut Stats) { match self {
        Self::WarDrum => stats.might += 0.08,
        Self::AegisCoil => { stats.armor += 1.0; stats.max_hp += 10.0; },
        Self::PhaseBoots => stats.move_speed += 22.0,
        Self::PrismLens => { stats.area += 0.10; stats.crit_chance += 0.04; },
        Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06).max(0.45),
        Self::GreedEngine => { stats.greed += 0.14; stats.luck += 0.06; },
    }}
}

pub fn apply_gear_affinities(gear: &[GearKind], weapons: &[WeaponKind], passives: &[PassiveKind], stats: &mut Stats) {
    for item in gear {
        match item {
            GearKind::WarDrum if weapons.iter().any(|kind| matches!(kind, WeaponKind::Shotgun | WeaponKind::Boomerang)) => stats.might += 0.05,
            GearKind::AegisCoil if weapons.iter().any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) => stats.armor += 1.0,
            GearKind::PhaseBoots if weapons.iter().any(|kind| matches!(kind, WeaponKind::Knife | WeaponKind::Boomerang)) => stats.cooldown = (stats.cooldown - 0.04).max(0.42),
            GearKind::PrismLens if weapons.iter().any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) => stats.crit_chance += 0.05,
            GearKind::ChronoSpindle if weapons.contains(&WeaponKind::Lightning) && passives.contains(&PassiveKind::Luck) => stats.luck += 0.10,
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
        for (index, item) in GearKind::ALL.iter().enumerate() { assert!(!GearKind::ALL[index + 1..].contains(item)); }
        assert_eq!(GearKind::ALL.len(), 6);
        assert_eq!(GearKind::MAX_SLOTS, 2);
    }
    #[test]
    fn gear_affinity_requires_the_matching_build_piece() {
        let mut plain = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Pistol], &[], &mut plain);
        assert_eq!(plain.might, 1.0);
        let mut matched = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Shotgun], &[], &mut matched);
        assert!(matched.might > 1.0);
    }
}
