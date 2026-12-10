//! Meta progression: gold earned in runs, permanent upgrades, save file.
//!
//! The genre standard (Vampire Survivors, Brotato): a run ends, you keep the
//! gold, spend it on permanent upgrades, then start stronger. The save file is
//! a tiny `key=value` text so it survives hand editing and version bumps.

use std::fs;
use std::path::{Path, PathBuf};

use crate::game::Stats;

/// The eight permanent upgrades available on the title screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaUpgrade {
    Might,
    Armor,
    MaxHp,
    MoveSpeed,
    Greed,
    Growth,
    Luck,
    Magnet,
}

impl MetaUpgrade {
    pub const ALL: [MetaUpgrade; 8] = [
        MetaUpgrade::Might,
        MetaUpgrade::Armor,
        MetaUpgrade::MaxHp,
        MetaUpgrade::MoveSpeed,
        MetaUpgrade::Greed,
        MetaUpgrade::Growth,
        MetaUpgrade::Luck,
        MetaUpgrade::Magnet,
    ];

    pub const MAX_LEVEL: u32 = 10;

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "Might",
            MetaUpgrade::Armor => "Armor",
            MetaUpgrade::MaxHp => "Vitality",
            MetaUpgrade::MoveSpeed => "Agility",
            MetaUpgrade::Greed => "Greed",
            MetaUpgrade::Growth => "Growth",
            MetaUpgrade::Luck => "Luck",
            MetaUpgrade::Magnet => "Magnet",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "+5% damage per level",
            MetaUpgrade::Armor => "+1 armor per level",
            MetaUpgrade::MaxHp => "+15 max HP per level",
            MetaUpgrade::MoveSpeed => "+6 move speed per level",
            MetaUpgrade::Greed => "+10% gold per level",
            MetaUpgrade::Growth => "+8% experience per level",
            MetaUpgrade::Luck => "+8% luck per level",
            MetaUpgrade::Magnet => "+15% pickup radius per level",
        }
    }

    /// Price of the next level.
    pub fn cost(self, current_level: u32) -> u64 {
        30 + current_level as u64 * 25
    }

    pub fn apply(self, level: u32, stats: &mut Stats) {
        let level = level as f32;
        match self {
            MetaUpgrade::Might => stats.might += 0.05 * level,
            MetaUpgrade::Armor => stats.armor += level,
            MetaUpgrade::MaxHp => stats.max_hp += 15.0 * level,
            MetaUpgrade::MoveSpeed => stats.move_speed += 6.0 * level,
            MetaUpgrade::Greed => stats.greed += 0.10 * level,
            MetaUpgrade::Growth => stats.growth += 0.08 * level,
            MetaUpgrade::Luck => stats.luck += 0.08 * level,
            MetaUpgrade::Magnet => stats.magnet += 0.15 * level,
        }
    }

    fn key(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "might",
            MetaUpgrade::Armor => "armor",
            MetaUpgrade::MaxHp => "vitality",
            MetaUpgrade::MoveSpeed => "agility",
            MetaUpgrade::Greed => "greed",
            MetaUpgrade::Growth => "growth",
            MetaUpgrade::Luck => "luck",
            MetaUpgrade::Magnet => "magnet",
        }
    }

    fn from_key(key: &str) -> Option<MetaUpgrade> {
        MetaUpgrade::ALL
            .into_iter()
            .find(|upgrade| upgrade.key() == key)
    }
}

/// Persistent state between runs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MetaProgress {
    pub gold: u64,
    pub levels: [u32; 8],
}

impl MetaProgress {
    pub fn level(&self, upgrade: MetaUpgrade) -> u32 {
        self.levels[upgrade.index()]
    }

    pub fn maxed(&self, upgrade: MetaUpgrade) -> bool {
        self.level(upgrade) >= MetaUpgrade::MAX_LEVEL
    }

    pub fn next_cost(&self, upgrade: MetaUpgrade) -> Option<u64> {
        if self.maxed(upgrade) {
            None
        } else {
            Some(upgrade.cost(self.level(upgrade)))
        }
    }

    /// Buy one level; returns an error message when not possible.
    pub fn buy(&mut self, upgrade: MetaUpgrade) -> Result<(), String> {
        let Some(cost) = self.next_cost(upgrade) else {
            return Err(format!("{} is already maxed", upgrade.name()));
        };
        if self.gold < cost {
            return Err(format!("need {cost} gold, have {}", self.gold));
        }
        self.gold -= cost;
        self.levels[upgrade.index()] += 1;
        Ok(())
    }

    /// Apply every purchased level to freshly created character stats.
    pub fn apply(&self, stats: &mut Stats) {
        for upgrade in MetaUpgrade::ALL {
            upgrade.apply(self.level(upgrade), stats);
        }
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("gold={}\n", self.gold);
        for upgrade in MetaUpgrade::ALL {
            text.push_str(&format!("{}={}\n", upgrade.key(), self.level(upgrade)));
        }
        text
    }

    pub fn from_text(text: &str) -> MetaProgress {
        let mut progress = MetaProgress::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim().parse::<u32>().unwrap_or(0);
            match key.trim() {
                "gold" => progress.gold = value as u64,
                other => {
                    if let Some(upgrade) = MetaUpgrade::from_key(other) {
                        progress.levels[upgrade.index()] = value.min(MetaUpgrade::MAX_LEVEL);
                    }
                }
            }
        }
        progress
    }

    pub fn load(path: &Path) -> MetaProgress {
        fs::read_to_string(path)
            .map(|text| MetaProgress::from_text(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.to_text())
    }

    /// `%LOCALAPPDATA%\arena\save.txt` when the variable exists.
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|base| PathBuf::from(base).join("arena").join("save.txt"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stats;

    #[test]
    fn buying_requires_gold_and_levels_up() {
        let mut progress = MetaProgress {
            gold: 30,
            levels: [0; 8],
        };
        assert_eq!(progress.next_cost(MetaUpgrade::Might), Some(30));
        progress.buy(MetaUpgrade::Might).unwrap();
        assert_eq!(progress.gold, 0);
        assert_eq!(progress.level(MetaUpgrade::Might), 1);
        assert!(progress.buy(MetaUpgrade::Might).is_err(), "no gold left");
    }

    #[test]
    fn upgrades_stop_at_max_level() {
        let mut progress = MetaProgress {
            gold: u64::MAX,
            levels: [0; 8],
        };
        for _ in 0..MetaUpgrade::MAX_LEVEL {
            progress.buy(MetaUpgrade::Armor).unwrap();
        }
        assert!(progress.maxed(MetaUpgrade::Armor));
        assert!(progress.next_cost(MetaUpgrade::Armor).is_none());
        assert!(progress.buy(MetaUpgrade::Armor).is_err());
    }

    #[test]
    fn levels_apply_to_stats() {
        let mut progress = MetaProgress {
            gold: 0,
            levels: [0; 8],
        };
        progress.levels[MetaUpgrade::Might.index()] = 3;
        progress.levels[MetaUpgrade::Armor.index()] = 2;
        let mut stats = Stats::default();
        progress.apply(&mut stats);
        assert!((stats.might - 1.15).abs() < 1e-6);
        assert!((stats.armor - 2.0).abs() < 1e-6);
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "arena-meta-test-{}-{:?}",
            std::process::id(),
            MetaUpgrade::Might as usize
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.txt");

        let progress = MetaProgress {
            gold: 1234,
            levels: [1, 2, 3, 4, 5, 6, 7, 8],
        };
        progress.save(&path).unwrap();
        let loaded = MetaProgress::load(&path);
        assert_eq!(loaded, progress);

        let missing = MetaProgress::load(&dir.join("nope.txt"));
        assert_eq!(missing, MetaProgress::default());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn broken_text_is_tolerated() {
        let progress = MetaProgress::from_text("gold=99\ngarbage line\nmight=999\nunknown=5\n");
        assert_eq!(progress.gold, 99);
        assert_eq!(progress.level(MetaUpgrade::Might), MetaUpgrade::MAX_LEVEL);
    }
}
