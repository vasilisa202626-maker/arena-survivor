//! Профиль игрока: агрегирует мета-прогресс в данные для экрана профиля.
//!
//! Модуль намеренно не знает про рендер: сюда попадает только `MetaProgress`,
//! а отрисовка — в `main.rs`. Так логику можно тестировать headless.

use crate::characters::CharacterKind;
use crate::meta::{Achievement, MetaProgress, MetaUpgrade};

/// Названия постоянных трофеев тайных боссов.
pub const TROPHY_NAMES: [&str; 2] = ["Печать Монарха", "Сердце Близнецов"];

/// Сводка профиля для экрана «Профиль игрока».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProfileSummary {
    pub gold: u64,
    pub runs: u32,
    pub best_wave: u32,
    pub best_kills: u32,
    pub best_level: u32,
    pub best_seconds: u32,
    pub achievements: u32,
    pub achievements_total: u32,
    pub trophies: u32,
    pub trophy_mask: u8,
    pub upgrades: u32,
    pub upgrades_total: u32,
    pub heroes: u32,
    pub heroes_total: u32,
    pub weapon_levels: u32,
    pub weapon_total: u32,
    pub best_daily_wave: u32,
    pub daily_streak: u32,
    pub biomes_reached: u32,
}

impl ProfileSummary {
    pub fn from_meta(meta: &MetaProgress) -> Self {
        let achievements = meta.unlocked_count() as u32;
        let achievements_total = Achievement::ALL.len() as u32;
        let upgrades = meta.levels.iter().sum::<u32>();
        let upgrades_total = MetaUpgrade::ALL.len() as u32 * MetaUpgrade::MAX_LEVEL;
        let heroes = CharacterKind::ALL
            .iter()
            .filter(|character| character.is_unlocked(meta))
            .count() as u32;
        let weapon_levels = meta
            .weapon_levels
            .iter()
            .map(|level| *level as u32)
            .sum::<u32>();
        let weapon_total =
            crate::game::WeaponKind::ALL.len() as u32 * crate::meta::WEAPON_MAX_LEVEL as u32;
        Self {
            gold: meta.gold,
            runs: meta.records.runs,
            best_wave: meta.records.best_wave,
            best_kills: meta.records.best_kills,
            best_level: meta.records.best_level,
            best_seconds: meta.records.best_seconds,
            achievements,
            achievements_total,
            trophies: (meta.secret_boss_mask & 0b11).count_ones(),
            trophy_mask: meta.secret_boss_mask & 0b11,
            upgrades,
            upgrades_total,
            heroes,
            heroes_total: CharacterKind::ALL.len() as u32,
            weapon_levels,
            weapon_total,
            best_daily_wave: meta.best_daily_wave,
            daily_streak: meta.daily_streak,
            biomes_reached: ((meta.records.best_wave.saturating_sub(1) / 4) + 1).min(142),
        }
    }

    /// Процент открытых достижений (0–100).
    pub fn achievement_percent(&self) -> u32 {
        percent(self.achievements, self.achievements_total)
    }

    /// Процент прокачки мастерской (0–100).
    pub fn upgrade_percent(&self) -> u32 {
        percent(self.upgrades, self.upgrades_total)
    }

    /// Процент прокачки арсенала (0–100).
    pub fn weapon_percent(&self) -> u32 {
        percent(self.weapon_levels, self.weapon_total)
    }

    pub fn has_trophy(&self, index: usize) -> bool {
        index < TROPHY_NAMES.len() && self.trophy_mask & (1 << index) != 0
    }

    /// Следующая цель для профиля: что игроку логично открыть дальше.
    pub fn next_goal(&self) -> String {
        if self.achievements < self.achievements_total {
            let remaining = self.achievements_total - self.achievements;
            return format!("достижения: осталось {remaining}");
        }
        if self.trophies < TROPHY_NAMES.len() as u32 {
            return "тайные боссы: оба трофея".to_string();
        }
        if self.weapon_levels < self.weapon_total {
            return "арсенал: прокачайте оружие в профиле".to_string();
        }
        if self.upgrades < self.upgrades_total {
            return "мастерская: максимальный уровень".to_string();
        }
        "все цели закрыты — попробуйте Кошмар".to_string()
    }
}

fn percent(part: u32, total: u32) -> u32 {
    if total == 0 {
        return 0;
    }
    ((part.min(total) as u64 * 100) / total as u64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::MetaProgress;

    #[test]
    fn empty_profile_has_zero_progress() {
        let summary = ProfileSummary::from_meta(&MetaProgress::default());
        assert_eq!(summary.gold, 0);
        assert_eq!(summary.runs, 0);
        assert_eq!(summary.achievements, 0);
        assert_eq!(summary.achievements_total, Achievement::ALL.len() as u32);
        assert_eq!(summary.heroes_total, CharacterKind::ALL.len() as u32);
        assert_eq!(summary.trophies, 0);
        assert_eq!(summary.weapon_levels, 0);
        assert!(summary.weapon_total > 0);
        assert_eq!(summary.achievement_percent(), 0);
        assert_eq!(summary.upgrade_percent(), 0);
    }

    #[test]
    fn profile_aggregates_meta_progress() {
        let mut meta = MetaProgress {
            gold: 480,
            ..Default::default()
        };
        meta.levels[0] = 3;
        meta.levels[1] = 2;
        meta.records.runs = 7;
        meta.records.best_wave = 12;
        meta.achievements[Achievement::FirstVictory.index()] = true;
        meta.achievements[Achievement::Wave10.index()] = true;
        meta.secret_boss_mask = 0b11;
        meta.weapon_levels[0] = 2;

        let summary = ProfileSummary::from_meta(&meta);
        assert_eq!(summary.gold, 480);
        assert_eq!(summary.runs, 7);
        assert_eq!(summary.best_wave, 12);
        assert_eq!(summary.achievements, 2);
        assert_eq!(summary.achievement_percent(), 2);
        assert_eq!(summary.upgrades, 5);
        assert_eq!(summary.trophies, 2);
        assert_eq!(summary.weapon_levels, 2);
        assert!(summary.has_trophy(0));
        assert!(summary.has_trophy(1));
        assert!(!summary.has_trophy(2));
        assert!(summary.heroes >= 3, "базовые герои открыты сразу");
    }

    #[test]
    fn next_goal_follows_progress() {
        let mut meta = MetaProgress::default();
        assert!(ProfileSummary::from_meta(&meta)
            .next_goal()
            .contains("достижения"));

        for achievement in Achievement::ALL {
            meta.achievements[achievement.index()] = true;
        }
        assert!(ProfileSummary::from_meta(&meta)
            .next_goal()
            .contains("тайные боссы"));

        meta.secret_boss_mask = 0b11;
        meta.levels.fill(MetaUpgrade::MAX_LEVEL);
        meta.weapon_levels.fill(crate::meta::WEAPON_MAX_LEVEL);
        assert!(ProfileSummary::from_meta(&meta)
            .next_goal()
            .contains("Кошмар"));
    }
}
