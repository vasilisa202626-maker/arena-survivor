//! Deterministic optional chamber challenges tied to realm transitions.
use crate::biomes::BiomeKind;
use crate::game::EnemyKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretRoom {
    pub name: &'static str,
    pub objective: &'static str,
    pub progress: u32,
    pub target: u32,
    pub reward: u64,
    pub active: bool,
    pub completed: bool,
}

impl SecretRoom {
    pub fn for_biome(biome: BiomeKind) -> Self {
        let (name, objective, target, reward) = match biome {
            BiomeKind::AshenFoundry => ("Тайная кузня", "Победите стражей кузни", 10, 90),
            BiomeKind::VerdantRift => ("Зелёное убежище", "Зачистите скрытое логово", 12, 100),
            BiomeKind::FrozenSanctum => ("Ледяная крипта", "Разбудите и победите стражей", 9, 95),
            BiomeKind::VoidCore => ("Комната разлома", "Стабилизируйте ядро", 14, 120),
            BiomeKind::SunkenArchive => {
                ("Затонувшая сокровищница", "Очистите архивный зал", 11, 115)
            }
            BiomeKind::CrimsonCitadel => ("Зал алой короны", "Победите охрану цитадели", 15, 140),
            BiomeKind::CrystalAbyss => ("Кристальный грот", "Разбейте стражей-кристаллов", 13, 125),
            BiomeKind::StormSpire => ("Зал громов", "Выдержите натиск бури", 14, 130),
            BiomeKind::ObsidianForge => ("Кузня обсидиана", "Закалите стражей кузни", 16, 150),
            BiomeKind::AstralVault => ("Хранилище звёзд", "Соберите звёздные печати", 17, 160),
            BiomeKind::SolarBastion => ("Солнечный бастион", "Пробейте солнечную стражу", 18, 165),
            BiomeKind::AbyssalRift => ("Глубинный разлом", "Закройте разлом бездны", 19, 175),
            BiomeKind::AetherSpire => ("Эфирный шпиль", "Соберите эфирные печати", 20, 185),
            BiomeKind::CrimsonMarsh => ("Топь багровой луны", "Очистите топь", 21, 195),
            BiomeKind::RunicSanctuary => ("Рунический круг", "Активируйте руны", 22, 205),
            BiomeKind::StarlightGlade => ("Звёздная роща", "Зажгите звёзды", 23, 215),
            BiomeKind::ShadowCatacomb => ("Склеп теней", "Победите тени", 24, 225),
            BiomeKind::VenomHollow => ("Ядовитый грот", "Очистите яд", 25, 235),
            BiomeKind::IronCitadel => ("Железный зал", "Сокрушите стражу", 26, 245),
            BiomeKind::FrostPeak => ("Ледяная вершина", "Покорите пик", 27, 255),
            BiomeKind::ThunderPlateau => ("Громовой алтарь", "Выдержите грозу", 28, 265),
            BiomeKind::AstralNexus => ("Астральный узел", "Стабилизируйте нексус", 29, 280),
        };
        Self {
            name,
            objective,
            progress: 0,
            target,
            reward,
            active: true,
            completed: false,
        }
    }

    /// Regular enemies add one point, elites three, bosses six.
    pub fn register_kill(&mut self, kind: EnemyKind) -> bool {
        if !self.active || self.completed {
            return false;
        }
        let points = match kind {
            EnemyKind::Chaser
            | EnemyKind::Runner
            | EnemyKind::Tank
            | EnemyKind::EmberHound
            | EnemyKind::BriarGuard
            | EnemyKind::FrostWisp
            | EnemyKind::RiftStalker
            | EnemyKind::ArchiveSentinel
            | EnemyKind::CrimsonDuelist => 1,
            EnemyKind::Elite => 3,
            EnemyKind::Boss => 6,
        };
        self.progress = self.progress.saturating_add(points).min(self.target);
        if self.progress == self.target {
            self.completed = true;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_biomes_have_distinct_room_challenges() {
        let biomes = [
            BiomeKind::AshenFoundry,
            BiomeKind::VerdantRift,
            BiomeKind::FrozenSanctum,
            BiomeKind::VoidCore,
            BiomeKind::SunkenArchive,
            BiomeKind::CrimsonCitadel,
            BiomeKind::CrystalAbyss,
            BiomeKind::StormSpire,
        ];
        let rooms: Vec<_> = biomes.into_iter().map(SecretRoom::for_biome).collect();
        for (index, room) in rooms.iter().enumerate() {
            assert!(room.target >= 9 && room.reward >= 90);
            assert!(!rooms[index + 1..]
                .iter()
                .any(|other| other.name == room.name));
        }
    }

    #[test]
    fn room_completes_once_and_caps_progress() {
        let mut room = SecretRoom::for_biome(BiomeKind::AshenFoundry);
        let target = room.target;
        assert!(!room.register_kill(EnemyKind::Elite));
        let mut completions = 0;
        for _ in 0..10 {
            if room.register_kill(EnemyKind::Boss) {
                completions += 1;
            }
        }
        assert!(room.completed);
        assert_eq!(completions, 1);
        assert_eq!(room.progress, target);
        assert!(!room.register_kill(EnemyKind::Boss));
    }

    #[test]
    fn every_biome_has_a_distinct_secret_room() {
        use crate::biomes::for_wave;
        let mut names = Vec::new();
        for index in 0..22u32 {
            let biome = for_wave(1 + index * 4);
            let room = SecretRoom::for_biome(biome.kind);
            assert!(room.target >= 9);
            assert!(room.reward >= 90);
            names.push(room.name);
        }
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 22, "у всех биомов своя тайная комната");
    }
}
