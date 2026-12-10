//! Meta-прогрессия: золото за забеги, постоянные улучшения, рекорды, сохранение.
//!
//! Формат сохранения — маленький `key=value` текст: переживает правку руками и
//! обновления версий. Ключи остаются английскими для совместимости, отображаемые
//! названия — русские.

use std::fs;
use std::path::{Path, PathBuf};

use crate::game::Stats;

/// Восемь постоянных улучшений на титульном экране.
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
            MetaUpgrade::Might => "Мощь",
            MetaUpgrade::Armor => "Броня",
            MetaUpgrade::MaxHp => "Живучесть",
            MetaUpgrade::MoveSpeed => "Ловкость",
            MetaUpgrade::Greed => "Жадность",
            MetaUpgrade::Growth => "Рост",
            MetaUpgrade::Luck => "Удача",
            MetaUpgrade::Magnet => "Магнит",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            MetaUpgrade::Might => "+5% урона за уровень",
            MetaUpgrade::Armor => "+1 брони за уровень",
            MetaUpgrade::MaxHp => "+15 HP за уровень",
            MetaUpgrade::MoveSpeed => "+6 скорости за уровень",
            MetaUpgrade::Greed => "+10% золота за уровень",
            MetaUpgrade::Growth => "+8% опыта за уровень",
            MetaUpgrade::Luck => "+8% удачи за уровень",
            MetaUpgrade::Magnet => "+15% радиуса сбора за уровень",
        }
    }

    /// Цена следующего уровня.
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

/// Лучший результат и общее число забегов.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Records {
    pub best_wave: u32,
    pub best_kills: u32,
    pub best_seconds: u32,
    pub best_level: u32,
    pub best_gold: u64,
    pub runs: u32,
}

impl Records {
    /// Учесть новый забег; возвращает `true`, если побит хоть один рекорд.
    pub fn consider(&mut self, wave: u32, kills: u32, seconds: u32, level: u32, gold: u64) -> bool {
        self.runs += 1;
        let mut improved = false;
        if wave > self.best_wave {
            self.best_wave = wave;
            improved = true;
        }
        if kills > self.best_kills {
            self.best_kills = kills;
            improved = true;
        }
        if seconds > self.best_seconds {
            self.best_seconds = seconds;
            improved = true;
        }
        if level > self.best_level {
            self.best_level = level;
            improved = true;
        }
        if gold > self.best_gold {
            self.best_gold = gold;
            improved = true;
        }
        improved
    }
}

/// Состояние между забегами.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MetaProgress {
    pub gold: u64,
    pub levels: [u32; 8],
    pub records: Records,
    /// Последняя выбранная сложность (индекс в `Difficulty::ALL`).
    pub difficulty: u8,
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

    /// Купить уровень; возвращает сообщение об ошибке, если нельзя.
    pub fn buy(&mut self, upgrade: MetaUpgrade) -> Result<(), String> {
        let Some(cost) = self.next_cost(upgrade) else {
            return Err(format!("{} уже максимальна", upgrade.name()));
        };
        if self.gold < cost {
            return Err(format!("нужно {cost} золота, есть {}", self.gold));
        }
        self.gold -= cost;
        self.levels[upgrade.index()] += 1;
        Ok(())
    }

    /// Применить все купленные уровни к статам нового персонажа.
    pub fn apply(&self, stats: &mut Stats) {
        for upgrade in MetaUpgrade::ALL {
            upgrade.apply(self.level(upgrade), stats);
        }
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("gold={}\n", self.gold);
        text.push_str(&format!("difficulty={}\n", self.difficulty));
        for upgrade in MetaUpgrade::ALL {
            text.push_str(&format!("{}={}\n", upgrade.key(), self.level(upgrade)));
        }
        text.push_str(&format!("runs={}\n", self.records.runs));
        text.push_str(&format!("best_wave={}\n", self.records.best_wave));
        text.push_str(&format!("best_kills={}\n", self.records.best_kills));
        text.push_str(&format!("best_seconds={}\n", self.records.best_seconds));
        text.push_str(&format!("best_level={}\n", self.records.best_level));
        text.push_str(&format!("best_gold={}\n", self.records.best_gold));
        text
    }

    pub fn from_text(text: &str) -> MetaProgress {
        let mut progress = MetaProgress::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "gold" => progress.gold = value.parse().unwrap_or(0),
                "difficulty" => progress.difficulty = value.parse().unwrap_or(0).min(2),
                "runs" => progress.records.runs = value.parse().unwrap_or(0),
                "best_wave" => progress.records.best_wave = value.parse().unwrap_or(0),
                "best_kills" => progress.records.best_kills = value.parse().unwrap_or(0),
                "best_seconds" => progress.records.best_seconds = value.parse().unwrap_or(0),
                "best_level" => progress.records.best_level = value.parse().unwrap_or(0),
                "best_gold" => progress.records.best_gold = value.parse().unwrap_or(0),
                other => {
                    if let Some(upgrade) = MetaUpgrade::from_key(other) {
                        progress.levels[upgrade.index()] =
                            value.parse().unwrap_or(0).min(MetaUpgrade::MAX_LEVEL);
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

    /// `%LOCALAPPDATA%\arena\save.txt`, если переменная окружения есть.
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
            ..Default::default()
        };
        assert_eq!(progress.next_cost(MetaUpgrade::Might), Some(30));
        progress.buy(MetaUpgrade::Might).unwrap();
        assert_eq!(progress.gold, 0);
        assert_eq!(progress.level(MetaUpgrade::Might), 1);
        assert!(
            progress.buy(MetaUpgrade::Might).is_err(),
            "золота больше нет"
        );
    }

    #[test]
    fn upgrades_stop_at_max_level() {
        let mut progress = MetaProgress {
            gold: u64::MAX,
            ..Default::default()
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
        let mut progress = MetaProgress::default();
        progress.levels[MetaUpgrade::Might.index()] = 3;
        progress.levels[MetaUpgrade::Armor.index()] = 2;
        let mut stats = Stats::default();
        progress.apply(&mut stats);
        assert!((stats.might - 1.15).abs() < 1e-6);
        assert!((stats.armor - 2.0).abs() < 1e-6);
    }

    #[test]
    fn records_track_the_best_run() {
        let mut records = Records::default();
        assert!(records.consider(3, 20, 50, 2, 10));
        assert!(!records.consider(2, 10, 40, 1, 5), "слабый забег");
        assert_eq!(records.best_wave, 3);
        assert_eq!(records.best_kills, 20);
        assert_eq!(records.runs, 2);
        assert!(records.consider(1, 1, 1, 1, 100), "рекорд по золоту");
        assert_eq!(records.best_gold, 100);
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

        let mut progress = MetaProgress {
            gold: 1234,
            levels: [1, 2, 3, 4, 5, 6, 7, 8],
            ..Default::default()
        };
        progress.difficulty = 2;
        progress.records.best_wave = 11;
        progress.records.runs = 4;
        progress.save(&path).unwrap();
        let loaded = MetaProgress::load(&path);
        assert_eq!(loaded, progress);

        let missing = MetaProgress::load(&dir.join("nope.txt"));
        assert_eq!(missing, MetaProgress::default());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn broken_text_is_tolerated() {
        let progress = MetaProgress::from_text("gold=99\nмусор\nmight=999\nunknown=5\n");
        assert_eq!(progress.gold, 99);
        assert_eq!(progress.level(MetaUpgrade::Might), MetaUpgrade::MAX_LEVEL);
    }
}
