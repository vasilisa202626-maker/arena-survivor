//! Build synergies: meaningful bonuses for committing to a coherent weapon/passive plan.
//! This module is deliberately derived from the current run only; it never touches save data.

use crate::game::{Passive, PassiveKind, Stats, Weapon, WeaponKind};
use crate::relics::RelicKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildSynergy {
    Frontline,
    Precision,
    Tempest,
    Demolition,
    Ranger,
    Arcane,
    Warden,
    Reaper,
    Collector,
    Arsenal,
    Ascended,
}

impl BuildSynergy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Frontline => "Передовая",
            Self::Precision => "Точный удар",
            Self::Tempest => "Гроза",
            Self::Demolition => "Подрывник",
            Self::Ranger => "Следопыт",
            Self::Arcane => "Арканум",
            Self::Warden => "Страж",
            Self::Reaper => "Жнец",
            Self::Collector => "Алхимик",
            Self::Arsenal => "Арсенал",
            Self::Ascended => "Вознесение",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Frontline => "Аура + Орбиты: +12% площади, +1 броня",
            Self::Precision => "Пистолет + Ножи: +8% крит. шанса, +6% мощи",
            Self::Tempest => "Молния + Бумеранг: -8% перезарядки, +10% удачи",
            Self::Demolition => "Мины + Дробовик: +12% площади, +8% мощи",
            Self::Ranger => "Пистолет + Бумеранг + Удача II: +12% крит. шанса",
            Self::Arcane => "Орбиты + Молния + Площадь II: +18% площади",
            Self::Warden => "Аура + Мины + Броня II: +12 HP, +1 броня",
            Self::Reaper => "Ножи + Дробовик + Мощь II: +14% мощи",
            Self::Collector => "Магнит III + Удача III: +15% золота, +20% магнита",
            Self::Arsenal => "5 видов оружия: +8% мощи, -4% перезарядки",
            Self::Ascended => "2 эволюции: +12% мощи, +10% площади",
        }
    }

    fn apply(self, stats: &mut Stats) {
        match self {
            Self::Frontline => {
                stats.area += 0.12;
                stats.armor += 1.0;
            }
            Self::Precision => {
                stats.crit_chance += 0.08;
                stats.might += 0.06;
            }
            Self::Tempest => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.5);
                stats.luck += 0.10;
            }
            Self::Demolition => {
                stats.area += 0.12;
                stats.might += 0.08;
            }
            Self::Ranger => {
                stats.crit_chance += 0.12;
                stats.move_speed += 10.0;
            }
            Self::Arcane => {
                stats.area += 0.18;
                stats.cooldown = (stats.cooldown - 0.06).max(0.5);
            }
            Self::Warden => {
                stats.max_hp += 12.0;
                stats.armor += 1.0;
            }
            Self::Reaper => {
                stats.might += 0.14;
                stats.regen += 0.2;
            }
            Self::Collector => {
                stats.greed += 0.15;
                stats.magnet += 0.20;
            }
            Self::Arsenal => {
                stats.might += 0.08;
                stats.cooldown = (stats.cooldown - 0.04).max(0.5);
            }
            Self::Ascended => {
                stats.might += 0.12;
                stats.area += 0.10;
                stats.crit_chance += 0.05;
            }
        }
        stats.crit_chance = stats.crit_chance.min(0.75);
    }
}

fn owns(weapons: &[Weapon], kind: WeaponKind) -> bool {
    weapons.iter().any(|weapon| weapon.kind == kind)
}

fn passive_level(passives: &[Passive], kind: PassiveKind) -> u32 {
    passives
        .iter()
        .find(|passive| passive.kind == kind)
        .map(|passive| passive.level)
        .unwrap_or(0)
}

/// Returns every active synergy in a stable order so the HUD and stat pipeline agree.
pub fn active(weapons: &[Weapon], passives: &[Passive]) -> Vec<BuildSynergy> {
    let mut result = Vec::with_capacity(11);
    let has = |a, b| owns(weapons, a) && owns(weapons, b);

    if has(WeaponKind::Aura, WeaponKind::Orbit) {
        result.push(BuildSynergy::Frontline);
    }
    if has(WeaponKind::Pistol, WeaponKind::Knife) {
        result.push(BuildSynergy::Precision);
    }
    if has(WeaponKind::Lightning, WeaponKind::Boomerang) {
        result.push(BuildSynergy::Tempest);
    }
    if has(WeaponKind::Mine, WeaponKind::Shotgun) {
        result.push(BuildSynergy::Demolition);
    }
    if has(WeaponKind::Pistol, WeaponKind::Boomerang)
        && passive_level(passives, PassiveKind::Luck) >= 2
    {
        result.push(BuildSynergy::Ranger);
    }
    if has(WeaponKind::Orbit, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Area) >= 2
    {
        result.push(BuildSynergy::Arcane);
    }
    if has(WeaponKind::Aura, WeaponKind::Mine) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::Warden);
    }
    if has(WeaponKind::Knife, WeaponKind::Shotgun)
        && passive_level(passives, PassiveKind::Might) >= 2
    {
        result.push(BuildSynergy::Reaper);
    }
    if passive_level(passives, PassiveKind::Magnet) >= 3
        && passive_level(passives, PassiveKind::Luck) >= 3
    {
        result.push(BuildSynergy::Collector);
    }
    if weapons.len() >= 5 {
        result.push(BuildSynergy::Arsenal);
    }
    if weapons.iter().filter(|weapon| weapon.evolved).count() >= 2 {
        result.push(BuildSynergy::Ascended);
    }
    result
}

/// Apply the build bonuses after character, meta and passive stats are calculated.
pub fn apply(weapons: &[Weapon], passives: &[Passive], stats: &mut Stats) {
    for synergy in active(weapons, passives) {
        synergy.apply(stats);
    }
}

/// A second layer of buildcraft: specific relic pairs resonate when carried together.
/// Resonances are derived from the run's relic inventory and are never serialized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicResonance {
    Bloodfire,
    Colossus,
    Timefracture,
    GoldenAge,
    LeviathanOath,
    BloodMoonRitual,
}

impl RelicResonance {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bloodfire => "Кровавое пламя",
            Self::Colossus => "Титанический бастион",
            Self::Timefracture => "Разлом времени",
            Self::GoldenAge => "Золотой век",
            Self::LeviathanOath => "Клятва левиафана",
            Self::BloodMoonRitual => "Ритуал кровавой луны",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Bloodfire => "+8% мощи, +0.5 HP/с, +10 максимального HP",
            Self::Colossus => "+1 броня, +18 максимального HP, +8% скорости",
            Self::Timefracture => "-7% перезарядки, +12% площади",
            Self::GoldenAge => "+18% жадности, +10% удачи, +4% мощи",
            Self::LeviathanOath => "+1 броня, +20 максимального HP, +8% площади",
            Self::BloodMoonRitual => "+8% крит. шанса, +8% мощи, +0.4 HP/с",
        }
    }

    fn apply(self, stats: &mut Stats) {
        match self {
            Self::Bloodfire => {
                stats.might += 0.08;
                stats.regen += 0.5;
                stats.max_hp += 10.0;
            }
            Self::Colossus => {
                stats.armor += 1.0;
                stats.max_hp += 18.0;
                stats.move_speed += 18.0;
            }
            Self::Timefracture => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.area += 0.12;
            }
            Self::GoldenAge => {
                stats.greed += 0.18;
                stats.luck += 0.10;
                stats.might += 0.04;
            }
            Self::LeviathanOath => {
                stats.armor += 1.0;
                stats.max_hp += 20.0;
                stats.area += 0.08;
            }
            Self::BloodMoonRitual => {
                stats.crit_chance += 0.08;
                stats.might += 0.08;
                stats.regen += 0.4;
            }
        }
    }
}

pub fn active_relic_resonances(relics: &[RelicKind]) -> Vec<RelicResonance> {
    let has = |kind| relics.contains(&kind);
    let mut result = Vec::with_capacity(6);
    if has(RelicKind::EmberCore) && has(RelicKind::BloodChalice) {
        result.push(RelicResonance::Bloodfire);
    }
    if has(RelicKind::BastionSigil) && has(RelicKind::TitanHeart) {
        result.push(RelicResonance::Colossus);
    }
    if has(RelicKind::ChronoGear) && has(RelicKind::VoidPrism) {
        result.push(RelicResonance::Timefracture);
    }
    if has(RelicKind::FortuneDie) && has(RelicKind::GoldScarab) {
        result.push(RelicResonance::GoldenAge);
    }
    if has(RelicKind::LeviathanScale) && has(RelicKind::RiftCompass) {
        result.push(RelicResonance::LeviathanOath);
    }
    if has(RelicKind::PhoenixAsh) && has(RelicKind::BloodMoonIdol) {
        result.push(RelicResonance::BloodMoonRitual);
    }
    result
}

pub fn apply_relic_resonances(relics: &[RelicKind], stats: &mut Stats) {
    for resonance in active_relic_resonances(relics) {
        resonance.apply(stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Weapon;

    #[test]
    fn relic_resonance_requires_both_matching_relics() {
        let relics = [RelicKind::EmberCore, RelicKind::BloodChalice];
        assert_eq!(
            active_relic_resonances(&relics),
            vec![RelicResonance::Bloodfire]
        );
        assert!(active_relic_resonances(&[RelicKind::EmberCore]).is_empty());
    }

    #[test]
    fn new_relic_pairs_unlock_their_resonances() {
        assert_eq!(
            active_relic_resonances(&[RelicKind::LeviathanScale, RelicKind::RiftCompass]),
            vec![RelicResonance::LeviathanOath]
        );
        assert_eq!(
            active_relic_resonances(&[RelicKind::PhoenixAsh, RelicKind::BloodMoonIdol]),
            vec![RelicResonance::BloodMoonRitual]
        );
    }

    #[test]
    fn relic_resonance_applies_stats_without_mutating_inventory() {
        let relics = [RelicKind::FortuneDie, RelicKind::GoldScarab];
        let mut stats = Stats::default();
        apply_relic_resonances(&relics, &mut stats);
        assert!(stats.greed > 1.0);
        assert!(stats.luck > 1.0);
        assert_eq!(relics.len(), 2);
    }

    #[test]
    fn precision_synergy_requires_both_weapons() {
        let weapons = vec![
            Weapon::new(WeaponKind::Pistol),
            Weapon::new(WeaponKind::Knife),
        ];
        assert!(active(&weapons, &[]).contains(&BuildSynergy::Precision));
    }

    #[test]
    fn collector_requires_both_passives_at_threshold() {
        let passives = vec![
            Passive {
                kind: PassiveKind::Magnet,
                level: 3,
            },
            Passive {
                kind: PassiveKind::Luck,
                level: 3,
            },
        ];
        assert!(active(&[], &passives).contains(&BuildSynergy::Collector));
    }

    #[test]
    fn bonuses_are_applied_without_changing_base_build() {
        let weapons = vec![
            Weapon::new(WeaponKind::Pistol),
            Weapon::new(WeaponKind::Knife),
        ];
        let mut stats = Stats::default();
        apply(&weapons, &[], &mut stats);
        assert!(stats.might > 1.0);
        assert!(stats.crit_chance > 0.05);
    }
}
