//! Wave-driven arena identities. Visual themes are deterministic and do not alter saves.

use crate::math::Rgba;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiomeKind {
    AshenFoundry,
    VerdantRift,
    FrozenSanctum,
    VoidCore,
}

#[derive(Debug, Clone, Copy)]
pub struct Biome {
    pub kind: BiomeKind,
    pub name: &'static str,
    pub grid: Rgba,
    pub border: Rgba,
    pub accent: Rgba,
    pub background: Rgba,
}

pub fn for_wave(wave: u32) -> Biome {
    let kind = match (wave.saturating_sub(1) / 4) % 4 {
        0 => BiomeKind::AshenFoundry,
        1 => BiomeKind::VerdantRift,
        2 => BiomeKind::FrozenSanctum,
        _ => BiomeKind::VoidCore,
    };
    match kind {
        BiomeKind::AshenFoundry => Biome {
            kind, name: "Пепельная кузня",
            grid: Rgba::rgb(42, 48, 61), border: Rgba::rgb(120, 74, 63),
            accent: Rgba::rgb(251, 146, 60), background: Rgba::rgb(8, 10, 16),
        },
        BiomeKind::VerdantRift => Biome {
            kind, name: "Зелёный разлом",
            grid: Rgba::rgb(34, 62, 58), border: Rgba::rgb(54, 130, 104),
            accent: Rgba::rgb(74, 222, 128), background: Rgba::rgb(5, 15, 15),
        },
        BiomeKind::FrozenSanctum => Biome {
            kind, name: "Ледяное святилище",
            grid: Rgba::rgb(42, 60, 82), border: Rgba::rgb(91, 150, 190),
            accent: Rgba::rgb(125, 211, 252), background: Rgba::rgb(6, 12, 22),
        },
        BiomeKind::VoidCore => Biome {
            kind, name: "Ядро пустоты",
            grid: Rgba::rgb(58, 42, 75), border: Rgba::rgb(130, 82, 160),
            accent: Rgba::rgb(192, 132, 252), background: Rgba::rgb(12, 6, 20),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biome_changes_every_four_waves_and_cycles() {
        assert_eq!(for_wave(1).kind, BiomeKind::AshenFoundry);
        assert_eq!(for_wave(5).kind, BiomeKind::VerdantRift);
        assert_eq!(for_wave(9).kind, BiomeKind::FrozenSanctum);
        assert_eq!(for_wave(13).kind, BiomeKind::VoidCore);
        assert_eq!(for_wave(17).kind, BiomeKind::AshenFoundry);
    }
}
