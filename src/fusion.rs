//! Derived weapon convergences. They are rebuilt from owned evolved weapons,
//! so no extra save flags or one-way migration are needed.
use crate::game::{Stats, Weapon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FusionKind {
    StormCircuit,
    SiegeEngine,
    SolarBastion,
    PhantomProtocol,
}

impl FusionKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::StormCircuit => "Штормовой контур",
            Self::SiegeEngine => "Осадный двигатель",
            Self::SolarBastion => "Солнечный бастион",
            Self::PhantomProtocol => "Протокол фантома",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::StormCircuit => "Молния + Пистолет: +12% мощи и +8% крит. шанса",
            Self::SiegeEngine => "Дробовик + Мины: +18% площади и +10% урона",
            Self::SolarBastion => "Орбиты + Аура: +1 броня и +18 максимального HP",
            Self::PhantomProtocol => "Ножи + Бумеранг: -8% перезарядки и +12% скорости",
        }
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::StormCircuit => {
                stats.might += 0.12;
                stats.crit_chance += 0.08;
            }
            Self::SiegeEngine => {
                stats.area += 0.18;
                stats.might += 0.10;
            }
            Self::SolarBastion => {
                stats.armor += 1.0;
                stats.max_hp += 18.0;
            }
            Self::PhantomProtocol => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.40);
                stats.move_speed += 12.0;
            }
        }
    }
}

pub fn active_fusions(weapons: &[Weapon]) -> Vec<FusionKind> {
    let evolved = |kind| {
        weapons
            .iter()
            .any(|weapon| weapon.kind == kind && weapon.evolved)
    };
    let mut result = Vec::new();
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::StormCircuit);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Mine) {
        result.push(FusionKind::SiegeEngine);
    }
    if evolved(crate::game::WeaponKind::Orbit) && evolved(crate::game::WeaponKind::Aura) {
        result.push(FusionKind::SolarBastion);
    }
    if evolved(crate::game::WeaponKind::Knife) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::PhantomProtocol);
    }
    result
}

pub fn apply_fusions(weapons: &[Weapon], stats: &mut Stats) {
    for fusion in active_fusions(weapons) {
        fusion.apply(stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Weapon, WeaponKind};
    #[test]
    fn fusion_requires_both_evolved_weapons() {
        let mut pistol = Weapon::new(WeaponKind::Pistol);
        pistol.evolved = true;
        let mut lightning = Weapon::new(WeaponKind::Lightning);
        assert!(active_fusions(&[pistol.clone(), lightning.clone()]).is_empty());
        lightning.evolved = true;
        assert_eq!(
            active_fusions(&[pistol, lightning]),
            vec![FusionKind::StormCircuit]
        );
    }
}
