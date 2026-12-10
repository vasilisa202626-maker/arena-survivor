//! Playable characters: different starting weapons and stat leanings.

use crate::game::{Stats, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterKind {
    Ranger,
    Juggernaut,
    Oracle,
}

impl CharacterKind {
    pub const ALL: [CharacterKind; 3] = [
        CharacterKind::Ranger,
        CharacterKind::Juggernaut,
        CharacterKind::Oracle,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "Ranger",
            CharacterKind::Juggernaut => "Juggernaut",
            CharacterKind::Oracle => "Oracle",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "fast feet, reliable pistol",
            CharacterKind::Juggernaut => "heavy armour, close-range shotgun",
            CharacterKind::Oracle => "fragile caster with orbiting orbs",
        }
    }

    pub fn starting_weapon(self) -> WeaponKind {
        match self {
            CharacterKind::Ranger => WeaponKind::Pistol,
            CharacterKind::Juggernaut => WeaponKind::Shotgun,
            CharacterKind::Oracle => WeaponKind::Orbit,
        }
    }

    /// Stat tweaks applied on top of base and meta stats.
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
        }
    }

    pub fn index(self) -> usize {
        match self {
            CharacterKind::Ranger => 0,
            CharacterKind::Juggernaut => 1,
            CharacterKind::Oracle => 2,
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
