//! Игровые персонажи: разное стартовое оружие и склонности.

use crate::game::{Stats, WeaponKind};
use crate::meta::{Achievement, MetaProgress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterKind {
    Ranger,
    Juggernaut,
    Oracle,
    Arcanist,
    Vanguard,
    Engineer,
    Chronomancer,
}

impl CharacterKind {
    pub const ALL: [CharacterKind; 7] = [
        CharacterKind::Ranger,
        CharacterKind::Juggernaut,
        CharacterKind::Oracle,
        CharacterKind::Arcanist,
        CharacterKind::Vanguard,
        CharacterKind::Engineer,
        CharacterKind::Chronomancer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "Рейнджер",
            CharacterKind::Juggernaut => "Джаггернаут",
            CharacterKind::Oracle => "Оракул",
            CharacterKind::Arcanist => "Арканист",
            CharacterKind::Vanguard => "Авангард",
            CharacterKind::Engineer => "Инженер",
            CharacterKind::Chronomancer => "Хрономант",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "быстрые ноги и пистолет",
            CharacterKind::Juggernaut => "тяжёлая броня, дробовик",
            CharacterKind::Oracle => "маг орбитального ближнего боя",
            CharacterKind::Arcanist => "молнии, удача и контроль",
            CharacterKind::Vanguard => "непробиваемая линия обороны",
            CharacterKind::Engineer => "мины, площадь и сбор ресурсов",
            CharacterKind::Chronomancer => "контроль времени и бумеранг",
        }
    }

    pub fn starting_weapon(self) -> WeaponKind {
        match self {
            CharacterKind::Ranger => WeaponKind::Pistol,
            CharacterKind::Juggernaut => WeaponKind::Shotgun,
            CharacterKind::Oracle => WeaponKind::Orbit,
            CharacterKind::Arcanist => WeaponKind::Lightning,
            CharacterKind::Vanguard => WeaponKind::Aura,
            CharacterKind::Engineer => WeaponKind::Mine,
            CharacterKind::Chronomancer => WeaponKind::Boomerang,
        }
    }

    /// Бонусы персонажа поверх базовых и мета-статов.
    pub fn apply(self, stats: &mut Stats) {
        match self {
            CharacterKind::Ranger => {
                stats.move_speed += 14.0;
                stats.crit_chance += 0.02;
            }
            CharacterKind::Juggernaut => {
                stats.max_hp += 28.0;
                stats.armor += 2.0;
                stats.move_speed -= 10.0;
            }
            CharacterKind::Oracle => {
                // Орбиты требуют близкой дистанции: устойчивость и площадь
                // компенсируют риск ближнего боя, не превращая героя в танка.
                stats.might += 0.28;
                stats.regen += 1.35;
                stats.area += 0.22;
                stats.max_hp += 24.0;
            }
            CharacterKind::Arcanist => {
                stats.cooldown -= 0.10;
                stats.luck += 0.20;
                stats.max_hp -= 6.0;
            }
            CharacterKind::Vanguard => {
                // Аура должна наносить урон в гуще врагов; усиливаем её
                // выживаемость и убираем чрезмерный штраф к мобильности.
                stats.max_hp += 68.0;
                stats.armor += 3.0;
                stats.regen += 0.65;
                stats.might += 0.10;
                stats.move_speed -= 4.0;
            }
            CharacterKind::Engineer => {
                stats.area += 0.26;
                stats.magnet += 0.35;
                stats.regen += 0.60;
                stats.might += 0.08;
                stats.max_hp += 14.0;
                stats.move_speed -= 4.0;
            }
            CharacterKind::Chronomancer => {
                stats.cooldown -= 0.08;
                stats.move_speed += 8.0;
                stats.max_hp -= 8.0;
            }
        }
    }

    /// New heroes are earned through long-term milestones; the original trio stays open.
    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        match self {
            Self::Ranger | Self::Juggernaut | Self::Oracle => true,
            Self::Arcanist => meta.unlocked(Achievement::Wave10),
            Self::Vanguard => meta.unlocked(Achievement::FirstVictory),
            Self::Engineer => meta.unlocked(Achievement::RelicMaster),
            Self::Chronomancer => meta.unlocked(Achievement::BossSlayer),
        }
    }

    pub fn index(self) -> usize {
        match self {
            CharacterKind::Ranger => 0,
            CharacterKind::Juggernaut => 1,
            CharacterKind::Oracle => 2,
            CharacterKind::Arcanist => 3,
            CharacterKind::Vanguard => 4,
            CharacterKind::Engineer => 5,
            CharacterKind::Chronomancer => 6,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stats;

    #[test]
    fn each_character_has_a_distinct_starting_weapon() {
        let weapons: Vec<WeaponKind> = CharacterKind::ALL
            .into_iter()
            .map(|character| character.starting_weapon())
            .collect();
        assert_ne!(weapons[0], weapons[1]);
        assert_ne!(weapons[1], weapons[2]);
        assert_ne!(weapons[0], weapons[2]);
    }

    #[test]
    fn character_bonuses_reach_stats() {
        let mut ranger = Stats::default();
        CharacterKind::Ranger.apply(&mut ranger);
        let mut juggernaut = Stats::default();
        CharacterKind::Juggernaut.apply(&mut juggernaut);
        assert!(ranger.move_speed > juggernaut.move_speed);
        assert!(juggernaut.max_hp > ranger.max_hp);
        assert!(juggernaut.armor > ranger.armor);
    }

    #[test]
    fn close_range_characters_have_enough_sustain_to_commit() {
        let mut oracle = Stats::default();
        CharacterKind::Oracle.apply(&mut oracle);
        let mut vanguard = Stats::default();
        CharacterKind::Vanguard.apply(&mut vanguard);
        assert!(oracle.regen >= 0.8);
        assert!(oracle.area > 1.0);
        assert!(vanguard.max_hp >= 148.0);
        assert!(vanguard.armor >= 2.5);
        assert!(vanguard.move_speed >= 210.0);
    }

    #[test]
    fn every_character_keeps_viable_base_health_and_mobility() {
        for character in CharacterKind::ALL {
            let mut stats = Stats::default();
            character.apply(&mut stats);
            assert!(stats.max_hp >= 90.0, "{} health", character.name());
            assert!(stats.move_speed >= 200.0, "{} speed", character.name());
            assert!(stats.cooldown >= 0.8, "{} cooldown", character.name());
        }
    }
}
