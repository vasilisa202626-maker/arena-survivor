//! Уникальные особенности героев и награды за победу над боссом.
use crate::characters::CharacterKind;
use crate::game::Stats;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroTrait {
    pub name: &'static str,
    pub description: &'static str,
    pub boss_reward: &'static str,
    pub might: f32,
    pub armor: f32,
    pub regen: f32,
    pub move_speed: f32,
    pub area: f32,
    pub cooldown: f32,
    pub magnet: f32,
    pub crit_chance: f32,
    pub luck: f32,
}

impl HeroTrait {
    pub fn for_character(character: CharacterKind) -> Self {
        match character {
            CharacterKind::Ranger => Self {
                name: "Быстрый выстрел",
                description: "+4% крит. шанса и +10 скорости",
                boss_reward: "лечение на 20% максимального HP",
                might: 0.0,
                armor: 0.0,
                regen: 0.0,
                move_speed: 10.0,
                area: 0.0,
                cooldown: 0.0,
                magnet: 0.0,
                crit_chance: 0.04,
                luck: 0.0,
            },
            CharacterKind::Juggernaut => Self {
                name: "Несокрушимость",
                description: "+0,6 брони и +10 максимального HP",
                boss_reward: "+1,5 брони за босса",
                might: 0.0,
                armor: 0.6,
                regen: 0.0,
                move_speed: 0.0,
                area: 0.0,
                cooldown: 0.0,
                magnet: 0.0,
                crit_chance: 0.0,
                luck: 0.0,
            },
            CharacterKind::Oracle => Self {
                name: "Предвидение",
                description: "+6% площади и +0,2 регенерации",
                boss_reward: "+18 максимального HP и лечение на 18%",
                might: 0.0,
                armor: 0.0,
                regen: 0.2,
                move_speed: 0.0,
                area: 0.06,
                cooldown: 0.0,
                magnet: 0.0,
                crit_chance: 0.0,
                luck: 0.0,
            },
            CharacterKind::Arcanist => Self {
                name: "Резонанс",
                description: "-4% перезарядки и +6% удачи",
                boss_reward: "+25 золота за босса",
                might: 0.0,
                armor: 0.0,
                regen: 0.0,
                move_speed: 0.0,
                area: 0.0,
                cooldown: -0.04,
                magnet: 0.0,
                crit_chance: 0.0,
                luck: 0.06,
            },
            CharacterKind::Vanguard => Self {
                name: "Железный рубеж",
                description: "+0,5 брони и +0,12 регенерации",
                boss_reward: "+1 броня и лечение на 10%",
                might: 0.0,
                armor: 0.5,
                regen: 0.12,
                move_speed: 0.0,
                area: 0.0,
                cooldown: 0.0,
                magnet: 0.0,
                crit_chance: 0.0,
                luck: 0.0,
            },
            CharacterKind::Engineer => Self {
                name: "Сборщик трофеев",
                description: "+8% магнита и +6% площади",
                boss_reward: "+20% магнита за босса",
                might: 0.0,
                armor: 0.0,
                regen: 0.0,
                move_speed: 0.0,
                area: 0.06,
                cooldown: 0.0,
                magnet: 0.08,
                crit_chance: 0.0,
                luck: 0.0,
            },
            CharacterKind::Chronomancer => Self {
                name: "Петля времени",
                description: "-5% перезарядки и +4% крит. шанса",
                boss_reward: "-4% перезарядки за босса",
                might: 0.0,
                armor: 0.0,
                regen: 0.0,
                move_speed: 0.0,
                area: 0.0,
                cooldown: -0.05,
                magnet: 0.0,
                crit_chance: 0.04,
                luck: 0.0,
            },
        }
    }

    pub fn apply(self, stats: &mut Stats) {
        stats.might += self.might;
        stats.armor += self.armor;
        stats.regen += self.regen;
        stats.move_speed += self.move_speed;
        stats.area += self.area;
        stats.cooldown = (stats.cooldown + self.cooldown).clamp(0.40, 1.5);
        stats.magnet += self.magnet;
        stats.crit_chance = (stats.crit_chance + self.crit_chance).min(0.75);
        stats.luck += self.luck;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_heroes_have_distinct_named_traits_and_rewards() {
        let traits: Vec<_> = CharacterKind::ALL
            .into_iter()
            .map(HeroTrait::for_character)
            .collect();
        for (index, item) in traits.iter().enumerate() {
            assert!(!item.name.is_empty());
            assert!(!item.description.is_empty());
            assert!(!item.boss_reward.is_empty());
            assert!(!traits[index + 1..]
                .iter()
                .any(|other| other.name == item.name));
        }
    }
    #[test]
    fn trait_application_respects_critical_cap_and_cooldown_floor() {
        let mut stats = Stats {
            crit_chance: 0.74,
            cooldown: 0.41,
            ..Default::default()
        };
        HeroTrait::for_character(CharacterKind::Ranger).apply(&mut stats);
        assert_eq!(stats.crit_chance, 0.75);
        HeroTrait::for_character(CharacterKind::Arcanist).apply(&mut stats);
        assert!(stats.cooldown >= 0.40);
    }
}
