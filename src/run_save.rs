//! Versioned, atomic run checkpoint format with conservative legacy migration.
//! The checkpoint captures deterministic progression state. Transient combat entities are
//! intentionally not persisted by this first layer; a full combat-state serializer is tracked.
use crate::characters::CharacterKind;
use crate::game::{Difficulty, PassiveKind, WeaponKind};

pub const RUN_SAVE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct RunCheckpoint {
    pub version: u32,
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    pub seed: u64,
    pub wave: u32,
    pub wave_timer: f32,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub elapsed: f32,
    pub kills: u32,
    pub earned_gold: u64,
    pub weapons: Vec<(WeaponKind, u32, bool)>,
    pub passives: Vec<(PassiveKind, u32)>,
}

impl RunCheckpoint {
    pub fn to_text(&self) -> String {
        let mut out = format!("run_version={}\ncharacter={}\ndifficulty={}\nseed={}\nwave={}\nwave_timer={}\nlevel={}\nxp={}\nxp_next={}\nhp={}\nmax_hp={}\nelapsed={}\nkills={}\nearned_gold={}\n",
            RUN_SAVE_VERSION, self.character.index(), self.difficulty.index(), self.seed, self.wave,
            self.wave_timer, self.level, self.xp, self.xp_next, self.hp, self.max_hp, self.elapsed,
            self.kills, self.earned_gold);
        for (kind, level, evolved) in &self.weapons {
            out.push_str(&format!("weapon={},{},{}\n", *kind as u8, level, u8::from(*evolved)));
        }
        for (kind, level) in &self.passives {
            out.push_str(&format!("passive={},{},\n", *kind as u8, level));
        }
        out
    }

    pub fn from_text(text: &str) -> Result<Self, String> {
        let mut fields = std::collections::BTreeMap::new();
        let mut weapons = Vec::new();
        let mut passives = Vec::new();
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "weapon" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() >= 3 {
                            let index: usize = parts[0].parse().map_err(|_| "Оружие: индекс")?;
                            let kind = *WeaponKind::ALL.get(index).ok_or("Оружие: неизвестный тип")?;
                            let level = parts[1].parse().map_err(|_| "Оружие: уровень")?;
                            let evolved = parts[2].parse::<u8>().unwrap_or(0) != 0;
                            weapons.push((kind, level, evolved));
                        }
                    }
                    "passive" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() >= 2 {
                            let index: usize = parts[0].parse().map_err(|_| "Пассивка: индекс")?;
                            let kind = *PassiveKind::ALL.get(index).ok_or("Пассивка: неизвестный тип")?;
                            let level = parts[1].parse().map_err(|_| "Пассивка: уровень")?;
                            passives.push((kind, level));
                        }
                    }
                    _ => { fields.insert(key, value); }
                }
            }
        }
        let number = |key: &'static str| -> Result<f32, String> {
            fields.get(key).ok_or_else(|| format!("Нет поля {key}"))?.parse().map_err(|_| format!("Некорректное поле {key}"))
        };
        let int = |key: &'static str| -> Result<u64, String> {
            fields.get(key).ok_or_else(|| format!("Нет поля {key}"))?.parse().map_err(|_| format!("Некорректное поле {key}"))
        };
        let version = int("run_version")? as u32;
        if version > RUN_SAVE_VERSION { return Err("Сохранение забега создано более новой версией".to_string()); }
        let char_index = int("character")? as usize;
        let character = *CharacterKind::ALL.get(char_index).ok_or("Неизвестный персонаж")?;
        let difficulty = Difficulty::from_index(int("difficulty")? as usize);
        Ok(Self {
            version, character, difficulty, seed:int("seed")?, wave:int("wave")? as u32,
            wave_timer:number("wave_timer")?, level:int("level")? as u32, xp:number("xp")?,
            xp_next:number("xp_next")?, hp:number("hp")?, max_hp:number("max_hp")?,
            elapsed:number("elapsed")?, kills:int("kills")? as u32, earned_gold:int("earned_gold")?,
            weapons, passives,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_roundtrip_preserves_build_and_progress() {
        let checkpoint = RunCheckpoint {
            version: RUN_SAVE_VERSION, character: CharacterKind::Ranger, difficulty: Difficulty::Cursed,
            seed: 99, wave: 7, wave_timer: 3.5, level: 8, xp: 12.0, xp_next: 45.0,
            hp: 72.0, max_hp: 110.0, elapsed: 123.0, kills: 77, earned_gold: 28,
            weapons: vec![(WeaponKind::Pistol, 5, true)], passives: vec![(PassiveKind::Might, 3)],
        };
        let restored = RunCheckpoint::from_text(&checkpoint.to_text()).unwrap();
        assert_eq!(restored, checkpoint);
    }
    #[test]
    fn unsupported_future_checkpoint_is_rejected() {
        let text = "run_version=99\ncharacter=0\ndifficulty=0\nseed=1\nwave=1\nwave_timer=1\nlevel=1\nxp=0\nxp_next=25\nhp=100\nmax_hp=100\nelapsed=0\nkills=0\nearned_gold=0\n";
        assert!(RunCheckpoint::from_text(text).is_err());
    }
}
