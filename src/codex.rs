//! Codex catalog views over the curated 7.4.0 content (24 biomes, 30 bosses, 48 relics, 40 gear).

use crate::biomes::{self, BiomeKind};
use crate::bosses::BossArchetype;
use crate::gear::GearKind;
use crate::meta::MetaProgress;
use crate::relics::RelicKind;
use crate::trials::RealmTrial;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexTab {
    Biomes,
    Bosses,
    Relics,
    Gear,
}

impl CodexTab {
    pub const ALL: [Self; 4] = [Self::Biomes, Self::Bosses, Self::Relics, Self::Gear];

    pub fn name(self) -> &'static str {
        match self {
            Self::Biomes => "Биомы (24)",
            Self::Bosses => "Боссы (30)",
            Self::Relics => "Реликвии (48)",
            Self::Gear => "Снаряжение (40)",
        }
    }

    pub fn total_count(self) -> usize {
        match self {
            Self::Biomes => BiomeKind::ALL.len(),
            Self::Bosses => BossArchetype::ALL.len(),
            Self::Relics => RelicKind::ALL.len(),
            Self::Gear => GearKind::ALL.len(),
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Biomes => 0,
            Self::Bosses => 1,
            Self::Relics => 2,
            Self::Gear => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexEntryView {
    pub title: &'static str,
    pub subtitle: String,
    pub detail: String,
    pub source: &'static str,
    pub discovered: bool,
}

pub fn entries_for_tab(tab: CodexTab, meta: &MetaProgress) -> Vec<CodexEntryView> {
    match tab {
        CodexTab::Biomes => BiomeKind::ALL
            .iter()
            .enumerate()
            .map(|(idx, &kind)| {
                let biome = biomes::for_wave((idx as u32) * 4 + 1);
                let (eff_name, eff_desc) = biome.effect_info();
                let guardian = BossArchetype::for_biome(kind).profile().name;
                let trial = RealmTrial::for_biome(kind).name;
                CodexEntryView {
                    title: biome.name,
                    subtitle: format!("Опасность: {eff_name} | Страж: {guardian}"),
                    detail: format!("{eff_desc}. Испытание: {trial}"),
                    source: "Волны арены (смена каждые 4 волны)",
                    discovered: meta.is_biome_discovered(kind),
                }
            })
            .collect(),
        CodexTab::Bosses => BossArchetype::ALL
            .iter()
            .map(|&boss| {
                let p = boss.profile();
                let p1 = boss.phase_plan(1).attacks.len();
                let p2 = boss.phase_plan(2).attacks.len();
                let p3 = boss.phase_plan(3).attacks.len();
                CodexEntryView {
                    title: p.name,
                    subtitle: format!("{} | Механика: {}", p.title, p.mechanic.name()),
                    detail: format!(
                        "{}. Фазы: {}/{}/{} атак (пороги {}% / {}% HP)",
                        p.mechanic_hint,
                        p1,
                        p2,
                        p3,
                        (p.phase_two_at * 100.0) as u32,
                        (p.phase_three_at * 100.0) as u32,
                    ),
                    source: if matches!(
                        boss,
                        BossArchetype::EclipseMonarch | BossArchetype::AbyssalTwin
                    ) {
                        "Тайный босс (волны 24 / 30)"
                    } else {
                        "Босс-волна биома (каждая 3-я волна)"
                    },
                    discovered: meta.is_boss_discovered(boss),
                }
            })
            .collect(),
        CodexTab::Relics => RelicKind::ALL
            .iter()
            .enumerate()
            .map(|(idx, &relic)| {
                let rarity = match idx % 4 {
                    0 => "Обычная",
                    1 => "Редкая",
                    2 => "Эпическая",
                    _ => "Легендарная",
                };
                CodexEntryView {
                    title: relic.name(),
                    subtitle: format!("Редкость: {rarity}"),
                    detail: relic.description().to_string(),
                    source: "Сундуки боссов, магазин, испытания биомов",
                    discovered: meta.is_relic_discovered(relic),
                }
            })
            .collect(),
        CodexTab::Gear => GearKind::ALL
            .iter()
            .enumerate()
            .map(|(idx, &gear)| {
                let rarity = match idx % 4 {
                    0 => "Обычное",
                    1 => "Редкое",
                    2 => "Эпическое",
                    _ => "Легендарное",
                };
                CodexEntryView {
                    title: gear.name(),
                    subtitle: format!("Категория: {rarity}"),
                    detail: gear.description().to_string(),
                    source: "Элитные враги, боссы, тайные комнаты",
                    discovered: meta.is_gear_discovered(gear),
                }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_covers_all_curated_entities() {
        let meta = MetaProgress::default();
        assert_eq!(entries_for_tab(CodexTab::Biomes, &meta).len(), 24);
        assert_eq!(entries_for_tab(CodexTab::Bosses, &meta).len(), 30);
        assert_eq!(entries_for_tab(CodexTab::Relics, &meta).len(), 48);
        assert_eq!(entries_for_tab(CodexTab::Gear, &meta).len(), 40);
        for tab in CodexTab::ALL {
            for entry in entries_for_tab(tab, &meta) {
                assert!(!entry.title.is_empty());
                assert!(!entry.subtitle.is_empty());
                assert!(!entry.detail.is_empty());
                assert!(!entry.source.is_empty());
                assert!(!entry.discovered);
            }
        }
    }

    #[test]
    fn codex_discovery_persists_and_keeps_legacy_saves_compatible() {
        let mut meta = MetaProgress::default();
        meta.discover_biome(BiomeKind::AshenFoundry);
        meta.discover_biome(BiomeKind::DuskHollow);
        meta.discover_boss(BossArchetype::Warden);
        meta.discover_boss(BossArchetype::AbyssalTwin);
        meta.discover_relic(RelicKind::ALL[0]);
        meta.discover_relic(RelicKind::ALL[47]);
        meta.discover_gear(GearKind::ALL[0]);
        meta.discover_gear(GearKind::ALL[39]);

        assert_eq!(meta.codex_counts(), (2, 2, 2, 2));
        let serialized = meta.to_text();
        let parsed = MetaProgress::from_text(&serialized);
        assert_eq!(parsed.codex_counts(), (2, 2, 2, 2));
        assert!(parsed.is_biome_discovered(BiomeKind::AshenFoundry));
        assert!(parsed.is_boss_discovered(BossArchetype::AbyssalTwin));
        assert!(parsed.is_relic_discovered(RelicKind::ALL[47]));
        assert!(parsed.is_gear_discovered(GearKind::ALL[39]));

        // Legacy 7.3.0 meta.sav without codex_* keys loads cleanly.
        let legacy = "save_version=2\ngold=250\ndifficulty=1\nruns=4\nbest_wave=12\n";
        let legacy_parsed = MetaProgress::from_text(legacy);
        assert_eq!(legacy_parsed.gold, 250);
        assert_eq!(legacy_parsed.codex_counts(), (0, 0, 0, 0));
        assert!(!legacy_parsed.tutorial_seen);
    }

    #[test]
    fn codex_tabs_have_distinct_names_and_matching_totals() {
        assert_eq!(CodexTab::ALL.len(), 4);
        assert_eq!(CodexTab::Biomes.total_count(), 24);
        assert_eq!(CodexTab::Bosses.total_count(), 30);
        assert_eq!(CodexTab::Relics.total_count(), 48);
        assert_eq!(CodexTab::Gear.total_count(), 40);
    }

    #[test]
    fn codex_biomes_include_guardian_and_trial_names() {
        let meta = MetaProgress::default();
        let entries = entries_for_tab(CodexTab::Biomes, &meta);
        assert!(entries[0].subtitle.contains("Страж:"));
        assert!(entries[0].detail.contains("Испытание:"));
    }

    #[test]
    fn codex_bosses_mark_secret_bosses_separately() {
        let meta = MetaProgress::default();
        let entries = entries_for_tab(CodexTab::Bosses, &meta);
        let secret_count = entries
            .iter()
            .filter(|e| e.source.contains("Тайный босс"))
            .count();
        assert_eq!(secret_count, 2);
    }

    #[test]
    fn codex_relics_and_gear_have_unique_titles() {
        let meta = MetaProgress::default();
        let mut r_titles = std::collections::HashSet::new();
        for e in entries_for_tab(CodexTab::Relics, &meta) {
            assert!(r_titles.insert(e.title));
        }
        let mut g_titles = std::collections::HashSet::new();
        for e in entries_for_tab(CodexTab::Gear, &meta) {
            assert!(g_titles.insert(e.title));
        }
    }

    #[test]
    fn codex_discovery_is_idempotent() {
        let mut meta = MetaProgress::default();
        meta.discover_biome(BiomeKind::AshenFoundry);
        meta.discover_biome(BiomeKind::AshenFoundry);
        assert_eq!(meta.codex_counts().0, 1);
    }

    #[test]
    fn codex_counts_ignore_out_of_range_bits() {
        let meta = MetaProgress {
            codex_biomes: u32::MAX,
            codex_bosses: u32::MAX,
            codex_relics: u64::MAX,
            codex_gear: u64::MAX,
            ..MetaProgress::default()
        };
        assert_eq!(meta.codex_counts(), (24, 30, 48, 40));
    }
}
