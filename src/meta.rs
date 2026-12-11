//! Meta-прогрессия: золото за забеги, постоянные улучшения, рекорды, сохранение.
//!
//! Формат сохранения — маленький `key=value` текст: переживает правку руками и
//! обновления версий. Ключи остаются английскими для совместимости, отображаемые
//! названия — русские.

use std::fs;
use std::path::{Path, PathBuf};

use crate::game::{Stats, WeaponKind};

/// Постоянные улучшения и экономика между волнами.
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
    ShopDiscount,
    RerollDiscount,
}

impl MetaUpgrade {
    pub const ALL: [MetaUpgrade; 10] = [
        MetaUpgrade::Might,
        MetaUpgrade::Armor,
        MetaUpgrade::MaxHp,
        MetaUpgrade::MoveSpeed,
        MetaUpgrade::Greed,
        MetaUpgrade::Growth,
        MetaUpgrade::Luck,
        MetaUpgrade::Magnet,
        MetaUpgrade::ShopDiscount,
        MetaUpgrade::RerollDiscount,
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
            MetaUpgrade::ShopDiscount => "Торговый талант",
            MetaUpgrade::RerollDiscount => "Переброс",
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
            MetaUpgrade::ShopDiscount => "-2% цены магазина за уровень",
            MetaUpgrade::RerollDiscount => "-3% цены переброса за уровень",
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
            MetaUpgrade::ShopDiscount => stats.shop_discount += 0.02 * level,
            MetaUpgrade::RerollDiscount => stats.reroll_discount += 0.03 * level,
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
            MetaUpgrade::ShopDiscount => "shop_discount",
            MetaUpgrade::RerollDiscount => "reroll_discount",
        }
    }

    fn from_key(key: &str) -> Option<MetaUpgrade> {
        MetaUpgrade::ALL
            .into_iter()
            .find(|upgrade| upgrade.key() == key)
    }
}

/// Достижения, которые открываются за забеги.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Achievement {
    FirstVictory,
    Wave10,
    Kills100,
    Kills500,
    Evolved,
    Rich,
    BossSlayer,
    RelicMaster,
    FirstFusion,
    FusionCollector,
    LegendaryFind,
    NightmareVictor,
    ApexHunter,
    VeteranTen,
    DailyHero,
    ArsenalMaster,
    MutatorChallenger,
    ChronoMaster,
    Wave20,
    RelicCollector,
    Wave25,
    Kills1000,
    BossMaster6,
    Rich1000,
}

impl Achievement {
    pub const ALL: [Achievement; 24] = [
        Achievement::FirstVictory,
        Achievement::Wave10,
        Achievement::Kills100,
        Achievement::Kills500,
        Achievement::Evolved,
        Achievement::Rich,
        Achievement::BossSlayer,
        Achievement::RelicMaster,
        Achievement::FirstFusion,
        Achievement::FusionCollector,
        Achievement::LegendaryFind,
        Achievement::NightmareVictor,
        Achievement::ApexHunter,
        Achievement::VeteranTen,
        Achievement::DailyHero,
        Achievement::ArsenalMaster,
        Achievement::MutatorChallenger,
        Achievement::ChronoMaster,
        Achievement::Wave20,
        Achievement::RelicCollector,
        Achievement::Wave25,
        Achievement::Kills1000,
        Achievement::BossMaster6,
        Achievement::Rich1000,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Achievement::FirstVictory => "Первая победа",
            Achievement::Wave10 => "До волны 10",
            Achievement::Kills100 => "100 убийств",
            Achievement::Kills500 => "500 убийств",
            Achievement::Evolved => "Первая эволюция",
            Achievement::Rich => "500 золота",
            Achievement::BossSlayer => "Охотник на боссов",
            Achievement::RelicMaster => "Коллекционер реликвий",
            Achievement::FirstFusion => "Слияние стихий",
            Achievement::FusionCollector => "Архитектор билдов",
            Achievement::LegendaryFind => "Легендарная добыча",
            Achievement::NightmareVictor => "Покоритель кошмара",
            Achievement::ApexHunter => "Вершина охоты",
            Achievement::VeteranTen => "Ветеран арены",
            Achievement::DailyHero => "Герой дня",
            Achievement::ArsenalMaster => "Мастер арсенала",
            Achievement::MutatorChallenger => "Исказитель правил",
            Achievement::ChronoMaster => "Властелин времени",
            Achievement::Wave20 => "До волны 20",
            Achievement::RelicCollector => "Хранитель реликвий",
            Achievement::Wave25 => "До волны 25",
            Achievement::Kills1000 => "1000 убийств",
            Achievement::BossMaster6 => "Повелитель боссов",
            Achievement::Rich1000 => "Золотой магнат",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Achievement::FirstVictory => "победите финального босса",
            Achievement::Wave10 => "дойдите до 10-й волны",
            Achievement::Kills100 => "убейте 100 врагов за забег",
            Achievement::Kills500 => "убейте 500 врагов за забег",
            Achievement::Evolved => "эволюционируйте оружие",
            Achievement::Rich => "накопите 500 золота",
            Achievement::BossSlayer => "победите трёх боссов за забег",
            Achievement::RelicMaster => "соберите три реликвии за забег",
            Achievement::FirstFusion => "соберите первую комбинированную эволюцию",
            Achievement::FusionCollector => "активируйте три разных слияния за забег",
            Achievement::LegendaryFind => "получите легендарную экипировку",
            Achievement::NightmareVictor => "победите финального босса на Кошмаре",
            Achievement::ApexHunter => "победите шесть боссов за один забег",
            Achievement::VeteranTen => "завершите десять забегов",
            Achievement::DailyHero => "пройдите 5 волн в ежедневном забеге",
            Achievement::ArsenalMaster => "улучшите любое оружие до 5-го уровня в кузнице",
            Achievement::MutatorChallenger => "победите с активным мутатором забега",
            Achievement::ChronoMaster => "дойдите до 15-й волны или победите за Хрономанта",
            Achievement::Wave20 => "дойдите до 20-й волны в любом режиме",
            Achievement::RelicCollector => "соберите 5 реликвий за один забег",
            Achievement::Wave25 => "дойдите до 25-й волны в бесконечном режиме",
            Achievement::Kills1000 => "уничтожьте 1000 врагов за один забег",
            Achievement::BossMaster6 => "победите 8 боссов за один забег",
            Achievement::Rich1000 => "накопите 1000 золота в казне",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Achievement::FirstVictory => "ach_victory",
            Achievement::Wave10 => "ach_wave10",
            Achievement::Kills100 => "ach_kills100",
            Achievement::Kills500 => "ach_kills500",
            Achievement::Evolved => "ach_evolved",
            Achievement::Rich => "ach_rich",
            Achievement::BossSlayer => "ach_boss_slayer",
            Achievement::RelicMaster => "ach_relic_master",
            Achievement::FirstFusion => "ach_first_fusion",
            Achievement::FusionCollector => "ach_fusion_collector",
            Achievement::LegendaryFind => "ach_legendary_find",
            Achievement::NightmareVictor => "ach_nightmare_victor",
            Achievement::ApexHunter => "ach_apex_hunter",
            Achievement::VeteranTen => "ach_veteran_ten",
            Achievement::DailyHero => "ach_daily_hero",
            Achievement::ArsenalMaster => "ach_arsenal_master",
            Achievement::MutatorChallenger => "ach_mutator_challenger",
            Achievement::ChronoMaster => "ach_chrono_master",
            Achievement::Wave20 => "ach_wave20",
            Achievement::RelicCollector => "ach_relic_collector",
            Achievement::Wave25 => "ach_wave25",
            Achievement::Kills1000 => "ach_kills1000",
            Achievement::BossMaster6 => "ach_boss_master8",
            Achievement::Rich1000 => "ach_rich1000",
        }
    }

    fn from_key(key: &str) -> Option<Achievement> {
        Achievement::ALL
            .into_iter()
            .find(|achievement| achievement.key() == key)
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
    pub levels: [u32; 10],
    pub records: Records,
    /// Последняя выбранная сложность (индекс в `Difficulty::ALL`).
    pub difficulty: u8,
    pub achievements: [bool; 24],
    /// Звук выключен игроком.
    pub muted: bool,
    /// Permanent trophies from the two hidden bosses (bits 0 and 1).
    pub secret_boss_mask: u8,
    /// Постоянное мастерство оружия (0..WEAPON_MAX_LEVEL).
    pub weapon_levels: [u8; 8],
    /// Накопленные убийства/фраги для глубины мастерства (опционально).
    pub weapon_kills: [u64; 8],
    /// UTC-день последнего полученного бонуса ежедневного забега.
    pub last_daily_day: u32,
    /// Лучшая волна в ежедневных забегах.
    pub best_daily_wave: u32,
    /// Серия последовательных побед в ежедневных забегах.
    pub daily_streak: u32,
}

/// Максимальный постоянный уровень мастерства оружия.
pub const WEAPON_MAX_LEVEL: u8 = 5;

/// Снимок эндшпиля для проверки эндшпильных достижений.
#[derive(Debug, Clone, Copy, Default)]
pub struct EndgameStats {
    pub victory: bool,
    pub wave: u32,
    pub mutator_active: bool,
    pub is_chronomancer: bool,
    pub relic_count: usize,
    pub kills: u32,
    pub boss_kills: u32,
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

    pub fn weapon_level(&self, kind: WeaponKind) -> u8 {
        self.weapon_levels[kind.index()]
    }

    /// Стоимость следующего уровня мастерства оружия (None — максимум).
    /// Накопленный боевой опыт (`weapon_kills`) снижает цену до 40%.
    pub fn weapon_upgrade_cost(&self, kind: WeaponKind) -> Option<u64> {
        let level = self.weapon_level(kind);
        if level >= WEAPON_MAX_LEVEL {
            None
        } else {
            let base = 120 + level as u64 * 180;
            let discount_pct = (self.weapon_kills[kind.index()] / 2).min(40);
            Some((base * (100 - discount_pct) / 100).max(1))
        }
    }

    /// Купить уровень мастерства оружия за золото профиля.
    pub fn upgrade_weapon(&mut self, kind: WeaponKind) -> Result<(), String> {
        let Some(cost) = self.weapon_upgrade_cost(kind) else {
            return Err(format!("{} уже максимального уровня", kind.name()));
        };
        if self.gold < cost {
            return Err(format!("нужно {cost} золота, есть {}", self.gold));
        }
        self.gold -= cost;
        self.weapon_levels[kind.index()] += 1;
        Ok(())
    }

    pub fn record_weapon_damage(&mut self, weapon_damage: &[f64; 8]) {
        for (index, dmg) in weapon_damage.iter().enumerate() {
            if *dmg > 0.0 {
                self.weapon_kills[index] =
                    self.weapon_kills[index].saturating_add((*dmg / 100.0) as u64);
            }
        }
    }

    pub fn complete_daily(&mut self, day_key: u32, wave: u32, victory: bool) -> u64 {
        self.best_daily_wave = self.best_daily_wave.max(wave);
        if victory && self.last_daily_day != day_key {
            self.daily_streak = if self.last_daily_day.saturating_add(1) == day_key {
                self.daily_streak.saturating_add(1)
            } else {
                1
            };
            self.last_daily_day = day_key;
            let streak_bonus = (self.daily_streak.saturating_sub(1).min(4) as u64) * 25;
            let bonus = 150 + streak_bonus;
            self.gold += bonus;
            bonus
        } else {
            0
        }
    }

    /// Применить все купленные уровни к статам нового персонажа.
    pub fn apply(&self, stats: &mut Stats) {
        for upgrade in MetaUpgrade::ALL {
            upgrade.apply(self.level(upgrade), stats);
        }
        let trophies = (self.secret_boss_mask & 0b11).count_ones() as f32;
        stats.might += trophies * 0.015;
        stats.luck += trophies * 0.015;
    }

    /// Persist newly earned hidden-boss trophies; returns the number of new ones.
    pub fn unlock_secret_bosses(&mut self, mask: u8) -> u32 {
        let before = self.secret_boss_mask & 0b11;
        self.secret_boss_mask |= mask & 0b11;
        (self.secret_boss_mask & 0b11 & !before).count_ones()
    }

    pub fn unlocked(&self, achievement: Achievement) -> bool {
        self.achievements[achievement.index()]
    }

    pub fn unlocked_count(&self) -> usize {
        self.achievements
            .iter()
            .filter(|unlocked| **unlocked)
            .count()
    }

    /// Проверить условия достижений; вернуть только новые.
    pub fn evaluate_achievements(
        &mut self,
        victory: bool,
        wave: u32,
        kills: u32,
        evolved: bool,
        boss_kills: u32,
        relic_count: usize,
    ) -> Vec<Achievement> {
        let conditions = [
            (Achievement::FirstVictory, victory),
            (Achievement::Wave10, wave >= 10),
            (Achievement::Kills100, kills >= 100),
            (Achievement::Kills500, kills >= 500),
            (Achievement::Evolved, evolved),
            (Achievement::Rich, self.gold >= 500),
            (Achievement::BossSlayer, boss_kills >= 3),
            (Achievement::RelicMaster, relic_count >= 3),
        ];
        let mut unlocked = Vec::new();
        for (achievement, reached) in conditions {
            if reached && !self.unlocked(achievement) {
                self.achievements[achievement.index()] = true;
                unlocked.push(achievement);
            }
        }
        unlocked
    }

    pub fn evaluate_endgame_achievements(&mut self, stats: &EndgameStats) -> Vec<Achievement> {
        let &EndgameStats {
            victory,
            wave,
            mutator_active,
            is_chronomancer,
            relic_count,
            kills,
            boss_kills,
        } = stats;
        let conditions = [
            (Achievement::MutatorChallenger, victory && mutator_active),
            (
                Achievement::ChronoMaster,
                wave >= 15 || (victory && is_chronomancer),
            ),
            (Achievement::Wave20, wave >= 20),
            (Achievement::RelicCollector, relic_count >= 5),
            (Achievement::Wave25, wave >= 25),
            (Achievement::Kills1000, kills >= 1000),
            (Achievement::BossMaster6, boss_kills >= 8),
            (Achievement::Rich1000, self.gold >= 1000),
        ];
        let mut unlocked = Vec::new();
        for (achievement, reached) in conditions {
            if reached && !self.unlocked(achievement) {
                self.achievements[achievement.index()] = true;
                unlocked.push(achievement);
            }
        }
        unlocked
    }

    pub fn evaluate_long_term_achievements(
        &mut self,
        victory: bool,
        difficulty: u8,
        boss_kills: u32,
        fusion_count: usize,
        legendary_gear: bool,
    ) -> Vec<Achievement> {
        let conditions = [
            (Achievement::FirstFusion, fusion_count >= 1),
            (Achievement::FusionCollector, fusion_count >= 3),
            (Achievement::LegendaryFind, legendary_gear),
            (Achievement::NightmareVictor, victory && difficulty == 2),
            (Achievement::ApexHunter, boss_kills >= 6),
            (Achievement::VeteranTen, self.records.runs >= 10),
            (Achievement::DailyHero, self.best_daily_wave >= 5),
            (
                Achievement::ArsenalMaster,
                self.weapon_levels
                    .iter()
                    .any(|&lvl| lvl >= WEAPON_MAX_LEVEL),
            ),
        ];
        let mut unlocked = Vec::new();
        for (achievement, reached) in conditions {
            if reached && !self.unlocked(achievement) {
                self.achievements[achievement.index()] = true;
                unlocked.push(achievement);
            }
        }
        unlocked
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("save_version=2\ngold={}\n", self.gold);
        text.push_str(&format!("difficulty={}\n", self.difficulty));
        text.push_str(&format!(
            "secret_boss_mask={}\n",
            self.secret_boss_mask & 0b11
        ));
        text.push_str(&format!("muted={}\n", u8::from(self.muted)));
        for upgrade in MetaUpgrade::ALL {
            text.push_str(&format!("{}={}\n", upgrade.key(), self.level(upgrade)));
        }
        for kind in WeaponKind::ALL {
            text.push_str(&format!(
                "weapon_{}={}\n",
                kind.index(),
                self.weapon_level(kind)
            ));
        }
        for achievement in Achievement::ALL {
            text.push_str(&format!(
                "{}={}\n",
                achievement.key(),
                u8::from(self.achievements[achievement.index()])
            ));
        }
        text.push_str(&format!("runs={}\n", self.records.runs));
        text.push_str(&format!("best_wave={}\n", self.records.best_wave));
        text.push_str(&format!("best_kills={}\n", self.records.best_kills));
        text.push_str(&format!("best_seconds={}\n", self.records.best_seconds));
        text.push_str(&format!("best_level={}\n", self.records.best_level));
        text.push_str(&format!("best_gold={}\n", self.records.best_gold));
        if self.last_daily_day > 0 {
            text.push_str(&format!("last_daily_day={}\n", self.last_daily_day));
        }
        if self.best_daily_wave > 0 {
            text.push_str(&format!("best_daily_wave={}\n", self.best_daily_wave));
        }
        if self.daily_streak > 0 {
            text.push_str(&format!("daily_streak={}\n", self.daily_streak));
        }
        for (index, kills) in self.weapon_kills.iter().enumerate() {
            if *kills > 0 {
                text.push_str(&format!("weapon_kills_{index}={kills}\n"));
            }
        }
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
                "secret_boss_mask" => {
                    progress.secret_boss_mask = value.parse::<u8>().unwrap_or(0) & 0b11
                }
                "muted" => progress.muted = value.parse::<u8>().unwrap_or(0) != 0,
                "runs" => progress.records.runs = value.parse().unwrap_or(0),
                "best_wave" => progress.records.best_wave = value.parse().unwrap_or(0),
                "best_kills" => progress.records.best_kills = value.parse().unwrap_or(0),
                "best_seconds" => progress.records.best_seconds = value.parse().unwrap_or(0),
                "best_level" => progress.records.best_level = value.parse().unwrap_or(0),
                "best_gold" => progress.records.best_gold = value.parse().unwrap_or(0),
                "last_daily_day" => progress.last_daily_day = value.parse().unwrap_or(0),
                "best_daily_wave" => progress.best_daily_wave = value.parse().unwrap_or(0),
                "daily_streak" => progress.daily_streak = value.parse().unwrap_or(0),
                other => {
                    if let Some(index) = other
                        .strip_prefix("weapon_kills_")
                        .and_then(|suffix| suffix.parse::<usize>().ok())
                    {
                        if index < WeaponKind::ALL.len() {
                            progress.weapon_kills[index] = value.parse().unwrap_or(0);
                        }
                    } else if let Some(index) = other
                        .strip_prefix("weapon_")
                        .and_then(|suffix| suffix.parse::<usize>().ok())
                    {
                        if index < WeaponKind::ALL.len() {
                            progress.weapon_levels[index] =
                                value.parse().unwrap_or(0).min(WEAPON_MAX_LEVEL);
                        }
                    } else if let Some(upgrade) = MetaUpgrade::from_key(other) {
                        progress.levels[upgrade.index()] =
                            value.parse().unwrap_or(0).min(MetaUpgrade::MAX_LEVEL);
                    } else if let Some(achievement) = Achievement::from_key(other) {
                        progress.achievements[achievement.index()] =
                            value.parse::<u8>().unwrap_or(0) != 0;
                    }
                }
            }
        }
        progress
    }

    pub fn load(path: &Path) -> MetaProgress {
        if let Ok(text) = fs::read_to_string(path) {
            if text.lines().any(|line| line.starts_with("gold=")) {
                return MetaProgress::from_text(&text);
            }
        }
        let backup = path.with_extension("txt.bak");
        fs::read_to_string(backup)
            .map(|text| MetaProgress::from_text(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        if path.exists() {
            let backup = path.with_extension("txt.bak");
            fs::copy(path, backup)?;
        }
        let temporary = path.with_extension("txt.tmp");
        fs::write(&temporary, self.to_text())?;
        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(temporary, path)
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
    fn secret_boss_trophies_persist_and_grant_bounded_mastery() {
        let mut progress = MetaProgress::default();
        assert_eq!(progress.unlock_secret_bosses(1), 1);
        assert_eq!(progress.unlock_secret_bosses(3), 1);
        assert_eq!(progress.unlock_secret_bosses(3), 0);
        let restored = MetaProgress::from_text(&progress.to_text());
        assert_eq!(restored.secret_boss_mask, 3);
        let mut stats = Stats::default();
        restored.apply(&mut stats);
        assert!((stats.might - 1.03).abs() < 1e-6);
        assert!((stats.luck - 1.03).abs() < 1e-6);
    }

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
    fn boss_and_relic_milestones_unlock_once() {
        let mut progress = MetaProgress::default();
        let unlocked = progress.evaluate_achievements(false, 8, 200, false, 3, 3);
        assert!(unlocked.contains(&Achievement::BossSlayer));
        assert!(unlocked.contains(&Achievement::RelicMaster));
        assert!(progress.unlocked(Achievement::BossSlayer));
        assert!(progress.unlocked(Achievement::RelicMaster));
    }

    #[test]
    fn long_term_milestones_unlock_once_and_keep_legacy_achievements() {
        let mut progress = MetaProgress {
            gold: 777,
            ..Default::default()
        };
        progress.achievements[Achievement::FirstVictory.index()] = true;
        progress.records.runs = 10;
        let unlocked = progress.evaluate_long_term_achievements(true, 2, 6, 3, true);
        assert_eq!(unlocked.len(), 6);
        assert!(progress.unlocked(Achievement::FirstVictory));
        assert!(progress.unlocked(Achievement::VeteranTen));
        let restored = MetaProgress::from_text(&progress.to_text());
        assert_eq!(restored.gold, 777);
        assert!(restored.unlocked(Achievement::FirstVictory));
        assert!(restored.unlocked(Achievement::LegendaryFind));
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
            levels: [1, 2, 3, 4, 5, 6, 7, 8, 2, 1],
            ..Default::default()
        };
        progress.difficulty = 2;
        progress.records.best_wave = 11;
        progress.records.runs = 4;
        progress.muted = true;
        progress.achievements[Achievement::Evolved.index()] = true;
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

    #[test]
    fn achievements_unlock_once() {
        let mut progress = MetaProgress::default();
        let unlocked = progress.evaluate_achievements(false, 10, 120, false, 0, 0);
        assert_eq!(unlocked.len(), 2, "волна 10 и 100 убийств");
        assert!(progress.unlocked(Achievement::Wave10));
        assert!(progress.unlocked(Achievement::Kills100));
        assert_eq!(progress.unlocked_count(), 2);

        let again = progress.evaluate_achievements(false, 10, 120, false, 0, 0);
        assert!(again.is_empty(), "повторно не выдаются");

        let evolved = progress.evaluate_achievements(true, 15, 600, true, 0, 0);
        assert_eq!(evolved.len(), 3, "победа, 500 убийств, эволюция");
        assert_eq!(progress.unlocked_count(), 5);
    }

    #[test]
    fn weapon_mastery_costs_and_caps() {
        let mut meta = MetaProgress::default();
        let kind = WeaponKind::Pistol;
        assert_eq!(meta.weapon_level(kind), 0);
        assert_eq!(meta.weapon_upgrade_cost(kind), Some(120));
        meta.gold = 10_000;
        meta.upgrade_weapon(kind).expect("первый уровень");
        assert_eq!(meta.weapon_level(kind), 1);
        assert_eq!(meta.weapon_upgrade_cost(kind), Some(300));
        for _ in 0..10 {
            let _ = meta.upgrade_weapon(kind);
        }
        assert_eq!(meta.weapon_level(kind), crate::meta::WEAPON_MAX_LEVEL);
        assert_eq!(meta.weapon_upgrade_cost(kind), None);
        assert!(meta.upgrade_weapon(kind).is_err());
    }

    #[test]
    fn weapon_mastery_is_saved_and_loaded() {
        let mut meta = MetaProgress {
            gold: 55,
            ..Default::default()
        };
        meta.weapon_levels[2] = 3;
        meta.weapon_levels[7] = 1;
        let restored = MetaProgress::from_text(&meta.to_text());
        assert_eq!(restored.weapon_levels[2], 3);
        assert_eq!(restored.weapon_levels[7], 1);
        assert_eq!(restored.gold, 55);
    }

    #[test]
    fn daily_streak_and_mastery_discount_work() {
        let mut meta = MetaProgress::default();
        assert_eq!(meta.complete_daily(20_000, 15, true), 150);
        assert_eq!(meta.daily_streak, 1);
        assert_eq!(meta.complete_daily(20_000, 15, true), 0);
        assert_eq!(meta.complete_daily(20_001, 15, true), 175);
        assert_eq!(meta.daily_streak, 2);

        meta.weapon_kills[0] = 80;
        assert_eq!(meta.weapon_upgrade_cost(WeaponKind::Pistol), Some(72));
    }
}
