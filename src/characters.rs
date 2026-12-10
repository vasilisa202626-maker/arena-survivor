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
}

impl CharacterKind {
    pub const ALL: [CharacterKind; 6] = [
        CharacterKind::Ranger,
        CharacterKind::Juggernaut,
        CharacterKind::Oracle,
        CharacterKind::Arcanist,
        CharacterKind::Vanguard,
        CharacterKind::Engineer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "Рейнджер",
            CharacterKind::Juggernaut => "Джаггернаут",
            CharacterKind::Oracle => "Оракул",
            CharacterKind::Arcanist => "Арканист",
            CharacterKind::Vanguard => "Авангард",
            CharacterKind::Engineer => "Инженер",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "быстрые ноги и пистолет",
            CharacterKind::Juggernaut => "тяжёлая броня, дробовик",
            CharacterKind::Oracle => "хрупкий маг с орбитами",
            CharacterKind::Arcanist => "молнии, удача и контроль",
            CharacterKind::Vanguard => "непробиваемая линия обороны",
            CharacterKind::Engineer => "мины, площадь и сбор ресурсов",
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
        }
    }

    /// Бонусы персонажа поверх базовых и мета-статов.
    pub fn apply(self, stats: &mut Stats) {
        match self {
            CharacterKind::Ranger => {
                stats.move_speed += 18.0;
                stats.crit_chance += 0.03;
            }
            CharacterKind::Juggernaut => {
                stats.max_hp += 30.0;
                stats.armor += 2.0;
                stats.move_speed -= 12.0;
            }
            CharacterKind::Oracle => {
                stats.might += 0.15;
                stats.regen += 0.5;
                stats.max_hp -= 10.0;
            }
            CharacterKind::Arcanist => {
                stats.cooldown -= 0.08;
                stats.luck += 0.18;
                stats.max_hp -= 12.0;
            }
            CharacterKind::Vanguard => {
                stats.max_hp += 42.0;
                stats.armor += 2.0;
                stats.move_speed -= 22.0;
                stats.might -= 0.05;
            }
            CharacterKind::Engineer => {
                stats.area += 0.18;
                stats.magnet += 0.25;
                stats.move_speed -= 8.0;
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
}
