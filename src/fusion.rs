//! Derived weapon convergences. They are rebuilt from owned evolved weapons,
//! so no extra save flags or one-way migration are needed.
use crate::game::{Stats, Weapon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FusionKind {
    StormCircuit,
    SiegeEngine,
    SolarBastion,
    PhantomProtocol,
    AegisArray,
    Thunderclap,
    Nightfall,
    SiegeHunter,
    CrystalTempest,
    TemporalVortex,
    VoltaicNova,
    Singularity,
    BallisticStorm,
    TacticalGrid,
    ShockwaveBastion,
    ArcBlade,
    CycloneSanctuary,
    RicochetBarrage,
    OrbitalSalvo,
    GaleVolley,
    TwinFang,
    ShrapnelHalo,
    RendingFlurry,
    ThunderBore,
    BladeSanctum,
    BlastWard,
    AmbushMatrix,
    TempestArc,
}

impl FusionKind {
    pub const ALL: [Self; 28] = [
        Self::StormCircuit,
        Self::SiegeEngine,
        Self::SolarBastion,
        Self::PhantomProtocol,
        Self::AegisArray,
        Self::Thunderclap,
        Self::Nightfall,
        Self::SiegeHunter,
        Self::CrystalTempest,
        Self::TemporalVortex,
        Self::VoltaicNova,
        Self::Singularity,
        Self::BallisticStorm,
        Self::TacticalGrid,
        Self::ShockwaveBastion,
        Self::ArcBlade,
        Self::CycloneSanctuary,
        Self::RicochetBarrage,
        Self::OrbitalSalvo,
        Self::GaleVolley,
        Self::TwinFang,
        Self::ShrapnelHalo,
        Self::RendingFlurry,
        Self::ThunderBore,
        Self::BladeSanctum,
        Self::BlastWard,
        Self::AmbushMatrix,
        Self::TempestArc,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::StormCircuit => "Штормовой контур",
            Self::SiegeEngine => "Осадный двигатель",
            Self::SolarBastion => "Солнечный бастион",
            Self::PhantomProtocol => "Протокол фантома",
            Self::AegisArray => "Эгида авангарда",
            Self::Thunderclap => "Громовой разлом",
            Self::Nightfall => "Покров ночи",
            Self::SiegeHunter => "Охотник осады",
            Self::CrystalTempest => "Кристальная буря",
            Self::TemporalVortex => "Временной вихрь",
            Self::VoltaicNova => "Вольтова нова",
            Self::Singularity => "Сингулярность",
            Self::BallisticStorm => "Баллистический шквал",
            Self::TacticalGrid => "Тактическая сеть",
            Self::ShockwaveBastion => "Ударный бастион",
            Self::ArcBlade => "Дуговой клинок",
            Self::CycloneSanctuary => "Циклонный оплот",
            Self::RicochetBarrage => "Рикошетный залп",
            Self::OrbitalSalvo => "Орбитальный залп",
            Self::GaleVolley => "Вихревой залп",
            Self::TwinFang => "Двойной клык",
            Self::ShrapnelHalo => "Шрапнельный нимб",
            Self::RendingFlurry => "Разрывающий шквал",
            Self::ThunderBore => "Грозовой ствол",
            Self::BladeSanctum => "Святилище клинков",
            Self::BlastWard => "Взрывной бастион",
            Self::AmbushMatrix => "Матрица засады",
            Self::TempestArc => "Дуга бури",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::StormCircuit => "Молния + Пистолет: +12% мощи и +8% крит. шанса",
            Self::SiegeEngine => "Дробовик + Мины: +18% площади и +10% урона",
            Self::SolarBastion => "Орбиты + Аура: +1 броня и +18 максимального HP",
            Self::PhantomProtocol => "Ножи + Бумеранг: -8% перезарядки и +12% скорости",
            Self::AegisArray => "Аура + Пистолет: +1 броня и +10% мощи",
            Self::Thunderclap => "Мины + Молния: +15% площади и +8% крит. шанса",
            Self::Nightfall => "Ножи + Орбиты: +16% скорости и +8% крит. шанса",
            Self::SiegeHunter => "Дробовик + Бумеранг: +12% мощи и +10% удачи",
            Self::CrystalTempest => "Орбиты + Молния: +14% мощи, -8% перезарядки, +12% площади",
            Self::TemporalVortex => {
                "Бумеранг + Орбиты: -10% перезарядки, +16% площади и +10 скорости"
            }
            Self::VoltaicNova => "Аура + Молния: +14% мощи, +15% площади и +1 броня",
            Self::Singularity => "Мины + Орбиты: +18% площади, +15% мощи и +1 броня",
            Self::BallisticStorm => "Пистолет + Дробовик: +16% мощи и +10% крит. шанса",
            Self::TacticalGrid => "Пистолет + Мины: +18% площади и -8% перезарядки",
            Self::ShockwaveBastion => "Дробовик + Аура: +16% мощи, +1,5 брони и +12% площади",
            Self::ArcBlade => "Ножи + Молния: +12% крит. шанса и +16 скорости",
            Self::CycloneSanctuary => "Бумеранг + Аура: -10% перезарядки и +1,5 брони",
            Self::RicochetBarrage => "Мины + Бумеранг: +18% площади и +14% мощи",
            Self::OrbitalSalvo => "Пистолет + Орбиты: +12% мощи и +12% площади",
            Self::GaleVolley => "Пистолет + Бумеранг: +16 скорости и +10% крит. шанса",
            Self::TwinFang => "Пистолет + Ножи: +12% крит. шанса и -6% перезарядки",
            Self::ShrapnelHalo => "Дробовик + Орбиты: +14% площади и +12% мощи",
            Self::RendingFlurry => "Дробовик + Ножи: +14% мощи и +10% крит. шанса",
            Self::ThunderBore => "Дробовик + Молния: +15% мощи и +10% площади",
            Self::BladeSanctum => "Аура + Ножи: +1,5 брони и +10% крит. шанса",
            Self::BlastWard => "Аура + Мины: +18% площади и +1,5 брони",
            Self::AmbushMatrix => "Ножи + Мины: +16% площади и +10% крит. шанса",
            Self::TempestArc => "Молния + Бумеранг: -10% перезарядки и +12% мощи",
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
            Self::AegisArray => {
                stats.armor += 1.0;
                stats.might += 0.10;
            }
            Self::Thunderclap => {
                stats.area += 0.15;
                stats.crit_chance += 0.08;
            }
            Self::Nightfall => {
                stats.move_speed += 16.0;
                stats.crit_chance += 0.08;
            }
            Self::SiegeHunter => {
                stats.might += 0.12;
                stats.luck += 0.10;
            }
            Self::CrystalTempest => {
                stats.might += 0.14;
                stats.cooldown = (stats.cooldown - 0.08).max(0.40);
                stats.area += 0.12;
            }
            Self::TemporalVortex => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.40);
                stats.area += 0.16;
                stats.move_speed += 10.0;
            }
            Self::VoltaicNova => {
                stats.might += 0.14;
                stats.area += 0.15;
                stats.armor += 1.0;
            }
            Self::Singularity => {
                stats.area += 0.18;
                stats.might += 0.15;
                stats.armor += 1.0;
            }
            Self::BallisticStorm => {
                stats.might += 0.16;
                stats.crit_chance += 0.10;
            }
            Self::TacticalGrid => {
                stats.area += 0.18;
                stats.cooldown = (stats.cooldown - 0.08).max(0.40);
            }
            Self::ShockwaveBastion => {
                stats.might += 0.16;
                stats.armor += 1.5;
                stats.area += 0.12;
            }
            Self::ArcBlade => {
                stats.crit_chance += 0.12;
                stats.move_speed += 16.0;
            }
            Self::CycloneSanctuary => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.40);
                stats.armor += 1.5;
            }
            Self::RicochetBarrage => {
                stats.area += 0.18;
                stats.might += 0.14;
            }
            Self::OrbitalSalvo => {
                stats.might += 0.12;
                stats.area += 0.12;
            }
            Self::GaleVolley => {
                stats.move_speed += 16.0;
                stats.crit_chance += 0.10;
            }
            Self::TwinFang => {
                stats.crit_chance += 0.12;
                stats.cooldown = (stats.cooldown - 0.06).max(0.40);
            }
            Self::ShrapnelHalo => {
                stats.area += 0.14;
                stats.might += 0.12;
            }
            Self::RendingFlurry => {
                stats.might += 0.14;
                stats.crit_chance += 0.10;
            }
            Self::ThunderBore => {
                stats.might += 0.15;
                stats.area += 0.10;
            }
            Self::BladeSanctum => {
                stats.armor += 1.5;
                stats.crit_chance += 0.10;
            }
            Self::BlastWard => {
                stats.area += 0.18;
                stats.armor += 1.5;
            }
            Self::AmbushMatrix => {
                stats.area += 0.16;
                stats.crit_chance += 0.10;
            }
            Self::TempestArc => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.40);
                stats.might += 0.12;
            }
        }
        stats.crit_chance = stats.crit_chance.min(0.75);
    }
}

pub fn active_fusions(weapons: &[Weapon]) -> Vec<FusionKind> {
    let evolved = |kind| {
        weapons
            .iter()
            .any(|weapon| weapon.kind == kind && weapon.evolved)
    };
    let mut result = Vec::with_capacity(8);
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
    if evolved(crate::game::WeaponKind::Aura) && evolved(crate::game::WeaponKind::Pistol) {
        result.push(FusionKind::AegisArray);
    }
    if evolved(crate::game::WeaponKind::Mine) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::Thunderclap);
    }
    if evolved(crate::game::WeaponKind::Knife) && evolved(crate::game::WeaponKind::Orbit) {
        result.push(FusionKind::Nightfall);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::SiegeHunter);
    }
    if evolved(crate::game::WeaponKind::Orbit) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::CrystalTempest);
    }
    if evolved(crate::game::WeaponKind::Boomerang) && evolved(crate::game::WeaponKind::Orbit) {
        result.push(FusionKind::TemporalVortex);
    }
    if evolved(crate::game::WeaponKind::Aura) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::VoltaicNova);
    }
    if evolved(crate::game::WeaponKind::Mine) && evolved(crate::game::WeaponKind::Orbit) {
        result.push(FusionKind::Singularity);
    }
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Shotgun) {
        result.push(FusionKind::BallisticStorm);
    }
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Mine) {
        result.push(FusionKind::TacticalGrid);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Aura) {
        result.push(FusionKind::ShockwaveBastion);
    }
    if evolved(crate::game::WeaponKind::Knife) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::ArcBlade);
    }
    if evolved(crate::game::WeaponKind::Boomerang) && evolved(crate::game::WeaponKind::Aura) {
        result.push(FusionKind::CycloneSanctuary);
    }
    if evolved(crate::game::WeaponKind::Mine) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::RicochetBarrage);
    }
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Orbit) {
        result.push(FusionKind::OrbitalSalvo);
    }
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::GaleVolley);
    }
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Knife) {
        result.push(FusionKind::TwinFang);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Orbit) {
        result.push(FusionKind::ShrapnelHalo);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Knife) {
        result.push(FusionKind::RendingFlurry);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::ThunderBore);
    }
    if evolved(crate::game::WeaponKind::Aura) && evolved(crate::game::WeaponKind::Knife) {
        result.push(FusionKind::BladeSanctum);
    }
    if evolved(crate::game::WeaponKind::Aura) && evolved(crate::game::WeaponKind::Mine) {
        result.push(FusionKind::BlastWard);
    }
    if evolved(crate::game::WeaponKind::Knife) && evolved(crate::game::WeaponKind::Mine) {
        result.push(FusionKind::AmbushMatrix);
    }
    if evolved(crate::game::WeaponKind::Lightning) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::TempestArc);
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
    fn fusion_catalog_is_complete_and_indexes_are_stable() {
        assert_eq!(FusionKind::ALL.len(), 28);
        for (index, fusion) in FusionKind::ALL.iter().copied().enumerate() {
            assert_eq!(fusion.index(), index);
            assert!(!fusion.name().is_empty());
            assert!(!fusion.description().is_empty());
        }
    }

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

    #[test]
    fn fusion_critical_chance_is_capped() {
        let mut stats = Stats {
            crit_chance: 0.72,
            ..Default::default()
        };
        FusionKind::Thunderclap.apply(&mut stats);
        assert_eq!(stats.crit_chance, 0.75);
    }

    #[test]
    fn all_eight_fusions_are_derived_from_their_evolved_pairs() {
        let pairs = [
            (
                WeaponKind::Pistol,
                WeaponKind::Lightning,
                FusionKind::StormCircuit,
            ),
            (
                WeaponKind::Shotgun,
                WeaponKind::Mine,
                FusionKind::SiegeEngine,
            ),
            (
                WeaponKind::Orbit,
                WeaponKind::Aura,
                FusionKind::SolarBastion,
            ),
            (
                WeaponKind::Knife,
                WeaponKind::Boomerang,
                FusionKind::PhantomProtocol,
            ),
            (WeaponKind::Aura, WeaponKind::Pistol, FusionKind::AegisArray),
            (
                WeaponKind::Mine,
                WeaponKind::Lightning,
                FusionKind::Thunderclap,
            ),
            (WeaponKind::Knife, WeaponKind::Orbit, FusionKind::Nightfall),
            (
                WeaponKind::Shotgun,
                WeaponKind::Boomerang,
                FusionKind::SiegeHunter,
            ),
            (
                WeaponKind::Boomerang,
                WeaponKind::Orbit,
                FusionKind::TemporalVortex,
            ),
            (
                WeaponKind::Aura,
                WeaponKind::Lightning,
                FusionKind::VoltaicNova,
            ),
            (WeaponKind::Mine, WeaponKind::Orbit, FusionKind::Singularity),
            (
                WeaponKind::Pistol,
                WeaponKind::Shotgun,
                FusionKind::BallisticStorm,
            ),
            (
                WeaponKind::Pistol,
                WeaponKind::Mine,
                FusionKind::TacticalGrid,
            ),
            (
                WeaponKind::Shotgun,
                WeaponKind::Aura,
                FusionKind::ShockwaveBastion,
            ),
            (
                WeaponKind::Knife,
                WeaponKind::Lightning,
                FusionKind::ArcBlade,
            ),
            (
                WeaponKind::Boomerang,
                WeaponKind::Aura,
                FusionKind::CycloneSanctuary,
            ),
            (
                WeaponKind::Mine,
                WeaponKind::Boomerang,
                FusionKind::RicochetBarrage,
            ),
            (
                WeaponKind::Pistol,
                WeaponKind::Orbit,
                FusionKind::OrbitalSalvo,
            ),
            (
                WeaponKind::Pistol,
                WeaponKind::Boomerang,
                FusionKind::GaleVolley,
            ),
            (WeaponKind::Pistol, WeaponKind::Knife, FusionKind::TwinFang),
            (
                WeaponKind::Shotgun,
                WeaponKind::Orbit,
                FusionKind::ShrapnelHalo,
            ),
            (
                WeaponKind::Shotgun,
                WeaponKind::Knife,
                FusionKind::RendingFlurry,
            ),
            (
                WeaponKind::Shotgun,
                WeaponKind::Lightning,
                FusionKind::ThunderBore,
            ),
            (
                WeaponKind::Aura,
                WeaponKind::Knife,
                FusionKind::BladeSanctum,
            ),
            (WeaponKind::Aura, WeaponKind::Mine, FusionKind::BlastWard),
            (
                WeaponKind::Knife,
                WeaponKind::Mine,
                FusionKind::AmbushMatrix,
            ),
            (
                WeaponKind::Lightning,
                WeaponKind::Boomerang,
                FusionKind::TempestArc,
            ),
        ];
        for (left, right, expected) in pairs {
            let mut a = Weapon::new(left);
            let mut b = Weapon::new(right);
            a.evolved = true;
            b.evolved = true;
            assert!(active_fusions(&[a, b]).contains(&expected));
        }
    }
}
