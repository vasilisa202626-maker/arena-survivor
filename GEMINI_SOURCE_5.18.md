# Arena Survivor 5.18.0 — исходник для Gemini

Снимок: ветка main, коммит 9c9d3d8, тег v5.18.0.
Репозиторий: https://github.com/vasilisa202626-maker/arena-survivor
195 тестов (193 lib + 2 bin); fmt/clippy/release зелёные.

Этот файл — конкатенация ключевого исходника и документации. Ограничения проекта,
фокус ревью и формат ответа — в GEMINI_BRIEF_5.18.md.

---

## `Cargo.toml`

```toml
[package]
name = "arena"
version = "5.18.0"
edition = "2021"

[dependencies]
macroquad = { version = "0.4", features = ["audio"] }

```

---

## `src/arena_events.rs`

```rust
//! Deterministic arena events. Each wave gets one readable combat modifier.
//!
//! Events are derived from the wave number and biome, so they do not consume
//! simulation RNG and require no save-file migration.

use crate::biomes::BiomeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaEventKind {
    Ashfall,
    Overgrowth,
    Whiteout,
    VoidSurge,
    BloodTide,
    IronRain,
    EchoStorm,
    GoldenHunt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArenaEvent {
    pub kind: ArenaEventKind,
    pub name: &'static str,
    pub description: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub count: f32,
    pub tank_delta: f32,
    pub runner_delta: f32,
    pub elite_interval: f32,
}

impl ArenaEvent {
    pub fn profile(kind: ArenaEventKind) -> Self {
        let (name, description, hp, speed, damage, count, tank_delta, runner_delta, elite_interval) =
            match kind {
                ArenaEventKind::Ashfall => (
                    "ПЕПЕЛЬНЫЙ ШТОРМ",
                    "Больше врагов, повышенная стойкость",
                    1.08,
                    0.96,
                    1.05,
                    1.10,
                    0.04,
                    -0.02,
                    1.0,
                ),
                ArenaEventKind::Overgrowth => (
                    "БУЙНЫЙ РОСТ",
                    "Быстрые стаи, меньше бронированных врагов",
                    0.94,
                    1.12,
                    1.0,
                    1.12,
                    -0.04,
                    0.08,
                    1.0,
                ),
                ArenaEventKind::Whiteout => (
                    "БЕЛАЯ МГЛА",
                    "Медленные, но крепкие противники",
                    1.10,
                    0.88,
                    0.92,
                    0.96,
                    0.05,
                    -0.04,
                    1.08,
                ),
                ArenaEventKind::VoidSurge => (
                    "ВСПЛЕСК ПУСТОТЫ",
                    "Все противники опаснее",
                    1.08,
                    1.08,
                    1.08,
                    1.04,
                    0.0,
                    0.02,
                    0.92,
                ),
                ArenaEventKind::BloodTide => (
                    "КРОВАВЫЙ ПРИЛИВ",
                    "Быстрые и многочисленные стаи",
                    0.96,
                    1.14,
                    1.10,
                    1.18,
                    -0.03,
                    0.08,
                    0.88,
                ),
                ArenaEventKind::IronRain => (
                    "ЖЕЛЕЗНЫЙ ДОЖДЬ",
                    "Больше тяжёлых противников",
                    1.18,
                    0.92,
                    1.08,
                    0.96,
                    0.12,
                    -0.08,
                    1.05,
                ),
                ArenaEventKind::EchoStorm => (
                    "ЭХО-ШТОРМ",
                    "Увеличенная численность волн",
                    0.92,
                    1.05,
                    1.0,
                    1.20,
                    -0.02,
                    0.05,
                    0.90,
                ),
                ArenaEventKind::GoldenHunt => (
                    "ЗОЛОТАЯ ОХОТА",
                    "Элита появляется чаще",
                    1.0,
                    1.0,
                    0.95,
                    1.0,
                    0.0,
                    0.0,
                    0.68,
                ),
            };
        Self {
            kind,
            name,
            description,
            hp,
            speed,
            damage,
            count,
            tank_delta,
            runner_delta,
            elite_interval,
        }
    }
}

/// The event cycle is offset by biome so adjacent regions feel distinct.
pub fn for_wave(wave: u32, biome: BiomeKind) -> ArenaEvent {
    let biome_offset = match biome {
        BiomeKind::AshenFoundry => 0,
        BiomeKind::VerdantRift => 2,
        BiomeKind::FrozenSanctum => 4,
        BiomeKind::VoidCore => 6,
        BiomeKind::SunkenArchive => 1,
        BiomeKind::CrimsonCitadel => 5,
        BiomeKind::CrystalAbyss => 7,
        BiomeKind::StormSpire => 3,
    };
    let index = (wave.saturating_sub(1) as usize + biome_offset) % 8;
    let kind = match index {
        0 => ArenaEventKind::Ashfall,
        1 => ArenaEventKind::Overgrowth,
        2 => ArenaEventKind::Whiteout,
        3 => ArenaEventKind::VoidSurge,
        4 => ArenaEventKind::BloodTide,
        5 => ArenaEventKind::IronRain,
        6 => ArenaEventKind::EchoStorm,
        _ => ArenaEventKind::GoldenHunt,
    };
    ArenaEvent::profile(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_has_valid_combat_multipliers() {
        let kinds = [
            ArenaEventKind::Ashfall,
            ArenaEventKind::Overgrowth,
            ArenaEventKind::Whiteout,
            ArenaEventKind::VoidSurge,
            ArenaEventKind::BloodTide,
            ArenaEventKind::IronRain,
            ArenaEventKind::EchoStorm,
            ArenaEventKind::GoldenHunt,
        ];
        for kind in kinds {
            let event = ArenaEvent::profile(kind);
            assert!(event.hp > 0.0 && event.speed > 0.0 && event.damage > 0.0);
            assert!(event.count > 0.0 && event.elite_interval > 0.0);
            assert!(!event.name.is_empty() && !event.description.is_empty());
        }
    }

    #[test]
    fn event_selection_is_deterministic_and_covers_the_roster() {
        let first = BiomeKind::AshenFoundry;
        let kinds: Vec<_> = (1..=8).map(|wave| for_wave(wave, first).kind).collect();
        assert_eq!(kinds.len(), 8);
        for (index, kind) in kinds.iter().enumerate() {
            assert!(!kinds[index + 1..].contains(kind));
        }
        assert_eq!(for_wave(5, first).kind, for_wave(5, first).kind);
        assert_ne!(
            for_wave(1, first).kind,
            for_wave(1, BiomeKind::VerdantRift).kind
        );
    }

    #[test]
    fn modifiers_stay_inside_safe_bounds() {
        for kind in [
            ArenaEventKind::Ashfall,
            ArenaEventKind::Overgrowth,
            ArenaEventKind::Whiteout,
            ArenaEventKind::VoidSurge,
            ArenaEventKind::BloodTide,
            ArenaEventKind::IronRain,
            ArenaEventKind::EchoStorm,
            ArenaEventKind::GoldenHunt,
        ] {
            let event = ArenaEvent::profile(kind);
            assert!((0.85..=1.25).contains(&event.hp));
            assert!((0.85..=1.25).contains(&event.speed));
            assert!((0.85..=1.25).contains(&event.damage));
            assert!((0.85..=1.25).contains(&event.count));
            assert!((0.5..=1.2).contains(&event.elite_interval));
        }
    }
}

```

---

## `src/audio.rs`

```rust
//! Процедурный звук: WAV-данные синтезируются в рантайме, ассетов не нужно.
//!
//! Модуль зависит только от `std`: тесты проверяют формат WAV, длину, пики и
//! детерминированность. Загрузка в аудио-бэкенд macroquad живёт в бинарнике.

use std::f32::consts::TAU;

pub const SAMPLE_RATE: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    Sine,
    Square,
    Saw,
    Noise,
}

/// Один тон: свип частоты с огибающей и задержкой в миксе.
#[derive(Debug, Clone, Copy)]
pub struct Tone {
    pub start_freq: f32,
    pub end_freq: f32,
    pub duration: f32,
    pub volume: f32,
    pub waveform: Waveform,
    pub delay: f32,
}

impl Tone {
    pub fn new(
        start_freq: f32,
        end_freq: f32,
        duration: f32,
        volume: f32,
        waveform: Waveform,
    ) -> Tone {
        Tone {
            start_freq,
            end_freq,
            duration,
            volume,
            waveform,
            delay: 0.0,
        }
    }

    pub fn with_delay(mut self, delay: f32) -> Tone {
        self.delay = delay;
        self
    }
}

/// Смешивает тоны и возвращает готовый WAV-файл (PCM16, моно).
pub fn render(tones: &[Tone]) -> Vec<u8> {
    let total_seconds = tones
        .iter()
        .map(|tone| tone.delay + tone.duration)
        .fold(0.0f32, f32::max)
        .max(0.01);
    let sample_count = (total_seconds * SAMPLE_RATE as f32).ceil() as usize + 1;
    let mut mix = vec![0.0f32; sample_count];

    for tone in tones {
        render_tone(tone, &mut mix);
    }

    // Мягкое ограничение, чтобы всплески не клиппировали.
    let peak = mix.iter().fold(0.0f32, |acc, sample| acc.max(sample.abs()));
    if peak > 0.95 {
        let scale = 0.95 / peak;
        for sample in &mut mix {
            *sample *= scale;
        }
    }

    wav_from_samples(&mix)
}

fn render_tone(tone: &Tone, mix: &mut [f32]) {
    let start = (tone.delay * SAMPLE_RATE as f32) as usize;
    let length = (tone.duration * SAMPLE_RATE as f32) as usize;
    let mut noise_state = 0x2545_F491_4F6C_DD1Du64;
    for index in 0..length {
        let output = start + index;
        if output >= mix.len() {
            break;
        }
        let progress = index as f32 / tone.duration.max(1e-4) / SAMPLE_RATE as f32;
        let t = progress * tone.duration;
        let frequency = tone.start_freq + (tone.end_freq - tone.start_freq) * progress;
        let phase = TAU
            * (tone.start_freq * t
                + 0.5 * (tone.end_freq - tone.start_freq) * t * t / tone.duration.max(1e-4));
        noise_state ^= noise_state >> 12;
        noise_state ^= noise_state << 25;
        noise_state ^= noise_state >> 27;
        let noise =
            ((noise_state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / 8_388_608.0) - 1.0;
        let base = match tone.waveform {
            Waveform::Sine => (phase + frequency * 0.0).sin(),
            Waveform::Square => {
                if (phase).sin() >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            }
            Waveform::Saw => 2.0 * ((phase / TAU).fract()) - 1.0,
            Waveform::Noise => noise,
        };
        // Атака 3 мс и экспоненциальный спад.
        let attack = (index as f32 / (SAMPLE_RATE as f32 * 0.003)).min(1.0);
        let release = (-4.0 * progress).exp();
        mix[output] += base * attack * release * tone.volume;
    }
}

/// 16-битный PCM WAV, моно.
pub fn wav_from_samples(samples: &[f32]) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // моно
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let clamped = sample.clamp(-1.0, 1.0);
        out.extend_from_slice(&((clamped * 32_767.0) as i16).to_le_bytes());
    }
    out
}

// ------------------------------------------------------------------ звуки

/// Выстрел: короткий нисходящий бип.
pub fn shoot() -> Vec<u8> {
    render(&[Tone::new(880.0, 620.0, 0.06, 0.10, Waveform::Square)])
}

/// Попадание: короткий шумовой щелчок.
pub fn hit() -> Vec<u8> {
    render(&[
        Tone::new(300.0, 180.0, 0.04, 0.10, Waveform::Noise),
        Tone::new(600.0, 400.0, 0.03, 0.05, Waveform::Square),
    ])
}

/// Смерть врага.
pub fn kill() -> Vec<u8> {
    render(&[
        Tone::new(320.0, 120.0, 0.12, 0.14, Waveform::Saw),
        Tone::new(160.0, 80.0, 0.14, 0.10, Waveform::Noise),
    ])
}

/// Подбор гема опыта.
pub fn pickup() -> Vec<u8> {
    render(&[
        Tone::new(900.0, 900.0, 0.04, 0.05, Waveform::Sine),
        Tone::new(1350.0, 1350.0, 0.05, 0.04, Waveform::Sine).with_delay(0.035),
    ])
}

/// Монета.
pub fn coin() -> Vec<u8> {
    render(&[
        Tone::new(1_200.0, 1_200.0, 0.05, 0.06, Waveform::Square),
        Tone::new(1_800.0, 1_800.0, 0.06, 0.05, Waveform::Sine).with_delay(0.05),
    ])
}

/// Новый уровень: восходящее арпеджио.
pub fn level_up() -> Vec<u8> {
    render(&[
        Tone::new(523.0, 523.0, 0.12, 0.10, Waveform::Sine),
        Tone::new(659.0, 659.0, 0.12, 0.10, Waveform::Sine).with_delay(0.09),
        Tone::new(784.0, 784.0, 0.18, 0.11, Waveform::Sine).with_delay(0.18),
        Tone::new(1_046.0, 1_046.0, 0.22, 0.09, Waveform::Sine).with_delay(0.27),
    ])
}

/// Эволюция оружия: яркий аккорд.
pub fn evolve() -> Vec<u8> {
    render(&[
        Tone::new(523.0, 523.0, 0.30, 0.08, Waveform::Saw),
        Tone::new(659.0, 659.0, 0.30, 0.08, Waveform::Saw),
        Tone::new(784.0, 784.0, 0.34, 0.08, Waveform::Saw),
        Tone::new(1_046.0, 1_046.0, 0.40, 0.09, Waveform::Sine),
    ])
}

/// Игрок получил урон.
pub fn hurt() -> Vec<u8> {
    render(&[
        Tone::new(220.0, 90.0, 0.18, 0.16, Waveform::Saw),
        Tone::new(110.0, 70.0, 0.20, 0.10, Waveform::Square),
    ])
}

/// Появление босса: низкий рык.
pub fn boss() -> Vec<u8> {
    render(&[
        Tone::new(90.0, 55.0, 0.65, 0.18, Waveform::Saw),
        Tone::new(140.0, 70.0, 0.55, 0.10, Waveform::Noise),
    ])
}

/// Фаза 2 босса.
pub fn phase_two() -> Vec<u8> {
    render(&[
        Tone::new(330.0, 110.0, 0.45, 0.15, Waveform::Saw),
        Tone::new(160.0, 60.0, 0.55, 0.12, Waveform::Square),
    ])
}

/// Сундук.
pub fn chest() -> Vec<u8> {
    render(&[
        Tone::new(392.0, 392.0, 0.10, 0.09, Waveform::Square),
        Tone::new(523.0, 523.0, 0.10, 0.09, Waveform::Square).with_delay(0.08),
        Tone::new(784.0, 784.0, 0.20, 0.10, Waveform::Sine).with_delay(0.16),
    ])
}

/// Взрыв бомбы.
pub fn bomb() -> Vec<u8> {
    render(&[
        Tone::new(120.0, 40.0, 0.35, 0.20, Waveform::Noise),
        Tone::new(80.0, 30.0, 0.40, 0.15, Waveform::Saw),
    ])
}

/// Победа.
pub fn victory() -> Vec<u8> {
    render(&[
        Tone::new(523.0, 523.0, 0.18, 0.10, Waveform::Sine),
        Tone::new(659.0, 659.0, 0.18, 0.10, Waveform::Sine).with_delay(0.16),
        Tone::new(784.0, 784.0, 0.18, 0.10, Waveform::Sine).with_delay(0.32),
        Tone::new(1_046.0, 1_046.0, 0.45, 0.11, Waveform::Sine).with_delay(0.48),
    ])
}

/// Поражение.
pub fn game_over() -> Vec<u8> {
    render(&[
        Tone::new(392.0, 196.0, 0.55, 0.12, Waveform::Saw),
        Tone::new(196.0, 98.0, 0.65, 0.12, Waveform::Square).with_delay(0.12),
    ])
}

/// Реролл карточек.
pub fn reroll() -> Vec<u8> {
    render(&[
        Tone::new(700.0, 500.0, 0.07, 0.07, Waveform::Square),
        Tone::new(900.0, 650.0, 0.07, 0.06, Waveform::Square).with_delay(0.06),
    ])
}

/// Рывок.
pub fn dash() -> Vec<u8> {
    render(&[
        Tone::new(900.0, 380.0, 0.12, 0.08, Waveform::Noise),
        Tone::new(700.0, 300.0, 0.10, 0.05, Waveform::Sine),
    ])
}

/// Зацикленная фоновая музыка: простой чиптюн-луп на 8 тактов
/// (Am - F - C - G, бас + арпеджио + хэты). Длина кратна 8 долям,
/// начало и конец сэмпла — в нуле, чтобы петля была бесшовной.
pub fn music() -> Vec<u8> {
    let bpm = 104.0;
    let beat = 60.0 / bpm;
    // Аккорды: основной тон баса и ноты арпеджио.
    let chords: [(f32, [f32; 3]); 4] = [
        (110.0, [220.0, 261.63, 329.63]),  // Am
        (87.31, [174.61, 220.0, 261.63]),  // F
        (130.81, [261.63, 329.63, 392.0]), // C
        (98.0, [196.0, 246.94, 293.66]),   // G
    ];
    let tones_per_chord = 2.0 * 4.0; // 2 такта по 4 доли
    let total_beats = chords.len() as f32 * tones_per_chord;
    let mut tones: Vec<Tone> = Vec::new();

    for (chord_index, (bass, arp)) in chords.iter().enumerate() {
        let start = chord_index as f32 * tones_per_chord * beat;
        // Бас: четверти.
        for beat_index in 0..(tones_per_chord as usize) {
            let delay = start + beat_index as f32 * beat;
            tones.push(
                Tone::new(*bass, *bass, beat * 0.9, 0.10, Waveform::Square).with_delay(delay),
            );
        }
        // Арпеджио: восьмые.
        for step in 0..(tones_per_chord as usize * 2) {
            let note = arp[step % arp.len()];
            let delay = start + step as f32 * beat * 0.5;
            tones.push(
                Tone::new(note * 2.0, note * 2.0, beat * 0.42, 0.045, Waveform::Sine)
                    .with_delay(delay),
            );
        }
        // Хэты: шум на слабых долях.
        for step in 0..(tones_per_chord as usize * 2) {
            if step % 2 == 1 {
                let delay = start + step as f32 * beat * 0.5;
                tones.push(
                    Tone::new(6_000.0, 4_000.0, 0.03, 0.02, Waveform::Noise).with_delay(delay),
                );
            }
        }
    }

    let _ = total_beats;
    render(&tones)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_valid() {
        let bytes = render(&[Tone::new(440.0, 440.0, 0.1, 0.5, Waveform::Sine)]);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[12..16], b"fmt ");
        assert_eq!(&bytes[36..40], b"data");
        let data_len = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]) as usize;
        assert_eq!(data_len, bytes.len() - 44);
        assert_eq!(data_len % 2, 0, "16-битные сэмплы");
        let sample_rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
        assert_eq!(sample_rate, SAMPLE_RATE);
        let channels = u16::from_le_bytes([bytes[22], bytes[23]]);
        assert_eq!(channels, 1);
    }

    #[test]
    fn render_is_deterministic_and_in_range() {
        let tones = [
            Tone::new(200.0, 800.0, 0.2, 0.4, Waveform::Saw),
            Tone::new(300.0, 50.0, 0.3, 0.3, Waveform::Noise).with_delay(0.05),
        ];
        let first = render(&tones);
        let second = render(&tones);
        assert_eq!(first, second);

        let mut samples: Vec<i16> = Vec::new();
        let mut index = 44;
        while index + 1 < first.len() {
            samples.push(i16::from_le_bytes([first[index], first[index + 1]]));
            index += 2;
        }
        assert!(samples.iter().any(|sample| *sample != 0), "звук не тишина");
        assert!(samples.iter().all(|sample| *sample >= -32_767));
    }

    #[test]
    fn duration_matches_longest_tone() {
        let bytes = render(&[
            Tone::new(440.0, 440.0, 0.10, 0.3, Waveform::Sine),
            Tone::new(660.0, 660.0, 0.20, 0.3, Waveform::Sine).with_delay(0.1),
        ]);
        let seconds = (bytes.len() - 44) as f32 / 2.0 / SAMPLE_RATE as f32;
        assert!((seconds - 0.3).abs() < 0.02, "длительность {seconds}");
    }

    #[test]
    fn game_sounds_are_loaded_with_expected_headers() {
        for sound in [
            shoot(),
            hit(),
            kill(),
            pickup(),
            coin(),
            level_up(),
            evolve(),
            hurt(),
            boss(),
            phase_two(),
            chest(),
            bomb(),
            victory(),
            game_over(),
            dash(),
            reroll(),
            music(),
        ] {
            assert!(sound.len() > 44, "у звука есть сэмплы");
            assert_eq!(&sound[0..4], b"RIFF");
        }
    }

    #[test]
    fn music_loop_is_a_few_seconds_long_and_quiet() {
        let bytes = music();
        let seconds = (bytes.len() - 44) as f32 / 2.0 / SAMPLE_RATE as f32;
        assert!(
            (6.0..20.0).contains(&seconds),
            "музыкальный луп слишком короткий или длинный: {seconds}"
        );
        let mut samples: Vec<i16> = Vec::new();
        let mut index = 44;
        while index + 1 < bytes.len() {
            samples.push(i16::from_le_bytes([bytes[index], bytes[index + 1]]));
            index += 2;
        }
        let peak = samples.iter().map(|sample| sample.abs()).max().unwrap_or(0);
        assert!(peak > 0, "музыка не должна быть тишиной");
        assert!(peak <= 32_000);
    }
}

```

---

## `src/balance.rs`

```rust
//! Баланс-харнесс: прогоняет детерминированного бота ([`crate::bot::Bot`]) через
//! забеги и считает метрики. Только `std`, без окна и рендера.
//!
//! Результат прогона — функция от `(seed, character, difficulty, meta)`: никаких
//! `rand`, времени и порядка хеш-таблиц. Бинарник `balance` (`src/bin/balance.rs`)
//! — тонкая обёртка над этим модулем.

use crate::bot::{Bot, BotPolicy};
use crate::characters::CharacterKind;
use crate::game::{Difficulty, Game, State};
use crate::meta::MetaProgress;
use crate::rng::Rng;

/// Шаг симуляции — тот же, что в игре (60 Гц).
pub const STEP: f32 = 1.0 / 60.0;
/// Лимит симулируемого времени одного забега: 15 минут игры.
pub const MAX_SIM_SECONDS: f32 = 15.0 * 60.0;
/// Соль сида бота: у бота и у игры независимые потоки случайных чисел.
const BOT_SEED_SALT: u64 = 0xB075_EED5_A17C_0DE5;

/// Итог одного забега.
#[derive(Debug, Clone, PartialEq)]
pub struct RunReport {
    pub seed: u64,
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    /// Финальный босс убит.
    pub victory: bool,
    /// Номер последней достигнутой волны.
    pub waves: u32,
    pub kills: u32,
    /// Симулируемые секунды (экраны левелапа время не тратят).
    pub seconds: f32,
    pub level: u32,
    /// Золото, заработанное за забег.
    pub gold: u64,
    pub damage_dealt: f64,
    pub damage_taken: f64,
}

/// Агрегаты по серии забегов.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchReport {
    pub runs: Vec<RunReport>,
    pub win_rate: f32,
    pub mean_waves: f32,
    pub mean_seconds: f32,
    pub mean_kills: f32,
    pub mean_level: f32,
    pub mean_damage_dealt: f64,
    pub mean_damage_taken: f64,
}

impl BatchReport {
    /// Сколько забегов закончилось на каждой волне: `(волна, число забегов)`
    /// по возрастанию волны; волны без забегов пропущены.
    pub fn wave_histogram(&self) -> Vec<(u32, u32)> {
        let mut counts: Vec<(u32, u32)> = Vec::new();
        for run in &self.runs {
            match counts.iter_mut().find(|(wave, _)| *wave == run.waves) {
                Some((_, count)) => *count += 1,
                None => counts.push((run.waves, 1)),
            }
        }
        counts.sort_unstable();
        counts
    }
}

/// Один забег бота до победы, смерти или лимита [`MAX_SIM_SECONDS`].
pub fn run_one(
    seed: u64,
    character: CharacterKind,
    difficulty: Difficulty,
    meta: &MetaProgress,
) -> RunReport {
    run_one_with_policy(seed, character, difficulty, meta, BotPolicy::default())
}

/// Забег с явно заданной политикой бота. Игровые правила и урон не модифицируются.
pub fn run_one_with_policy(
    seed: u64,
    character: CharacterKind,
    difficulty: Difficulty,
    meta: &MetaProgress,
    policy: BotPolicy,
) -> RunReport {
    run_one_limited_with_policy(seed, character, difficulty, meta, MAX_SIM_SECONDS, policy)
}

/// То же, что [`run_one`], но с явным лимитом симулируемых секунд (для тестов).
pub fn run_one_limited(
    seed: u64,
    character: CharacterKind,
    difficulty: Difficulty,
    meta: &MetaProgress,
    max_seconds: f32,
) -> RunReport {
    run_one_limited_with_policy(
        seed,
        character,
        difficulty,
        meta,
        max_seconds,
        BotPolicy::default(),
    )
}

/// Короткий/полный забег с явной политикой бота (для калибровки поведения).
pub fn run_one_limited_with_policy(
    seed: u64,
    character: CharacterKind,
    difficulty: Difficulty,
    meta: &MetaProgress,
    max_seconds: f32,
    policy: BotPolicy,
) -> RunReport {
    let mut game = Game::new_with_difficulty(character, meta, difficulty, seed);
    let mut bot = Bot::with_policy(policy);
    let mut bot_rng = Rng::new(seed ^ BOT_SEED_SALT);
    // Экраны левелапа не двигают `elapsed`, поэтому ограничиваем и число шагов.
    let max_steps = (max_seconds / STEP) as u64 * 2 + 600;
    for _ in 0..max_steps {
        if matches!(game.state, State::GameOver | State::Victory) || game.elapsed >= max_seconds {
            break;
        }
        let input = bot.decide(&game, &mut bot_rng);
        game.update(STEP, &input, meta);
    }
    RunReport {
        seed,
        character,
        difficulty,
        victory: game.state == State::Victory,
        waves: game.wave,
        kills: game.kills,
        seconds: game.elapsed,
        level: game.level,
        gold: game.earned_gold,
        damage_dealt: game.damage_dealt,
        damage_taken: game.damage_taken,
    }
}

/// `runs` забегов с сидами `seed_base, seed_base + 1, ...`.
pub fn run_batch(
    runs: u32,
    seed_base: u64,
    character: CharacterKind,
    difficulty: Difficulty,
    meta: &MetaProgress,
) -> BatchReport {
    run_batch_with_policy(
        runs,
        seed_base,
        character,
        difficulty,
        meta,
        BotPolicy::default(),
    )
}

/// Серия забегов с одной и той же политикой бота.
pub fn run_batch_with_policy(
    runs: u32,
    seed_base: u64,
    character: CharacterKind,
    difficulty: Difficulty,
    meta: &MetaProgress,
    policy: BotPolicy,
) -> BatchReport {
    let reports = (0..runs)
        .map(|index| {
            run_one_with_policy(
                seed_base.wrapping_add(index as u64),
                character,
                difficulty,
                meta,
                policy,
            )
        })
        .collect();
    aggregate(reports)
}

/// Считает агрегаты. Для пустого списка все метрики равны нулю (никаких NaN).
pub fn aggregate(runs: Vec<RunReport>) -> BatchReport {
    let count = runs.len();
    if count == 0 {
        return BatchReport {
            runs,
            win_rate: 0.0,
            mean_waves: 0.0,
            mean_seconds: 0.0,
            mean_kills: 0.0,
            mean_level: 0.0,
            mean_damage_dealt: 0.0,
            mean_damage_taken: 0.0,
        };
    }
    let n = count as f64;
    let mean = |value: &dyn Fn(&RunReport) -> f64| runs.iter().map(value).sum::<f64>() / n;
    let win_rate = mean(&|run| if run.victory { 1.0 } else { 0.0 }) as f32;
    let mean_waves = mean(&|run| run.waves as f64) as f32;
    let mean_seconds = mean(&|run| run.seconds as f64) as f32;
    let mean_kills = mean(&|run| run.kills as f64) as f32;
    let mean_level = mean(&|run| run.level as f64) as f32;
    let mean_damage_dealt = mean(&|run| run.damage_dealt);
    let mean_damage_taken = mean(&|run| run.damage_taken);
    BatchReport {
        runs,
        win_rate,
        mean_waves,
        mean_seconds,
        mean_kills,
        mean_level,
        mean_damage_dealt,
        mean_damage_taken,
    }
}

// ------------------------------------------------------------------ вывод

pub fn character_key(character: CharacterKind) -> &'static str {
    match character {
        CharacterKind::Ranger => "ranger",
        CharacterKind::Juggernaut => "juggernaut",
        CharacterKind::Oracle => "oracle",
        CharacterKind::Arcanist => "arcanist",
        CharacterKind::Vanguard => "vanguard",
        CharacterKind::Engineer => "engineer",
    }
}

pub fn difficulty_key(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Normal => "normal",
        Difficulty::Cursed => "cursed",
        Difficulty::Nightmare => "nightmare",
    }
}

/// Читаемая таблица + мини-гистограмма волн (ASCII: безопасно для консоли Windows).
pub fn render_table(
    report: &BatchReport,
    character: CharacterKind,
    difficulty: Difficulty,
    seed_base: u64,
) -> String {
    render_table_with_policy(
        report,
        character,
        difficulty,
        seed_base,
        BotPolicy::default(),
    )
}

pub fn render_table_with_policy(
    report: &BatchReport,
    character: CharacterKind,
    difficulty: Difficulty,
    seed_base: u64,
    policy: BotPolicy,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Arena Survivor balance: character={} difficulty={} seed={} kite_radius={:.1}\n\n",
        character_key(character),
        difficulty_key(difficulty),
        seed_base,
        policy.kite_radius
    ));
    out.push_str(&format!("{:<20}{}\n", "runs", report.runs.len()));
    out.push_str(&format!(
        "{:<20}{:.3} ({:.1}%)\n",
        "win_rate",
        report.win_rate,
        report.win_rate * 100.0
    ));
    out.push_str(&format!("{:<20}{:.2}\n", "mean_waves", report.mean_waves));
    out.push_str(&format!(
        "{:<20}{:.1}\n",
        "mean_seconds", report.mean_seconds
    ));
    out.push_str(&format!("{:<20}{:.1}\n", "mean_kills", report.mean_kills));
    out.push_str(&format!("{:<20}{:.2}\n", "mean_level", report.mean_level));
    out.push_str(&format!(
        "{:<20}{:.0}\n",
        "mean_damage_dealt", report.mean_damage_dealt
    ));
    out.push_str(&format!(
        "{:<20}{:.0}\n",
        "mean_damage_taken", report.mean_damage_taken
    ));

    let histogram = report.wave_histogram();
    if !histogram.is_empty() {
        out.push_str("\nwave reached (runs ended on each wave)\n");
        let peak = histogram
            .iter()
            .map(|(_, count)| *count)
            .max()
            .unwrap_or(1)
            .max(1);
        for (wave, count) in histogram {
            let width = ((count as f32 / peak as f32) * 40.0).ceil() as usize;
            out.push_str(&format!(
                "  wave {:>2} | {:<40} {}\n",
                wave,
                "#".repeat(width),
                count
            ));
        }
    }
    out
}

/// Однострочный JSON для скриптов. Числа без локали, ключи как в [`render_table`].
pub fn render_json(
    report: &BatchReport,
    character: CharacterKind,
    difficulty: Difficulty,
    seed_base: u64,
) -> String {
    render_json_with_policy(
        report,
        character,
        difficulty,
        seed_base,
        BotPolicy::default(),
    )
}

pub fn render_json_with_policy(
    report: &BatchReport,
    character: CharacterKind,
    difficulty: Difficulty,
    seed_base: u64,
    policy: BotPolicy,
) -> String {
    let histogram = report
        .wave_histogram()
        .iter()
        .map(|(wave, count)| format!("[{wave},{count}]"))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"character\":\"{}\",\"difficulty\":\"{}\",\"seed\":{},\"runs\":{},\
         \"kite_radius\":{:.1},\"win_rate\":{:.4},\"mean_waves\":{:.3},\"mean_seconds\":{:.2},\
         \"mean_kills\":{:.2},\"mean_level\":{:.3},\"mean_damage_dealt\":{:.1},\
         \"mean_damage_taken\":{:.1},\"wave_histogram\":[{}]}}",
        character_key(character),
        difficulty_key(difficulty),
        seed_base,
        report.runs.len(),
        policy.kite_radius,
        report.win_rate,
        report.mean_waves,
        report.mean_seconds,
        report.mean_kills,
        report.mean_level,
        report.mean_damage_dealt,
        report.mean_damage_taken,
        histogram
    )
}

// ------------------------------------------------------------- аргументы CLI

pub const USAGE: &str = "\
Arena Survivor balance harness

USAGE:
    balance [OPTIONS]

OPTIONS:
    --runs <N>            number of runs (default 100)
    --seed <N>            first seed; run i uses seed + i (default 1)
    --seed-set <A-B>      inclusive seed range; sets --seed and --runs
    --difficulty <D>      normal | cursed | nightmare (default normal)
    --character <C>       ranger | juggernaut | oracle | arcanist | vanguard | engineer
                          (default ranger)
    --kite-radius <PX>    bot enemy-avoidance radius in pixels (default 260)
    --policy <kite|melee> select standard kiting or close-range test profile
    --json                print one machine-readable JSON line
    --help                show this help

EXAMPLES:
    cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
    cargo run --release --bin balance -- --runs 50 --character oracle --difficulty nightmare --json";

/// Параметры запуска харнесса.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub runs: u32,
    pub seed: u64,
    pub difficulty: Difficulty,
    pub character: CharacterKind,
    pub policy: BotPolicy,
    pub json: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            runs: 100,
            seed: 1,
            difficulty: Difficulty::Normal,
            character: CharacterKind::Ranger,
            policy: BotPolicy::default(),
            json: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run(Options),
    Help,
}

/// Разбор аргументов командной строки (без имени программы).
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut options = Options::default();
    let mut explicit_runs = false;
    let mut explicit_seed = false;
    let mut seed_set = false;
    let mut index = 0;
    while index < args.len() {
        let flag = args[index].as_str();
        let mut value = || -> Result<&str, String> {
            index += 1;
            args.get(index)
                .map(String::as_str)
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--help" | "-h" => return Ok(Command::Help),
            "--json" => options.json = true,
            "--policy" => match value()? {
                "kite" => options.policy.kite_radius = 260.0,
                "melee" => options.policy.kite_radius = 90.0,
                other => return Err(format!("unknown policy: {other} (kite | melee)")),
            },
            "--kite-radius" => {
                let text = value()?;
                let radius = text
                    .parse::<f32>()
                    .map_err(|_| format!("invalid --kite-radius value: {text}"))?;
                if !radius.is_finite() || !(1.0..=2000.0).contains(&radius) {
                    return Err("--kite-radius must be between 1 and 2000".to_string());
                }
                options.policy.kite_radius = radius;
            }
            "--seed-set" => {
                if seed_set || explicit_runs || explicit_seed {
                    return Err("--seed-set cannot be combined with --seed or --runs".to_string());
                }
                let text = value()?;
                let (start, end) = text
                    .split_once('-')
                    .ok_or_else(|| "--seed-set must use START-END".to_string())?;
                let start = start
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --seed-set start: {start}"))?;
                let end = end
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --seed-set end: {end}"))?;
                if end < start {
                    return Err("--seed-set end must be >= start".to_string());
                }
                let count = (end - start)
                    .checked_add(1)
                    .ok_or_else(|| "--seed-set range overflows".to_string())?;
                if count > u32::MAX as u64 {
                    return Err("--seed-set contains too many seeds".to_string());
                }
                options.seed = start;
                options.runs = count as u32;
                seed_set = true;
            }
            "--runs" => {
                if seed_set {
                    return Err("--runs cannot be combined with --seed-set".to_string());
                }
                explicit_runs = true;
                let text = value()?;
                options.runs = text
                    .parse::<u32>()
                    .map_err(|_| format!("invalid --runs value: {text}"))?;
                if options.runs == 0 {
                    return Err("--runs must be at least 1".to_string());
                }
            }
            "--seed" => {
                if seed_set {
                    return Err("--seed cannot be combined with --seed-set".to_string());
                }
                explicit_seed = true;
                let text = value()?;
                options.seed = text
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --seed value: {text}"))?;
            }
            "--difficulty" => {
                let text = value()?;
                options.difficulty = Difficulty::ALL
                    .into_iter()
                    .find(|difficulty| difficulty_key(*difficulty) == text)
                    .ok_or_else(|| {
                        format!("unknown difficulty: {text} (normal | cursed | nightmare)")
                    })?;
            }
            "--character" => {
                let text = value()?;
                options.character = CharacterKind::ALL
                    .into_iter()
                    .find(|character| character_key(*character) == text)
                    .ok_or_else(|| {
                        format!(
                            "unknown character: {text} (ranger | juggernaut | oracle | arcanist | vanguard | engineer)"
                        )
                    })?;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        index += 1;
    }
    Ok(Command::Run(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Короткий прогон: полные забеги в debug-сборке слишком медленны для тестов.
    const TEST_SECONDS: f32 = 25.0;

    fn short_run(seed: u64) -> RunReport {
        run_one_limited(
            seed,
            CharacterKind::Ranger,
            Difficulty::Normal,
            &MetaProgress::default(),
            TEST_SECONDS,
        )
    }

    fn report(waves: u32, victory: bool) -> RunReport {
        RunReport {
            seed: 0,
            character: CharacterKind::Ranger,
            difficulty: Difficulty::Normal,
            victory,
            waves,
            kills: waves * 10,
            seconds: waves as f32 * 18.0,
            level: waves + 1,
            gold: 5,
            damage_dealt: 1000.0,
            damage_taken: 100.0,
        }
    }

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn bot_determinism() {
        let meta = MetaProgress::default();
        let a = run_one(42, CharacterKind::Ranger, Difficulty::Normal, &meta);
        let b = run_one(42, CharacterKind::Ranger, Difficulty::Normal, &meta);
        assert_eq!(a, b);
        assert!(a.seconds > 0.0 && a.seconds <= MAX_SIM_SECONDS);
    }

    #[test]
    fn short_runs_are_deterministic_too() {
        assert_eq!(short_run(42), short_run(42));
    }

    #[test]
    fn different_seeds_give_different_runs() {
        let a = short_run(1);
        let b = short_run(2);
        assert!(a.damage_dealt != b.damage_dealt || a.kills != b.kills || a.level != b.level);
    }

    #[test]
    fn simulation_reaches_wave_1() {
        let run = run_one(
            3,
            CharacterKind::Ranger,
            Difficulty::Normal,
            &MetaProgress::default(),
        );
        assert!(run.waves >= 1);
        assert!(run.seconds > 0.0);
    }

    #[test]
    fn short_run_respects_its_time_limit() {
        let run = short_run(4);
        assert!(run.seconds <= TEST_SECONDS + STEP * 2.0, "{}", run.seconds);
    }

    #[test]
    fn player_damage_grows_with_time() {
        let early = run_one_limited(
            5,
            CharacterKind::Ranger,
            Difficulty::Normal,
            &MetaProgress::default(),
            8.0,
        );
        let later = run_one_limited(
            5,
            CharacterKind::Ranger,
            Difficulty::Normal,
            &MetaProgress::default(),
            30.0,
        );
        assert!(later.damage_dealt > early.damage_dealt);
        assert!(later.kills >= early.kills);
    }

    #[test]
    fn batch_aggregates_are_sane() {
        let batch = run_batch(
            3,
            10,
            CharacterKind::Oracle,
            Difficulty::Cursed,
            &MetaProgress::default(),
        );
        assert_eq!(batch.runs.len(), 3);
        assert_eq!(batch.runs[0].seed, 10);
        assert_eq!(batch.runs[2].seed, 12);
        assert!((0.0..=1.0).contains(&batch.win_rate));
        for value in [
            batch.mean_waves,
            batch.mean_seconds,
            batch.mean_kills,
            batch.mean_level,
        ] {
            assert!(value.is_finite() && value >= 0.0);
        }
        assert!(batch.mean_damage_dealt.is_finite());
        assert!(batch.mean_damage_taken.is_finite());
    }

    #[test]
    fn batch_is_deterministic() {
        let meta = MetaProgress::default();
        let a = run_batch(2, 7, CharacterKind::Juggernaut, Difficulty::Normal, &meta);
        let b = run_batch(2, 7, CharacterKind::Juggernaut, Difficulty::Normal, &meta);
        assert_eq!(a, b);
    }

    #[test]
    fn aggregate_computes_means_and_win_rate() {
        let batch = aggregate(vec![report(4, false), report(15, true)]);
        assert_eq!(batch.win_rate, 0.5);
        assert_eq!(batch.mean_waves, 9.5);
        assert_eq!(batch.mean_kills, 95.0);
        assert_eq!(batch.mean_damage_dealt, 1000.0);
    }

    #[test]
    fn empty_batch_has_zero_metrics() {
        let batch = aggregate(Vec::new());
        assert_eq!(batch.win_rate, 0.0);
        assert_eq!(batch.mean_waves, 0.0);
        assert_eq!(batch.mean_damage_taken, 0.0);
        assert!(batch.wave_histogram().is_empty());
    }

    #[test]
    fn histogram_counts_every_run_in_wave_order() {
        let batch = aggregate(vec![
            report(7, false),
            report(3, false),
            report(7, false),
            report(15, true),
        ]);
        assert_eq!(batch.wave_histogram(), vec![(3, 1), (7, 2), (15, 1)]);
        let total: u32 = batch.wave_histogram().iter().map(|(_, count)| count).sum();
        assert_eq!(total as usize, batch.runs.len());
    }

    #[test]
    fn table_and_json_contain_all_metrics() {
        let batch = aggregate(vec![report(5, false), report(15, true)]);
        let table = render_table(&batch, CharacterKind::Ranger, Difficulty::Normal, 1);
        for key in [
            "runs",
            "win_rate",
            "mean_waves",
            "mean_seconds",
            "mean_kills",
            "mean_level",
            "mean_damage_dealt",
            "mean_damage_taken",
            "wave  5 |",
            "wave 15 |",
        ] {
            assert!(table.contains(key), "table misses {key}:\n{table}");
        }
        let json = render_json(&batch, CharacterKind::Oracle, Difficulty::Nightmare, 9);
        assert!(json.starts_with('{') && json.ends_with('}'));
        assert!(json.contains("\"character\":\"oracle\""));
        assert!(json.contains("\"difficulty\":\"nightmare\""));
        assert!(json.contains("\"runs\":2"));
        assert!(json.contains("\"win_rate\":0.5000"));
        assert!(json.contains("\"wave_histogram\":[[5,1],[15,1]]"));
        assert!(!json.contains('\n'));
    }

    #[test]
    fn parse_defaults() {
        assert_eq!(
            parse_args(&[]),
            Ok(Command::Run(Options::default())),
            "no arguments = defaults"
        );
    }

    #[test]
    fn parse_all_options() {
        let parsed = parse_args(&args(&[
            "--runs",
            "50",
            "--seed",
            "7",
            "--character",
            "oracle",
            "--difficulty",
            "nightmare",
            "--kite-radius",
            "90",
            "--json",
        ]));
        assert_eq!(
            parsed,
            Ok(Command::Run(Options {
                runs: 50,
                seed: 7,
                difficulty: Difficulty::Nightmare,
                character: CharacterKind::Oracle,
                policy: BotPolicy {
                    kite_radius: 90.0,
                    ..BotPolicy::default()
                },
                json: true,
            }))
        );
    }

    #[test]
    fn parse_help_and_errors() {
        assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
        assert!(parse_args(&args(&["--runs"])).is_err());
        assert!(parse_args(&args(&["--runs", "0"])).is_err());
        assert!(parse_args(&args(&["--runs", "abc"])).is_err());
        assert!(parse_args(&args(&["--difficulty", "easy"])).is_err());
        assert!(parse_args(&args(&["--character", "wizard"])).is_err());
        assert!(parse_args(&args(&["--kite-radius", "NaN"])).is_err());
        assert!(parse_args(&args(&["--kite-radius", "0"])).is_err());
        assert!(parse_args(&args(&["--kite-radius", "2001"])).is_err());
        assert_eq!(
            parse_args(&args(&["--policy", "melee"])).unwrap(),
            Command::Run(Options {
                policy: BotPolicy {
                    kite_radius: 90.0,
                    ..BotPolicy::default()
                },
                ..Options::default()
            })
        );
        assert_eq!(
            parse_args(&args(&["--policy", "kite"])).unwrap(),
            Command::Run(Options::default())
        );
        assert!(parse_args(&args(&["--policy", "aggressive"])).is_err());
        assert!(parse_args(&args(&["--seed-set", "1-100"])).is_ok());
        assert!(parse_args(&args(&["--seed-set", "1000-1100"])).is_ok());
        assert!(parse_args(&args(&["--seed-set", "10-9"])).is_err());
        assert!(parse_args(&args(&["--seed-set", "1-4294967296"])).is_err());
        assert!(parse_args(&args(&["--seed-set", "0-18446744073709551615"])).is_err());
        assert!(parse_args(&args(&["--seed-set", "1-10", "--runs", "5"])).is_err());
        assert!(parse_args(&args(&["--seed-set", "1-10", "--seed", "5"])).is_err());
        assert!(parse_args(&args(&["--bogus"])).is_err());
    }

    fn state_fingerprint(seed: u64) -> (u32, u32, u32, f32, f32, f64, usize) {
        let meta = MetaProgress::default();
        let mut game =
            Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Normal, seed);
        let mut bot = Bot::new();
        let mut rng = Rng::new(seed ^ 0x9E37_79B9);
        for _ in 0..600 {
            let input = bot.decide(&game, &mut rng);
            game.update(1.0 / 60.0, &input, &meta);
        }
        (
            game.wave,
            game.kills,
            game.level,
            game.player.hp,
            game.player.pos.x,
            game.damage_dealt,
            game.enemies.len(),
        )
    }

    #[test]
    fn same_seed_reports_and_state_are_bitwise_identical() {
        let meta = MetaProgress::default();
        let first = run_one(4242, CharacterKind::Ranger, Difficulty::Normal, &meta);
        let second = run_one(4242, CharacterKind::Ranger, Difficulty::Normal, &meta);
        assert_eq!(first, second, "отчёт должен совпасть побитово");
        assert_eq!(
            state_fingerprint(4242),
            state_fingerprint(4242),
            "состояние через 600 шагов должно совпасть побитово"
        );
    }
}

```

---

## `src/bin/balance.rs`

```rust
//! CLI баланс-харнесс: гоняет детерминированного бота через N забегов.
//!
//! ```text
//! cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
//! cargo run --release --bin balance -- --runs 50 --character oracle --difficulty nightmare --json
//! ```
//!
//! Только `arena::` — ни окна, ни macroquad.

use arena::balance::{
    parse_args, render_json_with_policy, render_table_with_policy, run_batch_with_policy, Command,
    USAGE,
};
use arena::meta::MetaProgress;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => println!("{USAGE}"),
        Ok(Command::Run(options)) => {
            // Чистый профиль без постоянных улучшений: измеряем «базовый» баланс.
            let meta = MetaProgress::default();
            let report = run_batch_with_policy(
                options.runs,
                options.seed,
                options.character,
                options.difficulty,
                &meta,
                options.policy,
            );
            let text = if options.json {
                render_json_with_policy(
                    &report,
                    options.character,
                    options.difficulty,
                    options.seed,
                    options.policy,
                )
            } else {
                render_table_with_policy(
                    &report,
                    options.character,
                    options.difficulty,
                    options.seed,
                    options.policy,
                )
            };
            println!("{text}");
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
}

```

---

## `src/biomes.rs`

```rust
//! Wave-driven arena identities. Visual themes are deterministic and do not alter saves.

use crate::math::Rgba;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiomeKind {
    AshenFoundry,
    VerdantRift,
    FrozenSanctum,
    VoidCore,
    SunkenArchive,
    CrimsonCitadel,
    CrystalAbyss,
    StormSpire,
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

impl Biome {
    /// (enemy HP, enemy speed, enemy damage) multipliers for this region.
    pub fn enemy_scaling(self) -> (f32, f32, f32) {
        match self.kind {
            BiomeKind::AshenFoundry => (1.05, 0.96, 1.05),
            BiomeKind::VerdantRift => (0.96, 1.08, 1.00),
            BiomeKind::FrozenSanctum => (1.10, 0.92, 0.95),
            BiomeKind::VoidCore => (1.08, 1.08, 1.08),
            BiomeKind::SunkenArchive => (0.92, 0.94, 1.12),
            BiomeKind::CrimsonCitadel => (1.14, 1.10, 1.06),
            BiomeKind::CrystalAbyss => (1.06, 1.02, 1.06),
            BiomeKind::StormSpire => (1.12, 1.05, 1.03),
        }
    }

    /// (interval seconds, zones per pulse, radius, damage, warning seconds).
    /// Each realm has a distinct arena hazard cadence and footprint.
    pub fn hazard_profile(self) -> (f32, usize, f32, f32, f32) {
        match self.kind {
            BiomeKind::AshenFoundry => (12.0, 2, 78.0, 18.0, 1.15),
            BiomeKind::VerdantRift => (10.0, 3, 62.0, 14.0, 1.30),
            BiomeKind::FrozenSanctum => (13.0, 2, 92.0, 16.0, 1.45),
            BiomeKind::VoidCore => (11.0, 3, 70.0, 20.0, 1.05),
            BiomeKind::SunkenArchive => (14.0, 2, 105.0, 17.0, 1.35),
            BiomeKind::CrimsonCitadel => (9.5, 2, 84.0, 22.0, 0.95),
            BiomeKind::CrystalAbyss => (12.5, 2, 88.0, 19.0, 1.20),
            BiomeKind::StormSpire => (9.0, 3, 72.0, 21.0, 1.00),
        }
    }

    /// (tank chance, runner chance) among ordinary wave spawns.
    pub fn enemy_mix(self) -> (f32, f32) {
        match self.kind {
            BiomeKind::AshenFoundry => (0.22, 0.24),
            BiomeKind::VerdantRift => (0.10, 0.42),
            BiomeKind::FrozenSanctum => (0.20, 0.18),
            BiomeKind::VoidCore => (0.18, 0.32),
            BiomeKind::SunkenArchive => (0.08, 0.22),
            BiomeKind::CrimsonCitadel => (0.24, 0.28),
            BiomeKind::CrystalAbyss => (0.14, 0.30),
            BiomeKind::StormSpire => (0.20, 0.34),
        }
    }
}

pub fn for_wave(wave: u32) -> Biome {
    let kind = match (wave.saturating_sub(1) / 4) % 8 {
        0 => BiomeKind::AshenFoundry,
        1 => BiomeKind::VerdantRift,
        2 => BiomeKind::FrozenSanctum,
        3 => BiomeKind::VoidCore,
        4 => BiomeKind::SunkenArchive,
        5 => BiomeKind::CrimsonCitadel,
        6 => BiomeKind::CrystalAbyss,
        _ => BiomeKind::StormSpire,
    };
    match kind {
        BiomeKind::AshenFoundry => Biome {
            kind,
            name: "Пепельная кузня",
            grid: Rgba::rgb(42, 48, 61),
            border: Rgba::rgb(120, 74, 63),
            accent: Rgba::rgb(251, 146, 60),
            background: Rgba::rgb(8, 10, 16),
        },
        BiomeKind::VerdantRift => Biome {
            kind,
            name: "Зелёный разлом",
            grid: Rgba::rgb(34, 62, 58),
            border: Rgba::rgb(54, 130, 104),
            accent: Rgba::rgb(74, 222, 128),
            background: Rgba::rgb(5, 15, 15),
        },
        BiomeKind::FrozenSanctum => Biome {
            kind,
            name: "Ледяное святилище",
            grid: Rgba::rgb(42, 60, 82),
            border: Rgba::rgb(91, 150, 190),
            accent: Rgba::rgb(125, 211, 252),
            background: Rgba::rgb(6, 12, 22),
        },
        BiomeKind::VoidCore => Biome {
            kind,
            name: "Ядро пустоты",
            grid: Rgba::rgb(58, 42, 75),
            border: Rgba::rgb(130, 82, 160),
            accent: Rgba::rgb(192, 132, 252),
            background: Rgba::rgb(12, 6, 20),
        },
        BiomeKind::SunkenArchive => Biome {
            kind,
            name: "Затонувший архив",
            grid: Rgba::rgb(35, 67, 76),
            border: Rgba::rgb(67, 154, 168),
            accent: Rgba::rgb(103, 232, 249),
            background: Rgba::rgb(5, 17, 25),
        },
        BiomeKind::CrimsonCitadel => Biome {
            kind,
            name: "Багровая цитадель",
            grid: Rgba::rgb(75, 38, 48),
            border: Rgba::rgb(170, 64, 82),
            accent: Rgba::rgb(251, 113, 133),
            background: Rgba::rgb(22, 7, 14),
        },
        BiomeKind::CrystalAbyss => Biome {
            kind,
            name: "Кристальная бездна",
            grid: Rgba::rgb(42, 56, 82),
            border: Rgba::rgb(110, 150, 220),
            accent: Rgba::rgb(150, 220, 255),
            background: Rgba::rgb(4, 10, 22),
        },
        BiomeKind::StormSpire => Biome {
            kind,
            name: "Грозовой шпиль",
            grid: Rgba::rgb(66, 60, 42),
            border: Rgba::rgb(170, 148, 62),
            accent: Rgba::rgb(253, 224, 71),
            background: Rgba::rgb(18, 14, 5),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_biome_has_a_bounded_hazard_profile() {
        for wave in [1, 5, 9, 13, 17, 21, 25, 29] {
            let (interval, count, radius, damage, warning) = for_wave(wave).hazard_profile();
            assert!((8.0..=15.0).contains(&interval));
            assert!((1..=3).contains(&count));
            assert!((50.0..=110.0).contains(&radius));
            assert!((10.0..=25.0).contains(&damage));
            assert!((0.8..=1.6).contains(&warning));
        }
    }

    #[test]
    fn biome_changes_every_four_waves_and_cycles() {
        assert_eq!(for_wave(1).kind, BiomeKind::AshenFoundry);
        assert_eq!(for_wave(5).kind, BiomeKind::VerdantRift);
        assert_eq!(for_wave(9).kind, BiomeKind::FrozenSanctum);
        assert_eq!(for_wave(13).kind, BiomeKind::VoidCore);
        assert_eq!(for_wave(17).kind, BiomeKind::SunkenArchive);
        assert_eq!(for_wave(21).kind, BiomeKind::CrimsonCitadel);
        assert_eq!(for_wave(25).kind, BiomeKind::CrystalAbyss);
        assert_eq!(for_wave(29).kind, BiomeKind::StormSpire);
        assert_eq!(for_wave(33).kind, BiomeKind::AshenFoundry);
    }

    #[test]
    fn new_biomes_have_distinct_identities() {
        let crystal = for_wave(25);
        let storm = for_wave(29);
        assert_eq!(crystal.kind, BiomeKind::CrystalAbyss);
        assert_eq!(storm.kind, BiomeKind::StormSpire);
        assert_ne!(crystal.name, storm.name);
        assert_ne!(crystal.accent, storm.accent);
        let (hp, speed, damage) = crystal.enemy_scaling();
        assert!(hp > 0.9 && speed > 0.9 && damage > 0.9);
        let (interval, count, radius, damage, warning) = storm.hazard_profile();
        assert!((8.0..=15.0).contains(&interval));
        assert!((1..=3).contains(&count));
        assert!(radius > 0.0 && damage > 0.0 && warning > 0.0);
    }
}

```

---

## `src/bosses.rs`

```rust
//! Boss roster: readable archetypes with distinct combat profiles and phase plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossArchetype {
    Warden,
    Ravager,
    Artillerist,
    Broodmother,
    Stormcaller,
    Devourer,
    Harbinger,
    EclipseMonarch,
    AbyssalTwin,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossProfile {
    pub archetype: BossArchetype,
    pub name: &'static str,
    pub title: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub phase_two_at: f32,
    pub phase_three_at: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossAttack {
    Charge,
    Volley,
    GroundRupture,
    Summon,
    BeamSweep,
    Minefield,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasePlan {
    pub phase: u8,
    pub attacks: &'static [BossAttack],
    pub warning_seconds: u16,
}

const WARDEN: &[BossAttack] = &[BossAttack::Charge, BossAttack::GroundRupture];
const RAVAGER: &[BossAttack] = &[BossAttack::Charge, BossAttack::Volley];
const ARTILLERIST: &[BossAttack] = &[BossAttack::Volley, BossAttack::BeamSweep];
const BROODMOTHER: &[BossAttack] = &[BossAttack::Summon, BossAttack::Minefield];
const HARBINGER: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::GroundRupture,
    BossAttack::Summon,
];
const STORMCALLER: &[BossAttack] = &[BossAttack::BeamSweep, BossAttack::Volley];
const DEVOURER: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::GroundRupture,
];
const WARDEN_PHASE_TWO: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::GroundRupture,
    BossAttack::Volley,
];
const RAVAGER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::Volley,
    BossAttack::Minefield,
];
const STORMCALLER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::Volley,
    BossAttack::Minefield,
];
const DEVOURER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::GroundRupture,
    BossAttack::Volley,
];
const HARBINGER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::GroundRupture,
    BossAttack::Summon,
    BossAttack::Volley,
];
const ABYSSAL_PHASE_TWO: &[BossAttack] = &[
    BossAttack::GroundRupture,
    BossAttack::Volley,
    BossAttack::Summon,
    BossAttack::BeamSweep,
];
const WARDEN_FINAL: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::GroundRupture,
    BossAttack::Minefield,
];
const RAVAGER_FINAL: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::Volley,
    BossAttack::GroundRupture,
];
const ARTILLERIST_FINAL: &[BossAttack] = &[
    BossAttack::Volley,
    BossAttack::BeamSweep,
    BossAttack::Minefield,
];
const BROODMOTHER_FINAL: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::BeamSweep,
];
const HARBINGER_FINAL: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::GroundRupture,
    BossAttack::Summon,
    BossAttack::Minefield,
];
const STORMCALLER_FINAL: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::Volley,
    BossAttack::GroundRupture,
];
const DEVOURER_FINAL: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::GroundRupture,
    BossAttack::BeamSweep,
];
const ECLIPSE_FINAL: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::Charge,
    BossAttack::Minefield,
    BossAttack::Summon,
];
const ABYSSAL_FINAL: &[BossAttack] = &[
    BossAttack::GroundRupture,
    BossAttack::Volley,
    BossAttack::Summon,
    BossAttack::BeamSweep,
];

impl BossArchetype {
    pub const ALL: [Self; 9] = [
        Self::Warden,
        Self::Ravager,
        Self::Artillerist,
        Self::Broodmother,
        Self::Stormcaller,
        Self::Devourer,
        Self::Harbinger,
        Self::EclipseMonarch,
        Self::AbyssalTwin,
    ];

    pub fn profile(self) -> BossProfile {
        match self {
            Self::Warden => BossProfile {
                archetype: self,
                name: "Страж бастиона",
                title: "Тяжёлый танк",
                hp: 1.55,
                speed: 0.78,
                damage: 1.25,
                phase_two_at: 0.66,
                phase_three_at: 0.28,
            },
            Self::Ravager => BossProfile {
                archetype: self,
                name: "Кровавый гонитель",
                title: "Агрессивный дуэлянт",
                hp: 0.88,
                speed: 1.48,
                damage: 1.15,
                phase_two_at: 0.70,
                phase_three_at: 0.30,
            },
            Self::Artillerist => BossProfile {
                archetype: self,
                name: "Орудие пустоты",
                title: "Дальний обстрел",
                hp: 1.08,
                speed: 0.90,
                damage: 1.10,
                phase_two_at: 0.62,
                phase_three_at: 0.25,
            },
            Self::Broodmother => BossProfile {
                archetype: self,
                name: "Матриарх выводка",
                title: "Призыватель",
                hp: 1.22,
                speed: 0.82,
                damage: 0.95,
                phase_two_at: 0.68,
                phase_three_at: 0.32,
            },
            Self::Stormcaller => BossProfile {
                archetype: self,
                name: "Громовержец",
                title: "Повелитель разрядов",
                hp: 1.12,
                speed: 1.08,
                damage: 1.22,
                phase_two_at: 0.64,
                phase_three_at: 0.27,
            },
            Self::Devourer => BossProfile {
                archetype: self,
                name: "Пожиратель бастиона",
                title: "Живой катаклизм",
                hp: 1.62,
                speed: 0.72,
                damage: 1.42,
                phase_two_at: 0.68,
                phase_three_at: 0.30,
            },
            Self::Harbinger => BossProfile {
                archetype: self,
                name: "Предвестник конца",
                title: "Финальный экзамен",
                hp: 1.35,
                speed: 1.05,
                damage: 1.35,
                phase_two_at: 0.72,
                phase_three_at: 0.38,
            },
            Self::EclipseMonarch => BossProfile {
                archetype: self,
                name: "Монарх затмения",
                title: "Тайный владыка архива",
                hp: 1.82,
                speed: 1.12,
                damage: 1.38,
                phase_two_at: 0.72,
                phase_three_at: 0.34,
            },
            Self::AbyssalTwin => BossProfile {
                archetype: self,
                name: "Близнецы бездны",
                title: "Тайная стража цитадели",
                hp: 2.05,
                speed: 0.96,
                damage: 1.48,
                phase_two_at: 0.68,
                phase_three_at: 0.32,
            },
        }
    }

    /// Selects the signature guardian for the biome in which the boss wave begins.
    /// Secret bosses keep their dedicated wave slots and are selected separately.
    pub fn for_biome(biome: crate::biomes::BiomeKind) -> Self {
        match biome {
            crate::biomes::BiomeKind::AshenFoundry => Self::Warden,
            crate::biomes::BiomeKind::VerdantRift => Self::Ravager,
            crate::biomes::BiomeKind::FrozenSanctum => Self::Stormcaller,
            crate::biomes::BiomeKind::VoidCore => Self::Devourer,
            crate::biomes::BiomeKind::SunkenArchive => Self::Artillerist,
            crate::biomes::BiomeKind::CrimsonCitadel => Self::Harbinger,
            crate::biomes::BiomeKind::CrystalAbyss => Self::Broodmother,
            crate::biomes::BiomeKind::StormSpire => Self::Stormcaller,
        }
    }

    pub fn for_wave(wave: u32) -> Self {
        match wave {
            3 => Self::Warden,
            6 => Self::Ravager,
            9 => Self::Stormcaller,
            12 => Self::Devourer,
            15 => Self::Harbinger,
            24 => Self::EclipseMonarch,
            30 => Self::AbyssalTwin,
            wave if wave >= 18 => {
                let roster = [
                    Self::Artillerist,
                    Self::Broodmother,
                    Self::Stormcaller,
                    Self::Devourer,
                ];
                roster[((wave - 18) / 3) as usize % roster.len()]
            }
            _ => Self::Warden,
        }
    }

    pub fn phase_plan(self, phase: u8) -> PhasePlan {
        let phase = phase.clamp(1, 3);
        let attacks = if phase == 3 {
            match self {
                Self::Warden => WARDEN_FINAL,
                Self::Ravager => RAVAGER_FINAL,
                Self::Artillerist => ARTILLERIST_FINAL,
                Self::Broodmother => BROODMOTHER_FINAL,
                Self::Stormcaller => STORMCALLER_FINAL,
                Self::Devourer => DEVOURER_FINAL,
                Self::Harbinger => HARBINGER_FINAL,
                Self::EclipseMonarch => ECLIPSE_FINAL,
                Self::AbyssalTwin => ABYSSAL_FINAL,
            }
        } else if phase == 2 {
            match self {
                Self::Warden => WARDEN_PHASE_TWO,
                Self::Ravager => RAVAGER_PHASE_TWO,
                Self::Artillerist => ARTILLERIST_FINAL,
                Self::Broodmother => BROODMOTHER_FINAL,
                Self::Stormcaller => STORMCALLER_PHASE_TWO,
                Self::Devourer => DEVOURER_PHASE_TWO,
                Self::Harbinger => HARBINGER_PHASE_TWO,
                Self::EclipseMonarch => ECLIPSE_FINAL,
                Self::AbyssalTwin => ABYSSAL_PHASE_TWO,
            }
        } else {
            match self {
                Self::Warden => WARDEN,
                Self::Ravager => RAVAGER,
                Self::Artillerist => ARTILLERIST,
                Self::Broodmother => BROODMOTHER,
                Self::Stormcaller => STORMCALLER,
                Self::Devourer => DEVOURER,
                Self::Harbinger => HARBINGER,
                Self::EclipseMonarch => HARBINGER,
                Self::AbyssalTwin => DEVOURER,
            }
        };
        PhasePlan {
            phase,
            attacks,
            warning_seconds: if phase >= 3 {
                850
            } else if phase == 2 {
                1050
            } else {
                1200
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boss_roster_has_nine_distinct_profiles() {
        for (i, boss) in BossArchetype::ALL.iter().enumerate() {
            assert!(!BossArchetype::ALL[i + 1..].contains(boss));
            assert!(!boss.profile().name.is_empty());
        }
    }
    #[test]
    fn final_phase_adds_a_distinct_attack_and_shortens_warnings() {
        for boss in BossArchetype::ALL {
            let phase_one = boss.phase_plan(1);
            let phase_three = boss.phase_plan(3);
            assert!(phase_three.attacks.len() > phase_one.attacks.len());
            assert!(phase_three.warning_seconds < phase_one.warning_seconds);
        }
    }
    #[test]
    fn final_boss_is_a_distinct_archetype() {
        assert_eq!(BossArchetype::for_wave(15), BossArchetype::Harbinger);
        assert_eq!(BossArchetype::for_wave(9), BossArchetype::Stormcaller);
        assert_eq!(BossArchetype::for_wave(12), BossArchetype::Devourer);
        assert_eq!(BossArchetype::for_wave(18), BossArchetype::Artillerist);
        assert_eq!(BossArchetype::for_wave(21), BossArchetype::Broodmother);
        assert_eq!(BossArchetype::for_wave(24), BossArchetype::EclipseMonarch);
        assert_eq!(BossArchetype::for_wave(30), BossArchetype::AbyssalTwin);
        assert_ne!(BossArchetype::for_wave(3), BossArchetype::for_wave(6));
    }
    #[test]
    fn six_biomes_have_six_distinct_signature_guardians() {
        use crate::biomes::BiomeKind::*;
        let guardians = [
            BossArchetype::for_biome(AshenFoundry),
            BossArchetype::for_biome(VerdantRift),
            BossArchetype::for_biome(FrozenSanctum),
            BossArchetype::for_biome(VoidCore),
            BossArchetype::for_biome(SunkenArchive),
            BossArchetype::for_biome(CrimsonCitadel),
        ];
        for (index, guardian) in guardians.iter().enumerate() {
            assert!(!guardians[index + 1..].contains(guardian));
        }
    }

    #[test]
    fn phase_two_escalates_each_biome_guardian() {
        use crate::biomes::BiomeKind::*;
        for biome in [
            AshenFoundry,
            VerdantRift,
            FrozenSanctum,
            VoidCore,
            SunkenArchive,
            CrimsonCitadel,
        ] {
            let boss = BossArchetype::for_biome(biome);
            assert!(boss.phase_plan(2).attacks.len() > boss.phase_plan(1).attacks.len());
            assert!(boss.phase_plan(3).warning_seconds < boss.phase_plan(2).warning_seconds);
        }
    }

    #[test]
    fn every_known_biome_maps_to_a_regular_guardian() {
        use crate::biomes::BiomeKind;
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
        for biome in biomes {
            let guardian = BossArchetype::for_biome(biome);
            assert!(
                !matches!(
                    guardian,
                    BossArchetype::EclipseMonarch | BossArchetype::AbyssalTwin
                ),
                "обычная босс-волна не должна выбирать тайного босса"
            );
        }
    }
}

```

---

## `src/bot.rs`

```rust
//! Детерминированный headless-бот.
//!
//! Бот читает только публичное состояние [`Game`] и возвращает [`InputState`],
//! поэтому им можно играть без окна: из баланс-харнесса (`balance`), из тестов и
//! из демо-режимов `main.rs`. Всё случайное берётся из переданного [`Rng`] —
//! результат прогона зависит только от `(seed, character, difficulty, meta)`.
//!
//! Поведение:
//! * **движение** — кайтинг: уходит от ближайших врагов спиной (с боковым сносом
//!   к центру арены, чтобы не застревать у стен), подбирает лут, огибает зоны босса
//!   и вражеские снаряды, не выходит за границы арены;
//! * **прицел** — на ближайшего врага;
//! * **карточки** — эволюции, затем улучшение оружия, затем новое оружие, затем
//!   пассивки по весам, иначе золото; плохой пул ревёрится, пока есть заряды.

use crate::characters::CharacterKind;
use crate::game::{
    Choice, Game, InputState, PassiveKind, PickupKind, State, ARENA_HALF, MAX_WEAPONS,
};
use crate::math::Vec2;
use crate::rng::Rng;

/// Карточка со счётом ниже этого порога считается «плохой» (повод для реролла).
const BAD_SCORE: f32 = 6.0;
/// Столько золота (до множителей) даёт пропуск левелапа; меньшее золото берём не стоит.
const SKIP_GOLD: u32 = 15;
/// Отступ от стены арены, в котором бот начинает отталкиваться от неё.
const WALL_MARGIN: f32 = 170.0;
/// Радиус, в котором бот замечает лут.
const LOOT_RANGE: f32 = 620.0;

/// Настройки поведения бота.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BotPolicy {
    /// Дистанция, на которой бот начинает уходить от врагов.
    pub kite_radius: f32,
    /// Брать эволюции в первую очередь и тянуть пассивку к готовому оружию.
    pub prefer_evolutions: bool,
    /// Приоритеты пассивок в порядке [`PassiveKind::ALL`].
    pub passive_weights: [f32; 8],
}

impl BotPolicy {
    /// Веса по умолчанию в порядке `PassiveKind::ALL`:
    /// сила, броня, реген, скорость, область, перезарядка, магнит, удача.
    pub const DEFAULT_WEIGHTS: [f32; 8] = [1.0, 0.9, 0.6, 0.8, 0.8, 0.9, 0.5, 0.3];

    /// Вес пассивки из `passive_weights`.
    pub fn weight(&self, kind: PassiveKind) -> f32 {
        PassiveKind::ALL
            .iter()
            .position(|candidate| *candidate == kind)
            .map(|index| self.passive_weights[index])
            .unwrap_or(0.0)
    }
}

impl Default for BotPolicy {
    fn default() -> BotPolicy {
        BotPolicy {
            kite_radius: 260.0,
            prefer_evolutions: true,
            passive_weights: BotPolicy::DEFAULT_WEIGHTS,
        }
    }
}

/// Бот, принимающий решение на каждый кадр.
#[derive(Debug, Clone)]
pub struct Bot {
    pub policy: BotPolicy,
    /// Фаза блуждания; выбирается из `Rng` при первом решении.
    phase: Option<f32>,
}

impl Default for Bot {
    fn default() -> Bot {
        Bot::new()
    }
}

impl Bot {
    pub fn new() -> Bot {
        Bot::with_policy(BotPolicy::default())
    }

    pub fn with_policy(policy: BotPolicy) -> Bot {
        Bot {
            policy,
            phase: None,
        }
    }

    /// Решение на текущий кадр: движение, прицел, выбор карточки.
    pub fn decide(&mut self, game: &Game, rng: &mut Rng) -> InputState {
        match &game.state {
            State::Paused => InputState {
                toggle_pause: true,
                ..InputState::default()
            },
            State::GameOver | State::Victory => InputState::default(),
            State::LevelUp(choices) => self.decide_level_up(game, choices),
            State::Shop => {
                let buy = game.shop.as_ref().and_then(|shop| {
                    shop.offers
                        .iter()
                        .position(|offer| game.earned_gold >= offer.price as u64)
                });
                InputState {
                    choose_upgrade: buy,
                    skip: buy.is_none(),
                    ..InputState::default()
                }
            }
            State::Playing => self.decide_playing(game, rng),
        }
    }

    /// Выбор карточки левелапа по индексу (0..3).
    ///
    /// `None` — ни одна карточка не стоит выбора: пул пуст или в нём только
    /// мелкое золото (тогда выгоднее пропуск или реролл).
    pub fn pick_choice(&mut self, game: &Game, choices: &[Choice]) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (index, choice) in choices.iter().enumerate() {
            let score = self.score_choice(game, *choice);
            if best.map(|(_, top)| score > top).unwrap_or(true) {
                best = Some((index, score));
            }
        }
        let (index, _) = best?;
        match choices[index] {
            Choice::Gold(amount) if amount < SKIP_GOLD => None,
            _ => Some(index),
        }
    }

    /// Ценность карточки: чем больше, тем лучше. Порядок «слоёв» по брифу:
    /// эволюция > улучшение оружия > новое оружие > пассивка > золото.
    pub fn score_choice(&self, game: &Game, choice: Choice) -> f32 {
        match choice {
            Choice::Evolve(_) | Choice::EvolveAlt(_) => {
                if self.policy.prefer_evolutions {
                    1000.0
                } else {
                    60.0
                }
            }
            Choice::Relic(_) => {
                // Реликвии редкие и меняют правила забега — берём почти всегда.
                90.0
            }
            Choice::Gear(_, tier) => {
                // Гир даёт статы; качество важнее, но эволюции всё равно выше.
                40.0 + tier as f32 * 8.0
            }
            Choice::Weapon(kind) => match game.weapon(kind) {
                Some(weapon) => 88.0 + weapon.level as f32 * 1.5,
                None => {
                    let owned = game.weapons.len().min(MAX_WEAPONS);
                    if owned < 3 {
                        96.0 - owned as f32 * 3.0
                    } else {
                        66.0 - (owned - 3) as f32 * 5.0
                    }
                }
            },
            Choice::Passive(kind) => {
                let mut score = 12.0 * self.policy.weight(kind);
                let health = game.hp_fraction();
                // Бот раньше переоценивал урон и недобирал защиту. Вес лечения,
                // брони и скорости теперь адаптируется к состоянию забега.
                score += match kind {
                    PassiveKind::Armor => (1.0 - health).max(0.0) * 22.0,
                    PassiveKind::Regen => (1.0 - health).max(0.0) * 25.0,
                    PassiveKind::Haste => {
                        if game.wave >= 5 {
                            5.0
                        } else {
                            0.0
                        }
                    }
                    PassiveKind::Might | PassiveKind::Cooldown => {
                        if health > 0.55 {
                            7.0
                        } else {
                            2.0
                        }
                    }
                    _ => 0.0,
                };
                if self.policy.prefer_evolutions {
                    if self.completes_evolution(game, kind) {
                        // Оружие уже на максимуме и ждёт эту пассивку.
                        score += 150.0;
                    } else if self.pairs_with_owned_weapon(game, kind) {
                        score += 7.0;
                    }
                }
                score
            }
            Choice::Gold(amount) => amount.min(50) as f32 / 50.0,
        }
    }

    fn completes_evolution(&self, game: &Game, kind: PassiveKind) -> bool {
        game.passive_level(kind) < 3
            && game.weapons.iter().any(|weapon| {
                !weapon.evolved && weapon.maxed() && weapon.kind.evolution_passive() == Some(kind)
            })
    }

    fn pairs_with_owned_weapon(&self, game: &Game, kind: PassiveKind) -> bool {
        game.weapons
            .iter()
            .any(|weapon| !weapon.evolved && weapon.kind.evolution_passive() == Some(kind))
    }

    fn decide_level_up(&mut self, game: &Game, choices: &[Choice]) -> InputState {
        let mut input = InputState {
            aim: game.player.pos,
            ..InputState::default()
        };
        match self.pick_choice(game, choices) {
            Some(index) => {
                let weak = self.score_choice(game, choices[index]) < BAD_SCORE;
                if weak && game.rerolls > 0 {
                    input.reroll = true;
                } else {
                    input.choose_upgrade = Some(index);
                }
            }
            None => {
                if game.rerolls > 0 {
                    input.reroll = true;
                } else {
                    input.skip = true;
                }
            }
        }
        input
    }

    /// Радиус кайтинга с поправкой на оружие ближнего боя.
    ///
    /// Политика «держать дистанцию 260 px» не даёт работать орбитам и ауре:
    /// враги не подходят в зону поражения, волна не закрывается и забег
    /// зависает. Поэтому у героев с ближним стартовым оружием (Оракул — орбиты,
    /// Авангард — аура) бот подходит ближе, по фактическому радиусу поражения,
    /// но не меньше 60 px. У остальных героев политика не меняется.
    fn effective_kite_radius(&self, game: &Game) -> f32 {
        let mut radius = self.policy.kite_radius.max(1.0);
        let close_hero = matches!(
            game.character,
            CharacterKind::Oracle | CharacterKind::Vanguard
        );
        if !close_hero {
            return radius;
        }
        if let Some(orbit_radius) = game.orbit_radius() {
            let reach = orbit_radius + 20.0;
            radius = radius.min(reach.max(60.0));
        }
        if let Some(aura) = game.aura_visual_radius() {
            radius = radius.min((aura * 0.85).max(60.0));
        }
        radius
    }

    fn decide_playing(&mut self, game: &Game, rng: &mut Rng) -> InputState {
        let phase = *self
            .phase
            .get_or_insert_with(|| rng.range_f32(0.0, std::f32::consts::TAU));
        let player = game.player.pos;
        let radius = self.effective_kite_radius(game);

        // Угроза: сумма «от врага», ближние врагу весят больше.
        let mut threat = Vec2::ZERO;
        let mut nearest: Option<(Vec2, f32)> = None;
        for (_, enemy) in game.enemies.iter() {
            let distance = enemy.pos.dist(player);
            if distance < radius {
                threat += (player - enemy.pos).normalized() / distance.max(1.0);
            }
            if nearest.map(|(_, best)| distance < best).unwrap_or(true) {
                nearest = Some((enemy.pos, distance));
            }
        }
        let nearest_distance = nearest.map(|(_, distance)| distance).unwrap_or(f32::MAX);
        let urgency = (1.0 - nearest_distance / radius).clamp(0.0, 1.0);

        let mut steer = Vec2::ZERO;

        // 1. Кайтинг: спиной к врагам + снос в сторону центра, чтобы не прижаться к стене.
        let flee = threat.normalized();
        if flee.len_sq() > 0.01 {
            let side = if flee.perp().dot(-player) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            steer += flee * (0.4 + urgency) + flee.perp() * (side * 0.45 * urgency);
        }

        // 2. Лут: когда врагов рядом нет, идём за ценным.
        if let Some(target) = self.best_loot(game) {
            steer += (target - player).normalized() * (0.75 * (1.0 - urgency));
        }

        // 3. Опасные зоны босса и вражеские снаряды.
        for hazard in &game.hazards {
            let distance = hazard.pos.dist(player);
            if distance < hazard.radius + 70.0 {
                steer += (player - hazard.pos).normalized() * 2.5;
            }
        }
        for bullet in &game.enemy_bullets {
            let to_player = player - bullet.pos;
            if to_player.len_sq() < 140.0 * 140.0 && bullet.vel.dot(to_player) > 0.0 {
                let lateral = bullet.vel.perp().normalized();
                let side = if lateral.dot(to_player) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                steer += lateral * side * 1.2;
            }
        }

        // 4. Стены арены.
        steer += wall_push(player);

        // 5. Если делать нечего — неспешно блуждаем (детерминированно от времени).
        if steer.len_sq() < 1e-4 {
            let t = game.elapsed;
            steer =
                Vec2::new((t * 0.9 + phase).sin(), (t * 1.3 + phase).cos()) * 0.8 - player * 0.0004;
        }

        let aim = match nearest {
            Some((position, _)) => position,
            None => {
                let heading = steer.normalized();
                if heading.len_sq() > 0.0 {
                    player + heading * 300.0
                } else {
                    player + Vec2::new(300.0, 0.0)
                }
            }
        };

        let close_enemies = game
            .enemies
            .iter()
            .filter(|(_, enemy)| enemy.pos.dist(player) < 150.0)
            .count();
        let danger = game.hp_fraction() < 0.45 || close_enemies >= 3;

        InputState {
            move_dir: steer,
            aim,
            ability: danger && game.ability_ready(),
            ..InputState::default()
        }
    }

    /// Самый ценный лут поблизости: `ценность / (расстояние + 60)`.
    fn best_loot(&self, game: &Game) -> Option<Vec2> {
        let player = game.player.pos;
        let hp_fraction = game.hp_fraction();
        let crowded = game.enemies.len() > 40;
        let mut best: Option<(Vec2, f32)> = None;
        for pickup in &game.pickups {
            let distance = pickup.pos.dist(player);
            if distance > LOOT_RANGE {
                continue;
            }
            let value = match pickup.kind {
                PickupKind::Gem { .. } => 1.0,
                PickupKind::Coin { .. } => 0.8,
                PickupKind::Medkit { .. } => {
                    if hp_fraction < 0.6 {
                        3.0
                    } else {
                        0.2
                    }
                }
                PickupKind::Magnet => 1.5,
                PickupKind::Bomb => {
                    if crowded {
                        2.5
                    } else {
                        0.5
                    }
                }
                PickupKind::Chest => 4.0,
            };
            let score = value / (distance + 60.0);
            if best.map(|(_, top)| score > top).unwrap_or(true) {
                best = Some((pickup.pos, score));
            }
        }
        best.map(|(position, _)| position)
    }
}

/// Отталкивание от границ арены: растёт линейно внутри `WALL_MARGIN`.
fn wall_push(player: Vec2) -> Vec2 {
    let edge = |position: f32, half: f32| -> f32 {
        let from_max = ((position - (half - WALL_MARGIN)) / WALL_MARGIN).clamp(0.0, 1.0);
        let from_min = ((-position - (half - WALL_MARGIN)) / WALL_MARGIN).clamp(0.0, 1.0);
        (from_min - from_max) * 1.6
    };
    Vec2::new(edge(player.x, ARENA_HALF.x), edge(player.y, ARENA_HALF.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characters::CharacterKind;
    use crate::game::{arena_rect, Enemy, EnemyKind, Passive, Pickup, WeaponKind};
    use crate::meta::MetaProgress;

    fn new_game(seed: u64) -> Game {
        Game::new(CharacterKind::Ranger, &MetaProgress::default(), seed)
    }

    fn quiet_game(seed: u64) -> Game {
        let mut game = new_game(seed);
        game.enemies.clear();
        game.pickups.clear();
        game.hazards.clear();
        game.enemy_bullets.clear();
        game
    }

    fn decide(game: &Game) -> InputState {
        Bot::new().decide(game, &mut Rng::new(7))
    }

    #[test]
    fn bot_picks_evolution_when_available() {
        let mut game = new_game(1);
        game.weapons[0].level = WeaponKind::MAX_LEVEL;
        game.passives.push(Passive {
            kind: PassiveKind::Cooldown,
            level: 3,
        });
        assert!(game.evolution_ready(WeaponKind::Pistol));
        game.state = State::LevelUp(vec![
            Choice::Passive(PassiveKind::Might),
            Choice::Evolve(WeaponKind::Pistol),
            Choice::Weapon(WeaponKind::Knife),
        ]);
        let input = decide(&game);
        assert_eq!(input.choose_upgrade, Some(1));
        assert!(!input.reroll && !input.skip);
    }

    #[test]
    fn bot_prefers_weapon_upgrade_over_passive_and_gold() {
        let mut game = new_game(2);
        game.state = State::LevelUp(vec![
            Choice::Gold(50),
            Choice::Passive(PassiveKind::Might),
            Choice::Weapon(WeaponKind::Pistol),
        ]);
        assert_eq!(decide(&game).choose_upgrade, Some(2));
    }

    #[test]
    fn bot_takes_passive_that_completes_a_ready_weapon() {
        let mut game = new_game(3);
        game.weapons[0].level = WeaponKind::MAX_LEVEL;
        game.state = State::LevelUp(vec![
            Choice::Weapon(WeaponKind::Knife),
            Choice::Passive(PassiveKind::Cooldown),
            Choice::Passive(PassiveKind::Luck),
        ]);
        // Пистолет на максимуме ждёт «Перезарядку» для эволюции.
        assert_eq!(decide(&game).choose_upgrade, Some(1));
    }

    #[test]
    fn bot_follows_passive_weights() {
        let mut game = new_game(4);
        game.state = State::LevelUp(vec![
            Choice::Passive(PassiveKind::Luck),
            Choice::Passive(PassiveKind::Regen),
            Choice::Passive(PassiveKind::Magnet),
        ]);
        let mut weights = [0.0; 8];
        weights[PassiveKind::ALL
            .iter()
            .position(|kind| *kind == PassiveKind::Magnet)
            .unwrap()] = 1.0;
        let mut bot = Bot::with_policy(BotPolicy {
            passive_weights: weights,
            prefer_evolutions: false,
            ..BotPolicy::default()
        });
        let input = bot.decide(&game, &mut Rng::new(1));
        assert_eq!(input.choose_upgrade, Some(2));
    }

    #[test]
    fn bot_rerolls() {
        let mut game = new_game(5);
        assert!(game.rerolls > 0);
        game.state = State::LevelUp(vec![Choice::Gold(5), Choice::Gold(5), Choice::Gold(5)]);
        let input = decide(&game);
        assert!(input.reroll);
        assert_eq!(input.choose_upgrade, None);
        assert!(!input.skip);
    }

    #[test]
    fn bot_skips_when_no_good_choice() {
        let mut game = new_game(6);
        game.rerolls = 0;
        game.state = State::LevelUp(vec![Choice::Gold(5), Choice::Gold(5), Choice::Gold(5)]);
        let input = decide(&game);
        assert!(input.skip);
        assert_eq!(input.choose_upgrade, None);
        assert!(!input.reroll);
    }

    #[test]
    fn bot_takes_big_gold_instead_of_skipping() {
        let mut game = new_game(7);
        game.rerolls = 0;
        game.state = State::LevelUp(vec![Choice::Gold(50)]);
        let input = decide(&game);
        assert_eq!(input.choose_upgrade, Some(0));
        assert!(!input.skip);
    }

    #[test]
    fn bot_rerolls_a_weak_pool_only_while_charges_remain() {
        let mut game = new_game(8);
        game.state = State::LevelUp(vec![Choice::Passive(PassiveKind::Luck)]);
        assert!(decide(&game).reroll);
        game.rerolls = 0;
        let input = decide(&game);
        assert_eq!(input.choose_upgrade, Some(0));
        assert!(!input.reroll);
    }

    #[test]
    fn bot_unpauses_and_ignores_finished_runs() {
        let mut game = new_game(9);
        game.state = State::Paused;
        assert!(decide(&game).toggle_pause);
        game.state = State::GameOver;
        let input = decide(&game);
        assert!(!input.restart && !input.toggle_pause);
    }

    #[test]
    fn bot_moves_away_from_nearest_enemy() {
        let mut game = quiet_game(10);
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(100.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let input = decide(&game);
        assert!(input.move_dir.x < 0.0, "move_dir = {:?}", input.move_dir);
        assert!(input.aim.x > 0.0, "aim = {:?}", input.aim);
    }

    #[test]
    fn bot_aims_at_the_nearest_enemy() {
        let mut game = quiet_game(11);
        let far = Vec2::new(0.0, 400.0);
        let near = Vec2::new(-150.0, 0.0);
        game.enemies
            .insert(Enemy::new(EnemyKind::Chaser, far, 1.0, 1.0, 1.0));
        game.enemies
            .insert(Enemy::new(EnemyKind::Chaser, near, 1.0, 1.0, 1.0));
        assert_eq!(decide(&game).aim, near);
    }

    #[test]
    fn bot_collects_loot_when_the_coast_is_clear() {
        let mut game = quiet_game(12);
        game.pickups.push(Pickup {
            pos: Vec2::new(300.0, 0.0),
            kind: PickupKind::Gem { value: 5.0 },
            collected: false,
        });
        let input = decide(&game);
        assert!(input.move_dir.x > 0.0, "move_dir = {:?}", input.move_dir);
    }

    #[test]
    fn bot_is_pushed_off_the_wall() {
        let mut game = quiet_game(13);
        game.player.pos = Vec2::new(ARENA_HALF.x - 10.0, 0.0);
        assert!(decide(&game).move_dir.x < 0.0);
        game.player.pos = Vec2::new(0.0, -ARENA_HALF.y + 10.0);
        assert!(decide(&game).move_dir.y > 0.0);
    }

    #[test]
    fn bot_steps_out_of_a_boss_hazard() {
        let mut game = quiet_game(14);
        game.hazards.push(crate::game::Hazard {
            pos: Vec2::new(-20.0, 0.0),
            radius: 90.0,
            warn: 1.0,
            damage: 30.0,
        });
        let input = decide(&game);
        assert!(input.move_dir.x > 0.0, "move_dir = {:?}", input.move_dir);
    }

    #[test]
    fn bot_never_leaves_the_arena_and_keeps_moving() {
        let mut game = new_game(15);
        let meta = MetaProgress::default();
        let mut bot = Bot::new();
        let mut rng = Rng::new(15);
        let rect = arena_rect();
        let mut travelled = 0.0;
        let mut last = game.player.pos;
        for _ in 0..3_600 {
            let input = bot.decide(&game, &mut rng);
            game.update(1.0 / 60.0, &input, &meta);
            assert!(rect.contains_point(game.player.pos));
            travelled += game.player.pos.dist(last);
            last = game.player.pos;
            if matches!(game.state, State::GameOver | State::Victory) {
                break;
            }
        }
        assert!(travelled > 200.0, "bot barely moved: {travelled}");
    }

    /// Игрок, стоящий на месте, должен умирать заметно раньше кайтящего бота.
    #[test]
    fn kiting_bot_outlives_an_idle_player() {
        fn survival(seed: u64, idle: bool) -> f32 {
            let meta = MetaProgress::default();
            let mut game = Game::new(CharacterKind::Ranger, &meta, seed);
            let mut bot = Bot::new();
            let mut rng = Rng::new(seed);
            for _ in 0..60 * 90 {
                if matches!(game.state, State::GameOver | State::Victory) {
                    break;
                }
                let mut input = bot.decide(&game, &mut rng);
                if idle {
                    input.move_dir = Vec2::ZERO;
                }
                game.update(1.0 / 60.0, &input, &meta);
            }
            game.elapsed
        }
        let seeds = 1..=4u64;
        let active: f32 = seeds.clone().map(|seed| survival(seed, false)).sum();
        let idle: f32 = seeds.map(|seed| survival(seed, true)).sum();
        assert!(active > idle * 2.0, "active {active} vs idle {idle}");
    }

    #[test]
    fn same_inputs_give_same_decisions() {
        let game = new_game(16);
        let a = Bot::new().decide(&game, &mut Rng::new(99));
        let b = Bot::new().decide(&game, &mut Rng::new(99));
        assert_eq!(a.move_dir, b.move_dir);
        assert_eq!(a.aim, b.aim);
    }

    #[test]
    fn bot_adapts_passive_choices_to_low_health() {
        let mut game = quiet_game(44);
        game.player.hp = game.player.max_hp * 0.25;
        let bot = Bot::new();
        let armor = bot.score_choice(&game, Choice::Passive(PassiveKind::Armor));
        let might = bot.score_choice(&game, Choice::Passive(PassiveKind::Might));
        assert!(armor > might);
    }

    #[test]
    fn bot_builds_a_broader_arsenal_before_overstacking_one_weapon() {
        let game = quiet_game(45);
        let bot = Bot::new();
        let new_weapon = bot.score_choice(&game, Choice::Weapon(WeaponKind::Knife));
        let passive = bot.score_choice(&game, Choice::Passive(PassiveKind::Might));
        assert!(new_weapon > passive);
    }

    #[test]
    fn bot_dashes_when_surrounded_or_low_health() {
        let mut game = Game::new(
            crate::characters::CharacterKind::Ranger,
            &crate::meta::MetaProgress::default(),
            77,
        );
        game.enemies.clear();
        for index in 0..3 {
            game.enemies.insert(crate::game::Enemy::new(
                crate::game::EnemyKind::Chaser,
                Vec2::new(20.0 + index as f32 * 5.0, 0.0),
                1.0,
                1.0,
                1.0,
            ));
        }
        game.player.hp = game.player.max_hp * 0.3;
        let mut bot = Bot::new();
        let mut rng = Rng::new(1);
        let input = bot.decide(&game, &mut rng);
        assert!(input.ability, "бот должен использовать рывок в опасности");
    }
}

```

---

## `src/camera.rs`

```rust
//! Camera: smooth follow plus screen shake, and the world/screen transforms.

use crate::math::{clamp, Vec2};

/// Trauma-based shake: hits add trauma, it decays, the offset is trauma^2 so
/// small taps barely move the view.
#[derive(Debug, Clone, Default)]
pub struct ScreenShake {
    pub trauma: f32,
    pub offset: Vec2,
    phase: f32,
}

impl ScreenShake {
    pub fn add(&mut self, amount: f32) {
        self.trauma = clamp(self.trauma + amount, 0.0, 1.0);
    }

    pub fn update(&mut self, dt: f32) {
        self.trauma = (self.trauma - dt * 1.6).max(0.0);
        self.phase += dt;
        let magnitude = self.trauma * self.trauma * 22.0;
        self.offset = Vec2::new((self.phase * 57.0).sin(), (self.phase * 43.0).cos()) * magnitude;
    }
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub center: Vec2,
    /// Half of the visible world area, in world units.
    pub half_size: Vec2,
    pub shake: ScreenShake,
}

impl Camera {
    pub fn new(half_size: Vec2) -> Camera {
        Camera {
            center: Vec2::ZERO,
            half_size,
            shake: ScreenShake::default(),
        }
    }

    /// Exponential-ish follow towards `target`.
    pub fn follow(&mut self, target: Vec2, dt: f32, stiffness: f32) {
        let t = (dt * stiffness).min(1.0);
        self.center = self.center.lerp(target, t);
    }

    pub fn scale(&self, screen_size: Vec2) -> f32 {
        screen_size.x / (self.half_size.x * 2.0)
    }

    pub fn world_to_screen(&self, world: Vec2, screen_size: Vec2) -> Vec2 {
        let scale = self.scale(screen_size);
        (world - self.center) * scale + screen_size * 0.5 + self.shake.offset
    }

    pub fn screen_to_world(&self, screen: Vec2, screen_size: Vec2) -> Vec2 {
        let scale = self.scale(screen_size);
        (screen - screen_size * 0.5 - self.shake.offset) / scale + self.center
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_screen_roundtrip() {
        let mut camera = Camera::new(Vec2::new(800.0, 450.0));
        camera.center = Vec2::new(120.0, -40.0);
        let screen = Vec2::new(1280.0, 720.0);
        for world in [
            Vec2::new(120.0, -40.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(-500.0, 300.0),
        ] {
            let projected = camera.world_to_screen(world, screen);
            let back = camera.screen_to_world(projected, screen);
            assert!((back.x - world.x).abs() < 1e-3, "{back:?}");
            assert!((back.y - world.y).abs() < 1e-3, "{back:?}");
        }
        let center_screen = camera.world_to_screen(camera.center, screen);
        assert!((center_screen.x - 640.0).abs() < 1e-3);
        assert!((center_screen.y - 360.0).abs() < 1e-3);
    }

    #[test]
    fn follow_moves_towards_target() {
        let mut camera = Camera::new(Vec2::new(800.0, 450.0));
        camera.center = Vec2::ZERO;
        camera.follow(Vec2::new(100.0, 0.0), 0.1, 8.0);
        assert!(camera.center.x > 0.0 && camera.center.x < 100.0);
        for _ in 0..100 {
            camera.follow(Vec2::new(100.0, 0.0), 0.1, 8.0);
        }
        assert!((camera.center.x - 100.0).abs() < 1.0);
    }

    #[test]
    fn shake_decays_to_zero() {
        let mut shake = ScreenShake::default();
        shake.add(1.0);
        assert!(shake.trauma > 0.9);
        for _ in 0..300 {
            shake.update(1.0 / 60.0);
        }
        assert_eq!(shake.trauma, 0.0);
        assert_eq!(shake.offset, Vec2::ZERO);
    }
}

```

---

## `src/characters.rs`

```rust
//! Игровые персонажи: разное стартовое оружие и склонности.

use crate::game::{Stats, WeaponKind};
use crate::meta::{Achievement, MetaProgress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterKind {
    Ranger,
    Juggernaut,
    Oracle,
    Arcanist,
    Vanguard,
    Engineer,
}

impl CharacterKind {
    pub const ALL: [CharacterKind; 6] = [
        CharacterKind::Ranger,
        CharacterKind::Juggernaut,
        CharacterKind::Oracle,
        CharacterKind::Arcanist,
        CharacterKind::Vanguard,
        CharacterKind::Engineer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "Рейнджер",
            CharacterKind::Juggernaut => "Джаггернаут",
            CharacterKind::Oracle => "Оракул",
            CharacterKind::Arcanist => "Арканист",
            CharacterKind::Vanguard => "Авангард",
            CharacterKind::Engineer => "Инженер",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            CharacterKind::Ranger => "быстрые ноги и пистолет",
            CharacterKind::Juggernaut => "тяжёлая броня, дробовик",
            CharacterKind::Oracle => "маг орбитального ближнего боя",
            CharacterKind::Arcanist => "молнии, удача и контроль",
            CharacterKind::Vanguard => "непробиваемая линия обороны",
            CharacterKind::Engineer => "мины, площадь и сбор ресурсов",
        }
    }

    pub fn starting_weapon(self) -> WeaponKind {
        match self {
            CharacterKind::Ranger => WeaponKind::Pistol,
            CharacterKind::Juggernaut => WeaponKind::Shotgun,
            CharacterKind::Oracle => WeaponKind::Orbit,
            CharacterKind::Arcanist => WeaponKind::Lightning,
            CharacterKind::Vanguard => WeaponKind::Aura,
            CharacterKind::Engineer => WeaponKind::Mine,
        }
    }

    /// Бонусы персонажа поверх базовых и мета-статов.
    pub fn apply(self, stats: &mut Stats) {
        match self {
            CharacterKind::Ranger => {
                stats.move_speed += 18.0;
                stats.crit_chance += 0.03;
            }
            CharacterKind::Juggernaut => {
                stats.max_hp += 36.0;
                stats.armor += 2.5;
                stats.move_speed -= 8.0;
            }
            CharacterKind::Oracle => {
                // Орбиты требуют близкой дистанции: устойчивость и площадь
                // компенсируют риск ближнего боя, не превращая героя в танка.
                stats.might += 0.18;
                stats.regen += 0.8;
                stats.area += 0.12;
                stats.max_hp -= 5.0;
            }
            CharacterKind::Arcanist => {
                stats.cooldown -= 0.10;
                stats.luck += 0.20;
                stats.max_hp -= 6.0;
            }
            CharacterKind::Vanguard => {
                // Аура должна наносить урон в гуще врагов; усиливаем её
                // выживаемость и убираем чрезмерный штраф к мобильности.
                stats.max_hp += 48.0;
                stats.armor += 2.5;
                stats.regen += 0.25;
                stats.move_speed -= 14.0;
            }
            CharacterKind::Engineer => {
                stats.area += 0.22;
                stats.magnet += 0.30;
                stats.regen += 0.2;
                stats.move_speed -= 5.0;
            }
        }
    }

    /// New heroes are earned through long-term milestones; the original trio stays open.
    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        match self {
            Self::Ranger | Self::Juggernaut | Self::Oracle => true,
            Self::Arcanist => meta.unlocked(Achievement::Wave10),
            Self::Vanguard => meta.unlocked(Achievement::FirstVictory),
            Self::Engineer => meta.unlocked(Achievement::RelicMaster),
        }
    }

    pub fn index(self) -> usize {
        match self {
            CharacterKind::Ranger => 0,
            CharacterKind::Juggernaut => 1,
            CharacterKind::Oracle => 2,
            CharacterKind::Arcanist => 3,
            CharacterKind::Vanguard => 4,
            CharacterKind::Engineer => 5,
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

    #[test]
    fn close_range_characters_have_enough_sustain_to_commit() {
        let mut oracle = Stats::default();
        CharacterKind::Oracle.apply(&mut oracle);
        let mut vanguard = Stats::default();
        CharacterKind::Vanguard.apply(&mut vanguard);
        assert!(oracle.regen >= 0.8);
        assert!(oracle.area > 1.0);
        assert!(vanguard.max_hp >= 148.0);
        assert!(vanguard.armor >= 2.5);
        assert!(vanguard.move_speed >= 210.0);
    }

    #[test]
    fn every_character_keeps_viable_base_health_and_mobility() {
        for character in CharacterKind::ALL {
            let mut stats = Stats::default();
            character.apply(&mut stats);
            assert!(stats.max_hp >= 90.0, "{} health", character.name());
            assert!(stats.move_speed >= 200.0, "{} speed", character.name());
            assert!(stats.cooldown >= 0.8, "{} cooldown", character.name());
        }
    }
}

```

---

## `src/contracts.rs`

```rust
//! Run contracts: optional objectives that add a second decision layer to every run.
//! Contract state is ephemeral and is never serialized into the meta save.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractKind {
    Exterminator,
    EliteHunter,
    BossBreaker,
    Quartermaster,
    Evolutionist,
    Endurance,
}

#[derive(Debug, Clone)]
pub struct RunContract {
    pub kind: ContractKind,
    pub progress: f32,
    pub target: f32,
    pub reward: u64,
    pub completed: bool,
}

impl RunContract {
    /// Seeded selection keeps replays deterministic without consuming combat RNG.
    pub fn for_seed(seed: u64) -> Self {
        let kind = match seed % 6 {
            0 => ContractKind::Exterminator,
            1 => ContractKind::EliteHunter,
            2 => ContractKind::BossBreaker,
            3 => ContractKind::Quartermaster,
            4 => ContractKind::Evolutionist,
            _ => ContractKind::Endurance,
        };
        let (target, reward) = match kind {
            ContractKind::Exterminator => (100.0, 70),
            ContractKind::EliteHunter => (3.0, 90),
            ContractKind::BossBreaker => (2.0, 110),
            ContractKind::Quartermaster => (350.0, 85),
            ContractKind::Evolutionist => (1.0, 100),
            ContractKind::Endurance => (180.0, 80),
        };
        Self {
            kind,
            progress: 0.0,
            target,
            reward,
            completed: false,
        }
    }

    pub fn title(&self) -> &'static str {
        match self.kind {
            ContractKind::Exterminator => "Зачистка",
            ContractKind::EliteHunter => "Охота на элиту",
            ContractKind::BossBreaker => "Палач боссов",
            ContractKind::Quartermaster => "Сбор ресурсов",
            ContractKind::Evolutionist => "Высшая форма",
            ContractKind::Endurance => "Испытание выносливости",
        }
    }

    pub fn description(&self) -> &'static str {
        match self.kind {
            ContractKind::Exterminator => "Уничтожьте 100 противников",
            ContractKind::EliteHunter => "Победите 3 элитных врагов",
            ContractKind::BossBreaker => "Победите 2 боссов",
            ContractKind::Quartermaster => "Соберите 350 единиц опыта",
            ContractKind::Evolutionist => "Эволюционируйте любое оружие",
            ContractKind::Endurance => "Продержитесь 180 секунд",
        }
    }

    /// Returns true only on the frame the contract is completed.
    pub fn update(
        &mut self,
        kills: u32,
        elite_kills: u32,
        boss_kills: u32,
        xp_collected: f64,
        elapsed: f32,
        evolved: bool,
    ) -> bool {
        if self.completed {
            return false;
        }
        self.progress = match self.kind {
            ContractKind::Exterminator => kills as f32,
            ContractKind::EliteHunter => elite_kills as f32,
            ContractKind::BossBreaker => boss_kills as f32,
            ContractKind::Quartermaster => xp_collected as f32,
            ContractKind::Evolutionist => {
                if evolved {
                    1.0
                } else {
                    0.0
                }
            }
            ContractKind::Endurance => elapsed,
        }
        .min(self.target);
        if self.progress >= self.target {
            self.completed = true;
            true
        } else {
            false
        }
    }

    pub fn fraction(&self) -> f32 {
        if self.target <= 0.0 {
            0.0
        } else {
            (self.progress / self.target).clamp(0.0, 1.0)
        }
    }

    pub fn progress_text(&self) -> String {
        match self.kind {
            ContractKind::Quartermaster => format!("{:.0}/{:.0} XP", self.progress, self.target),
            ContractKind::Endurance => format!("{:.0}/{:.0} сек", self.progress, self.target),
            _ => format!("{:.0}/{:.0}", self.progress, self.target),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_selection_is_deterministic() {
        assert_eq!(
            RunContract::for_seed(42).kind,
            RunContract::for_seed(42).kind
        );
        assert_ne!(RunContract::for_seed(1).kind, RunContract::for_seed(2).kind);
    }

    #[test]
    fn reward_is_claimed_only_once() {
        let mut contract = RunContract::for_seed(0);
        assert!(contract.update(100, 0, 0, 0.0, 0.0, false));
        assert!(!contract.update(120, 0, 0, 0.0, 0.0, false));
        assert!(contract.completed);
    }

    #[test]
    fn endurance_contract_tracks_elapsed_time() {
        let mut contract = RunContract::for_seed(5);
        assert!(!contract.update(0, 0, 0, 0.0, 179.0, false));
        assert!(contract.update(0, 0, 0, 0.0, 180.0, false));
    }
}

```

---

## `src/ecs.rs`

```rust
//! Entity storage with generational ids.
//!
//! A slot index is reused after removal, but its generation is bumped, so stale
//! ids never touch the new value. This is the classic small-game ECS building
//! block and it keeps enemy lists dense and cache-friendly.

/// Stable handle to one stored value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(u64);

impl Entity {
    fn new(index: u32, generation: u32) -> Entity {
        Entity(((generation as u64) << 32) | index as u64)
    }

    pub fn index(self) -> u32 {
        (self.0 & 0xFFFF_FFFF) as u32
    }

    pub fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

/// Dense storage with stable-but-versioned ids.
#[derive(Debug, Clone)]
pub struct Slab<T> {
    slots: Vec<Option<T>>,
    generations: Vec<u32>,
    free: Vec<u32>,
}

impl<T> Default for Slab<T> {
    fn default() -> Self {
        Slab {
            slots: Vec::new(),
            generations: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl<T> Slab<T> {
    pub fn new() -> Slab<T> {
        Slab::default()
    }

    pub fn insert(&mut self, value: T) -> Entity {
        if let Some(index) = self.free.pop() {
            self.slots[index as usize] = Some(value);
            Entity::new(index, self.generations[index as usize])
        } else {
            let index = self.slots.len() as u32;
            self.slots.push(Some(value));
            self.generations.push(0);
            Entity::new(index, 0)
        }
    }

    pub fn get(&self, entity: Entity) -> Option<&T> {
        let index = entity.index() as usize;
        match self.slots.get(index) {
            Some(Some(value)) if entity.generation() == self.generations[index] => Some(value),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        let index = entity.index() as usize;
        match self.slots.get_mut(index) {
            Some(Some(value)) if entity.generation() == self.generations[index] => Some(value),
            _ => None,
        }
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.get(entity).is_some()
    }

    pub fn remove(&mut self, entity: Entity) -> Option<T> {
        if !self.contains(entity) {
            return None;
        }
        let index = entity.index() as usize;
        let value = self.slots[index].take();
        // Bump the generation so old handles become innocent.
        self.generations[index] = self.generations[index].wrapping_add(1);
        self.free.push(entity.index());
        value
    }

    pub fn len(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        self.slots.clear();
        self.generations.clear();
        self.free.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> + '_ {
        self.slots
            .iter()
            .enumerate()
            .filter_map(move |(index, slot)| {
                slot.as_ref()
                    .map(|value| (Entity::new(index as u32, self.generations[index]), value))
            })
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> + '_ {
        let generations = &self.generations;
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, slot)| {
                slot.as_mut()
                    .map(|value| (Entity::new(index as u32, generations[index]), value))
            })
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> + '_ {
        self.slots.iter_mut().filter_map(|slot| slot.as_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_remove() {
        let mut slab: Slab<i32> = Slab::new();
        let a = slab.insert(1);
        let b = slab.insert(2);
        assert_eq!(slab.get(a), Some(&1));
        assert_eq!(slab.get(b), Some(&2));
        assert_eq!(slab.len(), 2);

        assert_eq!(slab.remove(a), Some(1));
        assert_eq!(slab.get(a), None, "removed id must not resolve");
        assert_eq!(slab.get(b), Some(&2));
        assert_eq!(slab.len(), 1);
    }

    #[test]
    fn slot_reuse_bumps_generation() {
        let mut slab: Slab<&'static str> = Slab::new();
        let old = slab.insert("old");
        slab.remove(old);
        let new = slab.insert("new");
        assert_eq!(new.index(), old.index(), "slot should be reused");
        assert_ne!(new.generation(), old.generation());
        assert_eq!(slab.get(new), Some(&"new"));
        assert_eq!(
            slab.get(old),
            None,
            "stale handle must not see the new value"
        );
    }

    #[test]
    fn iteration_visits_live_values() {
        let mut slab: Slab<u32> = Slab::new();
        let a = slab.insert(10);
        slab.insert(20);
        slab.insert(30);
        slab.remove(a);
        let values: Vec<u32> = slab.iter().map(|(_, value)| *value).collect();
        assert_eq!(values, vec![20, 30]);
        assert_eq!(slab.values_mut().count(), 2);
    }
}

```

---

## `src/floating.rs`

```rust
//! Floating combat text: damage numbers, pickups, level-ups.

use crate::math::{Rgba, Vec2};

#[derive(Debug, Clone)]
pub struct FloatText {
    pub pos: Vec2,
    pub text: String,
    pub color: Rgba,
    pub life: f32,
    pub max_life: f32,
    pub rise: f32,
}

#[derive(Debug, Clone, Default)]
pub struct FloatTexts {
    pub list: Vec<FloatText>,
    pub max: usize,
}

impl FloatTexts {
    pub fn new(max: usize) -> FloatTexts {
        FloatTexts {
            list: Vec::new(),
            max: max.max(1),
        }
    }

    pub fn spawn(&mut self, pos: Vec2, text: impl Into<String>, color: Rgba, life: f32, rise: f32) {
        if self.list.len() >= self.max {
            // Drop the oldest so the newest damage is always visible.
            self.list.remove(0);
        }
        self.list.push(FloatText {
            pos,
            text: text.into(),
            color,
            life,
            max_life: life.max(0.01),
            rise,
        });
    }

    pub fn update(&mut self, dt: f32) {
        for text in &mut self.list {
            text.life -= dt;
            text.pos.y -= text.rise * dt;
        }
        self.list.retain(|text| text.life > 0.0);
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_rises_and_expires() {
        let mut texts = FloatTexts::new(8);
        texts.spawn(Vec2::ZERO, "42", Rgba::rgb(255, 255, 255), 0.5, 30.0);
        assert_eq!(texts.len(), 1);
        let start_y = texts.list[0].pos.y;
        texts.update(0.2);
        assert!(texts.list[0].pos.y < start_y);
        texts.update(0.4);
        assert!(texts.is_empty());
    }

    #[test]
    fn oldest_is_dropped_over_budget() {
        let mut texts = FloatTexts::new(2);
        texts.spawn(Vec2::ZERO, "a", Rgba::rgb(255, 0, 0), 1.0, 0.0);
        texts.spawn(Vec2::ZERO, "b", Rgba::rgb(0, 255, 0), 1.0, 0.0);
        texts.spawn(Vec2::ZERO, "c", Rgba::rgb(0, 0, 255), 1.0, 0.0);
        assert_eq!(texts.len(), 2);
        assert_eq!(texts.list[0].text, "b");
        assert_eq!(texts.list[1].text, "c");
    }
}

```

---

## `src/fusion.rs`

```rust
//! Derived weapon convergences. They are rebuilt from owned evolved weapons,
//! so no extra save flags or one-way migration are needed.
use crate::game::{Stats, Weapon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FusionKind {
    StormCircuit,
    SiegeEngine,
    SolarBastion,
    PhantomProtocol,
    AegisArray,
    Thunderclap,
    Nightfall,
    SiegeHunter,
}

impl FusionKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::StormCircuit => "Штормовой контур",
            Self::SiegeEngine => "Осадный двигатель",
            Self::SolarBastion => "Солнечный бастион",
            Self::PhantomProtocol => "Протокол фантома",
            Self::AegisArray => "Эгида авангарда",
            Self::Thunderclap => "Громовой разлом",
            Self::Nightfall => "Покров ночи",
            Self::SiegeHunter => "Охотник осады",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::StormCircuit => "Молния + Пистолет: +12% мощи и +8% крит. шанса",
            Self::SiegeEngine => "Дробовик + Мины: +18% площади и +10% урона",
            Self::SolarBastion => "Орбиты + Аура: +1 броня и +18 максимального HP",
            Self::PhantomProtocol => "Ножи + Бумеранг: -8% перезарядки и +12% скорости",
            Self::AegisArray => "Аура + Пистолет: +1 броня и +10% мощи",
            Self::Thunderclap => "Мины + Молния: +15% площади и +8% крит. шанса",
            Self::Nightfall => "Ножи + Орбиты: +16% скорости и +8% крит. шанса",
            Self::SiegeHunter => "Дробовик + Бумеранг: +12% мощи и +10% удачи",
        }
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::StormCircuit => {
                stats.might += 0.12;
                stats.crit_chance += 0.08;
            }
            Self::SiegeEngine => {
                stats.area += 0.18;
                stats.might += 0.10;
            }
            Self::SolarBastion => {
                stats.armor += 1.0;
                stats.max_hp += 18.0;
            }
            Self::PhantomProtocol => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.40);
                stats.move_speed += 12.0;
            }
            Self::AegisArray => {
                stats.armor += 1.0;
                stats.might += 0.10;
            }
            Self::Thunderclap => {
                stats.area += 0.15;
                stats.crit_chance += 0.08;
            }
            Self::Nightfall => {
                stats.move_speed += 16.0;
                stats.crit_chance += 0.08;
            }
            Self::SiegeHunter => {
                stats.might += 0.12;
                stats.luck += 0.10;
            }
        }
        stats.crit_chance = stats.crit_chance.min(0.75);
    }
}

pub fn active_fusions(weapons: &[Weapon]) -> Vec<FusionKind> {
    let evolved = |kind| {
        weapons
            .iter()
            .any(|weapon| weapon.kind == kind && weapon.evolved)
    };
    let mut result = Vec::with_capacity(8);
    if evolved(crate::game::WeaponKind::Pistol) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::StormCircuit);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Mine) {
        result.push(FusionKind::SiegeEngine);
    }
    if evolved(crate::game::WeaponKind::Orbit) && evolved(crate::game::WeaponKind::Aura) {
        result.push(FusionKind::SolarBastion);
    }
    if evolved(crate::game::WeaponKind::Knife) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::PhantomProtocol);
    }
    if evolved(crate::game::WeaponKind::Aura) && evolved(crate::game::WeaponKind::Pistol) {
        result.push(FusionKind::AegisArray);
    }
    if evolved(crate::game::WeaponKind::Mine) && evolved(crate::game::WeaponKind::Lightning) {
        result.push(FusionKind::Thunderclap);
    }
    if evolved(crate::game::WeaponKind::Knife) && evolved(crate::game::WeaponKind::Orbit) {
        result.push(FusionKind::Nightfall);
    }
    if evolved(crate::game::WeaponKind::Shotgun) && evolved(crate::game::WeaponKind::Boomerang) {
        result.push(FusionKind::SiegeHunter);
    }
    result
}

pub fn apply_fusions(weapons: &[Weapon], stats: &mut Stats) {
    for fusion in active_fusions(weapons) {
        fusion.apply(stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Weapon, WeaponKind};
    #[test]
    fn fusion_requires_both_evolved_weapons() {
        let mut pistol = Weapon::new(WeaponKind::Pistol);
        pistol.evolved = true;
        let mut lightning = Weapon::new(WeaponKind::Lightning);
        assert!(active_fusions(&[pistol.clone(), lightning.clone()]).is_empty());
        lightning.evolved = true;
        assert_eq!(
            active_fusions(&[pistol, lightning]),
            vec![FusionKind::StormCircuit]
        );
    }

    #[test]
    fn fusion_critical_chance_is_capped() {
        let mut stats = Stats {
            crit_chance: 0.72,
            ..Default::default()
        };
        FusionKind::Thunderclap.apply(&mut stats);
        assert_eq!(stats.crit_chance, 0.75);
    }

    #[test]
    fn all_eight_fusions_are_derived_from_their_evolved_pairs() {
        let pairs = [
            (
                WeaponKind::Pistol,
                WeaponKind::Lightning,
                FusionKind::StormCircuit,
            ),
            (
                WeaponKind::Shotgun,
                WeaponKind::Mine,
                FusionKind::SiegeEngine,
            ),
            (
                WeaponKind::Orbit,
                WeaponKind::Aura,
                FusionKind::SolarBastion,
            ),
            (
                WeaponKind::Knife,
                WeaponKind::Boomerang,
                FusionKind::PhantomProtocol,
            ),
            (WeaponKind::Aura, WeaponKind::Pistol, FusionKind::AegisArray),
            (
                WeaponKind::Mine,
                WeaponKind::Lightning,
                FusionKind::Thunderclap,
            ),
            (WeaponKind::Knife, WeaponKind::Orbit, FusionKind::Nightfall),
            (
                WeaponKind::Shotgun,
                WeaponKind::Boomerang,
                FusionKind::SiegeHunter,
            ),
        ];
        for (left, right, expected) in pairs {
            let mut a = Weapon::new(left);
            let mut b = Weapon::new(right);
            a.evolved = true;
            b.evolved = true;
            assert!(active_fusions(&[a, b]).contains(&expected));
        }
    }
}

```

---

## `src/game.rs`

```rust
//! Game rules 2.0 - the survivor-like loop.
//!
//! Pillars taken from the genre (Vampire Survivors, Brotato, Halls of Torment):
//! auto-firing weapons, weapon slots and evolutions, passive items that pair
//! with weapons, level-up cards with rerolls, treasure chests from elites and
//! bosses, boss health bars, permanent gold progression between runs and short
//! repeatable stages with a final boss.

use crate::bosses::{BossArchetype, BossAttack};
use crate::camera::Camera;
use crate::characters::CharacterKind;
use crate::contracts::RunContract;
use crate::ecs::{Entity, Slab};
use crate::floating::FloatTexts;
use crate::gear::{GearKind, ItemRarity};
use crate::math::{clamp, Rect, Rgba, Vec2};
use crate::meta::MetaProgress;
use crate::momentum::KillMomentum;
use crate::particles::{Burst, Particles};
use crate::relics::RelicKind;
use crate::rng::Rng;
use crate::secret_rooms::SecretRoom;
use crate::shop::IntermissionShop;
use crate::spatial::SpatialHash;
use crate::trials::RealmTrial;

/// Half of the playable arena.
pub const ARENA_HALF: Vec2 = Vec2::new(1200.0, 800.0);
pub const PLAYER_RADIUS: f32 = 16.0;
/// Seconds between waves.
pub const WAVE_INTERVAL: f32 = 18.0;
/// Wave at which the final boss appears; killing it wins the run.
pub const WAVES_TO_WIN: u32 = 15;
pub const MAX_WEAPONS: usize = 6;

const BOSS_EVERY_N_WAVES: u32 = 3;
const ELITE_INTERVAL: f32 = 30.0;

/// Кулдаун активной способности (рывок).
pub const ABILITY_COOLDOWN: f32 = 5.0;
const DASH_TIME: f32 = 0.18;
const DASH_SPEED: f32 = 950.0;
const DASH_INVULN: f32 = 0.35;

pub const COLOR_PLAYER: Rgba = Rgba::rgb(94, 234, 212);
pub const COLOR_BULLET: Rgba = Rgba::rgb(253, 224, 71);
pub const COLOR_GEM: Rgba = Rgba::rgb(74, 222, 128);
pub const COLOR_COIN: Rgba = Rgba::rgb(250, 204, 21);
pub const COLOR_CRIT: Rgba = Rgba::rgb(255, 236, 120);

pub fn arena_rect() -> Rect {
    Rect::from_center(Vec2::ZERO, ARENA_HALF)
}

/// Run difficulty ("curse" in genre terms): tougher enemies, better rewards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Normal,
    Cursed,
    Nightmare,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [
        Difficulty::Normal,
        Difficulty::Cursed,
        Difficulty::Nightmare,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Normal => "Обычная",
            Difficulty::Cursed => "Проклятая",
            Difficulty::Nightmare => "Кошмар",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Difficulty::Normal => "стандартные враги и награды",
            Difficulty::Cursed => "+25% HP и скорости врагов, +25% золота",
            Difficulty::Nightmare => "+50% HP и скорости врагов, +50% золота",
        }
    }

    pub fn hp_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.0,
            Difficulty::Cursed => 1.25,
            Difficulty::Nightmare => 1.5,
        }
    }

    pub fn speed_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.0,
            Difficulty::Cursed => 1.12,
            Difficulty::Nightmare => 1.25,
        }
    }

    pub fn damage_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.0,
            Difficulty::Cursed => 1.15,
            Difficulty::Nightmare => 1.3,
        }
    }

    pub fn gold_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.0,
            Difficulty::Cursed => 1.25,
            Difficulty::Nightmare => 1.5,
        }
    }

    pub fn from_index(index: usize) -> Difficulty {
        Difficulty::ALL
            .get(index)
            .copied()
            .unwrap_or(Difficulty::Normal)
    }

    pub fn index(self) -> usize {
        match self {
            Difficulty::Normal => 0,
            Difficulty::Cursed => 1,
            Difficulty::Nightmare => 2,
        }
    }
}

/// Derived combat stats: base + character + meta upgrades + passives.
#[derive(Debug, Clone)]
pub struct Stats {
    pub max_hp: f32,
    pub regen: f32,
    pub armor: f32,
    pub move_speed: f32,
    pub might: f32,
    pub area: f32,
    /// Cooldown multiplier: lower is faster.
    pub cooldown: f32,
    pub magnet: f32,
    pub crit_chance: f32,
    pub greed: f32,
    pub growth: f32,
    pub luck: f32,
    /// Permanent meta modifiers used by the intermission economy.
    pub shop_discount: f32,
    pub reroll_discount: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Stats {
            max_hp: 100.0,
            regen: 0.0,
            armor: 0.0,
            move_speed: 230.0,
            might: 1.0,
            area: 1.0,
            cooldown: 1.0,
            magnet: 1.0,
            crit_chance: 0.05,
            greed: 1.0,
            growth: 1.0,
            luck: 1.0,
            shop_discount: 0.0,
            reroll_discount: 0.0,
        }
    }
}

/// Passive items that pair with weapons for evolutions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassiveKind {
    Might,
    Armor,
    Regen,
    Haste,
    Area,
    Cooldown,
    Magnet,
    Luck,
}

impl PassiveKind {
    pub const ALL: [PassiveKind; 8] = [
        PassiveKind::Might,
        PassiveKind::Armor,
        PassiveKind::Regen,
        PassiveKind::Haste,
        PassiveKind::Area,
        PassiveKind::Cooldown,
        PassiveKind::Magnet,
        PassiveKind::Luck,
    ];

    pub const MAX_LEVEL: u32 = 5;

    pub fn name(self) -> &'static str {
        match self {
            PassiveKind::Might => "Мощь",
            PassiveKind::Armor => "Броня",
            PassiveKind::Regen => "Регенерация",
            PassiveKind::Haste => "Скорость",
            PassiveKind::Area => "Площадь",
            PassiveKind::Cooldown => "Перезарядка",
            PassiveKind::Magnet => "Магнит",
            PassiveKind::Luck => "Удача",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PassiveKind::Might => "+8% урона",
            PassiveKind::Armor => "+1 броня",
            PassiveKind::Regen => "+0.4 HP/с",
            PassiveKind::Haste => "+6% скорости",
            PassiveKind::Area => "+10% площади",
            PassiveKind::Cooldown => "-5% перезарядки",
            PassiveKind::Magnet => "+20% радиус сбора",
            PassiveKind::Luck => "+8% удачи",
        }
    }

    pub fn apply(self, level: u32, stats: &mut Stats) {
        let level = level as f32;
        match self {
            PassiveKind::Might => stats.might += 0.08 * level,
            PassiveKind::Armor => stats.armor += level,
            PassiveKind::Regen => stats.regen += 0.4 * level,
            PassiveKind::Haste => stats.move_speed += 14.0 * level,
            PassiveKind::Area => stats.area += 0.10 * level,
            PassiveKind::Cooldown => stats.cooldown = (stats.cooldown - 0.05 * level).max(0.5),
            PassiveKind::Magnet => stats.magnet += 0.20 * level,
            PassiveKind::Luck => stats.luck += 0.08 * level,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Pistol,
    Shotgun,
    Orbit,
    Aura,
    Knife,
    Lightning,
    Boomerang,
    Mine,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 8] = [
        WeaponKind::Pistol,
        WeaponKind::Shotgun,
        WeaponKind::Orbit,
        WeaponKind::Aura,
        WeaponKind::Knife,
        WeaponKind::Lightning,
        WeaponKind::Boomerang,
        WeaponKind::Mine,
    ];

    pub const MAX_LEVEL: u32 = 8;

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "Пистолет",
            WeaponKind::Shotgun => "Дробовик",
            WeaponKind::Orbit => "Орбиты",
            WeaponKind::Aura => "Аура",
            WeaponKind::Knife => "Ножи",
            WeaponKind::Lightning => "Молния",
            WeaponKind::Boomerang => "Бумеранг",
            WeaponKind::Mine => "Мины",
        }
    }

    pub fn alternate_evolved_name(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "Ионный пронзатель",
            WeaponKind::Shotgun => "Громовой залп",
            WeaponKind::Orbit => "Планетарный разлом",
            WeaponKind::Aura => "Солнечная корона",
            WeaponKind::Knife => "Фантомный шквал",
            WeaponKind::Lightning => "Цепная буря",
            WeaponKind::Boomerang => "Эхо-циклон",
            WeaponKind::Mine => "Сингулярность",
        }
    }

    pub fn evolved_name(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "Рельсотрон",
            WeaponKind::Shotgun => "Шрапнель",
            WeaponKind::Orbit => "Шторм",
            WeaponKind::Aura => "Инферно",
            WeaponKind::Knife => "Вихрь клинков",
            WeaponKind::Lightning => "Гроза",
            WeaponKind::Boomerang => "Циклон",
            WeaponKind::Mine => "Минное поле",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "самонаводящиеся выстрелы",
            WeaponKind::Shotgun => "веер картечи",
            WeaponKind::Orbit => "орбы кружат вокруг игрока",
            WeaponKind::Aura => "импульс урона вокруг",
            WeaponKind::Knife => "быстрые пробивающие ножи",
            WeaponKind::Lightning => "удары по случайным врагам",
            WeaponKind::Boomerang => "возвращающийся диск",
            WeaponKind::Mine => "взрывные мины под ногами",
        }
    }

    /// Passive required to evolve this weapon.
    pub fn evolution_passive(self) -> Option<PassiveKind> {
        match self {
            WeaponKind::Pistol => Some(PassiveKind::Cooldown),
            WeaponKind::Orbit => Some(PassiveKind::Area),
            WeaponKind::Aura => Some(PassiveKind::Might),
            WeaponKind::Lightning => Some(PassiveKind::Luck),
            WeaponKind::Shotgun => Some(PassiveKind::Area),
            WeaponKind::Knife => Some(PassiveKind::Haste),
            WeaponKind::Boomerang => Some(PassiveKind::Magnet),
            WeaponKind::Mine => Some(PassiveKind::Area),
        }
    }

    pub fn base_cooldown(self) -> f32 {
        match self {
            // Orbit is continuous; the number is only a damage tick interval.
            WeaponKind::Pistol => 0.42,
            WeaponKind::Shotgun => 0.95,
            WeaponKind::Orbit => 0.0,
            WeaponKind::Aura => 1.1,
            WeaponKind::Knife => 0.55,
            WeaponKind::Lightning => 1.6,
            WeaponKind::Boomerang => 1.1,
            WeaponKind::Mine => 1.8,
        }
    }

    pub fn base_damage(self) -> f32 {
        match self {
            WeaponKind::Pistol => 9.0,
            WeaponKind::Shotgun => 6.0,
            WeaponKind::Orbit => 10.0,
            WeaponKind::Aura => 12.0,
            WeaponKind::Knife => 7.0,
            WeaponKind::Lightning => 20.0,
            WeaponKind::Boomerang => 14.0,
            WeaponKind::Mine => 18.0,
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            WeaponKind::Pistol => COLOR_BULLET,
            WeaponKind::Shotgun => Rgba::rgb(251, 146, 60),
            WeaponKind::Orbit => Rgba::rgb(96, 165, 250),
            WeaponKind::Aura => Rgba::rgb(244, 114, 182),
            WeaponKind::Knife => Rgba::rgb(203, 213, 225),
            WeaponKind::Lightning => Rgba::rgb(167, 139, 250),
            WeaponKind::Boomerang => Rgba::rgb(45, 212, 191),
            WeaponKind::Mine => Rgba::rgb(251, 113, 133),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Weapon {
    pub kind: WeaponKind,
    pub level: u32,
    pub evolved: bool,
    pub evolved_alt: bool,
    pub timer: f32,
}

impl Weapon {
    pub fn new(kind: WeaponKind) -> Weapon {
        Weapon {
            kind,
            level: 1,
            evolved: false,
            evolved_alt: false,
            timer: 0.0,
        }
    }

    pub fn display_name(&self) -> &'static str {
        if self.evolved && self.evolved_alt {
            self.kind.alternate_evolved_name()
        } else if self.evolved {
            self.kind.evolved_name()
        } else {
            self.kind.name()
        }
    }

    pub fn maxed(&self) -> bool {
        self.level >= WeaponKind::MAX_LEVEL
    }

    pub fn damage(&self) -> f32 {
        let levels = (self.level.saturating_sub(1)) as f32;
        self.kind.base_damage() * (1.0 + 0.18 * levels) * if self.evolved { 1.8 } else { 1.0 }
    }

    pub fn cooldown(&self) -> f32 {
        let levels = (self.level.saturating_sub(1)) as f32;
        (self.kind.base_cooldown() - 0.02 * levels).max(0.08)
    }
}

/// One option on the level-up screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Weapon(WeaponKind),
    Evolve(WeaponKind),
    EvolveAlt(WeaponKind),
    Passive(PassiveKind),
    Gear(GearKind, u8),
    Gold(u32),
    Relic(RelicKind),
}

impl Choice {
    pub fn title(self) -> String {
        match self {
            Choice::Weapon(kind) => kind.name().to_string(),
            Choice::Evolve(kind) => format!("ЭВОЛЮЦИЯ: {}", kind.evolved_name()),
            Choice::EvolveAlt(kind) => format!("АЛЬТ. ЭВОЛЮЦИЯ: {}", kind.alternate_evolved_name()),
            Choice::Gear(kind, tier) => format!(
                "{}: {}",
                ItemRarity::from_tier(tier).name().to_uppercase(),
                kind.name()
            ),
            Choice::Passive(kind) => kind.name().to_string(),
            Choice::Gold(amount) => format!("+{amount} золота"),
            Choice::Relic(kind) => format!("РЕЛИКВИЯ: {}", kind.name()),
        }
    }

    pub fn description(self) -> String {
        match self {
            Choice::Weapon(kind) => kind.description().to_string(),
            Choice::Evolve(kind) => format!(
                "{} -> {}: мощь и пробитие",
                kind.name(),
                kind.evolved_name()
            ),
            Choice::EvolveAlt(kind) => format!(
                "{} -> {}: особая специализация",
                kind.name(),
                kind.alternate_evolved_name()
            ),
            Choice::Gear(kind, tier) => format!(
                "{} | качество {}x",
                kind.description(),
                ItemRarity::from_tier(tier).multiplier()
            ),
            Choice::Passive(kind) => kind.description().to_string(),
            Choice::Gold(_) => "потратьте на постоянные улучшения".to_string(),
            Choice::Relic(kind) => kind.description().to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Passive {
    pub kind: PassiveKind,
    pub level: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Chaser,
    Runner,
    Tank,
    Elite,
    Boss,
    EmberHound,
    BriarGuard,
    FrostWisp,
    RiftStalker,
    ArchiveSentinel,
    CrimsonDuelist,
}

impl EnemyKind {
    pub fn radius(self) -> f32 {
        match self {
            EnemyKind::Chaser => 14.0,
            EnemyKind::Runner => 11.0,
            EnemyKind::Tank => 24.0,
            EnemyKind::Elite => 28.0,
            EnemyKind::Boss => 46.0,
            EnemyKind::EmberHound => 13.0,
            EnemyKind::BriarGuard => 25.0,
            EnemyKind::FrostWisp => 10.0,
            EnemyKind::RiftStalker => 16.0,
            EnemyKind::ArchiveSentinel => 22.0,
            EnemyKind::CrimsonDuelist => 12.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            EnemyKind::Chaser => 95.0,
            EnemyKind::Runner => 165.0,
            EnemyKind::Tank => 58.0,
            EnemyKind::Elite => 75.0,
            EnemyKind::Boss => 62.0,
            EnemyKind::EmberHound => 142.0,
            EnemyKind::BriarGuard => 52.0,
            EnemyKind::FrostWisp => 188.0,
            EnemyKind::RiftStalker => 112.0,
            EnemyKind::ArchiveSentinel => 68.0,
            EnemyKind::CrimsonDuelist => 156.0,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            EnemyKind::Chaser => 30.0,
            EnemyKind::Runner => 16.0,
            EnemyKind::Tank => 120.0,
            EnemyKind::Elite => 240.0,
            EnemyKind::Boss => 900.0,
            EnemyKind::EmberHound => 25.0,
            EnemyKind::BriarGuard => 175.0,
            EnemyKind::FrostWisp => 22.0,
            EnemyKind::RiftStalker => 58.0,
            EnemyKind::ArchiveSentinel => 145.0,
            EnemyKind::CrimsonDuelist => 42.0,
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            EnemyKind::Chaser => 9.0,
            EnemyKind::Runner => 6.0,
            EnemyKind::Tank => 16.0,
            EnemyKind::Elite => 20.0,
            EnemyKind::Boss => 28.0,
            EnemyKind::EmberHound => 13.0,
            EnemyKind::BriarGuard => 19.0,
            EnemyKind::FrostWisp => 8.0,
            EnemyKind::RiftStalker => 14.0,
            EnemyKind::ArchiveSentinel => 17.0,
            EnemyKind::CrimsonDuelist => 16.0,
        }
    }

    pub fn xp(self) -> f32 {
        match self {
            EnemyKind::Chaser => 3.0,
            EnemyKind::Runner => 4.0,
            EnemyKind::Tank => 8.0,
            EnemyKind::Elite => 25.0,
            EnemyKind::Boss => 120.0,
            EnemyKind::EmberHound => 5.0,
            EnemyKind::BriarGuard => 11.0,
            EnemyKind::FrostWisp => 6.0,
            EnemyKind::RiftStalker => 7.0,
            EnemyKind::ArchiveSentinel => 10.0,
            EnemyKind::CrimsonDuelist => 8.0,
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            EnemyKind::Chaser => Rgba::rgb(239, 68, 68),
            EnemyKind::Runner => Rgba::rgb(250, 204, 21),
            EnemyKind::Tank => Rgba::rgb(168, 85, 247),
            EnemyKind::Elite => Rgba::rgb(249, 115, 22),
            EnemyKind::Boss => Rgba::rgb(190, 18, 60),
            EnemyKind::EmberHound => Rgba::rgb(249, 115, 22),
            EnemyKind::BriarGuard => Rgba::rgb(34, 197, 94),
            EnemyKind::FrostWisp => Rgba::rgb(125, 211, 252),
            EnemyKind::RiftStalker => Rgba::rgb(192, 132, 252),
            EnemyKind::ArchiveSentinel => Rgba::rgb(103, 232, 249),
            EnemyKind::CrimsonDuelist => Rgba::rgb(251, 113, 133),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Chaser => "chaser",
            EnemyKind::Runner => "runner",
            EnemyKind::Tank => "tank",
            EnemyKind::Elite => "elite",
            EnemyKind::Boss => "boss",
            EnemyKind::EmberHound => "ember_hound",
            EnemyKind::BriarGuard => "briar_guard",
            EnemyKind::FrostWisp => "frost_wisp",
            EnemyKind::RiftStalker => "rift_stalker",
            EnemyKind::ArchiveSentinel => "archive_sentinel",
            EnemyKind::CrimsonDuelist => "crimson_duelist",
        }
    }

    pub fn is_boss(self) -> bool {
        self == EnemyKind::Boss
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EliteAffix {
    Swift,
    Bulwark,
    Ravager,
}

impl EliteAffix {
    pub fn name(self) -> &'static str {
        match self {
            Self::Swift => "Стремительный",
            Self::Bulwark => "Бронированный",
            Self::Ravager => "Разрушитель",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub pos: Vec2,
    pub kind: EnemyKind,
    pub affix: Option<EliteAffix>,
    pub boss_archetype: Option<BossArchetype>,
    pub boss_phase: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub attack_cooldown: f32,
    pub hit_flash: f32,
    /// Bosses go into phase 2 at half health.
    pub enraged: bool,
    // Boss-only state.
    pub charge_cooldown: f32,
    pub charge_time: f32,
    pub charge_dir: Vec2,
    pub summon_timer: f32,
    /// Залп снарядов у босса.
    pub volley_timer: f32,
    /// Опасные зоны босса.
    pub hazard_timer: f32,
    pub special_timer: f32,
}

impl Enemy {
    pub fn new(
        kind: EnemyKind,
        pos: Vec2,
        hp_scale: f32,
        speed_scale: f32,
        damage_scale: f32,
    ) -> Enemy {
        let max_hp = kind.max_hp() * hp_scale;
        Enemy {
            pos,
            kind,
            affix: None,
            boss_archetype: None,
            boss_phase: 1,
            hp: max_hp,
            max_hp,
            speed: kind.speed() * speed_scale,
            damage: kind.damage() * damage_scale,
            attack_cooldown: 0.0,
            hit_flash: 0.0,
            enraged: false,
            charge_cooldown: 2.5,
            charge_time: 0.0,
            charge_dir: Vec2::ZERO,
            summon_timer: 5.0,
            volley_timer: 4.0,
            hazard_timer: 3.0,
            special_timer: 7.0,
        }
    }
}

/// Одно сообщение о произошедшем — рендер/звук реагируют на них.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    Shoot,
    Hit,
    Kill,
    Pickup,
    Coin,
    LevelUp,
    Evolve,
    BossSpawn,
    BossEnrage,
    Hurt,
    Chest,
    Bomb,
    Reroll,
    Dash,
    Wave,
    Victory,
    Defeat,
}

/// Вражеский снаряд (сейчас — залпы босса).
#[derive(Debug, Clone)]
pub struct EnemyBullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub radius: f32,
    pub life: f32,
}

/// Мина, которую ставит оружие «Мины».
#[derive(Debug, Clone)]
pub struct Mine {
    pub pos: Vec2,
    pub radius: f32,
    pub damage: f32,
    /// Секунды до взведения.
    pub arm: f32,
    pub age: f32,
}

/// Телеграфируемая опасная зона босса: предупреждение, затем взрыв.
#[derive(Debug, Clone)]
pub struct Hazard {
    pub pos: Vec2,
    pub radius: f32,
    pub warn: f32,
    pub damage: f32,
}

#[derive(Debug, Clone)]
pub struct BossBeam {
    pub origin: Vec2,
    pub angle: f32,
    pub angular_speed: f32,
    pub length: f32,
    pub width: f32,
    pub warn: f32,
    pub life: f32,
    pub damage: f32,
}

#[derive(Debug, Clone)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub life: f32,
    pub pierce: u32,
    pub radius: f32,
    pub color: Rgba,
    pub hit: Vec<Entity>,
    pub dead: bool,
    /// Летит к цели, затем возвращается к игроку.
    pub boomerang: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PickupKind {
    Gem { value: f32 },
    Coin { gold: u32 },
    Medkit { heal: f32 },
    Magnet,
    Bomb,
    Chest,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub pos: Vec2,
    pub kind: PickupKind,
    pub collected: bool,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub invuln: f32,
}

/// One run's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Playing,
    Paused,
    LevelUp(Vec<Choice>),
    Shop,
    GameOver,
    Victory,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub move_dir: Vec2,
    pub aim: Vec2,
    pub choose_upgrade: Option<usize>,
    pub reroll: bool,
    pub skip: bool,
    pub restart: bool,
    pub toggle_pause: bool,
    /// Нажатие активной способности (рывок).
    pub ability: bool,
    /// ЛКМ удерживается: стрелять по курсору, а не по авто-цели.
    pub shoot: bool,
}

type BossTimers = (Entity, f32, f32, f32, f32, f32, f32, Vec2);

pub struct Game {
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    pub player: Player,
    pub stats: Stats,
    pub enemies: Slab<Enemy>,
    pub bullets: Vec<Bullet>,
    pub pickups: Vec<Pickup>,
    pub particles: Particles,
    pub float_texts: FloatTexts,
    pub camera: Camera,
    pub rng: Rng,
    pub spatial: SpatialHash,
    pub weapons: Vec<Weapon>,
    pub passives: Vec<Passive>,
    /// One-time run relics; never written to the meta save.
    pub relics: Vec<RelicKind>,
    pub gear: Vec<GearKind>,
    pub gear_quality: Vec<u8>,
    pub shop: Option<IntermissionShop>,
    pub shop_might_bonus: f32,
    pub shop_magnet_bonus: f32,
    pub shop_max_hp_bonus: f32,
    pub wave: u32,
    pub wave_timer: f32,
    pub elite_timer: f32,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub kills: u32,
    pub elapsed: f32,
    pub state: State,
    pub earned_gold: u64,
    pub rerolls: u32,
    pub muzzle_flash: f32,
    pub orbit_angle: f32,
    pub orbit_tick: f32,
    pub boss: Option<Entity>,
    pub final_boss: bool,
    pub endless: bool,
    pub enemy_bullets: Vec<EnemyBullet>,
    pub mines: Vec<Mine>,
    pub hazards: Vec<Hazard>,
    /// Timer for deterministic, biome-specific arena hazard pulses.
    pub biome_hazard_timer: f32,
    pub boss_beams: Vec<BossBeam>,
    pub events: Vec<GameEvent>,
    /// Статистика забега.
    pub damage_dealt: f64,
    pub damage_taken: f64,
    pub gold_collected: u64,
    pub xp_collected: f64,
    /// Вспышка экрана при важных событиях.
    pub flash: f32,
    /// Kill-chain state is run-local and deliberately excluded from meta saves.
    pub momentum: KillMomentum,
    /// Optional run objective; never persisted to the meta save.
    pub contract: RunContract,
    /// Current biome challenge; resets on each realm transition.
    pub realm_trial: RealmTrial,
    pub elite_kills: u32,
    pub boss_kills: u32,
    /// Optional chamber challenge for the current realm.
    pub secret_room: SecretRoom,
    /// Bit 0: Eclipse Monarch; bit 1: Abyssal Twins.
    pub secret_boss_mask: u8,
    /// Остаток кулдауна рывка в секундах.
    pub ability_cooldown: f32,
    /// Остаток времени активного рывка.
    pub dash_timer: f32,
    /// Направление рывка.
    pub dash_dir: Vec2,
    /// Сколько золота забега потрачено в магазинах.
    pub gold_spent: u64,
    /// Фактическое направление последнего выстрела (для поворота оружия).
    pub aim_dir: Vec2,
    /// ЛКМ удерживается (для лазера прицела).
    pub shooting: bool,
    /// Постоянное мастерство оружия, скопированное из профиля.
    pub weapon_mastery: [u8; 8],
}

impl Game {
    pub fn new(character: CharacterKind, meta: &MetaProgress, seed: u64) -> Game {
        Game::new_with_difficulty(character, meta, Difficulty::Normal, seed)
    }

    pub fn new_with_difficulty(
        character: CharacterKind,
        meta: &MetaProgress,
        difficulty: Difficulty,
        seed: u64,
    ) -> Game {
        let mut stats = Stats::default();
        meta.apply(&mut stats);
        character.apply(&mut stats);
        crate::hero_traits::HeroTrait::for_character(character).apply(&mut stats);
        stats.luck += difficulty.gold_mult() - 1.0;

        let mut game = Game {
            character,
            difficulty,
            player: Player {
                pos: Vec2::ZERO,
                hp: stats.max_hp,
                max_hp: stats.max_hp,
                invuln: 0.0,
            },
            stats,
            enemies: Slab::new(),
            bullets: Vec::new(),
            pickups: Vec::new(),
            particles: Particles::new(2000),
            float_texts: FloatTexts::new(200),
            camera: Camera::new(Vec2::new(760.0, 430.0)),
            rng: Rng::new(seed),
            spatial: SpatialHash::new(96.0),
            weapons: vec![Weapon::new(character.starting_weapon())],
            passives: Vec::new(),
            relics: Vec::new(),
            gear: Vec::new(),
            gear_quality: Vec::new(),
            shop: None,
            shop_might_bonus: 0.0,
            shop_magnet_bonus: 0.0,
            shop_max_hp_bonus: 0.0,
            wave: 0,
            wave_timer: 1.0,
            elite_timer: ELITE_INTERVAL,
            level: 1,
            xp: 0.0,
            xp_next: 25.0,
            kills: 0,
            elapsed: 0.0,
            state: State::Playing,
            earned_gold: 0,
            rerolls: 3,
            muzzle_flash: 0.0,
            orbit_angle: 0.0,
            orbit_tick: 0.0,
            boss: None,
            final_boss: false,
            endless: false,
            enemy_bullets: Vec::new(),
            mines: Vec::new(),
            hazards: Vec::new(),
            biome_hazard_timer: 8.0,
            boss_beams: Vec::new(),
            events: Vec::new(),
            damage_dealt: 0.0,
            damage_taken: 0.0,
            gold_collected: 0,
            xp_collected: 0.0,
            flash: 0.0,
            momentum: KillMomentum::default(),
            contract: RunContract::for_seed(seed),
            realm_trial: RealmTrial::for_biome(crate::biomes::for_wave(1).kind),
            elite_kills: 0,
            boss_kills: 0,
            secret_room: SecretRoom {
                active: false,
                ..SecretRoom::for_biome(crate::biomes::for_wave(1).kind)
            },
            secret_boss_mask: 0,
            ability_cooldown: 0.0,
            dash_timer: 0.0,
            dash_dir: Vec2::new(1.0, 0.0),
            gold_spent: 0,
            aim_dir: Vec2::new(1.0, 0.0),
            shooting: false,
            weapon_mastery: meta.weapon_levels,
        };
        game.wave = 1;
        game.spawn_wave();
        game.wave_timer = WAVE_INTERVAL;
        game
    }

    // ---------------------------------------------------------------- stats

    pub fn passive_level(&self, kind: PassiveKind) -> u32 {
        self.passives
            .iter()
            .find(|passive| passive.kind == kind)
            .map(|passive| passive.level)
            .unwrap_or(0)
    }

    pub fn has_weapon(&self, kind: WeaponKind) -> bool {
        self.weapons.iter().any(|weapon| weapon.kind == kind)
    }

    pub fn weapon(&self, kind: WeaponKind) -> Option<&Weapon> {
        self.weapons.iter().find(|weapon| weapon.kind == kind)
    }

    fn weapon_mut(&mut self, kind: WeaponKind) -> Option<&mut Weapon> {
        self.weapons.iter_mut().find(|weapon| weapon.kind == kind)
    }

    /// Recompute stats from the base, character, meta levels and passives.
    pub fn recompute_stats(&mut self, meta: &MetaProgress) {
        let mut stats = Stats::default();
        meta.apply(&mut stats);
        self.character.apply(&mut stats);
        crate::hero_traits::HeroTrait::for_character(self.character).apply(&mut stats);
        // boss_kills is already part of the run checkpoint, so mastery survives continue.
        match self.character {
            CharacterKind::Juggernaut => {
                stats.armor += self.boss_kills as f32 * 1.5;
            }
            CharacterKind::Oracle => {
                stats.max_hp += self.boss_kills as f32 * 18.0;
            }
            CharacterKind::Vanguard => {
                stats.armor += self.boss_kills as f32;
            }
            CharacterKind::Engineer => {
                stats.magnet += self.boss_kills as f32 * 0.20;
            }
            CharacterKind::Ranger | CharacterKind::Arcanist => {}
        }
        for passive in &self.passives {
            passive.kind.apply(passive.level, &mut stats);
        }
        crate::synergy::apply(&self.weapons, &self.passives, &mut stats);
        for relic in &self.relics {
            relic.apply(&mut stats);
        }
        crate::synergy::apply_relic_resonances(&self.relics, &mut stats);
        for (index, item) in self.gear.iter().enumerate() {
            item.apply(&mut stats);
            item.apply_quality(
                ItemRarity::from_tier(*self.gear_quality.get(index).unwrap_or(&0)),
                &mut stats,
            );
        }
        crate::gear::apply_gear_set(&self.gear, &mut stats);
        let weapon_kinds = self
            .weapons
            .iter()
            .map(|weapon| weapon.kind)
            .collect::<Vec<_>>();
        let passive_kinds = self
            .passives
            .iter()
            .map(|passive| passive.kind)
            .collect::<Vec<_>>();
        crate::gear::apply_gear_affinities(&self.gear, &weapon_kinds, &passive_kinds, &mut stats);
        crate::fusion::apply_fusions(&self.weapons, &mut stats);
        stats.might += self.shop_might_bonus;
        stats.magnet += self.shop_magnet_bonus;
        stats.max_hp += self.shop_max_hp_bonus;
        let hp_bonus = stats.max_hp - self.stats.max_hp;
        if hp_bonus > 0.0 {
            self.player.hp += hp_bonus;
        }
        self.stats = stats;
        self.player.max_hp = self.stats.max_hp;
        self.player.hp = self.player.hp.min(self.player.max_hp);
    }

    pub fn evolution_ready(&self, kind: WeaponKind) -> bool {
        let Some(weapon) = self.weapon(kind) else {
            return false;
        };
        if weapon.evolved || !weapon.maxed() {
            return false;
        }
        match kind.evolution_passive() {
            Some(passive) => self.passive_level(passive) >= 3,
            None => false,
        }
    }

    // --------------------------------------------------------------- update

    pub fn update(&mut self, dt: f32, input: &InputState, meta: &MetaProgress) {
        self.events.clear();
        match self.state.clone() {
            State::GameOver | State::Victory => {
                // Рестарт/выход после забега обрабатывает main.rs: R ведёт в меню,
                // Enter — новый забег, кнопки на экране итогов кликабельны.
                return;
            }
            State::Paused => {
                if input.toggle_pause {
                    self.state = State::Playing;
                }
                return;
            }
            State::Shop => {
                if input.reroll {
                    if let Some(shop) = self.shop.as_mut() {
                        let cost = shop.reroll_cost(self.stats.reroll_discount);
                        if self.earned_gold >= cost as u64 {
                            self.earned_gold -= cost as u64;
                            self.gold_spent += cost as u64;
                            shop.roll(self.stats.luck, self.stats.shop_discount, &mut self.rng);
                        }
                    }
                }
                if let Some(index) = input.choose_upgrade {
                    if let Some(mut shop) = self.shop.take() {
                        if shop.buy(index, self).is_ok() {
                            self.recompute_stats(meta);
                        }
                        self.shop = Some(shop);
                    }
                }
                if input.skip
                    || self
                        .shop
                        .as_ref()
                        .is_some_and(|shop| shop.offers.is_empty())
                {
                    self.shop = None;
                    self.state = State::Playing;
                    self.wave += 1;
                    self.wave_timer = WAVE_INTERVAL;
                    self.events.push(GameEvent::Wave);
                    self.spawn_wave();
                    if self.wave.is_multiple_of(BOSS_EVERY_N_WAVES) {
                        self.spawn_boss();
                    }
                }
                return;
            }
            State::LevelUp(choices) => {
                if input.reroll && self.rerolls > 0 {
                    self.rerolls -= 1;
                    self.state = State::LevelUp(self.roll_choices(meta));
                    self.events.push(GameEvent::Reroll);
                    return;
                }
                if input.skip {
                    self.earned_gold += self.gold_gain(15.0);
                    self.state = State::Playing;
                    return;
                }
                if let Some(index) = input.choose_upgrade {
                    if index < choices.len() {
                        self.apply_choice(choices[index], meta);
                        self.state = State::Playing;
                    }
                }
                return;
            }
            State::Playing => {}
        }

        if input.toggle_pause {
            self.state = State::Paused;
            return;
        }

        self.elapsed += dt;
        self.momentum.update(dt);
        self.particles.update(dt);
        self.float_texts.update(dt);
        self.camera.shake.update(dt);
        self.muzzle_flash = (self.muzzle_flash - dt * 6.0).max(0.0);
        self.flash = (self.flash - dt * 3.5).max(0.0);
        self.orbit_angle += dt * 2.2;
        self.orbit_tick -= dt;

        self.player.hp = (self.player.hp + self.stats.regen * dt).min(self.player.max_hp);
        self.player.invuln = (self.player.invuln - dt).max(0.0);

        self.update_ability(dt, input);
        self.move_player(dt, input);
        self.camera.follow(self.player.pos, dt, 9.0);

        self.rebuild_spatial();
        let hits = self.move_enemies(dt);
        self.apply_hits(hits, meta);
        self.rebuild_spatial();

        self.update_weapons(dt, input, meta);
        self.update_bullets(dt, meta);
        self.update_enemy_bullets(dt);
        self.update_boss_beams(dt);
        self.update_mines(dt, meta);
        self.update_hazards(dt);
        self.update_pickups(dt, meta);
        if self.contract.update(
            self.kills,
            self.elite_kills,
            self.boss_kills,
            self.xp_collected,
            self.elapsed,
            self.has_evolved_weapon(),
        ) {
            self.earned_gold += self.contract.reward;
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -58.0),
                format!("КОНТРАКТ ВЫПОЛНЕН! +{} золота", self.contract.reward),
                COLOR_CRIT,
                2.0,
                16.0,
            );
            self.camera.shake.add(0.25);
        }
        self.update_director(dt);
        if self.state != State::Playing {
            return;
        }
        self.contact_damage(dt);

        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.state = State::GameOver;
            self.events.push(GameEvent::Defeat);
            self.camera.shake.add(0.9);
            self.particles.spawn_burst(
                self.player.pos,
                Burst::new(
                    30,
                    220.0,
                    4.0,
                    0.8,
                    &[COLOR_PLAYER, Rgba::rgb(255, 255, 255)],
                ),
                &mut self.rng,
            );
        }
    }

    fn rebuild_spatial(&mut self) {
        self.spatial.clear();
        for (entity, enemy) in self.enemies.iter() {
            self.spatial.insert(enemy.pos, entity);
        }
    }

    fn move_player(&mut self, dt: f32, input: &InputState) {
        let speed = self.stats.move_speed.max(60.0);
        self.player.pos += input.move_dir.normalized() * speed * dt;
        if self.dash_timer > 0.0 {
            self.player.pos += self.dash_dir * DASH_SPEED * dt;
        }
        self.player.pos = arena_rect().clamp_point(self.player.pos, PLAYER_RADIUS);
    }

    /// Активная способность: короткий рывок с неуязвимостью.
    fn update_ability(&mut self, dt: f32, input: &InputState) {
        self.ability_cooldown = (self.ability_cooldown - dt).max(0.0);
        self.dash_timer = (self.dash_timer - dt).max(0.0);
        if !input.ability || self.ability_cooldown > 0.0 {
            return;
        }
        let dir = input.move_dir.normalized();
        let mut dash_dir = if dir.len_sq() > 0.01 {
            dir
        } else {
            (input.aim - self.player.pos).normalized()
        };
        if dash_dir.len_sq() < 0.01 {
            dash_dir = Vec2::new(1.0, 0.0);
        }
        self.dash_dir = dash_dir;
        self.dash_timer = DASH_TIME;
        self.ability_cooldown = ABILITY_COOLDOWN;
        self.player.invuln = self.player.invuln.max(DASH_INVULN);
        self.events.push(GameEvent::Dash);
        self.camera.shake.add(0.15);
        self.particles.spawn_burst(
            self.player.pos,
            Burst::new(
                8,
                180.0,
                2.0,
                0.25,
                &[COLOR_PLAYER, Rgba::rgb(255, 255, 255)],
            ),
            &mut self.rng,
        );
    }

    /// Множитель урона от постоянного мастерства оружия (+4% за уровень).
    pub fn weapon_mastery_mult(&self, kind: WeaponKind) -> f32 {
        1.0 + self.weapon_mastery[kind.index()] as f32 * 0.04
    }

    /// Готов ли рывок (для HUD).
    pub fn ability_ready(&self) -> bool {
        self.ability_cooldown <= 0.0
    }

    /// Прогресс кулдауна: 1.0 — готов, 0.0 — только что использован.
    pub fn ability_progress(&self) -> f32 {
        if ABILITY_COOLDOWN <= 0.0 {
            return 1.0;
        }
        1.0 - (self.ability_cooldown / ABILITY_COOLDOWN).clamp(0.0, 1.0)
    }

    /// Move enemies and return contact damage dealt to the player this frame.
    fn move_enemies(&mut self, dt: f32) -> Vec<Hit> {
        let player_pos = self.player.pos;
        let mut updates: Vec<(Entity, Vec2)> = Vec::with_capacity(self.enemies.len());
        let mut hits = Vec::new();
        let mut neighbours: Vec<Entity> = Vec::new();

        for (entity, enemy) in self.enemies.iter() {
            let to_player = player_pos - enemy.pos;
            let dir = to_player.normalized();
            let mut speed = enemy.speed;
            if enemy.affix == Some(EliteAffix::Swift) {
                speed *= 1.30;
            }
            if enemy.kind.is_boss() && enemy.enraged {
                speed *= 1.35;
            }

            // Bosses periodically charge in a straight line.
            if enemy.kind.is_boss() && enemy.charge_time > 0.0 {
                speed = enemy.speed * if enemy.enraged { 5.0 } else { 4.0 };
            }

            let mut pos = if enemy.kind.is_boss() && enemy.charge_time > 0.0 {
                enemy.pos + enemy.charge_dir * speed * dt
            } else {
                enemy.pos + dir * speed * dt
            };

            self.spatial
                .query_into(pos, enemy.kind.radius() * 1.5, &mut neighbours);
            let mut push = Vec2::ZERO;
            for other in neighbours.iter().copied() {
                if other == entity {
                    continue;
                }
                if let Some(other_enemy) = self.enemies.get(other) {
                    let delta = pos - other_enemy.pos;
                    let distance = delta.len();
                    let min_distance = enemy.kind.radius() + other_enemy.kind.radius();
                    if distance > 1e-3 && distance < min_distance {
                        push += delta.normalized() * ((min_distance - distance) * 2.0);
                    }
                }
            }
            pos += push.clamped(120.0) * dt;
            pos = arena_rect().clamp_point(pos, enemy.kind.radius());
            updates.push((entity, pos));
        }

        for (entity, pos) in updates {
            if let Some(enemy) = self.enemies.get_mut(entity) {
                enemy.pos = pos;
            }
        }

        // Advance boss timers separately to keep the borrow simple.
        let mut boss_updates: Vec<BossTimers> = Vec::new();
        let mut spawned: Vec<Enemy> = Vec::new();
        let mut volleys: Vec<EnemyBullet> = Vec::new();
        let mut beams: Vec<BossBeam> = Vec::new();
        for (entity, enemy) in self.enemies.iter() {
            if !enemy.kind.is_boss() {
                continue;
            }
            let mut charge_cooldown = enemy.charge_cooldown - dt;
            let mut charge_time = (enemy.charge_time - dt).max(0.0);
            let mut summon_timer = enemy.summon_timer - dt;
            let mut volley_timer = enemy.volley_timer - dt;
            let mut hazard_timer = enemy.hazard_timer - dt;
            let mut special_timer = enemy.special_timer - dt;
            let mut new_charge_dir = enemy.charge_dir;
            let boss_profile = enemy.boss_archetype.unwrap_or(BossArchetype::Warden);
            let phase_plan = boss_profile.phase_plan(enemy.boss_phase);
            let phase_attacks = phase_plan.attacks;
            let attack_warning = phase_plan.warning_seconds as f32 / 1000.0;
            let can_charge = phase_attacks.contains(&BossAttack::Charge);
            let can_summon = phase_attacks.contains(&BossAttack::Summon);
            let can_volley = phase_attacks.contains(&BossAttack::Volley);
            let can_hazard = phase_attacks.contains(&BossAttack::GroundRupture)
                || phase_attacks.contains(&BossAttack::Minefield);
            let can_beam = phase_attacks.contains(&BossAttack::BeamSweep);
            if can_charge && charge_cooldown <= 0.0 && charge_time <= 0.0 {
                new_charge_dir = (player_pos - enemy.pos).normalized();
                charge_time = 0.55;
                charge_cooldown = if enemy.enraged { 2.1 } else { 3.2 };
                hits.push(Hit {
                    entity,
                    damage: 0.0,
                    pos: enemy.pos,
                    crit: false,
                    shake: true,
                });
            }
            if can_summon && summon_timer <= 0.0 {
                summon_timer = if enemy.enraged { 3.0 } else { 5.0 };
                let adds = if enemy.boss_archetype == Some(BossArchetype::Devourer) {
                    if enemy.enraged {
                        6
                    } else {
                        3
                    }
                } else if enemy.enraged {
                    4
                } else {
                    2
                };
                for _ in 0..adds {
                    let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
                    let pos =
                        arena_rect().clamp_point(enemy.pos + Vec2::from_angle(angle) * 70.0, 20.0);
                    let add_kind = if enemy.boss_archetype == Some(BossArchetype::Devourer) {
                        EnemyKind::Tank
                    } else {
                        EnemyKind::Runner
                    };
                    spawned.push(Enemy::new(add_kind, pos, 1.2, 1.0, 1.0));
                }
            }
            // Залп: кольцо снарядов + один прицельный в игрока.
            if can_volley && volley_timer <= 0.0 {
                volley_timer = if enemy.enraged { 2.4 } else { 3.8 };
                let damage = 10.0 * self.difficulty.damage_mult() * (1.0 + self.wave as f32 * 0.01);
                let speed = if enemy.enraged { 250.0 } else { 215.0 };
                if enemy.boss_archetype == Some(BossArchetype::Ravager) {
                    let aim = player_pos - enemy.pos;
                    let base_angle = aim.y.atan2(aim.x);
                    // The two missing central trajectories leave a readable escape lane.
                    for index in 0..9 {
                        if index == 3 || index == 4 {
                            continue;
                        }
                        let angle = base_angle + (index as f32 - 4.0) * 0.14;
                        volleys.push(EnemyBullet {
                            pos: enemy.pos,
                            vel: Vec2::from_angle(angle) * (speed + 35.0),
                            damage: damage * 0.9,
                            radius: 7.0,
                            life: 4.0,
                        });
                    }
                } else {
                    let count = if enemy.enraged { 14 } else { 10 };
                    for index in 0..count {
                        let angle = index as f32 * std::f32::consts::TAU / count as f32;
                        volleys.push(EnemyBullet {
                            pos: enemy.pos,
                            vel: Vec2::from_angle(angle) * speed,
                            damage,
                            radius: 7.0,
                            life: 4.0,
                        });
                    }
                    let aimed = (player_pos - enemy.pos).normalized() * (speed + 40.0);
                    volleys.push(EnemyBullet {
                        pos: enemy.pos,
                        vel: aimed,
                        damage: damage * 1.2,
                        radius: 8.0,
                        life: 4.0,
                    });
                }
            }
            if can_hazard && hazard_timer <= 0.0 {
                hazard_timer = if enemy.enraged { 3.2 } else { 4.8 };
                if enemy.boss_archetype == Some(BossArchetype::Warden) {
                    self.hazards.push(Hazard {
                        pos: enemy.pos,
                        radius: if enemy.boss_phase >= 3 { 220.0 } else { 176.0 },
                        warn: attack_warning,
                        damage: (22.0 + self.wave as f32 * 0.35) * self.difficulty.damage_mult(),
                    });
                } else if matches!(
                    enemy.boss_archetype,
                    Some(BossArchetype::Broodmother | BossArchetype::Devourer)
                ) {
                    let spread = if enemy.boss_archetype == Some(BossArchetype::Devourer) {
                        if enemy.boss_phase >= 3 {
                            158.0
                        } else {
                            132.0
                        }
                    } else if enemy.boss_phase >= 3 {
                        118.0
                    } else {
                        96.0
                    };
                    for (dx, dy) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        self.hazards.push(Hazard {
                            pos: arena_rect().clamp_point(
                                player_pos + Vec2::new(dx * spread, dy * spread),
                                84.0,
                            ),
                            radius: if enemy.boss_phase >= 3 { 62.0 } else { 54.0 },
                            warn: attack_warning,
                            damage: 15.0 * self.difficulty.damage_mult(),
                        });
                    }
                } else {
                    let count = if enemy.enraged { 3 } else { 2 };
                    for _ in 0..count {
                        let offset =
                            Vec2::from_angle(self.rng.range_f32(0.0, std::f32::consts::TAU))
                                * self.rng.range_f32(20.0, 140.0);
                        self.hazards.push(Hazard {
                            pos: player_pos + offset,
                            radius: if enemy.enraged { 90.0 } else { 75.0 },
                            warn: attack_warning,
                            damage: 18.0 * self.difficulty.damage_mult(),
                        });
                    }
                }
                self.events.push(GameEvent::Bomb);
                self.camera.shake.add(0.2);
            }
            if can_beam && special_timer <= 0.0 {
                let phase_factor = if enemy.boss_phase >= 3 {
                    0.78
                } else if enemy.boss_phase == 2 {
                    0.90
                } else {
                    1.0
                };
                special_timer = if enemy.boss_phase >= 3 {
                    5.2
                } else if enemy.boss_phase == 2 {
                    6.8
                } else {
                    8.5
                };
                let aim = player_pos - enemy.pos;
                beams.push(BossBeam {
                    origin: enemy.pos,
                    angle: aim.y.atan2(aim.x),
                    angular_speed: if enemy.boss_archetype == Some(BossArchetype::Stormcaller) {
                        -1.55 * phase_factor
                    } else if enemy.boss_archetype == Some(BossArchetype::Harbinger) {
                        -1.05 * phase_factor
                    } else {
                        0.82 * phase_factor
                    },
                    length: 1700.0,
                    width: if enemy.boss_archetype == Some(BossArchetype::Harbinger) {
                        54.0
                    } else if enemy.boss_archetype == Some(BossArchetype::Stormcaller) {
                        34.0
                    } else {
                        42.0
                    },
                    warn: attack_warning,
                    life: if enemy.boss_phase >= 3 { 2.8 } else { 2.2 },
                    damage: (17.0 + self.wave as f32 * 0.45) * self.difficulty.damage_mult(),
                });
            }
            boss_updates.push((
                entity,
                charge_cooldown,
                charge_time,
                summon_timer,
                volley_timer,
                hazard_timer,
                special_timer,
                new_charge_dir,
            ));
        }
        for (
            entity,
            charge_cooldown,
            charge_time,
            summon_timer,
            volley_timer,
            hazard_timer,
            special_timer,
            charge_dir,
        ) in boss_updates
        {
            if let Some(boss) = self.enemies.get_mut(entity) {
                boss.charge_cooldown = charge_cooldown;
                boss.charge_time = charge_time;
                boss.summon_timer = summon_timer;
                boss.volley_timer = volley_timer;
                boss.hazard_timer = hazard_timer;
                boss.special_timer = special_timer;
                boss.charge_dir = charge_dir;
            }
        }
        for bullet in volleys {
            if self.enemy_bullets.len() < 200 {
                self.enemy_bullets.push(bullet);
            }
        }
        self.boss_beams.extend(beams);
        for enemy in spawned {
            if self.enemies.len() < 400 {
                self.enemies.insert(enemy);
            }
        }

        hits
    }

    // -------------------------------------------------------------- weapons

    fn update_weapons(&mut self, dt: f32, input: &InputState, meta: &MetaProgress) {
        let cursor_dir = {
            let direction = (input.aim - self.player.pos).normalized();
            if direction.len_sq() < 1e-6 {
                Vec2::new(1.0, 0.0)
            } else {
                direction
            }
        };
        // ЛКМ — ручной огонь по курсору; без ЛКМ оружие само выбирает ближайшую цель.
        self.shooting = input.shoot;
        let auto_target = if input.shoot {
            None
        } else {
            self.nearest_enemy(self.player.pos, 820.0)
        };
        let aim_dir = match auto_target.and_then(|target| self.enemies.get(target)) {
            Some(enemy) if enemy.pos.dist_sq(self.player.pos) > 1e-4 => {
                (enemy.pos - self.player.pos).normalized()
            }
            _ => cursor_dir,
        };
        self.aim_dir = aim_dir;

        let mut hits: Vec<Hit> = Vec::new();
        let mut new_bullets: Vec<Bullet> = Vec::new();
        let fusions = crate::fusion::active_fusions(&self.weapons);
        let storm_circuit = fusions.contains(&crate::fusion::FusionKind::StormCircuit);
        let siege_engine = fusions.contains(&crate::fusion::FusionKind::SiegeEngine);
        let solar_bastion = fusions.contains(&crate::fusion::FusionKind::SolarBastion);
        let phantom_protocol = fusions.contains(&crate::fusion::FusionKind::PhantomProtocol);

        for weapon_index in 0..self.weapons.len() {
            let kind = self.weapons[weapon_index].kind;
            let evolved = self.weapons[weapon_index].evolved;
            let evolved_alt = self.weapons[weapon_index].evolved_alt;
            let level = self.weapons[weapon_index].level;
            let damage = self.weapons[weapon_index].damage()
                * self.stats.might
                * self.momentum.damage_multiplier()
                * self.weapon_mastery_mult(kind);
            let cooldown = (self.weapons[weapon_index].cooldown()
                * self.stats.cooldown
                * self.momentum.cooldown_multiplier())
            .max(0.05);
            self.weapons[weapon_index].timer -= dt;
            if self.weapons[weapon_index].timer > 0.0 {
                continue;
            }
            self.weapons[weapon_index].timer = cooldown;

            match kind {
                WeaponKind::Pistol => {
                    if let Some(target) = auto_target {
                        let pos = self
                            .enemies
                            .get(target)
                            .map(|enemy| enemy.pos)
                            .unwrap_or_default();
                        let dir = (pos - self.player.pos).normalized();
                        let crit = self.rng.chance(self.stats.crit_chance);
                        let damage = if crit { damage * 2.0 } else { damage };
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 6.0),
                            vel: dir * (evolved_speed(evolved, 900.0, 780.0)),
                            damage,
                            life: 1.2,
                            pierce: (if evolved_alt {
                                7
                            } else if evolved {
                                3
                            } else {
                                0
                            }) + if storm_circuit { 2 } else { 0 },
                            radius: if evolved { 6.0 } else { 4.0 },
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                        });
                        self.muzzle_flash = 1.0;
                    } else {
                        // No target: shoot where the player aims.
                        let crit = self.rng.chance(self.stats.crit_chance);
                        let damage = if crit { damage * 2.0 } else { damage };
                        new_bullets.push(Bullet {
                            pos: self.player.pos + aim_dir * (PLAYER_RADIUS + 6.0),
                            vel: aim_dir * 780.0,
                            damage,
                            life: 1.0,
                            pierce: 0,
                            radius: 4.0,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                        });
                        self.muzzle_flash = 1.0;
                    }
                }
                WeaponKind::Shotgun => {
                    let count = 3
                        + level / 2
                        + if evolved { 3 } else { 0 }
                        + if evolved_alt { 2 } else { 0 }
                        + if siege_engine { 2 } else { 0 };
                    let spread = if evolved_alt { 0.68 } else { 0.45 };
                    let crit = self.rng.chance(self.stats.crit_chance);
                    let damage = if crit { damage * 2.0 } else { damage };
                    for index in 0..count {
                        let offset = (index as f32 - (count - 1) as f32 / 2.0)
                            * (spread / count as f32)
                            * 3.0;
                        let dir = aim_dir.rotated(offset);
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 4.0),
                            vel: dir * 640.0,
                            damage,
                            life: 0.55,
                            pierce: 0,
                            radius: 4.5,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                        });
                    }
                    self.muzzle_flash = 1.0;
                }
                WeaponKind::Knife => {
                    let count = 2
                        + level / 3
                        + if evolved_alt { 3 } else { 0 }
                        + if phantom_protocol { 2 } else { 0 };
                    for index in 0..count {
                        let offset = (index as f32 - (count - 1) as f32 / 2.0) * 0.08;
                        let dir = aim_dir.rotated(offset);
                        let crit = self.rng.chance(self.stats.crit_chance);
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 4.0),
                            vel: dir * 980.0,
                            damage: if crit { damage * 2.0 } else { damage },
                            life: 0.9,
                            pierce: 2
                                + level / 4
                                + if evolved { 3 } else { 0 }
                                + if evolved_alt { 2 } else { 0 },
                            radius: 5.0,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                        });
                    }
                }
                WeaponKind::Boomerang => {
                    let count = (if evolved { 3 } else { 1 } + level / 5)
                        + if evolved_alt { 2 } else { 0 }
                        + if phantom_protocol { 1 } else { 0 };
                    let crit = self.rng.chance(self.stats.crit_chance);
                    let damage = if crit { damage * 2.0 } else { damage };
                    for index in 0..count {
                        let offset = (index as f32 - (count - 1) as f32 / 2.0) * 0.35;
                        let dir = aim_dir.rotated(offset);
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 6.0),
                            vel: dir * 560.0,
                            damage,
                            life: 1.7,
                            pierce: 6 + level / 2 + if evolved { 4 } else { 0 },
                            radius: 8.0,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: true,
                        });
                    }
                }
                WeaponKind::Mine => {
                    let count = if evolved { 2 } else { 1 } + level / 6;
                    let radius = (60.0
                        + level as f32 * 4.0
                        + if evolved { 30.0 } else { 0.0 }
                        + if evolved_alt { 42.0 } else { 0.0 }
                        + if siege_engine { 38.0 } else { 0.0 })
                        * self.stats.area;
                    let blast = damage
                        * if siege_engine {
                            1.18
                        } else if evolved_alt {
                            1.75
                        } else if evolved {
                            1.4
                        } else {
                            1.0
                        };
                    for _ in 0..count {
                        if self.mines.len() < 14 {
                            self.mines.push(Mine {
                                pos: self.player.pos,
                                radius,
                                damage: blast,
                                arm: 0.35,
                                age: 0.0,
                            });
                        }
                    }
                }
                WeaponKind::Aura => {
                    let radius = (aura_radius(level, evolved)
                        + if evolved_alt { 42.0 } else { 0.0 }
                        + if solar_bastion { 32.0 } else { 0.0 })
                        * self.stats.area;
                    let crit = self.rng.chance(self.stats.crit_chance);
                    let damage = if crit { damage * 2.0 } else { damage };
                    for (entity, enemy) in self.enemies.iter() {
                        if enemy.pos.dist(self.player.pos) <= radius + enemy.kind.radius() {
                            hits.push(Hit {
                                entity,
                                damage,
                                pos: enemy.pos,
                                crit,
                                shake: false,
                            });
                        }
                    }
                }
                WeaponKind::Lightning => {
                    let strikes = 1
                        + level / 2
                        + if evolved { 2 } else { 0 }
                        + if evolved_alt { 3 } else { 0 }
                        + if storm_circuit { 2 } else { 0 };
                    let mut targets: Vec<Entity> = Vec::new();
                    for (entity, enemy) in self.enemies.iter() {
                        if enemy.pos.dist(self.player.pos) <= 520.0 {
                            targets.push(entity);
                        }
                    }
                    self.rng.shuffle(&mut targets);
                    targets.truncate(strikes as usize);
                    for entity in targets {
                        if let Some(enemy) = self.enemies.get(entity) {
                            let crit = self.rng.chance(self.stats.crit_chance);
                            let strike_damage = if crit { damage * 2.0 } else { damage };
                            hits.push(Hit {
                                entity,
                                damage: strike_damage,
                                pos: enemy.pos,
                                crit,
                                shake: false,
                            });
                            self.particles.spawn_burst(
                                enemy.pos,
                                Burst::new(6, 220.0, 2.0, 0.3, &[kind.color()]),
                                &mut self.rng,
                            );
                        }
                    }
                }
                WeaponKind::Orbit => {}
            }
        }

        // Orbit weapon damages in ticks, independent of its (unused) cooldown.
        if self
            .weapons
            .iter()
            .any(|weapon| weapon.kind == WeaponKind::Orbit)
            && self.orbit_tick <= 0.0
        {
            self.orbit_tick = 0.24;
            let level = self
                .weapon(WeaponKind::Orbit)
                .map(|weapon| weapon.level)
                .unwrap_or(1);
            let evolved = self
                .weapon(WeaponKind::Orbit)
                .map(|weapon| weapon.evolved)
                .unwrap_or(false);
            let damage = self
                .weapon(WeaponKind::Orbit)
                .map(|weapon| weapon.damage())
                .unwrap_or(8.0)
                * self.stats.might
                * self.momentum.damage_multiplier();
            let radius = self.orbit_radius().unwrap_or(70.0 * self.stats.area);
            let count = orbit_count(level, evolved)
                + if self
                    .weapon(WeaponKind::Orbit)
                    .map(|w| w.evolved_alt)
                    .unwrap_or(false)
                {
                    2
                } else {
                    0
                }
                + if solar_bastion { 1 } else { 0 };
            for index in 0..count {
                let angle = self.orbit_angle + index as f32 * std::f32::consts::TAU / count as f32;
                let orb_pos = self.player.pos + Vec2::from_angle(angle) * radius;
                for (entity, enemy) in self.enemies.iter() {
                    if enemy.pos.dist(orb_pos) <= 14.0 + enemy.kind.radius() {
                        let crit = self.rng.chance(self.stats.crit_chance);
                        hits.push(Hit {
                            entity,
                            damage: if crit { damage * 2.0 } else { damage },
                            pos: enemy.pos,
                            crit,
                            shake: false,
                        });
                    }
                }
            }
        }

        self.apply_hits(hits, meta);
        if !new_bullets.is_empty() {
            self.events.push(GameEvent::Shoot);
        }
        for bullet in new_bullets {
            if self.bullets.len() < 600 {
                self.bullets.push(bullet);
            }
        }
    }

    fn nearest_enemy(&self, point: Vec2, max_range: f32) -> Option<Entity> {
        let mut best: Option<(Entity, f32)> = None;
        for (entity, enemy) in self.enemies.iter() {
            let distance = point.dist(enemy.pos);
            if distance <= max_range && best.map(|(_, best)| distance < best).unwrap_or(true) {
                best = Some((entity, distance));
            }
        }
        best.map(|(entity, _)| entity)
    }

    // -------------------------------------------------------------- bullets

    fn update_bullets(&mut self, dt: f32, meta: &MetaProgress) {
        let arena = arena_rect();
        let mut hits: Vec<Hit> = Vec::new();
        for index in 0..self.bullets.len() {
            let bullet = &mut self.bullets[index];
            bullet.life -= dt;
            bullet.pos += bullet.vel * dt;
            if bullet.boomerang && bullet.life < 0.9 {
                let home = self.player.pos - bullet.pos;
                if home.len() < 24.0 {
                    bullet.dead = true;
                    continue;
                }
                bullet.vel = home.normalized() * 640.0;
            }
            if bullet.life <= 0.0
                || bullet.pos.x < arena.min.x - 250.0
                || bullet.pos.x > arena.max.x + 250.0
                || bullet.pos.y < arena.min.y - 250.0
                || bullet.pos.y > arena.max.y + 250.0
            {
                bullet.dead = true;
                continue;
            }
            let candidates = self.spatial.query(bullet.pos, bullet.radius + 40.0);
            for entity in candidates {
                if bullet.hit.contains(&entity) {
                    continue;
                }
                let damage = bullet.damage;
                let Some(enemy) = self.enemies.get_mut(entity) else {
                    continue;
                };
                let enemy_radius = enemy.kind.radius();
                let enemy_pos = enemy.pos;
                if bullet.pos.dist(enemy_pos) > bullet.radius + enemy_radius {
                    continue;
                }
                let crit = false; // crit decided when the shot was created
                bullet.hit.push(entity);
                hits.push(Hit {
                    entity,
                    damage,
                    pos: enemy_pos,
                    crit,
                    shake: false,
                });
                if bullet.pierce == 0 {
                    bullet.dead = true;
                } else {
                    bullet.pierce -= 1;
                }
                if bullet.dead {
                    break;
                }
            }
        }
        self.bullets.retain(|bullet| !bullet.dead);
        self.apply_hits(hits, meta);
    }

    /// Полёт вражеских снарядов и урон игроку.
    fn update_enemy_bullets(&mut self, dt: f32) {
        for bullet in &mut self.enemy_bullets {
            bullet.life -= dt;
            bullet.pos += bullet.vel * dt;
        }

        let arena = arena_rect();
        let player_pos = self.player.pos;
        let invuln = self.player.invuln;
        let armor = self.stats.armor;
        let mut damage_taken = 0.0f32;
        self.enemy_bullets.retain(|bullet| {
            if bullet.life <= 0.0
                || bullet.pos.x < arena.min.x - 200.0
                || bullet.pos.x > arena.max.x + 200.0
                || bullet.pos.y < arena.min.y - 200.0
                || bullet.pos.y > arena.max.y + 200.0
            {
                return false;
            }
            if invuln <= 0.0 && bullet.pos.dist(player_pos) < bullet.radius + PLAYER_RADIUS {
                damage_taken = (bullet.damage - armor).max(1.0);
                return false;
            }
            true
        });

        if damage_taken > 0.0 {
            self.player.hp -= damage_taken;
            self.player.invuln = 0.45;
            self.damage_taken += damage_taken as f64;
            self.flash = 0.5;
            self.events.push(GameEvent::Hurt);
            self.camera.shake.add(0.45);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -24.0),
                format!("-{:.0}", damage_taken),
                Rgba::rgb(248, 113, 113),
                0.8,
                35.0,
            );
            self.particles.spawn_burst(
                self.player.pos,
                Burst::new(6, 140.0, 2.0, 0.3, &[Rgba::rgb(239, 68, 68)]),
                &mut self.rng,
            );
        }
    }

    fn update_boss_beams(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let invuln = self.player.invuln;
        let armor = self.stats.armor;
        let mut damage_taken = 0.0f32;
        self.boss_beams.retain_mut(|beam| {
            if beam.warn > 0.0 {
                beam.warn = (beam.warn - dt).max(0.0);
                return true;
            }
            beam.angle += beam.angular_speed * dt;
            beam.life -= dt;
            if invuln <= 0.0 {
                let dx = player_pos.x - beam.origin.x;
                let dy = player_pos.y - beam.origin.y;
                let along = dx * beam.angle.cos() + dy * beam.angle.sin();
                let across = -dx * beam.angle.sin() + dy * beam.angle.cos();
                if (0.0..=beam.length).contains(&along)
                    && across.abs() <= beam.width * 0.5 + PLAYER_RADIUS
                {
                    damage_taken = (beam.damage - armor).max(1.0);
                }
            }
            beam.life > 0.0
        });
        if damage_taken > 0.0 {
            self.player.hp -= damage_taken;
            self.player.invuln = 0.48;
            self.damage_taken += damage_taken as f64;
            self.flash = 0.42;
            self.events.push(GameEvent::Hurt);
            self.camera.shake.add(0.35);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -24.0),
                format!("-{:.0}", damage_taken),
                Rgba::rgb(248, 113, 113),
                0.8,
                35.0,
            );
        }
    }

    // --------------------------------------------------------------- damage

    fn apply_hits(&mut self, hits: Vec<Hit>, meta: &MetaProgress) {
        let mut dead: Vec<(Entity, Vec2, EnemyKind)> = Vec::new();
        let mut enraged: Vec<(Vec2, u8)> = Vec::new();
        for hit in hits {
            if hit.damage <= 0.0 {
                if hit.shake {
                    self.camera.shake.add(0.3);
                }
                continue;
            }
            let Some(enemy) = self.enemies.get_mut(hit.entity) else {
                continue;
            };
            let actual_damage = if enemy.affix == Some(EliteAffix::Bulwark) {
                hit.damage * 0.78
            } else {
                hit.damage
            };
            enemy.hp -= actual_damage;
            self.damage_dealt += actual_damage as f64;
            enemy.hit_flash = 0.1;
            let impact = hit.pos;
            let kind = enemy.kind;
            let damage = actual_damage;
            let crit = hit.crit;
            if enemy.kind.is_boss() {
                let profile = enemy
                    .boss_archetype
                    .unwrap_or(BossArchetype::Warden)
                    .profile();
                let hp_fraction = enemy.hp / enemy.max_hp;
                if enemy.boss_phase == 1 && hp_fraction <= profile.phase_two_at {
                    enemy.boss_phase = 2;
                    enemy.enraged = true;
                    enraged.push((enemy.pos, enemy.boss_phase));
                } else if enemy.boss_phase == 2 && hp_fraction <= profile.phase_three_at {
                    enemy.boss_phase = 3;
                    enemy.speed *= 1.18;
                    enemy.damage *= 1.15;
                    enraged.push((enemy.pos, enemy.boss_phase));
                }
            }
            self.events.push(GameEvent::Hit);
            self.float_texts.spawn(
                impact + Vec2::new(0.0, -12.0),
                format!("{:.0}", damage),
                if crit {
                    COLOR_CRIT
                } else {
                    Rgba::rgb(255, 255, 255)
                },
                if crit { 0.7 } else { 0.5 },
                if crit { 55.0 } else { 40.0 },
            );
            self.particles.spawn_burst(
                impact,
                Burst::new(if crit { 6 } else { 3 }, 130.0, 2.0, 0.18, &[kind.color()]),
                &mut self.rng,
            );
            if enemy.hp <= 0.0 {
                dead.push((hit.entity, enemy.pos, kind));
            }
            let _ = meta;
        }
        for (position, phase) in enraged {
            self.events.push(GameEvent::BossEnrage);
            self.flash = 0.55;
            self.camera.shake.add(0.7);
            self.float_texts.spawn(
                position + Vec2::new(0.0, -60.0),
                if phase >= 3 {
                    "ФАЗА 3: КАТАКЛИЗМ"
                } else {
                    "ФАЗА 2: ЯРОСТЬ"
                },
                Rgba::rgb(255, 120, 120),
                1.6,
                14.0,
            );
            self.particles.spawn_burst(
                position,
                Burst::new(24, 260.0, 3.5, 0.6, &[Rgba::rgb(248, 113, 113)]),
                &mut self.rng,
            );
        }
        for (entity, pos, kind) in dead {
            self.kill_enemy(entity, pos, kind);
        }
    }

    fn kill_enemy(&mut self, entity: Entity, pos: Vec2, kind: EnemyKind) {
        self.enemies.remove(entity);
        self.kills += 1;
        if self.realm_trial.register_kill(kind) {
            self.earned_gold += self.realm_trial.reward;
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -58.0),
                format!("ИСПЫТАНИЕ ПРОЙДЕНО: +{} ЗОЛОТА", self.realm_trial.reward),
                COLOR_CRIT,
                2.2,
                16.0,
            );
            self.camera.shake.add(0.3);
        }
        if self.secret_room.register_kill(kind) {
            self.earned_gold += self.secret_room.reward;
            self.pickups.push(Pickup {
                pos,
                kind: PickupKind::Chest,
                collected: false,
            });
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -78.0),
                format!(
                    "{} ПРОЙДЕНА: +{} ЗОЛОТА",
                    self.secret_room.name.to_uppercase(),
                    self.secret_room.reward
                ),
                COLOR_CRIT,
                2.4,
                17.0,
            );
            self.camera.shake.add(0.45);
        }
        if kind == EnemyKind::Elite {
            self.elite_kills += 1;
        }
        if kind == EnemyKind::Boss {
            self.boss_kills += 1;
            match BossArchetype::for_wave(self.wave) {
                BossArchetype::EclipseMonarch => self.secret_boss_mask |= 1,
                BossArchetype::AbyssalTwin => self.secret_boss_mask |= 2,
                _ => {}
            }
            // Every boss victory advances the hero's signature mastery.
            let reward_text = match self.character {
                CharacterKind::Ranger => {
                    self.player.hp =
                        (self.player.hp + self.player.max_hp * 0.20).min(self.player.max_hp);
                    "ОСОБЕННОСТЬ: ЛЕЧЕНИЕ +20% HP"
                }
                CharacterKind::Juggernaut => {
                    self.stats.armor += 1.5;
                    "ОСОБЕННОСТЬ: +1,5 БРОНИ"
                }
                CharacterKind::Oracle => {
                    self.stats.max_hp += 18.0;
                    self.player.max_hp += 18.0;
                    self.player.hp =
                        (self.player.hp + self.player.max_hp * 0.18).min(self.player.max_hp);
                    "ОСОБЕННОСТЬ: +18 HP И ЛЕЧЕНИЕ"
                }
                CharacterKind::Arcanist => {
                    let bonus = self.gold_gain(25.0);
                    self.earned_gold += bonus;
                    "ОСОБЕННОСТЬ: +25 ЗОЛОТА"
                }
                CharacterKind::Vanguard => {
                    self.stats.armor += 1.0;
                    self.player.hp =
                        (self.player.hp + self.player.max_hp * 0.10).min(self.player.max_hp);
                    "ОСОБЕННОСТЬ: +1 БРОНЯ И ЛЕЧЕНИЕ"
                }
                CharacterKind::Engineer => {
                    self.stats.magnet += 0.20;
                    "ОСОБЕННОСТЬ: +20% МАГНИТА"
                }
            };
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -76.0),
                reward_text,
                COLOR_CRIT,
                2.0,
                12.0,
            );
        }
        self.events.push(GameEvent::Kill);
        if self.momentum.on_kill() {
            let label = self.momentum.label().unwrap_or("РАЗГОН");
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -48.0),
                format!("{}!", label),
                COLOR_CRIT,
                1.1,
                24.0,
            );
            self.camera.shake.add(0.12);
        }
        self.pickups.push(Pickup {
            pos,
            kind: PickupKind::Gem { value: kind.xp() },
            collected: false,
        });
        if self.rng.chance(0.22 + 0.05 * self.stats.luck) {
            self.pickups.push(Pickup {
                pos: pos + Vec2::new(14.0, 0.0),
                kind: PickupKind::Coin { gold: 3 },
                collected: false,
            });
        }
        self.particles.spawn_burst(
            pos,
            Burst::new(
                12,
                180.0,
                3.0,
                0.4,
                &[kind.color(), Rgba::rgb(255, 255, 255)],
            ),
            &mut self.rng,
        );

        match kind {
            EnemyKind::Boss => {
                self.boss = None;
                self.boss_beams.clear();
                self.camera.shake.add(0.8);
                if self.final_boss {
                    self.state = State::Victory;
                    self.events.push(GameEvent::Victory);
                    let final_bounty = match self.difficulty {
                        Difficulty::Normal => 0.0,
                        Difficulty::Cursed => 50.0,
                        Difficulty::Nightmare => 120.0,
                    };
                    self.earned_gold += self.gold_gain(150.0 + final_bounty);
                } else {
                    self.pickups.push(Pickup {
                        pos: pos + Vec2::new(30.0, 0.0),
                        kind: PickupKind::Chest,
                        collected: false,
                    });
                    let difficulty_bounty = match self.difficulty {
                        Difficulty::Normal => 0.0,
                        Difficulty::Cursed => 20.0,
                        Difficulty::Nightmare => 55.0,
                    };
                    self.earned_gold += self.gold_gain(40.0 + difficulty_bounty);
                    self.enemies.clear();
                    self.bullets.clear();
                    self.enemy_bullets.clear();
                    self.hazards.clear();
                    self.mines.clear();
                    self.shop = Some(IntermissionShop::new(
                        self.wave,
                        self.stats.luck,
                        self.stats.shop_discount,
                        &mut self.rng,
                    ));
                    self.state = State::Shop;
                    self.float_texts.spawn(
                        self.player.pos + Vec2::new(0.0, -70.0),
                        "АРЕНА ЗАЧИЩЕНА: МАГАЗИН",
                        COLOR_CRIT,
                        2.0,
                        12.0,
                    );
                }
            }
            EnemyKind::Elite => {
                self.pickups.push(Pickup {
                    pos: pos + Vec2::new(24.0, 0.0),
                    kind: PickupKind::Chest,
                    collected: false,
                });
            }
            _ => {}
        }
    }

    fn contact_damage(&mut self, dt: f32) {
        for enemy in self.enemies.values_mut() {
            enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
        }
        if self.player.invuln > 0.0 {
            return;
        }
        let mut attacker = None;
        for (entity, enemy) in self.enemies.iter() {
            let touch_distance = PLAYER_RADIUS + enemy.kind.radius();
            if enemy.attack_cooldown <= 0.0 && self.player.pos.dist(enemy.pos) < touch_distance {
                attacker = Some((entity, enemy.damage));
                break;
            }
        }
        let Some((entity, damage)) = attacker else {
            return;
        };
        let damage = (damage - self.stats.armor).max(1.0);
        if let Some(enemy) = self.enemies.get_mut(entity) {
            enemy.attack_cooldown = 1.1;
        }
        self.player.hp -= damage;
        self.player.invuln = 0.45;
        self.damage_taken += damage as f64;
        self.flash = 0.5;
        self.events.push(GameEvent::Hurt);
        self.camera.shake.add(0.5);
        self.float_texts.spawn(
            self.player.pos + Vec2::new(0.0, -24.0),
            format!("-{:.0}", damage),
            Rgba::rgb(248, 113, 113),
            0.8,
            35.0,
        );
        self.particles.spawn_burst(
            self.player.pos,
            Burst::new(8, 150.0, 2.5, 0.3, &[Rgba::rgb(239, 68, 68)]),
            &mut self.rng,
        );
    }

    // -------------------------------------------------------------- pickups

    fn update_mines(&mut self, dt: f32, meta: &MetaProgress) {
        let mut survivors: Vec<Mine> = Vec::new();
        let mut hits: Vec<Hit> = Vec::new();
        let mut explosions: Vec<Vec2> = Vec::new();

        for mut mine in self.mines.drain(..) {
            mine.arm = (mine.arm - dt).max(0.0);
            mine.age += dt;
            let mut explode = mine.age >= 8.0;
            if mine.arm <= 0.0 {
                for (entity, enemy) in self.enemies.iter() {
                    if enemy.pos.dist(mine.pos) <= mine.radius + enemy.kind.radius() {
                        hits.push(Hit {
                            entity,
                            damage: mine.damage,
                            pos: enemy.pos,
                            crit: false,
                            shake: false,
                        });
                        explode = true;
                    }
                }
            }
            if explode {
                explosions.push(mine.pos);
            } else {
                survivors.push(mine);
            }
        }
        self.mines = survivors;

        for position in explosions {
            self.events.push(GameEvent::Bomb);
            self.camera.shake.add(0.25);
            self.particles.spawn_burst(
                position,
                Burst::new(
                    10,
                    190.0,
                    3.0,
                    0.35,
                    &[Rgba::rgb(251, 113, 133), Rgba::rgb(255, 255, 255)],
                ),
                &mut self.rng,
            );
        }
        self.apply_hits(hits, meta);
    }

    fn update_hazards(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let invuln = self.player.invuln;
        let armor = self.stats.armor;
        let mut damage_taken = 0.0f32;
        let mut survivors: Vec<Hazard> = Vec::new();

        for mut hazard in self.hazards.drain(..) {
            hazard.warn -= dt;
            if hazard.warn > 0.0 {
                survivors.push(hazard);
                continue;
            }
            if invuln <= 0.0 && player_pos.dist(hazard.pos) <= hazard.radius + PLAYER_RADIUS {
                damage_taken = (hazard.damage - armor).max(1.0);
            }
            self.camera.shake.add(0.3);
            self.particles.spawn_burst(
                hazard.pos,
                Burst::new(
                    14,
                    220.0,
                    3.5,
                    0.4,
                    &[Rgba::rgb(248, 113, 113), Rgba::rgb(255, 200, 120)],
                ),
                &mut self.rng,
            );
        }
        self.hazards = survivors;

        if damage_taken > 0.0 {
            self.player.hp -= damage_taken;
            self.player.invuln = 0.45;
            self.damage_taken += damage_taken as f64;
            self.flash = 0.45;
            self.events.push(GameEvent::Hurt);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -24.0),
                format!("-{:.0}", damage_taken),
                Rgba::rgb(248, 113, 113),
                0.8,
                35.0,
            );
        }
    }

    fn update_pickups(&mut self, dt: f32, meta: &MetaProgress) {
        let pickup_range = 150.0 * self.stats.magnet;
        let player = self.player.pos;
        let gold_mult = self.stats.greed * self.difficulty.gold_mult();
        let mut gained_xp = 0.0;
        let mut gained_gold: u64 = 0;
        let mut effects: Vec<PickupKind> = Vec::new();

        for index in 0..self.pickups.len() {
            let pickup_pos = self.pickups[index].pos;
            let kind = self.pickups[index].kind;
            let to_player = player - pickup_pos;
            let distance = to_player.len();

            let attracted = match kind {
                PickupKind::Gem { .. } | PickupKind::Coin { .. } => distance < pickup_range,
                _ => false,
            };
            if attracted && distance > 1e-3 {
                let step = (420.0 * dt).min(distance);
                self.pickups[index].pos += to_player.normalized() * step;
            }

            if distance < PLAYER_RADIUS + 12.0 {
                self.pickups[index].collected = true;
                match kind {
                    PickupKind::Gem { value } => {
                        gained_xp += value * self.stats.growth;
                        self.events.push(GameEvent::Pickup);
                    }
                    PickupKind::Coin { gold } => {
                        gained_gold += (gold as f32 * gold_mult).round() as u64;
                        self.events.push(GameEvent::Coin);
                    }
                    other => effects.push(other),
                }
            }
        }
        self.pickups.retain(|pickup| !pickup.collected);

        for effect in effects {
            self.apply_pickup_effect(effect, meta);
        }

        self.gold_collected += gained_gold;
        self.xp_collected += gained_xp as f64;

        if gained_gold > 0 {
            self.earned_gold += gained_gold;
            self.float_texts.spawn(
                player + Vec2::new(0.0, -28.0),
                format!("+{gained_gold} золота"),
                COLOR_COIN,
                0.7,
                40.0,
            );
        }
        if gained_xp > 0.0 {
            self.xp += gained_xp;
            if self.xp >= self.xp_next {
                self.level_up(meta);
            }
        }
    }

    fn apply_pickup_effect(&mut self, kind: PickupKind, meta: &MetaProgress) {
        match kind {
            PickupKind::Medkit { heal } => {
                self.player.hp = (self.player.hp + heal).min(self.player.max_hp);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -30.0),
                    format!("+{heal:.0} HP"),
                    Rgba::rgb(74, 222, 128),
                    0.8,
                    35.0,
                );
            }
            PickupKind::Magnet => {
                let mut pulled: Vec<PickupKind> = Vec::new();
                for pickup in &self.pickups {
                    if matches!(pickup.kind, PickupKind::Gem { .. }) {
                        pulled.push(pickup.kind);
                    }
                }
                let mut magnet_xp = 0.0;
                for gem in pulled {
                    if let PickupKind::Gem { value } = gem {
                        magnet_xp += value * self.stats.growth;
                    }
                }
                self.xp += magnet_xp;
                self.xp_collected += magnet_xp as f64;
                self.pickups
                    .retain(|pickup| !matches!(pickup.kind, PickupKind::Gem { .. }));
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -30.0),
                    "МАГНИТ",
                    Rgba::rgb(96, 165, 250),
                    0.9,
                    30.0,
                );
                if self.xp >= self.xp_next {
                    self.level_up(meta);
                }
            }
            PickupKind::Bomb => {
                let mut hits = Vec::new();
                for (entity, enemy) in self.enemies.iter() {
                    hits.push(Hit {
                        entity,
                        damage: 60.0 * self.stats.might,
                        pos: enemy.pos,
                        crit: false,
                        shake: false,
                    });
                }
                self.enemy_bullets.clear();
                self.events.push(GameEvent::Bomb);
                self.camera.shake.add(0.7);
                self.apply_hits(hits, meta);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -30.0),
                    "БУМ",
                    Rgba::rgb(251, 146, 60),
                    0.9,
                    30.0,
                );
            }
            PickupKind::Chest => {
                self.events.push(GameEvent::Chest);
                self.open_chest(meta);
            }
            PickupKind::Gem { .. } | PickupKind::Coin { .. } => {}
        }
    }

    fn open_chest(&mut self, meta: &MetaProgress) {
        let roll = self.rng.next_f32();
        if roll < 0.45 {
            // Upgrade a random weapon that is not maxed yet.
            let candidates: Vec<WeaponKind> = self
                .weapons
                .iter()
                .filter(|weapon| !weapon.maxed())
                .map(|weapon| weapon.kind)
                .collect();
            if let Some(kind) = self.rng.pick(&candidates).copied() {
                if let Some(weapon) = self.weapon_mut(kind) {
                    weapon.level += 1;
                }
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -34.0),
                    format!("{} +1", kind.name()),
                    COLOR_COIN,
                    1.0,
                    30.0,
                );
                return;
            }
        }
        if roll < 0.7 {
            let candidates: Vec<PassiveKind> = PassiveKind::ALL
                .into_iter()
                .filter(|kind| self.passive_level(*kind) < PassiveKind::MAX_LEVEL)
                .collect();
            if let Some(kind) = self.rng.pick(&candidates).copied() {
                self.add_passive(kind);
                self.recompute_stats(meta);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -34.0),
                    format!("{} +1", kind.name()),
                    COLOR_COIN,
                    1.0,
                    30.0,
                );
                return;
            }
        }
        let gold = (25.0 + self.rng.range_f32(0.0, 30.0)) * self.stats.greed;
        self.earned_gold += (gold * self.difficulty.gold_mult()).round() as u64;
        self.float_texts.spawn(
            self.player.pos + Vec2::new(0.0, -34.0),
            format!("+{:.0} золота", gold),
            COLOR_COIN,
            1.0,
            30.0,
        );
    }

    // ------------------------------------------------------- progression

    fn add_passive(&mut self, kind: PassiveKind) {
        if let Some(passive) = self
            .passives
            .iter_mut()
            .find(|passive| passive.kind == kind)
        {
            passive.level = (passive.level + 1).min(PassiveKind::MAX_LEVEL);
        } else {
            self.passives.push(Passive { kind, level: 1 });
        }
    }

    fn level_up(&mut self, meta: &MetaProgress) {
        while self.xp >= self.xp_next {
            self.xp -= self.xp_next;
            self.xp_next = self.xp_next * 1.22 + 3.0;
            self.level += 1;
        }
        let choices = self.roll_choices(meta);
        self.events.push(GameEvent::LevelUp);
        self.state = State::LevelUp(choices);
    }

    fn roll_choices(&mut self, _meta: &MetaProgress) -> Vec<Choice> {
        let mut pool: Vec<Choice> = Vec::new();

        // Evolutions first: they are the build-defining picks.
        for weapon in &self.weapons {
            if self.evolution_ready(weapon.kind) {
                pool.push(Choice::Evolve(weapon.kind));
                pool.push(Choice::EvolveAlt(weapon.kind));
            }
        }
        // Upgrades for owned weapons, then new weapons while slots remain.
        for weapon in &self.weapons {
            if !weapon.evolved && !weapon.maxed() {
                pool.push(Choice::Weapon(weapon.kind));
            }
        }
        if self.weapons.len() < MAX_WEAPONS {
            for kind in WeaponKind::ALL {
                if !self.has_weapon(kind) {
                    pool.push(Choice::Weapon(kind));
                }
            }
        }
        // Relics are deliberately rare: at most one candidate is offered per level-up.
        // This keeps them exciting without crowding out core weapon/passive decisions.
        if self.relics.len() < RelicKind::MAX_SLOTS && self.rng.next_f32() < 0.18 {
            let mut available = RelicKind::ALL.to_vec();
            available.retain(|kind| !self.relics.contains(kind));
            self.rng.shuffle(&mut available);
            if let Some(kind) = available.first() {
                pool.push(Choice::Relic(*kind));
            }
        }
        // Rare run equipment; no duplicates and only two slots.
        if self.gear.len() < GearKind::MAX_SLOTS && self.rng.next_f32() < 0.16 {
            let mut available = GearKind::ALL.to_vec();
            available.retain(|kind| !self.gear.contains(kind));
            self.rng.shuffle(&mut available);
            if let Some(kind) = available.first() {
                let rarity = ItemRarity::roll(self.stats.luck, self.rng.next_f32()) as u8;
                pool.push(Choice::Gear(*kind, rarity));
            }
        }
        // Passives.
        for kind in PassiveKind::ALL {
            if self.passive_level(kind) < PassiveKind::MAX_LEVEL {
                pool.push(Choice::Passive(kind));
            }
        }
        if pool.is_empty() {
            pool.push(Choice::Gold(50));
        }

        self.rng.shuffle(&mut pool);
        pool.truncate(3);
        pool
    }

    fn apply_choice(&mut self, choice: Choice, meta: &MetaProgress) {
        let previous_fusions = self.active_fusions();
        let previous_gear_set = self.active_gear_set_name();
        match choice {
            Choice::Weapon(kind) => {
                if let Some(weapon) = self.weapon_mut(kind) {
                    weapon.level = (weapon.level + 1).min(WeaponKind::MAX_LEVEL);
                } else {
                    self.weapons.push(Weapon::new(kind));
                }
            }
            Choice::Evolve(kind) | Choice::EvolveAlt(kind) => {
                let alternate = matches!(choice, Choice::EvolveAlt(_));
                if let Some(weapon) = self.weapon_mut(kind) {
                    weapon.evolved = true;
                    weapon.evolved_alt = alternate;
                    weapon.level = WeaponKind::MAX_LEVEL;
                }
                self.events.push(GameEvent::Evolve);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -36.0),
                    format!(
                        "{}!",
                        if alternate {
                            kind.alternate_evolved_name()
                        } else {
                            kind.evolved_name()
                        }
                    ),
                    COLOR_CRIT,
                    1.4,
                    25.0,
                );
            }
            Choice::Passive(kind) => self.add_passive(kind),
            Choice::Gear(kind, tier) => {
                if self.gear.len() < GearKind::MAX_SLOTS && !self.gear.contains(&kind) {
                    self.gear.push(kind);
                    self.gear_quality.push(tier.min(3));
                }
            }
            Choice::Relic(kind) => {
                if self.relics.len() < RelicKind::MAX_SLOTS && !self.relics.contains(&kind) {
                    self.relics.push(kind);
                }
            }
            Choice::Gold(amount) => self.earned_gold += amount as u64,
        }
        for fusion in self
            .active_fusions()
            .into_iter()
            .filter(|fusion| !previous_fusions.contains(fusion))
        {
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -72.0),
                format!("СЛИЯНИЕ: {}", fusion.name()),
                COLOR_CRIT,
                2.0,
                14.0,
            );
            self.camera.shake.add(0.35);
        }
        if previous_gear_set.is_none() {
            if let Some(name) = self.active_gear_set_name() {
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -92.0),
                    format!("КОМПЛЕКТ: {}", name),
                    Rgba::rgb(255, 205, 90),
                    2.0,
                    12.0,
                );
            }
        }
        self.recompute_stats(meta);
    }

    // ---------------------------------------------------------- director

    fn update_director(&mut self, dt: f32) {
        self.wave_timer -= dt;
        let can_advance = self.wave < WAVES_TO_WIN || self.endless;
        // A shop is a real intermission: never open it while a boss is still alive.
        if self.state == State::Playing
            && self.wave_timer <= 0.0
            && can_advance
            && self.boss.is_none()
            && self.enemies.is_empty()
        {
            self.bullets.clear();
            self.enemy_bullets.clear();
            self.hazards.clear();
            self.mines.clear();
            self.shop = Some(IntermissionShop::new(
                self.wave,
                self.stats.luck,
                self.stats.shop_discount,
                &mut self.rng,
            ));
            self.state = State::Shop;
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -70.0),
                "ВОЛНА ЗАВЕРШЕНА: МАГАЗИН",
                COLOR_CRIT,
                1.8,
                10.0,
            );
            return;
        }
        if self.wave_timer > 0.0 {
            let biome = crate::biomes::for_wave(self.wave);
            let event = crate::arena_events::for_wave(self.wave, biome.kind);
            self.biome_hazard_timer -= dt;
            if self.biome_hazard_timer <= 0.0 && self.hazards.len() < 8 {
                let (interval, count, radius, damage, warning) = biome.hazard_profile();
                self.biome_hazard_timer = interval;
                for index in 0..count {
                    let angle = self.rng.range_f32(0.0, std::f32::consts::TAU)
                        + index as f32 * std::f32::consts::TAU / count as f32;
                    let distance = self.rng.range_f32(110.0, 300.0);
                    let pos = arena_rect()
                        .clamp_point(self.player.pos + Vec2::from_angle(angle) * distance, radius);
                    self.hazards.push(Hazard {
                        pos,
                        radius,
                        warn: warning,
                        damage: damage * self.difficulty.damage_mult(),
                    });
                }
            }
            self.elite_timer -= dt;
            if self.elite_timer <= 0.0 {
                self.elite_timer = ELITE_INTERVAL * event.elite_interval;
                if self.elapsed > 20.0 {
                    self.spawn_elite();
                }
            }
        }
    }

    fn spawn_position(&mut self) -> Vec2 {
        let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
        let distance = self.rng.range_f32(540.0, 880.0);
        arena_rect().clamp_point(self.player.pos + Vec2::from_angle(angle) * distance, 30.0)
    }

    fn spawn_wave(&mut self) {
        if self.enemies.len() > 300 {
            return;
        }
        let wave = self.wave.max(1);
        let biome = crate::biomes::for_wave(wave);
        let (biome_hp, biome_speed, biome_damage) = biome.enemy_scaling();
        let event = crate::arena_events::for_wave(wave, biome.kind);
        let (base_tank_chance, base_runner_chance) = biome.enemy_mix();
        let tank_chance = (base_tank_chance + event.tank_delta).clamp(0.03, 0.65);
        let runner_chance =
            (base_runner_chance + event.runner_delta).clamp(0.03, (1.0 - tank_chance).max(0.03));
        let base_count = 4_u32.saturating_add(wave.saturating_mul(2));
        let count = (base_count as f32 * event.count).round().clamp(4.0, 40.0) as usize;
        let hp_scale = wave_hp_scale(wave, self.difficulty) * biome_hp * event.hp;
        let speed_scale = (1.0 + (wave.saturating_sub(1)) as f32 * 0.02)
            * self.difficulty.speed_mult()
            * biome_speed
            * event.speed;
        let damage_scale = wave_damage_scale(wave, self.difficulty) * biome_damage * event.damage;
        // A hidden cache may appear when entering a new realm (waves 5, 9, 13...).
        // Its position and appearance are driven by the run seed.
        if wave > 1 && (wave - 1).is_multiple_of(4) && self.rng.next_f32() < 0.35 {
            let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
            let cache_pos =
                arena_rect().clamp_point(self.player.pos + Vec2::from_angle(angle) * 190.0, 18.0);
            self.pickups.push(Pickup {
                pos: cache_pos,
                kind: PickupKind::Chest,
                collected: false,
            });
            self.float_texts.spawn(
                cache_pos + Vec2::new(0.0, -30.0),
                "ТАЙНЫЙ СХРОН",
                COLOR_COIN,
                1.8,
                12.0,
            );
        }
        self.biome_hazard_timer = biome.hazard_profile().0 * 0.65;
        if wave > 1 && (wave - 1).is_multiple_of(4) {
            self.secret_room = SecretRoom::for_biome(biome.kind);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -122.0),
                format!(
                    "ОТКРЫТА {}: {}",
                    self.secret_room.name, self.secret_room.objective
                ),
                biome.accent,
                2.4,
                13.0,
            );
            self.realm_trial = RealmTrial::for_biome(biome.kind);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -92.0),
                format!("НОВОЕ ИСПЫТАНИЕ: {}", self.realm_trial.name),
                biome.accent,
                2.0,
                13.0,
            );
        }
        for _ in 0..count {
            let pos = self.spawn_position();
            let roll = self.rng.next_f32();
            let biome_special = match biome.kind {
                crate::biomes::BiomeKind::AshenFoundry => EnemyKind::EmberHound,
                crate::biomes::BiomeKind::VerdantRift => EnemyKind::BriarGuard,
                crate::biomes::BiomeKind::FrozenSanctum => EnemyKind::FrostWisp,
                crate::biomes::BiomeKind::VoidCore => EnemyKind::RiftStalker,
                crate::biomes::BiomeKind::SunkenArchive => EnemyKind::ArchiveSentinel,
                crate::biomes::BiomeKind::CrimsonCitadel => EnemyKind::CrimsonDuelist,
                crate::biomes::BiomeKind::CrystalAbyss => EnemyKind::FrostWisp,
                crate::biomes::BiomeKind::StormSpire => EnemyKind::RiftStalker,
            };
            let special_chance = if wave >= 3 { 0.14 } else { 0.0 };
            let tank_chance_end = special_chance + if wave >= 4 { tank_chance } else { 0.0 };
            let runner_chance_end = tank_chance_end + if wave >= 2 { runner_chance } else { 0.0 };
            let kind = if roll < special_chance {
                biome_special
            } else if wave >= 4 && roll < tank_chance_end {
                EnemyKind::Tank
            } else if wave >= 2 && roll < runner_chance_end {
                EnemyKind::Runner
            } else {
                EnemyKind::Chaser
            };
            self.enemies
                .insert(Enemy::new(kind, pos, hp_scale, speed_scale, damage_scale));
        }
    }

    fn spawn_elite(&mut self) {
        let pos = self.spawn_position();
        let wave_scale = (1.0 + self.wave as f32 * 0.2) * self.difficulty.hp_mult();
        let mut elite = Enemy::new(
            EnemyKind::Elite,
            pos,
            wave_scale,
            self.difficulty.speed_mult(),
            (1.0 + self.wave as f32 * 0.04) * self.difficulty.damage_mult(),
        );
        let affix = match self.rng.next_u64() % 3 {
            0 => EliteAffix::Swift,
            1 => EliteAffix::Bulwark,
            _ => EliteAffix::Ravager,
        };
        elite.affix = Some(affix);
        match affix {
            EliteAffix::Swift => elite.speed *= 1.30,
            EliteAffix::Bulwark => {
                elite.hp *= 1.35;
                elite.max_hp *= 1.35;
            }
            EliteAffix::Ravager => elite.damage *= 1.25,
        }
        self.enemies.insert(elite);
        self.float_texts.spawn(
            pos + Vec2::new(0.0, -40.0),
            format!("ЭЛИТА: {}", affix.name()),
            Rgba::rgb(249, 115, 22),
            1.6,
            12.0,
        );
    }

    fn spawn_boss(&mut self) {
        let pos = self.spawn_position();
        let wave_scale = boss_hp_scale(self.wave, self.difficulty);
        let archetype = if matches!(self.wave, 24 | 30) {
            BossArchetype::for_wave(self.wave)
        } else {
            BossArchetype::for_biome(crate::biomes::for_wave(self.wave).kind)
        };
        let profile = archetype.profile();
        let mut boss = Enemy::new(
            EnemyKind::Boss,
            pos,
            wave_scale * profile.hp,
            self.difficulty.speed_mult() * profile.speed,
            (1.0 + self.wave as f32 * 0.03) * self.difficulty.damage_mult() * profile.damage,
        );
        boss.boss_archetype = Some(archetype);
        boss.volley_timer = match archetype {
            BossArchetype::Artillerist
            | BossArchetype::Stormcaller
            | BossArchetype::Harbinger
            | BossArchetype::EclipseMonarch
            | BossArchetype::AbyssalTwin => 2.4,
            _ => 4.0,
        };
        boss.summon_timer = match archetype {
            BossArchetype::Broodmother
            | BossArchetype::Devourer
            | BossArchetype::Harbinger
            | BossArchetype::AbyssalTwin => 3.2,
            _ => 5.0,
        };
        boss.hazard_timer = match archetype {
            BossArchetype::Warden | BossArchetype::Devourer => 2.5,
            BossArchetype::Harbinger => 1.8,
            BossArchetype::Stormcaller | BossArchetype::EclipseMonarch => 2.1,
            _ => 3.0,
        };
        let entity = self.enemies.insert(boss);
        self.boss = Some(entity);
        self.events.push(GameEvent::BossSpawn);
        if self.wave == WAVES_TO_WIN {
            self.final_boss = true;
        }
        self.camera.shake.add(0.6);
        self.flash = 0.4;
        self.float_texts.spawn(
            pos + Vec2::new(0.0, -70.0),
            profile.name,
            Rgba::rgb(248, 113, 113),
            2.2,
            8.0,
        );
    }

    // ------------------------------------------------------------- helpers

    pub fn active_synergies(&self) -> Vec<crate::synergy::BuildSynergy> {
        crate::synergy::active(&self.weapons, &self.passives)
    }

    pub fn active_relic_resonances(&self) -> Vec<crate::synergy::RelicResonance> {
        crate::synergy::active_relic_resonances(&self.relics)
    }

    pub fn hp_fraction(&self) -> f32 {
        if self.player.max_hp <= 0.0 {
            0.0
        } else {
            clamp(self.player.hp / self.player.max_hp, 0.0, 1.0)
        }
    }

    pub fn xp_fraction(&self) -> f32 {
        if self.xp_next <= 0.0 {
            0.0
        } else {
            clamp(self.xp / self.xp_next, 0.0, 1.0)
        }
    }

    pub fn boss_hp_fraction(&self) -> Option<f32> {
        let entity = self.boss?;
        let enemy = self.enemies.get(entity)?;
        Some(clamp(enemy.hp / enemy.max_hp, 0.0, 1.0))
    }

    pub fn time_left(&self) -> f32 {
        let total = WAVES_TO_WIN as f32 * WAVE_INTERVAL;
        (total - self.elapsed).max(0.0)
    }

    pub fn gold_earned(&self) -> u64 {
        self.earned_gold
    }

    /// Есть ли хотя бы одно эволюционировавшее оружие (для достижений).
    pub fn active_fusions(&self) -> Vec<crate::fusion::FusionKind> {
        crate::fusion::active_fusions(&self.weapons)
    }

    pub fn active_gear_set_name(&self) -> Option<&'static str> {
        let mut stats = self.stats.clone();
        crate::gear::apply_gear_set(&self.gear, &mut stats)
    }

    pub fn has_evolved_weapon(&self) -> bool {
        self.weapons.iter().any(|weapon| weapon.evolved)
    }

    /// После победы можно продолжить бесконечно: волны идут дальше, боссы
    /// возвращаются каждые три волны.
    pub fn continue_endless(&mut self) {
        if self.state != State::Victory {
            return;
        }
        self.endless = true;
        self.final_boss = false;
        self.state = State::Playing;
        self.wave_timer = WAVE_INTERVAL;
        self.camera.shake.add(0.5);
        self.float_texts.spawn(
            self.player.pos + Vec2::new(0.0, -48.0),
            "БЕСКОНЕЧНЫЙ РЕЖИМ",
            COLOR_CRIT,
            2.0,
            10.0,
        );
    }

    /// Gold from one source, including greed and the difficulty bonus.
    fn gold_gain(&self, base: f32) -> u64 {
        (base * self.stats.greed * self.difficulty.gold_mult()).round() as u64
    }

    /// Actual world-space radius used by both orbit damage and rendering.
    /// Includes alternate evolution and the Solar Bastion fusion bonus.
    pub fn orbit_radius(&self) -> Option<f32> {
        let weapon = self.weapon(WeaponKind::Orbit)?;
        let solar_bastion = crate::fusion::active_fusions(&self.weapons)
            .contains(&crate::fusion::FusionKind::SolarBastion);
        Some(
            (70.0
                + if weapon.evolved_alt { 24.0 } else { 0.0 }
                + if solar_bastion { 20.0 } else { 0.0 })
                * self.stats.area,
        )
    }

    /// World positions of the orbiting orbs, for the renderer.
    pub fn orbit_positions(&self) -> Vec<Vec2> {
        let Some(weapon) = self.weapon(WeaponKind::Orbit) else {
            return Vec::new();
        };
        let solar_bastion = crate::fusion::active_fusions(&self.weapons)
            .contains(&crate::fusion::FusionKind::SolarBastion);
        let count = orbit_count(weapon.level, weapon.evolved)
            + if weapon.evolved_alt { 2 } else { 0 }
            + if solar_bastion { 1 } else { 0 };
        let radius = self.orbit_radius().unwrap_or(70.0 * self.stats.area);
        (0..count)
            .map(|index| {
                let angle = self.orbit_angle + index as f32 * std::f32::consts::TAU / count as f32;
                self.player.pos + Vec2::from_angle(angle) * radius
            })
            .collect()
    }

    /// Radius of the aura pulse, when the Aura weapon is owned.
    pub fn aura_visual_radius(&self) -> Option<f32> {
        let weapon = self.weapon(WeaponKind::Aura)?;
        Some(aura_radius(weapon.level, weapon.evolved) * self.stats.area)
    }
}

#[cfg(test)]
mod orbit_radius_tests {
    use super::*;

    fn game_with_orbit(level: u32, evolved: bool, evolved_alt: bool) -> Game {
        let mut game = Game::new(CharacterKind::Oracle, &MetaProgress::default(), 901);
        let weapon = game.weapon_mut(WeaponKind::Orbit).unwrap();
        weapon.level = level;
        weapon.evolved = evolved;
        weapon.evolved_alt = evolved_alt;
        game
    }

    #[test]
    fn orbit_visual_radius_matches_shared_radius_at_levels_and_evolutions() {
        for level in [1, 4, 8] {
            for (evolved, evolved_alt, expected) in [
                (false, false, 70.0),
                (true, false, 70.0),
                (true, true, 94.0),
            ] {
                let game = game_with_orbit(level, evolved, evolved_alt);
                let radius = game.orbit_radius().expect("Oracle starts with Orbit");
                assert!((radius - expected * game.stats.area).abs() < 1e-4);
                let positions = game.orbit_positions();
                assert!(!positions.is_empty());
                for position in positions {
                    assert!((position.dist(game.player.pos) - radius).abs() < 1e-3);
                }
            }
        }
    }

    #[test]
    fn solar_bastion_extends_orbit_radius_and_adds_an_orb() {
        let mut game = game_with_orbit(4, true, false);
        let mut aura = Weapon::new(WeaponKind::Aura);
        aura.evolved = true;
        game.weapons.push(aura);

        let expected = 90.0 * game.stats.area;
        let radius = game.orbit_radius().expect("Orbit is owned");
        assert!((radius - expected).abs() < 1e-4);

        let positions = game.orbit_positions();
        assert_eq!(positions.len(), orbit_count(4, true) as usize + 1);
        for position in positions {
            assert!((position.dist(game.player.pos) - radius).abs() < 1e-3);
        }
    }
}

struct Hit {
    entity: Entity,
    damage: f32,
    pos: Vec2,
    crit: bool,
    shake: bool,
}

fn evolved_speed(evolved: bool, evolved_value: f32, base: f32) -> f32 {
    if evolved {
        evolved_value
    } else {
        base
    }
}

/// Балансные множители волн. Плавнее растёт HP и медленнее растёт урон,
/// чтобы кривая сложности не создавала резкий скачок на волнах 6–8.
fn wave_hp_scale(wave: u32, difficulty: Difficulty) -> f32 {
    // Плавнее растёт здоровье обычных врагов: ранний DPS-чек не должен
    // превращаться в стену на 6–8 волнах, но поздние волны остаются плотными.
    (1.0 + wave.saturating_sub(1) as f32 * 0.095) * difficulty.hp_mult()
}

fn wave_damage_scale(wave: u32, difficulty: Difficulty) -> f32 {
    // Урон растёт медленнее HP, чтобы ошибка позиционирования была наказуема,
    // но не стирала героя за один контакт после нескольких минут игры.
    (1.0 + wave as f32 * 0.025) * difficulty.damage_mult()
}

fn boss_hp_scale(wave: u32, difficulty: Difficulty) -> f32 {
    // Босс должен быть проверкой билда, а не затяжным DPS-губителем.
    (1.0 + wave as f32 * 0.17) * difficulty.hp_mult()
}

fn orbit_count(level: u32, evolved: bool) -> u32 {
    (1 + level / 3 + if evolved { 2 } else { 0 }).max(1)
}

fn aura_radius(level: u32, evolved: bool) -> f32 {
    (70.0 + level as f32 * 8.0 + if evolved { 60.0 } else { 0.0 }).max(60.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_input() -> InputState {
        InputState {
            move_dir: Vec2::ZERO,
            aim: Vec2::new(0.0, 9999.0),
            choose_upgrade: None,
            reroll: false,
            skip: false,
            restart: false,
            toggle_pause: false,
            ability: false,
            shoot: false,
        }
    }

    fn new_game(character: CharacterKind, seed: u64) -> Game {
        Game::new(character, &MetaProgress::default(), seed)
    }

    #[test]
    fn secret_room_completion_awards_gold_and_a_chest_once() {
        let mut game = new_game(CharacterKind::Ranger, 700);
        game.secret_room = SecretRoom {
            target: 1,
            active: true,
            ..SecretRoom::for_biome(crate::biomes::BiomeKind::AshenFoundry)
        };
        let gold_before = game.earned_gold;
        let chest_before = game
            .pickups
            .iter()
            .filter(|pickup| pickup.kind == PickupKind::Chest)
            .count();
        let enemy = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(100.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.kill_enemy(enemy, Vec2::ZERO, EnemyKind::Chaser);
        assert!(game.secret_room.completed);
        assert_eq!(game.earned_gold, gold_before + game.secret_room.reward);
        assert_eq!(
            game.pickups
                .iter()
                .filter(|pickup| pickup.kind == PickupKind::Chest)
                .count(),
            chest_before + 1
        );
    }

    #[test]
    fn secret_boss_victory_sets_the_correct_permanent_trophy_bit() {
        let mut game = new_game(CharacterKind::Ranger, 701);
        game.wave = 24;
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.kill_enemy(boss, Vec2::ZERO, EnemyKind::Boss);
        assert_eq!(game.secret_boss_mask, 1);
    }

    #[test]
    fn hero_signature_boss_rewards_are_applied() {
        let mut ranger = new_game(CharacterKind::Ranger, 701);
        ranger.player.hp -= 40.0;
        let ranger_entity = ranger.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            100.0,
            1.0,
            1.0,
        ));
        let ranger_hp = ranger.player.hp;
        ranger.kill_enemy(ranger_entity, Vec2::ZERO, EnemyKind::Boss);
        assert!(ranger.player.hp > ranger_hp);

        let mut juggernaut = new_game(CharacterKind::Juggernaut, 702);
        let armor = juggernaut.stats.armor;
        let boss = juggernaut.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            100.0,
            1.0,
            1.0,
        ));
        juggernaut.kill_enemy(boss, Vec2::ZERO, EnemyKind::Boss);
        assert!(juggernaut.stats.armor >= armor + 1.49);
        let rewarded_armor = juggernaut.stats.armor;
        juggernaut.recompute_stats(&MetaProgress::default());
        assert!(juggernaut.stats.armor >= rewarded_armor - 0.001);

        let mut arcanist = new_game(CharacterKind::Arcanist, 703);
        let gold = arcanist.earned_gold;
        let boss = arcanist.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            100.0,
            1.0,
            1.0,
        ));
        arcanist.kill_enemy(boss, Vec2::ZERO, EnemyKind::Boss);
        assert!(arcanist.earned_gold >= gold + 25);
    }

    #[test]
    fn new_game_starts_with_character_weapon_and_wave() {
        let game = new_game(CharacterKind::Oracle, 1);
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.wave, 1);
        assert!(game.has_weapon(WeaponKind::Orbit));
        assert_eq!(game.weapons.len(), 1);
        assert!(game.enemies.len() >= 6);
        assert_eq!(game.player.hp, game.stats.max_hp);
    }

    #[test]
    fn meta_upgrades_apply_to_run() {
        use crate::meta::{MetaProgress, MetaUpgrade};
        let mut meta = MetaProgress::default();
        meta.levels[MetaUpgrade::Might.index()] = 3;
        let game = Game::new(CharacterKind::Ranger, &meta, 2);
        assert!(game.stats.might > 1.14, "3 levels of Might = +15%");
    }

    #[test]
    fn enemies_chase_the_player() {
        let mut game = new_game(CharacterKind::Ranger, 3);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(500.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let before = game.enemies.get(entity).unwrap().pos.dist(Vec2::ZERO);
        for _ in 0..60 {
            game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        }
        let after = game.enemies.get(entity).unwrap().pos.dist(Vec2::ZERO);
        assert!(after < before, "enemy should approach: {before} -> {after}");
    }

    #[test]
    fn bullet_kills_enemy_and_drops_gem() {
        let mut game = new_game(CharacterKind::Ranger, 4);
        game.enemies.clear();
        let pos = Vec2::new(60.0, 0.0);
        game.enemies
            .insert(Enemy::new(EnemyKind::Chaser, pos, 1.0, 1.0, 1.0));
        game.rebuild_spatial();
        game.bullets.push(Bullet {
            pos,
            vel: Vec2::ZERO,
            damage: 40.0,
            life: 1.0,
            pierce: 0,
            radius: 4.0,
            color: COLOR_BULLET,
            hit: Vec::new(),
            dead: false,
            boomerang: false,
        });
        game.update_bullets(1.0 / 60.0, &MetaProgress::default());
        assert_eq!(game.kills, 1);
        assert!(game.enemies.is_empty());
        assert!(game
            .pickups
            .iter()
            .any(|pickup| matches!(pickup.kind, PickupKind::Gem { .. })));
    }

    #[test]
    fn xp_triggers_level_up_with_three_distinct_choices() {
        let mut game = new_game(CharacterKind::Ranger, 5);
        game.enemies.clear();
        game.xp = game.xp_next - 1.0;
        game.pickups.push(Pickup {
            pos: game.player.pos,
            kind: PickupKind::Gem { value: 10.0 },
            collected: false,
        });
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        match &game.state {
            State::LevelUp(choices) => {
                assert_eq!(choices.len(), 3);
                assert_ne!(choices[0], choices[1]);
                assert_ne!(choices[1], choices[2]);
            }
            other => panic!("expected level up, got {other:?}"),
        }
    }

    #[test]
    fn choosing_weapon_upgrade_levels_it() {
        let mut game = new_game(CharacterKind::Ranger, 6);
        game.state = State::LevelUp(vec![Choice::Weapon(WeaponKind::Pistol)]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input, &MetaProgress::default());
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.weapon(WeaponKind::Pistol).unwrap().level, 2);
    }

    #[test]
    fn new_weapon_choice_uses_free_slot() {
        let mut game = new_game(CharacterKind::Ranger, 7);
        game.state = State::LevelUp(vec![Choice::Weapon(WeaponKind::Knife)]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input, &MetaProgress::default());
        assert!(game.has_weapon(WeaponKind::Knife));
        assert_eq!(game.weapons.len(), 2);
    }

    #[test]
    fn passive_choice_changes_stats() {
        let mut game = new_game(CharacterKind::Ranger, 8);
        let before = game.stats.might;
        game.state = State::LevelUp(vec![Choice::Passive(PassiveKind::Might)]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input, &MetaProgress::default());
        assert!(game.stats.might > before);
        assert_eq!(game.passive_level(PassiveKind::Might), 1);
    }

    #[test]
    fn evolution_needs_max_weapon_and_passive() {
        let mut game = new_game(CharacterKind::Ranger, 9);
        assert!(!game.evolution_ready(WeaponKind::Pistol));
        game.weapon_mut(WeaponKind::Pistol).unwrap().level = WeaponKind::MAX_LEVEL;
        assert!(!game.evolution_ready(WeaponKind::Pistol), "passive missing");
        game.add_passive(PassiveKind::Cooldown);
        assert!(!game.evolution_ready(WeaponKind::Pistol), "passive too low");
        game.add_passive(PassiveKind::Cooldown);
        game.add_passive(PassiveKind::Cooldown);
        assert!(game.evolution_ready(WeaponKind::Pistol));
    }

    #[test]
    fn evolving_changes_weapon_and_boosts_damage() {
        let mut game = new_game(CharacterKind::Ranger, 10);
        game.weapon_mut(WeaponKind::Pistol).unwrap().level = WeaponKind::MAX_LEVEL;
        for _ in 0..3 {
            game.add_passive(PassiveKind::Cooldown);
        }
        let before = game.weapon(WeaponKind::Pistol).unwrap().damage();
        game.apply_choice(Choice::Evolve(WeaponKind::Pistol), &MetaProgress::default());
        let weapon = game.weapon(WeaponKind::Pistol).unwrap();
        assert!(weapon.evolved);
        assert_eq!(weapon.display_name(), "Рельсотрон");
        assert!(weapon.damage() > before);
    }

    #[test]
    fn alternate_evolution_is_distinct_and_persistable() {
        let mut game = new_game(CharacterKind::Ranger, 101);
        game.weapon_mut(WeaponKind::Pistol).unwrap().level = WeaponKind::MAX_LEVEL;
        for _ in 0..3 {
            game.add_passive(PassiveKind::Cooldown);
        }
        game.apply_choice(
            Choice::EvolveAlt(WeaponKind::Pistol),
            &MetaProgress::default(),
        );
        let weapon = game.weapon(WeaponKind::Pistol).unwrap();
        assert!(weapon.evolved && weapon.evolved_alt);
        assert_eq!(weapon.display_name(), "Ионный пронзатель");
    }

    #[test]
    fn gear_choice_applies_stats_and_respects_two_slots() {
        let mut game = new_game(CharacterKind::Ranger, 102);
        let before = game.stats.might;
        game.apply_choice(Choice::Gear(GearKind::WarDrum, 0), &MetaProgress::default());
        assert!(game.stats.might > before);
        assert_eq!(game.gear.len(), 1);
        assert_eq!(game.gear_quality, vec![0]);
    }

    #[test]
    fn reroll_consumes_a_charge_and_skips_give_gold() {
        let mut game = new_game(CharacterKind::Ranger, 11);
        game.state = State::LevelUp(vec![Choice::Gold(5)]);
        let rerolls = game.rerolls;
        game.update(
            1.0 / 60.0,
            &InputState {
                reroll: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.rerolls, rerolls - 1);
        assert!(matches!(game.state, State::LevelUp(_)));

        let gold = game.earned_gold;
        game.update(
            1.0 / 60.0,
            &InputState {
                skip: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.state, State::Playing);
        assert!(game.earned_gold > gold);
    }

    #[test]
    fn boss_spawns_on_third_wave_and_has_health_bar() {
        let mut game = new_game(CharacterKind::Ranger, 12);
        // В 5.4 между волнами открывается магазин: сначала чистим арену и
        // закрываем интермедию, только потом начинается следующая волна.
        game.enemies.clear();
        game.wave = 2;
        game.wave_timer = 0.001;
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        assert_eq!(game.state, State::Shop);
        game.update(
            1.0 / 60.0,
            &InputState {
                skip: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.wave, 3);
        assert!(game.boss.is_some());
        assert!(game.boss_hp_fraction().is_some());
    }

    #[test]
    fn killing_elite_drops_a_chest() {
        let mut game = new_game(CharacterKind::Ranger, 13);
        game.enemies.clear();
        let elite = game.enemies.insert(Enemy::new(
            EnemyKind::Elite,
            Vec2::new(80.0, 0.0),
            0.01,
            1.0,
            1.0,
        ));
        let position = game.enemies.get(elite).unwrap().pos;
        game.kill_enemy(elite, position, EnemyKind::Elite);
        assert!(game
            .pickups
            .iter()
            .any(|pickup| pickup.kind == PickupKind::Chest));
    }

    #[test]
    fn coin_and_medkit_pickups_apply_effects() {
        let mut game = new_game(CharacterKind::Ranger, 14);
        game.player.hp = 40.0;
        game.pickups.push(Pickup {
            pos: game.player.pos,
            kind: PickupKind::Coin { gold: 5 },
            collected: false,
        });
        game.pickups.push(Pickup {
            pos: game.player.pos,
            kind: PickupKind::Medkit { heal: 20.0 },
            collected: false,
        });
        game.update_pickups(1.0 / 60.0, &MetaProgress::default());
        assert!(game.earned_gold >= 5);
        assert!(game.player.hp > 40.0);
    }

    #[test]
    fn magnet_collects_all_gems() {
        let mut game = new_game(CharacterKind::Ranger, 15);
        game.xp = 0.0;
        for index in 0..5 {
            game.pickups.push(Pickup {
                pos: Vec2::new(index as f32 * 40.0, 0.0),
                kind: PickupKind::Gem { value: 3.0 },
                collected: false,
            });
        }
        game.apply_pickup_effect(PickupKind::Magnet, &MetaProgress::default());
        assert!(game
            .pickups
            .iter()
            .all(|pickup| !matches!(pickup.kind, PickupKind::Gem { .. })));
    }

    #[test]
    fn armor_reduces_contact_damage() {
        let mut game = new_game(CharacterKind::Juggernaut, 16);
        game.stats.armor = 10.0;
        game.enemies.clear();
        game.player.hp = 100.0;
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        game.contact_damage(1.0 / 60.0);
        assert!(game.player.hp >= 92.0, "armor should eat most of 9 damage");
    }

    #[test]
    fn final_boss_death_wins_the_run() {
        let mut game = new_game(CharacterKind::Ranger, 17);
        game.enemies.clear();
        game.wave = WAVES_TO_WIN;
        game.final_boss = true;
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            0.001,
            1.0,
            1.0,
        ));
        game.boss = Some(entity);
        let position = game.enemies.get(entity).unwrap().pos;
        game.kill_enemy(entity, position, EnemyKind::Boss);
        assert_eq!(game.state, State::Victory);
    }

    #[test]
    fn player_death_from_contact_sets_game_over() {
        let mut game = new_game(CharacterKind::Ranger, 18);
        game.enemies.clear();
        game.player.hp = 1.0;
        game.player.invuln = 0.0;
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        game.contact_damage(1.0 / 60.0);
        assert!(game.player.hp <= 0.0);
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        assert_eq!(game.state, State::GameOver);
    }

    #[test]
    fn regen_heals_over_time() {
        let mut game = new_game(CharacterKind::Oracle, 19);
        game.enemies.clear();
        game.player.hp = 50.0;
        game.stats.regen = 2.0;
        for _ in 0..60 {
            game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        }
        assert!(game.player.hp > 50.0);
    }

    #[test]
    fn pause_freezes_the_run() {
        let mut game = new_game(CharacterKind::Ranger, 20);
        let elapsed = game.elapsed;
        let pause = InputState {
            toggle_pause: true,
            ..idle_input()
        };
        game.update(1.0 / 60.0, &pause, &MetaProgress::default());
        assert_eq!(game.state, State::Paused);
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        assert_eq!(game.elapsed, elapsed);
        game.update(1.0 / 60.0, &pause, &MetaProgress::default());
        assert_eq!(game.state, State::Playing);
    }

    #[test]
    fn nightmare_difficulty_scales_enemies_and_rewards() {
        let meta = MetaProgress::default();
        let normal =
            Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Normal, 30);
        let nightmare =
            Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Nightmare, 30);
        let normal_hp: f32 = normal.enemies.iter().map(|(_, enemy)| enemy.max_hp).sum();
        let nightmare_hp: f32 = nightmare
            .enemies
            .iter()
            .map(|(_, enemy)| enemy.max_hp)
            .sum();
        assert!(
            nightmare_hp > normal_hp * 1.3,
            "кошмар должен усилить врагов: {normal_hp} -> {nightmare_hp}"
        );
        assert!(nightmare.difficulty.gold_mult() > 1.0);
    }

    #[test]
    fn boss_enrages_at_half_health() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 31);
        game.enemies.clear();
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            0.1,
            1.0,
            1.0,
        ));
        game.boss = Some(boss);
        let total = game.enemies.get(boss).unwrap().max_hp;
        game.apply_hits(
            vec![Hit {
                entity: boss,
                damage: total * 0.6,
                pos: Vec2::new(100.0, 0.0),
                crit: false,
                shake: false,
            }],
            &MetaProgress::default(),
        );
        assert!(game.enemies.get(boss).unwrap().enraged);
    }

    #[test]
    fn shotgun_and_knife_evolve_with_their_passives() {
        let mut game = Game::new(CharacterKind::Juggernaut, &MetaProgress::default(), 32);
        game.weapon_mut(WeaponKind::Shotgun).unwrap().level = WeaponKind::MAX_LEVEL;
        assert!(!game.evolution_ready(WeaponKind::Shotgun));
        for _ in 0..3 {
            game.add_passive(PassiveKind::Area);
        }
        assert!(game.evolution_ready(WeaponKind::Shotgun));

        game.weapons.push(Weapon::new(WeaponKind::Knife));
        game.weapon_mut(WeaponKind::Knife).unwrap().level = WeaponKind::MAX_LEVEL;
        assert!(!game.evolution_ready(WeaponKind::Knife));
        for _ in 0..3 {
            game.add_passive(PassiveKind::Haste);
        }
        assert!(game.evolution_ready(WeaponKind::Knife));
    }

    #[test]
    fn boss_fires_volleys_of_enemy_bullets() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 40);
        game.enemies.clear();
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(200.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.boss = Some(boss);
        // Залп есть только у архетипов с Volley в плане фазы (5.8+).
        game.enemies.get_mut(boss).unwrap().boss_archetype = Some(BossArchetype::Artillerist);
        game.enemies.get_mut(boss).unwrap().volley_timer = 0.0;
        game.rebuild_spatial();
        game.move_enemies(1.0 / 60.0);
        assert!(
            game.enemy_bullets.len() >= 10,
            "залп босса: {}",
            game.enemy_bullets.len()
        );
    }

    #[test]
    fn enemy_bullets_damage_the_player() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 41);
        game.enemies.clear();
        game.player.invuln = 0.0;
        let hp_before = game.player.hp;
        game.enemy_bullets.push(EnemyBullet {
            pos: game.player.pos,
            vel: Vec2::ZERO,
            damage: 12.0,
            radius: 7.0,
            life: 1.0,
        });
        game.update_enemy_bullets(1.0 / 60.0);
        assert!(game.player.hp < hp_before);
        assert!(game.enemy_bullets.is_empty());
        assert!(game.events.contains(&GameEvent::Hurt));
    }

    #[test]
    fn bomb_clears_enemy_bullets() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 42);
        game.enemies.clear();
        game.enemy_bullets.push(EnemyBullet {
            pos: Vec2::new(200.0, 0.0),
            vel: Vec2::ZERO,
            damage: 10.0,
            radius: 7.0,
            life: 2.0,
        });
        game.apply_pickup_effect(PickupKind::Bomb, &MetaProgress::default());
        assert!(game.enemy_bullets.is_empty());
        assert!(game.events.contains(&GameEvent::Bomb));
    }

    #[test]
    fn endless_mode_keeps_spawning_after_victory() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 43);
        game.enemies.clear();
        game.wave = WAVES_TO_WIN;
        game.state = State::Victory;
        game.continue_endless();
        assert_eq!(game.state, State::Playing);
        assert!(game.endless);
        game.wave_timer = 0.001;
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        // После победы волна тоже закрывается магазином, а не прыгает сразу.
        assert_eq!(game.state, State::Shop);
        game.update(
            1.0 / 60.0,
            &InputState {
                skip: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.wave > WAVES_TO_WIN);
        assert!(game.events.contains(&GameEvent::Wave));
    }

    #[test]
    fn kills_emit_events_for_sound() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 44);
        game.enemies.clear();
        game.events.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(50.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let position = game.enemies.get(entity).unwrap().pos;
        game.kill_enemy(entity, position, EnemyKind::Chaser);
        assert!(game.events.contains(&GameEvent::Kill));
    }

    #[test]
    fn boomerang_returns_to_the_player() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 50);
        game.enemies.clear();
        game.bullets.push(Bullet {
            pos: game.player.pos + Vec2::new(200.0, 0.0),
            vel: Vec2::new(600.0, 0.0),
            damage: 10.0,
            life: 0.85,
            pierce: 3,
            radius: 8.0,
            color: COLOR_BULLET,
            hit: Vec::new(),
            dead: false,
            boomerang: true,
        });
        game.update_bullets(1.0 / 60.0, &MetaProgress::default());
        assert!(
            game.bullets[0].vel.x < 0.0,
            "бумеранг должен развернуться к игроку"
        );
    }

    #[test]
    fn mine_explodes_near_enemy() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 51);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(40.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.mines.push(Mine {
            pos: Vec2::new(40.0, 0.0),
            radius: 60.0,
            damage: 100.0,
            arm: 0.0,
            age: 0.0,
        });
        game.update_mines(1.0 / 60.0, &MetaProgress::default());
        assert!(game.mines.is_empty());
        assert!(game.enemies.get(entity).is_none(), "враг погиб от взрыва");
        assert!(game.events.contains(&GameEvent::Bomb));
    }

    #[test]
    fn hazard_explosion_damages_player() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 52);
        game.enemies.clear();
        game.player.invuln = 0.0;
        let hp_before = game.player.hp;
        game.hazards.push(Hazard {
            pos: game.player.pos,
            radius: 80.0,
            warn: 0.0,
            damage: 20.0,
        });
        game.update_hazards(0.02);
        assert!(game.player.hp < hp_before);
        assert!(game.hazards.is_empty());
        assert!(game.damage_taken > 0.0);
    }

    #[test]
    fn boss_spawns_telegraphed_hazards() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 53);
        game.enemies.clear();
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(150.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.boss = Some(boss);
        game.enemies.get_mut(boss).unwrap().hazard_timer = 0.0;
        game.rebuild_spatial();
        game.move_enemies(0.1);
        assert!(!game.hazards.is_empty(), "босс оставляет опасные зоны");
    }

    #[test]
    fn realm_trial_rewards_are_added_once() {
        let mut game = new_game(CharacterKind::Ranger, 540);
        game.realm_trial.progress = game.realm_trial.target - 1;
        let gold_before = game.earned_gold;
        let entity = game
            .enemies
            .iter()
            .next()
            .map(|(entity, _)| entity)
            .unwrap();
        let pos = game.enemies.get(entity).unwrap().pos;
        game.kill_enemy(entity, pos, EnemyKind::Chaser);
        assert!(game.realm_trial.completed);
        assert_eq!(game.earned_gold, gold_before + game.realm_trial.reward);
        let gold_after = game.earned_gold;
        assert!(!game.realm_trial.register_kill(EnemyKind::Boss));
        assert_eq!(game.earned_gold, gold_after);
    }

    #[test]
    fn biome_hazards_are_scheduled_with_realm_specific_profiles() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 54);
        game.wave = 1;
        game.wave_timer = 10.0;
        game.biome_hazard_timer = 0.01;
        game.update_director(0.02);
        assert!(!game.hazards.is_empty());
        assert!(game.hazards.iter().all(|hazard| hazard.warn > 0.0));
        assert!(game.hazards.iter().all(|hazard| hazard.radius >= 50.0));
    }

    #[test]
    fn arena_event_modifies_wave_spawn_profile() {
        let mut game = new_game(CharacterKind::Ranger, 912);
        game.wave = 5;
        game.enemies.clear();
        game.spawn_wave();
        assert_eq!(game.enemies.len(), 17);
        let event =
            crate::arena_events::for_wave(game.wave, crate::biomes::for_wave(game.wave).kind);
        assert!(event.count > 0.0);
        assert!(!event.name.is_empty());
    }

    #[test]
    fn wave_scaling_is_smoother_than_the_previous_curve() {
        let hp = wave_hp_scale(9, Difficulty::Normal);
        let damage = wave_damage_scale(9, Difficulty::Normal);
        let boss = boss_hp_scale(9, Difficulty::Normal);
        assert!((hp - 1.76).abs() < 1e-5);
        assert!((damage - 1.225).abs() < 1e-5);
        assert!((boss - 2.53).abs() < 1e-5);
        assert!(hp < 1.0 + 8.0 * 0.12);
        assert!(damage < 1.0 + 9.0 * 0.03);
        assert!(boss < 1.0 + 9.0 * 0.20);
    }

    #[test]
    fn orbit_weapon_hits_enemy_on_orbit_path() {
        let mut game = new_game(CharacterKind::Oracle, 55);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos + Vec2::new(70.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let before = game.enemies.get(entity).unwrap().hp;
        game.update_weapons(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        let after = game.enemies.get(entity).unwrap().hp;
        assert!(after < before, "орбита должна наносить урон по траектории");
    }

    #[test]
    fn level_up_curve_gives_more_frequent_early_upgrades() {
        let mut game = new_game(CharacterKind::Ranger, 56);
        game.xp = game.xp_next;
        game.level_up(&MetaProgress::default());
        assert!((game.xp_next - 33.5).abs() < 1e-5);
        assert_eq!(game.level, 2);
    }

    #[test]
    fn run_stats_track_damage() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 54);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Tank,
            Vec2::new(60.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.apply_hits(
            vec![Hit {
                entity,
                damage: 7.0,
                pos: Vec2::new(60.0, 0.0),
                crit: false,
                shake: false,
            }],
            &MetaProgress::default(),
        );
        assert!((game.damage_dealt - 7.0).abs() < 1e-6);
    }

    #[test]
    fn biome_special_enemies_have_distinct_profiles() {
        let kinds = [
            EnemyKind::EmberHound,
            EnemyKind::BriarGuard,
            EnemyKind::FrostWisp,
            EnemyKind::RiftStalker,
            EnemyKind::ArchiveSentinel,
            EnemyKind::CrimsonDuelist,
        ];
        for (index, kind) in kinds.iter().enumerate() {
            assert!(kind.radius() > 0.0);
            assert!(kind.speed() > 0.0);
            assert!(kind.max_hp() > 0.0);
            assert!(kind.damage() > 0.0);
            assert!(!kind.is_boss());
            assert!(!kinds[index + 1..].contains(kind));
        }
        assert!(EnemyKind::FrostWisp.speed() > EnemyKind::BriarGuard.speed());
        assert!(EnemyKind::BriarGuard.max_hp() > EnemyKind::EmberHound.max_hp());
    }

    #[test]
    fn dash_uses_cooldown_grants_invulnerability_and_moves() {
        let mut game = new_game(CharacterKind::Ranger, 71);
        game.enemies.clear();
        game.player.invuln = 0.0;
        let before = game.player.pos;
        game.update(
            1.0 / 60.0,
            &InputState {
                move_dir: Vec2::new(1.0, 0.0),
                aim: game.player.pos + Vec2::new(100.0, 0.0),
                ability: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.events.contains(&GameEvent::Dash));
        assert!(game.ability_cooldown > 0.0);
        assert!(game.dash_timer > 0.0);
        assert!(game.player.invuln > 0.0);
        assert!(game.player.pos.x > before.x);

        let cooldown = game.ability_cooldown;
        game.update(
            1.0 / 60.0,
            &InputState {
                ability: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(
            game.ability_cooldown <= cooldown,
            "повторное нажатие не должно сбрасывать кулдаун"
        );

        game.ability_cooldown = 0.05;
        game.update(0.5, &idle_input(), &MetaProgress::default());
        assert!(game.ability_ready());
        assert!((game.ability_progress() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ability_is_ignored_outside_playing() {
        let mut game = new_game(CharacterKind::Ranger, 73);
        game.state = State::Paused;
        let before = (game.ability_cooldown, game.dash_timer);
        game.update(
            1.0 / 60.0,
            &InputState {
                ability: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!((game.ability_cooldown, game.dash_timer), before);
    }

    #[test]
    fn dash_invulnerability_blocks_contact_damage() {
        let meta = MetaProgress::default();
        let mut hurt = new_game(CharacterKind::Ranger, 74);
        hurt.enemies.clear();
        let entity = hurt.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            hurt.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        hurt.enemies.get_mut(entity).unwrap().attack_cooldown = 0.0;
        hurt.player.invuln = 0.0;
        let hp = hurt.player.hp;
        hurt.contact_damage(1.0 / 60.0);
        assert!(
            hurt.player.hp < hp,
            "контрольный случай: урон должен проходить"
        );

        let mut safe = new_game(CharacterKind::Ranger, 74);
        safe.enemies.clear();
        let entity = safe.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            safe.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        safe.enemies.get_mut(entity).unwrap().attack_cooldown = 0.0;
        safe.player.invuln = 0.5;
        let hp = safe.player.hp;
        safe.contact_damage(1.0 / 60.0);
        assert!((safe.player.hp - hp).abs() < 1e-4, "рывок должен защитить");
        let _ = meta;
    }

    #[test]
    fn shop_reroll_is_counted_as_spent_gold() {
        let mut game = new_game(CharacterKind::Ranger, 75);
        game.earned_gold = 10_000;
        let shop =
            IntermissionShop::new(1, game.stats.luck, game.stats.shop_discount, &mut game.rng);
        let cost = shop.reroll_cost(game.stats.reroll_discount);
        game.shop = Some(shop);
        game.state = State::Shop;
        let before = game.earned_gold;
        game.update(
            1.0 / 60.0,
            &InputState {
                reroll: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.gold_spent, cost as u64);
        assert_eq!(game.earned_gold, before - cost as u64);
    }

    #[test]
    fn left_mouse_aims_at_cursor_instead_of_auto_target() {
        let mut game = new_game(CharacterKind::Ranger, 91);
        game.enemies.clear();
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos + Vec2::new(300.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.weapons[0].timer = 0.0;
        game.update(
            1.0 / 60.0,
            &InputState {
                aim: game.player.pos + Vec2::new(-200.0, 0.0),
                shoot: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.aim_dir.x < -0.9, "при ЛКМ оружие смотрит по курсору");
        assert!(
            game.bullets.iter().any(|bullet| bullet.vel.x < 0.0),
            "выстрел уходит в сторону курсора"
        );
    }

    #[test]
    fn without_left_mouse_weapon_auto_targets_nearest_enemy() {
        let mut game = new_game(CharacterKind::Ranger, 92);
        game.enemies.clear();
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos + Vec2::new(300.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.weapons[0].timer = 0.0;
        game.update(
            1.0 / 60.0,
            &InputState {
                aim: game.player.pos + Vec2::new(-200.0, 0.0),
                shoot: false,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.aim_dir.x > 0.9, "без ЛКМ работает авто-цель");
    }

    #[test]
    fn weapon_mastery_boosts_damage_multiplier() {
        let meta = MetaProgress {
            weapon_levels: {
                let mut levels = [0u8; 8];
                levels[0] = 5;
                levels
            },
            ..Default::default()
        };
        let game = Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Normal, 93);
        assert!((game.weapon_mastery_mult(WeaponKind::Pistol) - 1.2).abs() < 1e-6);
        assert!((game.weapon_mastery_mult(WeaponKind::Shotgun) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn restart_input_is_ignored_on_game_over() {
        let meta = MetaProgress::default();
        let mut game = new_game(CharacterKind::Ranger, 101);
        game.state = State::GameOver;
        let wave = game.wave;
        game.update(
            1.0 / 60.0,
            &InputState {
                restart: true,
                ..idle_input()
            },
            &meta,
        );
        assert!(matches!(game.state, State::GameOver));
        assert_eq!(game.wave, wave, "R обрабатывает main: выход в меню");
    }
}

```

---

## `src/gear.rs`

```rust
//! Run-only equipment: two slots with distinct stat hooks and build affinities.
use crate::game::{PassiveKind, Stats, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ItemRarity {
    Common = 0,
    Rare = 1,
    Epic = 2,
    Legendary = 3,
}
impl ItemRarity {
    pub fn from_tier(tier: u8) -> Self {
        match tier {
            1 => Self::Rare,
            2 => Self::Epic,
            3.. => Self::Legendary,
            _ => Self::Common,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "Обычный",
            Self::Rare => "Редкий",
            Self::Epic => "Эпический",
            Self::Legendary => "Легендарный",
        }
    }
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Rare => 1.25,
            Self::Epic => 1.6,
            Self::Legendary => 2.1,
        }
    }
    pub fn roll(luck: f32, roll: f32) -> Self {
        let luck_bonus = ((luck - 1.0).max(0.0) * 0.035).min(0.12);
        let legendary = 0.015 + luck_bonus * 0.18;
        let epic = 0.085 + luck_bonus * 0.35;
        let rare = 0.28 + luck_bonus * 0.55;
        if roll < legendary {
            Self::Legendary
        } else if roll < legendary + epic {
            Self::Epic
        } else if roll < legendary + epic + rare {
            Self::Rare
        } else {
            Self::Common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind {
    WarDrum,
    AegisCoil,
    PhaseBoots,
    PrismLens,
    ChronoSpindle,
    GreedEngine,
}

impl GearKind {
    pub const ALL: [Self; 6] = [
        Self::WarDrum,
        Self::AegisCoil,
        Self::PhaseBoots,
        Self::PrismLens,
        Self::ChronoSpindle,
        Self::GreedEngine,
    ];
    pub const MAX_SLOTS: usize = 2;
    pub fn name(self) -> &'static str {
        match self {
            Self::WarDrum => "Боевой барабан",
            Self::AegisCoil => "Катушка эгиды",
            Self::PhaseBoots => "Фазовые сапоги",
            Self::PrismLens => "Призматическая линза",
            Self::ChronoSpindle => "Хроно-веретено",
            Self::GreedEngine => "Двигатель наживы",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::WarDrum => "+8% мощи; дробовик и бумеранг получают резонанс",
            Self::AegisCoil => "+1 броня и +10 максимального HP; орбиты и аура усиливают защиту",
            Self::PhaseBoots => "+22 скорости; ножи и бумеранг ускоряют темп",
            Self::PrismLens => "+10% площади и +4% крит. шанса; точное оружие получает крит-бонус",
            Self::ChronoSpindle => {
                "-6% перезарядки; молния с удачей получает дополнительный импульс"
            }
            Self::GreedEngine => "+14% жадности и +6% удачи; магнит усиливает добычу",
        }
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|item| *item == self).unwrap_or(0)
    }
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::WarDrum => stats.might += 0.08,
            Self::AegisCoil => {
                stats.armor += 1.0;
                stats.max_hp += 10.0;
            }
            Self::PhaseBoots => stats.move_speed += 22.0,
            Self::PrismLens => {
                stats.area += 0.10;
                stats.crit_chance += 0.04;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06).max(0.45),
            Self::GreedEngine => {
                stats.greed += 0.14;
                stats.luck += 0.06;
            }
        }
    }
    pub fn apply_quality(self, rarity: ItemRarity, stats: &mut Stats) {
        let extra = rarity.multiplier() - 1.0;
        match self {
            Self::WarDrum => stats.might += 0.08 * extra,
            Self::AegisCoil => {
                stats.armor += extra;
                stats.max_hp += 10.0 * extra;
            }
            Self::PhaseBoots => stats.move_speed += 22.0 * extra,
            Self::PrismLens => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.04 * extra;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06 * extra).max(0.40),
            Self::GreedEngine => {
                stats.greed += 0.14 * extra;
                stats.luck += 0.06 * extra;
            }
        }
    }
}

pub fn apply_gear_set(gear: &[GearKind], stats: &mut Stats) -> Option<&'static str> {
    if gear.len() < 2 {
        return None;
    }
    let has = |kind| gear.contains(&kind);
    if has(GearKind::WarDrum) && has(GearKind::PrismLens) {
        stats.might += 0.08;
        stats.crit_chance += 0.06;
        Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::AegisCoil) && has(GearKind::PhaseBoots) {
        stats.armor += 1.0;
        stats.move_speed += 16.0;
        stats.max_hp += 12.0;
        Some("НЕПРОБИВАЕМЫЙ КОМПЛЕКТ")
    } else if has(GearKind::ChronoSpindle) && has(GearKind::GreedEngine) {
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        stats.greed += 0.12;
        Some("ХРОНО-ЭКОНОМИЧЕСКИЙ КОМПЛЕКТ")
    } else {
        None
    }
}

pub fn apply_gear_affinities(
    gear: &[GearKind],
    weapons: &[WeaponKind],
    passives: &[PassiveKind],
    stats: &mut Stats,
) {
    for item in gear {
        match item {
            GearKind::WarDrum
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Shotgun | WeaponKind::Boomerang)) =>
            {
                stats.might += 0.05
            }
            GearKind::AegisCoil
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.armor += 1.0
            }
            GearKind::PhaseBoots
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Knife | WeaponKind::Boomerang)) =>
            {
                stats.cooldown = (stats.cooldown - 0.04).max(0.42)
            }
            GearKind::PrismLens
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.crit_chance += 0.05
            }
            GearKind::ChronoSpindle
                if weapons.contains(&WeaponKind::Lightning)
                    && passives.contains(&PassiveKind::Luck) =>
            {
                stats.luck += 0.10
            }
            GearKind::GreedEngine if passives.contains(&PassiveKind::Magnet) => stats.greed += 0.10,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gear_catalog_is_unique_and_slot_limited() {
        for (index, item) in GearKind::ALL.iter().enumerate() {
            assert!(!GearKind::ALL[index + 1..].contains(item));
        }
        assert_eq!(GearKind::ALL.len(), 6);
        assert_eq!(GearKind::MAX_SLOTS, 2);
    }
    #[test]
    fn gear_affinity_requires_the_matching_build_piece() {
        let mut plain = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Pistol], &[], &mut plain);
        assert_eq!(plain.might, 1.0);
        let mut matched = Stats::default();
        apply_gear_affinities(
            &[GearKind::WarDrum],
            &[WeaponKind::Shotgun],
            &[],
            &mut matched,
        );
        assert!(matched.might > 1.0);
    }
    #[test]
    fn rarity_rolls_and_quality_scale_item_effects() {
        assert_eq!(ItemRarity::roll(1.0, 0.0), ItemRarity::Legendary);
        assert_eq!(ItemRarity::roll(1.0, 0.99), ItemRarity::Common);
        let mut common = Stats::default();
        GearKind::WarDrum.apply(&mut common);
        GearKind::WarDrum.apply_quality(ItemRarity::Common, &mut common);
        let mut legendary = Stats::default();
        GearKind::WarDrum.apply(&mut legendary);
        GearKind::WarDrum.apply_quality(ItemRarity::Legendary, &mut legendary);
        assert!(legendary.might > common.might);
    }

    #[test]
    fn matching_two_piece_gear_set_grants_a_distinct_bonus() {
        let mut stats = Stats::default();
        assert!(apply_gear_set(&[GearKind::WarDrum], &mut stats).is_none());
        let name = apply_gear_set(&[GearKind::WarDrum, GearKind::PrismLens], &mut stats);
        assert_eq!(name, Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ"));
        assert!(stats.crit_chance > Stats::default().crit_chance);
    }
}

```

---

## `src/hero_traits.rs`

```rust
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

```

---

## `src/lib.rs`

```rust
//! Arena Survivor - engine core.
//!
//! Everything here is plain `std`: math, entity storage, spatial indexing,
//! timing, camera, particles, meta progression and the game rules. Rendering
//! lives in the binary (`main.rs`) so the whole simulation can be tested
//! headlessly.

pub mod arena_events;
pub mod audio;
pub mod balance;
pub mod biomes;
pub mod bosses;
pub mod bot;
pub mod camera;
pub mod characters;
pub mod contracts;
pub mod ecs;
pub mod floating;
pub mod fusion;
pub mod game;
pub mod gear;
pub mod hero_traits;
pub mod math;
pub mod menu;
pub mod meta;
pub mod momentum;
pub mod particles;
pub mod profile;
pub mod relics;
pub mod rng;
pub mod run_save;
pub mod secret_rooms;
pub mod shop;
pub mod spatial;
pub mod synergy;
pub mod time;
pub mod trials;

```

---

## `src/main.rs`

```rust
//! Рендер, меню и платформенная обвязка — единственный файл, знающий macroquad.
//!
//! Экраны: главное меню входа, профиль игрока, выбор героя, мастерская,
//! забег, итоги. Симуляция шагается фиксированным шагом 60 Гц и рисуется каждый кадр.

use arena::biomes;
use arena::bot::Bot;
use arena::characters::CharacterKind;
use arena::game::{
    Choice, Difficulty, EliteAffix, EnemyKind, Game, GameEvent, InputState, PickupKind, State,
    Stats, Weapon, WeaponKind, ARENA_HALF, COLOR_COIN, COLOR_GEM, COLOR_PLAYER, PLAYER_RADIUS,
    WAVES_TO_WIN,
};
use arena::gear::ItemRarity;
use arena::math::{Rgba, Vec2};
use arena::menu;
use arena::meta::{Achievement, MetaProgress, MetaUpgrade, WEAPON_MAX_LEVEL};
use arena::profile::{ProfileSummary, TROPHY_NAMES};
use arena::rng::Rng;
use arena::run_save::RunCheckpoint;
use arena::time::FixedTimestep;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude as mq;
use macroquad::text::{load_ttf_font_from_bytes, set_default_font};

const STEP: f32 = 1.0 / 60.0;

fn window_conf() -> mq::Conf {
    mq::Conf {
        window_title: "Arena Survivor 5.18: Wild Frontier".to_owned(),
        // Помещается на десктоп 1536x960 при масштабе Windows 125%.
        window_width: 1120,
        window_height: 630,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

/// Все звуки загружаются из процедурных WAV-байтов при старте.
#[derive(Default)]
struct SoundBank {
    shoot: Option<Sound>,
    hit: Option<Sound>,
    kill: Option<Sound>,
    pickup: Option<Sound>,
    coin: Option<Sound>,
    level_up: Option<Sound>,
    evolve: Option<Sound>,
    hurt: Option<Sound>,
    boss: Option<Sound>,
    phase_two: Option<Sound>,
    chest: Option<Sound>,
    bomb: Option<Sound>,
    reroll: Option<Sound>,
    dash: Option<Sound>,
    victory: Option<Sound>,
    game_over: Option<Sound>,
    music: Option<Sound>,
}

#[derive(Default)]
struct SoundCooldowns {
    shoot: f32,
    hit: f32,
    kill: f32,
    pickup: f32,
    coin: f32,
}

impl SoundBank {
    async fn load() -> SoundBank {
        SoundBank {
            shoot: load_sound_from_bytes(&arena::audio::shoot()).await.ok(),
            hit: load_sound_from_bytes(&arena::audio::hit()).await.ok(),
            kill: load_sound_from_bytes(&arena::audio::kill()).await.ok(),
            pickup: load_sound_from_bytes(&arena::audio::pickup()).await.ok(),
            coin: load_sound_from_bytes(&arena::audio::coin()).await.ok(),
            level_up: load_sound_from_bytes(&arena::audio::level_up()).await.ok(),
            evolve: load_sound_from_bytes(&arena::audio::evolve()).await.ok(),
            hurt: load_sound_from_bytes(&arena::audio::hurt()).await.ok(),
            boss: load_sound_from_bytes(&arena::audio::boss()).await.ok(),
            phase_two: load_sound_from_bytes(&arena::audio::phase_two()).await.ok(),
            chest: load_sound_from_bytes(&arena::audio::chest()).await.ok(),
            bomb: load_sound_from_bytes(&arena::audio::bomb()).await.ok(),
            reroll: load_sound_from_bytes(&arena::audio::reroll()).await.ok(),
            dash: load_sound_from_bytes(&arena::audio::dash()).await.ok(),
            victory: load_sound_from_bytes(&arena::audio::victory()).await.ok(),
            game_over: load_sound_from_bytes(&arena::audio::game_over()).await.ok(),
            music: load_sound_from_bytes(&arena::audio::music()).await.ok(),
        }
    }

    fn play(&self, sound: Option<&Sound>, muted: bool, volume: f32) {
        if muted {
            return;
        }
        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    /// Реакция на игровые события; частые звуки придушены кулдаунами.
    fn handle(&self, event: GameEvent, muted: bool, cooldowns: &mut SoundCooldowns) {
        match event {
            GameEvent::Shoot if cooldowns.shoot <= 0.0 => {
                self.play(self.shoot.as_ref(), muted, 0.35);
                cooldowns.shoot = 0.06;
            }
            GameEvent::Hit if cooldowns.hit <= 0.0 => {
                self.play(self.hit.as_ref(), muted, 0.30);
                cooldowns.hit = 0.03;
            }
            GameEvent::Kill if cooldowns.kill <= 0.0 => {
                self.play(self.kill.as_ref(), muted, 0.35);
                cooldowns.kill = 0.06;
            }
            GameEvent::Pickup if cooldowns.pickup <= 0.0 => {
                self.play(self.pickup.as_ref(), muted, 0.30);
                cooldowns.pickup = 0.04;
            }
            GameEvent::Coin if cooldowns.coin <= 0.0 => {
                self.play(self.coin.as_ref(), muted, 0.35);
                cooldowns.coin = 0.05;
            }
            GameEvent::LevelUp => self.play(self.level_up.as_ref(), muted, 0.6),
            GameEvent::Evolve => self.play(self.evolve.as_ref(), muted, 0.7),
            GameEvent::Hurt => self.play(self.hurt.as_ref(), muted, 0.6),
            GameEvent::BossSpawn => self.play(self.boss.as_ref(), muted, 0.7),
            GameEvent::BossEnrage => self.play(self.phase_two.as_ref(), muted, 0.7),
            GameEvent::Chest => self.play(self.chest.as_ref(), muted, 0.6),
            GameEvent::Bomb => self.play(self.bomb.as_ref(), muted, 0.7),
            GameEvent::Reroll => self.play(self.reroll.as_ref(), muted, 0.5),
            GameEvent::Dash => self.play(self.dash.as_ref(), muted, 0.5),
            GameEvent::Victory => self.play(self.victory.as_ref(), muted, 0.8),
            GameEvent::Defeat => self.play(self.game_over.as_ref(), muted, 0.8),
            _ => {}
        }
    }

    fn start_music(&self, muted: bool, music_on: bool) {
        if muted || !music_on {
            return;
        }
        if let Some(music) = &self.music {
            play_sound(
                music,
                PlaySoundParams {
                    looped: true,
                    volume: 0.28,
                },
            );
        }
    }

    fn stop_music(&self) {
        if let Some(music) = &self.music {
            stop_sound(music);
        }
    }

    fn restart_music(&self, muted: bool, music_on: bool) {
        self.stop_music();
        self.start_music(muted, music_on);
    }

    fn tick(&self, dt: f32, cooldowns: &mut SoundCooldowns) {
        let _ = self;
        cooldowns.shoot = (cooldowns.shoot - dt).max(0.0);
        cooldowns.hit = (cooldowns.hit - dt).max(0.0);
        cooldowns.kill = (cooldowns.kill - dt).max(0.0);
        cooldowns.pickup = (cooldowns.pickup - dt).max(0.0);
        cooldowns.coin = (cooldowns.coin - dt).max(0.0);
    }
}

/// Ставим системный шрифт с кириллицей вместо ASCII-шрифта macroquad.
fn install_cyrillic_font() {
    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                set_default_font(font);
                return;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuOrigin {
    Main,
    Title,
}

enum Screen {
    MainMenu {
        selected: usize,
    },
    Title {
        selected: usize,
        difficulty: Difficulty,
    },
    MetaShop {
        message: String,
        origin: MenuOrigin,
    },
    Profile {
        origin: MenuOrigin,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeaveTarget {
    Menu,
    Profile,
}

#[macroquad::main(window_conf)]
async fn main() {
    install_cyrillic_font();

    let save_path = MetaProgress::default_path();
    let run_save_path = save_path
        .as_ref()
        .map(|path| path.with_file_name("run.txt"));
    let mut checkpoint = run_save_path
        .as_ref()
        .and_then(|path| RunCheckpoint::load(path));
    let mut checkpoint_saved_wave: Option<u32> = None;
    let mut meta = save_path
        .as_ref()
        .map(|path| MetaProgress::load(path))
        .unwrap_or_default();
    let mut saved_difficulty = Difficulty::from_index(meta.difficulty as usize);

    let mut screen = Screen::MainMenu { selected: 0 };
    let mut run: Option<Game> = None;
    let mut run_banked = false;
    let mut clock = FixedTimestep::new(STEP as f64, 5);
    let mut last = mq::get_time();
    let bank = SoundBank::load().await;
    let mut muted = meta.muted;
    let mut cooldowns = SoundCooldowns::default();
    let mut toasts: Vec<(String, f32)> = Vec::new();
    let mut fullscreen = false;
    let mut profiler_on = false;
    // Разовые нажатия копятся до первого шага симуляции: на 144 Гц в большинстве
    // кадров 0 шагов, и нажатие иначе просто терялось.
    let mut pending_edges = InputState::default();
    let mut profiler_update_ms = 0.0f32;
    let mut profiler_draw_ms = 0.0f32;
    let mut music_on = true;
    let mut frozen_demo = false;
    bank.start_music(muted, music_on);

    // Демо-режим для скриншотов и QA: сразу открывает нужный экран.
    if let Some(demo) = parse_demo() {
        match demo.as_str() {
            "menu" => {
                screen = Screen::MainMenu { selected: 0 };
            }
            "profile" => {
                meta.gold = 480;
                meta.levels = [2, 1, 3, 0, 1, 0, 2, 1, 0, 0];
                meta.records.best_wave = 9;
                meta.records.best_kills = 137;
                meta.records.best_level = 7;
                meta.records.runs = 5;
                meta.achievements[Achievement::Wave10.index()] = true;
                meta.achievements[Achievement::Kills100.index()] = true;
                meta.secret_boss_mask = 0b01;
                screen = Screen::Profile {
                    origin: MenuOrigin::Main,
                };
            }
            "title" => {
                screen = Screen::Title {
                    selected: 0,
                    difficulty: saved_difficulty,
                };
            }
            "crystal" | "storm" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Normal, 20261211);
                game.wave = if demo == "crystal" { 25 } else { 29 };
                game.wave_timer = 60.0;
                let biome = biomes::for_wave(game.wave);
                game.realm_trial = arena::trials::RealmTrial::for_biome(biome.kind);
                game.secret_room = arena::secret_rooms::SecretRoom::for_biome(biome.kind);
                simulate(&mut game, &meta, "run");
                run = Some(game);
                run_banked = true;
            }
            "meta" => {
                meta.gold = 480;
                meta.levels = [2, 1, 3, 0, 1, 0, 2, 1, 0, 0];
                meta.records.best_wave = 9;
                meta.records.best_kills = 137;
                meta.achievements[Achievement::Wave10.index()] = true;
                meta.achievements[Achievement::Kills100.index()] = true;
                screen = Screen::MetaShop {
                    message: "демо-магазин".to_string(),
                    origin: MenuOrigin::Title,
                };
            }
            "weapons" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Cursed, 20261210);
                for kind in WeaponKind::ALL {
                    if let Some(weapon) = game.weapons.iter_mut().find(|weapon| weapon.kind == kind)
                    {
                        weapon.level = 5;
                    } else {
                        let mut weapon = Weapon::new(kind);
                        weapon.level = 5;
                        game.weapons.push(weapon);
                    }
                }
                simulate(&mut game, &meta, "run");
                run = Some(game);
                run_banked = true;
            }
            "run" | "levelup" | "boss" | "bossfight" | "hazard" | "gameover" | "victory"
            | "pause" | "endless" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Cursed, 20261210);
                simulate(&mut game, &meta, demo.as_str());
                // Кадр с зонами босса должен «замереть»: иначе они взорвутся до захвата.
                frozen_demo = demo == "hazard";
                match demo.as_str() {
                    "pause" => game.state = State::Paused,
                    "victory" | "endless" => {
                        // Демо-кадр: показываем экран победы с правдоподобной статистикой.
                        game.state = State::Victory;
                        game.wave = WAVES_TO_WIN;
                        game.kills = 428;
                        game.elapsed = 297.0;
                        game.level = 12;
                        game.earned_gold = 342;
                        game.boss = None;
                        if demo == "endless" {
                            game.continue_endless();
                            game.player.hp = game.player.max_hp;
                            game.wave_timer = 0.1;
                            simulate(&mut game, &meta, "run");
                            game.state = State::Playing;
                            game.enemies.clear();
                            game.enemy_bullets.clear();
                            game.player.hp = game.player.max_hp;
                        }
                    }
                    _ => {}
                }
                run = Some(game);
                run_banked = true;
            }
            _ => {}
        }
    }

    loop {
        let now = mq::get_time();
        let frame_dt = (now - last).max(0.0);
        last = now;
        let screen_size = mq::vec2(mq::screen_width(), mq::screen_height());
        let frame_start = mq::get_time();
        // Забег, начатый в этом кадре (пробелом на титуле), не получает то же нажатие как рывок.
        let had_run = run.is_some();

        if mq::is_key_pressed(mq::KeyCode::F11) {
            fullscreen = !fullscreen;
            mq::set_fullscreen(fullscreen);
        }
        if mq::is_key_pressed(mq::KeyCode::F3) {
            profiler_on = !profiler_on;
        }
        if mq::is_key_pressed(mq::KeyCode::N) {
            music_on = !music_on;
            bank.restart_music(muted, music_on);
            toasts.push((
                if music_on {
                    "Музыка включена".to_string()
                } else {
                    "Музыка выключена".to_string()
                },
                1.5,
            ));
        }
        if mq::is_key_pressed(mq::KeyCode::M) {
            muted = !muted;
            meta.muted = muted;
            save_meta(&meta, save_path.as_deref());
            bank.restart_music(muted, music_on);
            toasts.push((
                if muted {
                    "Звук выключен".to_string()
                } else {
                    "Звук включён".to_string()
                },
                1.5,
            ));
        }
        let frame_dt_f32 = frame_dt as f32;
        for toast in &mut toasts {
            toast.1 -= frame_dt_f32;
        }
        toasts.retain(|toast| toast.1 > 0.0);
        bank.tick(frame_dt_f32, &mut cooldowns);

        let mut next_screen: Option<Screen> = None;
        match &mut screen {
            Screen::MainMenu { selected } => {
                if mq::is_key_pressed(mq::KeyCode::Up) || mq::is_key_pressed(mq::KeyCode::W) {
                    *selected = menu::step_selection(*selected, -1, menu::MAIN_MENU_OPTIONS.len());
                }
                if mq::is_key_pressed(mq::KeyCode::Down) || mq::is_key_pressed(mq::KeyCode::S) {
                    *selected = menu::step_selection(*selected, 1, menu::MAIN_MENU_OPTIONS.len());
                }
                for (index, key) in [
                    mq::KeyCode::Key1,
                    mq::KeyCode::Key2,
                    mq::KeyCode::Key3,
                    mq::KeyCode::Key4,
                ]
                .iter()
                .enumerate()
                {
                    if mq::is_key_pressed(*key) {
                        *selected = index;
                    }
                }
                let mut activate = pressed_enter();
                if let Some(pointer) = pointer_click() {
                    for (index, rect) in main_menu_rects(screen_size).iter().enumerate() {
                        if rect.contains(pointer) {
                            *selected = index;
                            activate = true;
                        }
                    }
                }
                if activate {
                    match *selected {
                        0 => {
                            screen = Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            };
                        }
                        1 => {
                            screen = Screen::Profile {
                                origin: MenuOrigin::Main,
                            };
                        }
                        2 => {
                            screen = Screen::MetaShop {
                                message: String::new(),
                                origin: MenuOrigin::Main,
                            };
                        }
                        _ => {
                            save_meta(&meta, save_path.as_deref());
                            break;
                        }
                    }
                }
            }
            Screen::Title {
                selected,
                difficulty,
            } => {
                if mq::is_key_pressed(mq::KeyCode::Escape) {
                    screen = Screen::MainMenu { selected: 0 };
                } else {
                    if let Some(digit) = pressed_digit() {
                        if digit < CharacterKind::ALL.len()
                            && CharacterKind::ALL[digit].is_unlocked(&meta)
                        {
                            *selected = digit;
                        }
                    }
                    if mq::is_key_pressed(mq::KeyCode::Q) {
                        *difficulty = Difficulty::from_index(
                            (difficulty.index() + Difficulty::ALL.len() - 1)
                                % Difficulty::ALL.len(),
                        );
                        saved_difficulty = *difficulty;
                        meta.difficulty = difficulty.index() as u8;
                        save_meta(&meta, save_path.as_deref());
                    }
                    if mq::is_key_pressed(mq::KeyCode::E) {
                        *difficulty = Difficulty::from_index(
                            (difficulty.index() + 1) % Difficulty::ALL.len(),
                        );
                        saved_difficulty = *difficulty;
                        meta.difficulty = difficulty.index() as u8;
                        save_meta(&meta, save_path.as_deref());
                    }
                    if mq::is_key_pressed(mq::KeyCode::C) {
                        if let Some(saved) = checkpoint.take() {
                            run = Some(saved.restore(&meta));
                            run_banked = false;
                            checkpoint_saved_wave = None;
                        }
                    }
                    let mut clicked_action: Option<usize> = None;
                    if let Some(pointer) = pointer_click() {
                        for (index, rect) in hero_card_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer)
                                && CharacterKind::ALL[index].is_unlocked(&meta)
                            {
                                *selected = index;
                            }
                        }
                        for (index, rect) in title_action_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                clicked_action = Some(index);
                            }
                        }
                    }
                    match clicked_action {
                        Some(0) if run.is_none() => {
                            let character = CharacterKind::ALL[*selected];
                            run = Some(Game::new_with_difficulty(
                                character,
                                &meta,
                                *difficulty,
                                next_seed(),
                            ));
                            run_banked = false;
                            checkpoint = None;
                            checkpoint_saved_wave = None;
                            if let Some(path) = run_save_path.as_ref() {
                                RunCheckpoint::clear(path);
                            }
                        }
                        Some(1) => {
                            next_screen = Some(Screen::Profile {
                                origin: MenuOrigin::Title,
                            });
                        }
                        Some(2) => {
                            next_screen = Some(Screen::MetaShop {
                                message: String::new(),
                                origin: MenuOrigin::Title,
                            });
                        }
                        Some(3) => {
                            next_screen = Some(Screen::MainMenu { selected: 0 });
                        }
                        _ => {}
                    }
                    if mq::is_key_pressed(mq::KeyCode::P) {
                        screen = Screen::Profile {
                            origin: MenuOrigin::Title,
                        };
                    } else if mq::is_key_pressed(mq::KeyCode::Tab) {
                        screen = Screen::MetaShop {
                            message: String::new(),
                            origin: MenuOrigin::Title,
                        };
                    } else if pressed_enter() && run.is_none() {
                        let character = CharacterKind::ALL[*selected];
                        run = Some(Game::new_with_difficulty(
                            character,
                            &meta,
                            *difficulty,
                            next_seed(),
                        ));
                        run_banked = false;
                        checkpoint = None;
                        checkpoint_saved_wave = None;
                        if let Some(path) = run_save_path.as_ref() {
                            RunCheckpoint::clear(path);
                        }
                    }
                }
            }
            Screen::MetaShop { message, origin } => {
                if let Some(digit) = pressed_digit() {
                    if digit < MetaUpgrade::ALL.len() {
                        let upgrade = MetaUpgrade::ALL[digit];
                        *message = match meta.buy(upgrade) {
                            Ok(()) => {
                                save_meta(&meta, save_path.as_deref());
                                format!("{} улучшена!", upgrade.name())
                            }
                            Err(error) => error,
                        };
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Tab)
                    || mq::is_key_pressed(mq::KeyCode::Escape)
                    || pressed_enter()
                {
                    screen = match *origin {
                        MenuOrigin::Main => Screen::MainMenu { selected: 2 },
                        MenuOrigin::Title => Screen::Title {
                            selected: 0,
                            difficulty: saved_difficulty,
                        },
                    };
                }
            }
            Screen::Profile { origin } => {
                if let Some(pointer) = pointer_click() {
                    let (back, shop) = profile_action_rects(screen_size);
                    if back.contains(pointer) {
                        next_screen = Some(match *origin {
                            MenuOrigin::Main => Screen::MainMenu { selected: 1 },
                            MenuOrigin::Title => Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            },
                        });
                    } else if shop.contains(pointer) {
                        next_screen = Some(Screen::MetaShop {
                            message: String::new(),
                            origin: MenuOrigin::Main,
                        });
                    } else {
                        for (index, rect) in profile_weapon_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                let kind = WeaponKind::ALL[index];
                                match meta.upgrade_weapon(kind) {
                                    Ok(()) => {
                                        save_meta(&meta, save_path.as_deref());
                                        toasts.push((
                                            format!(
                                                "{}: мастерство {}/{}",
                                                kind.name(),
                                                meta.weapon_level(kind),
                                                WEAPON_MAX_LEVEL
                                            ),
                                            2.5,
                                        ));
                                    }
                                    Err(error) => toasts.push((error, 2.8)),
                                }
                            }
                        }
                    }
                }
                if let Some(digit) = pressed_digit() {
                    if digit < WeaponKind::ALL.len() {
                        let kind = WeaponKind::ALL[digit];
                        match meta.upgrade_weapon(kind) {
                            Ok(()) => {
                                save_meta(&meta, save_path.as_deref());
                                toasts.push((
                                    format!(
                                        "{}: мастерство {}/{}",
                                        kind.name(),
                                        meta.weapon_level(kind),
                                        WEAPON_MAX_LEVEL
                                    ),
                                    2.5,
                                ));
                            }
                            Err(error) => toasts.push((error, 2.8)),
                        }
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Escape) || pressed_enter() {
                    screen = match *origin {
                        MenuOrigin::Main => Screen::MainMenu { selected: 1 },
                        MenuOrigin::Title => Screen::Title {
                            selected: 0,
                            difficulty: saved_difficulty,
                        },
                    };
                } else if mq::is_key_pressed(mq::KeyCode::Tab) {
                    screen = Screen::MetaShop {
                        message: String::new(),
                        origin: MenuOrigin::Main,
                    };
                }
            }
        }

        if let Some(next) = next_screen {
            screen = next;
        }

        let mut leave_run: Option<(usize, Difficulty, LeaveTarget)> = None;
        let mut restart_run: Option<(CharacterKind, Difficulty)> = None;
        if let Some(game) = run.as_mut() {
            let input = read_run_input(game, screen_size);
            if had_run && !frozen_demo {
                pending_edges = merge_edges(pending_edges, &input);
            } else {
                pending_edges = InputState::default();
            }
            let steps = if frozen_demo {
                0
            } else {
                clock.advance(frame_dt)
            };
            let mut events: Vec<GameEvent> = Vec::new();
            for step in 0..steps {
                // Разовые нажатия получает только первый шаг кадра, иначе при 2+ шагах
                // «пауза» включилась бы и тут же выключилась.
                let step_input = if step == 0 {
                    InputState {
                        move_dir: input.move_dir,
                        aim: input.aim,
                        ..pending_edges
                    }
                } else {
                    InputState {
                        move_dir: input.move_dir,
                        aim: input.aim,
                        ..InputState::default()
                    }
                };
                game.update(STEP, &step_input, &meta);
                events.extend(game.events.iter().copied());
            }
            if steps > 0 {
                pending_edges = InputState::default();
            }
            for event in events {
                bank.handle(event, muted, &mut cooldowns);
            }

            if matches!(game.state, State::Shop) {
                if checkpoint_saved_wave != Some(game.wave)
                    || input.choose_upgrade.is_some()
                    || input.reroll
                {
                    let saved = RunCheckpoint::capture(game);
                    if let Some(path) = run_save_path.as_ref() {
                        let _ = saved.save(path);
                    }
                    checkpoint = Some(saved);
                    checkpoint_saved_wave = Some(game.wave);
                }
            } else if checkpoint_saved_wave.is_some() {
                if let Some(path) = run_save_path.as_ref() {
                    RunCheckpoint::clear(path);
                }
                checkpoint = None;
                checkpoint_saved_wave = None;
            }

            if matches!(game.state, State::Paused) {
                let pause_buttons = pause_action_rects(screen_size);
                let pointer = pointer_click();
                let clicked = |index: usize| {
                    pointer
                        .map(|position| pause_buttons[index].contains(position))
                        .unwrap_or(false)
                };
                if mq::is_key_pressed(mq::KeyCode::R) || clicked(1) {
                    restart_run = Some((game.character, game.difficulty));
                }
                if clicked(0) {
                    game.state = State::Playing;
                }
                let leave_to = if mq::is_key_pressed(mq::KeyCode::Q) || clicked(2) {
                    Some(LeaveTarget::Profile)
                } else if mq::is_key_pressed(mq::KeyCode::E) || clicked(3) {
                    Some(LeaveTarget::Menu)
                } else {
                    None
                };
                if let Some(target) = leave_to {
                    meta.gold += game.gold_earned();
                    let trophies = meta.unlock_secret_bosses(game.secret_boss_mask);
                    if trophies > 0 {
                        toasts.push((
                            format!("ТАЙНЫЕ ТРОФЕИ: открыто {} постоянных бонуса", trophies),
                            4.5,
                        ));
                    }
                    save_meta(&meta, save_path.as_deref());
                    run_banked = true;
                    leave_run = Some((game.character.index(), game.difficulty, target));
                }
            }
            if matches!(game.state, State::Victory) && mq::is_key_pressed(mq::KeyCode::C) {
                game.continue_endless();
            }

            let finished = matches!(game.state, State::GameOver | State::Victory);
            if finished && !run_banked {
                if let Some(path) = run_save_path.as_ref() {
                    RunCheckpoint::clear(path);
                }
                checkpoint = None;
                checkpoint_saved_wave = None;
                meta.gold += game.gold_earned();
                let trophies = meta.unlock_secret_bosses(game.secret_boss_mask);
                if trophies > 0 {
                    toasts.push((
                        format!("ТАЙНЫЕ ТРОФЕИ: открыто {} постоянных бонуса", trophies),
                        4.5,
                    ));
                }
                meta.records.consider(
                    game.wave,
                    game.kills,
                    game.elapsed as u32,
                    game.level,
                    game.gold_earned(),
                );
                let victory = matches!(game.state, State::Victory);
                let newly = meta.evaluate_achievements(
                    victory,
                    game.wave,
                    game.kills,
                    game.has_evolved_weapon(),
                    game.boss_kills,
                    game.relics.len(),
                );
                for achievement in newly {
                    toasts.push((format!("Достижение: {}", achievement.name()), 4.0));
                }
                let long_term = meta.evaluate_long_term_achievements(
                    victory,
                    game.difficulty.index() as u8,
                    game.boss_kills,
                    game.active_fusions().len(),
                    game.gear_quality.iter().any(|quality| *quality >= 3),
                );
                for achievement in long_term {
                    toasts.push((format!("ДОЛГОСРОЧНАЯ ЦЕЛЬ: {}", achievement.name()), 4.5));
                }
                save_meta(&meta, save_path.as_deref());
                run_banked = true;
            }
            if finished {
                if let Some(pointer) = pointer_click() {
                    let (menu, profile, again) = end_action_rects(screen_size);
                    if menu.contains(pointer) {
                        leave_run =
                            Some((game.character.index(), game.difficulty, LeaveTarget::Menu));
                    } else if profile.contains(pointer) {
                        leave_run = Some((
                            game.character.index(),
                            game.difficulty,
                            LeaveTarget::Profile,
                        ));
                    } else if again.contains(pointer) {
                        restart_run = Some((game.character, game.difficulty));
                    }
                }
            }
            if finished && mq::is_key_pressed(mq::KeyCode::R) {
                leave_run = Some((game.character.index(), game.difficulty, LeaveTarget::Menu));
            }
            if finished && mq::is_key_pressed(mq::KeyCode::P) {
                leave_run = Some((
                    game.character.index(),
                    game.difficulty,
                    LeaveTarget::Profile,
                ));
            }
            if finished && pressed_enter() {
                restart_run = Some((game.character, game.difficulty));
            }
        }
        if let Some((character, difficulty)) = restart_run {
            run = Some(Game::new_with_difficulty(
                character,
                &meta,
                difficulty,
                next_seed(),
            ));
            run_banked = false;
            cooldowns = SoundCooldowns::default();
        }
        if let Some((character_index, difficulty, target)) = leave_run {
            run = None;
            saved_difficulty = difficulty;
            screen = match target {
                LeaveTarget::Menu => Screen::MainMenu { selected: 0 },
                LeaveTarget::Profile => Screen::Profile {
                    origin: MenuOrigin::Main,
                },
            };
            let _ = character_index;
        }

        let update_elapsed = ((mq::get_time() - frame_start) * 1000.0) as f32;
        profiler_update_ms = profiler_update_ms * 0.9 + update_elapsed * 0.1;
        let draw_start = mq::get_time();

        if let Some(game) = run.as_ref() {
            draw_run(game, screen_size, muted);
        } else {
            match &screen {
                Screen::MainMenu { selected } => draw_main_menu(&meta, *selected, screen_size),
                Screen::Title {
                    selected,
                    difficulty,
                } => draw_title(&meta, *selected, *difficulty, screen_size),
                Screen::MetaShop { message, .. } => draw_meta_shop(&meta, message, screen_size),
                Screen::Profile { .. } => draw_profile(&meta, screen_size),
            }
        }
        draw_toasts(&toasts, screen_size);
        let draw_elapsed = ((mq::get_time() - draw_start) * 1000.0) as f32;
        profiler_draw_ms = profiler_draw_ms * 0.9 + draw_elapsed * 0.1;
        if profiler_on {
            draw_profiler(
                screen_size,
                frame_dt,
                profiler_update_ms,
                profiler_draw_ms,
                run.as_ref(),
            );
        }

        mq::next_frame().await;
    }
}

// ------------------------------------------------------------------ helpers

fn pressed_digit() -> Option<usize> {
    const DIGITS: [mq::KeyCode; 10] = [
        mq::KeyCode::Key1,
        mq::KeyCode::Key2,
        mq::KeyCode::Key3,
        mq::KeyCode::Key4,
        mq::KeyCode::Key5,
        mq::KeyCode::Key6,
        mq::KeyCode::Key7,
        mq::KeyCode::Key8,
        mq::KeyCode::Key9,
        mq::KeyCode::Key0,
    ];
    DIGITS.iter().position(|key| mq::is_key_pressed(*key))
}

fn pressed_enter() -> bool {
    mq::is_key_pressed(mq::KeyCode::Enter) || mq::is_key_pressed(mq::KeyCode::Space)
}

fn next_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0xDEAD_BEEF)
}

fn save_meta(meta: &MetaProgress, path: Option<&std::path::Path>) {
    if let Some(path) = path {
        let _ = meta.save(path);
    }
}

/// `--demo run|levelup|boss|gameover|victory|meta` открывает готовый экран.
fn parse_demo() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    let index = args.iter().position(|arg| arg == "--demo")?;
    args.get(index + 1).cloned()
}

/// Гоняем симуляцию синтетическим вводом до нужной ситуации.
fn simulate(game: &mut Game, meta: &MetaProgress, target: &str) {
    let max_steps = match target {
        "run" => 420,
        "levelup" | "gameover" => 9_000,
        "boss" | "bossfight" => 6_000,
        "hazard" => 8_000,
        "victory" | "endless" => 300,
        _ => 300,
    };
    let mut boss_step: Option<usize> = None;
    // Тот же детерминированный бот, что гоняет баланс-харнесс (`arena::bot`).
    let mut bot = Bot::new();
    let mut bot_rng = Rng::new(0xDE30_B075);
    for step in 0..max_steps {
        let t = step as f32 * STEP;
        let mut input = bot.decide(game, &mut bot_rng);
        if target == "gameover" {
            // Для экрана поражения бот не должен уворачиваться: блуждаем и стреляем по кругу.
            input.move_dir = Vec2::new((t * 1.1).sin(), (t * 1.7).cos()) * 0.8;
            input.aim =
                game.player.pos + Vec2::new((t * 2.3).cos() * 320.0, (t * 2.3).sin() * 320.0);
        }
        if target == "levelup" {
            // Для экрана левелапа карточки не выбираем: останавливаемся на самом экране.
            input.choose_upgrade = None;
            input.reroll = false;
            input.skip = false;
        }
        game.update(STEP, &input, meta);
        match target {
            "levelup" if matches!(game.state, State::LevelUp(_)) => break,
            "boss" if game.boss.is_some() => break,
            "bossfight" | "hazard" => {
                if game.boss.is_some() {
                    if boss_step.is_none() {
                        boss_step = Some(step);
                    }
                    if step > boss_step.unwrap_or(0) + 200 {
                        // Для `hazard` ждём именно кадр с телеграфом зоны, а не «через N шагов».
                        let hazard_ready = target != "hazard" || !game.hazards.is_empty();
                        let safety = target != "hazard" || step > boss_step.unwrap_or(0) + 900;
                        if hazard_ready || safety {
                            break;
                        }
                    }
                }
            }
            "gameover" if matches!(game.state, State::GameOver) => break,
            "victory" if matches!(game.state, State::Victory) => break,
            "endless" if matches!(game.state, State::Victory) => break,
            _ => {}
        }
        if matches!(game.state, State::GameOver | State::Victory)
            && target != "gameover"
            && target != "victory"
            && target != "endless"
        {
            break;
        }
    }
}

fn to_math(v: mq::Vec2) -> Vec2 {
    Vec2::new(v.x, v.y)
}

fn screen_pos(camera: &arena::camera::Camera, world: Vec2, screen: Vec2) -> Vec2 {
    camera.world_to_screen(world, screen)
}

fn color(rgba: Rgba) -> mq::Color {
    mq::Color::new(
        rgba.r as f32 / 255.0,
        rgba.g as f32 / 255.0,
        rgba.b as f32 / 255.0,
        rgba.a as f32 / 255.0,
    )
}

fn color_alpha(rgba: Rgba, alpha: f32) -> mq::Color {
    mq::Color::new(
        rgba.r as f32 / 255.0,
        rgba.g as f32 / 255.0,
        rgba.b as f32 / 255.0,
        alpha.clamp(0.0, 1.0),
    )
}

fn text_center(text: &str, y: f32, size: f32, color: mq::Color, screen: mq::Vec2) {
    let measured = mq::measure_text(text, None, size as u16, 1.0);
    mq::draw_text(text, (screen.x - measured.width) / 2.0, y, size, color);
}

fn merge_edges(pending: InputState, input: &InputState) -> InputState {
    InputState {
        choose_upgrade: input.choose_upgrade.or(pending.choose_upgrade),
        reroll: pending.reroll || input.reroll,
        skip: pending.skip || input.skip,
        restart: pending.restart || input.restart,
        toggle_pause: pending.toggle_pause || input.toggle_pause,
        ability: pending.ability || input.ability,
        ..InputState::default()
    }
}

fn read_run_input(game: &Game, screen: mq::Vec2) -> InputState {
    let mut move_dir = Vec2::ZERO;
    if mq::is_key_down(mq::KeyCode::A) || mq::is_key_down(mq::KeyCode::Left) {
        move_dir.x -= 1.0;
    }
    if mq::is_key_down(mq::KeyCode::D) || mq::is_key_down(mq::KeyCode::Right) {
        move_dir.x += 1.0;
    }
    if mq::is_key_down(mq::KeyCode::W) || mq::is_key_down(mq::KeyCode::Up) {
        move_dir.y -= 1.0;
    }
    if mq::is_key_down(mq::KeyCode::S) || mq::is_key_down(mq::KeyCode::Down) {
        move_dir.y += 1.0;
    }

    let mouse = mq::vec2(mq::mouse_position().0, mq::mouse_position().1);
    let aim = game.camera.screen_to_world(to_math(mouse), to_math(screen));

    let mut choose_upgrade = None;
    if mq::is_key_pressed(mq::KeyCode::Key1) {
        choose_upgrade = Some(0);
    }
    if mq::is_key_pressed(mq::KeyCode::Key2) {
        choose_upgrade = Some(1);
    }
    if mq::is_key_pressed(mq::KeyCode::Key3) {
        choose_upgrade = Some(2);
    }
    if mq::is_key_pressed(mq::KeyCode::Key4) {
        choose_upgrade = Some(3);
    }

    InputState {
        move_dir,
        aim,
        choose_upgrade,
        reroll: mq::is_key_pressed(mq::KeyCode::R),
        skip: mq::is_key_pressed(mq::KeyCode::S),
        restart: mq::is_key_pressed(mq::KeyCode::R),
        toggle_pause: mq::is_key_pressed(mq::KeyCode::Escape) || mq::is_key_pressed(mq::KeyCode::P),
        ability: mq::is_key_pressed(mq::KeyCode::Space),
        shoot: mq::is_mouse_button_down(mq::MouseButton::Left),
    }
}

// -------------------------------------------------------------- титул/мета

// ---------------------------------------------------------- меню и профиль

fn panel(x: f32, y: f32, w: f32, h: f32, accent: mq::Color) {
    draw_vertical_gradient(
        x,
        y,
        w,
        h,
        mq::Color::new(0.075, 0.105, 0.16, 0.96),
        mq::Color::new(0.028, 0.040, 0.070, 0.96),
    );
    glow_line(
        Vec2::new(x, y),
        Vec2::new(x + w, y),
        fade(accent, 0.55),
        2.0,
    );
    mq::draw_rectangle(x, y, w, 2.5, accent);
    mq::draw_rectangle(x, y + 2.5, w, 1.0, fade(mq::WHITE, 0.06));
    mq::draw_rectangle_lines(x, y, w, h, 1.5, mq::Color::new(0.22, 0.30, 0.38, 1.0));
}

fn progress_bar(x: f32, y: f32, width: f32, height: f32, fraction: f32, fill: mq::Color) {
    mq::draw_rectangle(x, y, width, height, mq::Color::new(0.12, 0.15, 0.20, 1.0));
    let clamped = fraction.clamp(0.0, 1.0);
    mq::draw_rectangle(x, y, width * clamped, height, fill);
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.0,
        mq::Color::new(0.30, 0.38, 0.48, 1.0),
    );
}

fn main_menu_rects(screen: mq::Vec2) -> [UiRect; 4] {
    let card_x = screen.x * 0.075;
    let card_w = 430.0;
    let button_h = 58.0;
    let gap = 12.0;
    let buttons_y = screen.y * 0.36;
    std::array::from_fn(|index| UiRect {
        x: card_x,
        y: buttons_y + 16.0 + index as f32 * (button_h + gap),
        w: card_w,
        h: button_h,
    })
}

fn hero_card_size() -> (f32, f32, f32) {
    (232.0, 168.0, 14.0)
}

fn hero_card_rects(screen: mq::Vec2) -> [UiRect; 6] {
    let (card_width, card_height, gap) = hero_card_size();
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let start_y = screen.y * 0.17;
    std::array::from_fn(|index| {
        let col = index % 3;
        let row = index / 3;
        UiRect {
            x: start_x + col as f32 * (card_width + gap),
            y: start_y + row as f32 * (card_height + 10.0),
            w: card_width,
            h: card_height,
        }
    })
}

fn title_action_rects(screen: mq::Vec2) -> [UiRect; 4] {
    let width = 138.0;
    let height = 26.0;
    let gap = 12.0;
    let total = width * 4.0 + gap * 3.0;
    let x = (screen.x - total) / 2.0;
    let y = screen.y - 46.0;
    std::array::from_fn(|index| UiRect {
        x: x + index as f32 * (width + gap),
        y,
        w: width,
        h: height,
    })
}

fn profile_action_rects(screen: mq::Vec2) -> (UiRect, UiRect) {
    let width = 132.0;
    let height = 28.0;
    let back = UiRect {
        x: screen.x * 0.52 + screen.x * 0.42 - width - 18.0,
        y: screen.y * 0.13 - 4.0,
        w: width,
        h: height,
    };
    let shop = UiRect {
        x: back.x - width - 12.0,
        y: back.y,
        w: width,
        h: height,
    };
    (back, shop)
}

fn profile_weapon_rects(screen: mq::Vec2) -> [UiRect; 8] {
    let left_x = screen.x * 0.06;
    let left_w = screen.x * 0.42;
    let top = screen.y * 0.13;
    let summary_h = 258.0;
    let trophy_y = top + summary_h + 16.0;
    let arms_y = trophy_y + 76.0 + 16.0;
    let arms_h = (screen.y - 60.0 - arms_y).max(130.0);
    let column_w = (left_w - 36.0) / 2.0;
    let row_height = ((arms_h - 44.0) / 4.0).clamp(18.0, 30.0);
    std::array::from_fn(|index| {
        let col = index % 2;
        let row = index / 2;
        UiRect {
            x: left_x + 12.0 + col as f32 * column_w,
            y: arms_y + 36.0 + row as f32 * row_height,
            w: column_w - 6.0,
            h: row_height - 2.0,
        }
    })
}

fn draw_menu_background(screen: mq::Vec2, time: f32) {
    mq::clear_background(mq::Color::new(0.025, 0.035, 0.055, 1.0));
    // Мягкий вертикальный градиент.
    let bands = 14;
    for band in 0..bands {
        let fraction = band as f32 / bands as f32;
        mq::draw_rectangle(
            0.0,
            screen.y * fraction,
            screen.x,
            screen.y / bands as f32 + 1.0,
            mq::Color::new(0.03 + 0.02 * fraction, 0.05 + 0.03 * fraction, 0.09, 1.0),
        );
    }
    draw_background_stars(screen);
    // Арена-эмблема из концентрических окружностей и лучей.
    let cx = screen.x * 0.76;
    let cy = screen.y * 0.42;
    let pulse = 1.0 + (time * 1.2).sin() * 0.02;
    for (index, radius) in [70.0f32, 130.0, 200.0, 290.0].iter().enumerate() {
        let alpha = 0.24 - index as f32 * 0.045;
        mq::draw_circle_lines(
            cx,
            cy,
            radius * pulse,
            1.5,
            mq::Color::new(0.25, 0.75, 0.72, alpha.max(0.05)),
        );
    }
    for spoke in 0..8 {
        let angle = spoke as f32 * std::f32::consts::TAU / 8.0 + time * 0.15;
        let direction = Vec2::from_angle(angle);
        mq::draw_line(
            cx + direction.x * 72.0,
            cy + direction.y * 72.0,
            cx + direction.x * 196.0,
            cy + direction.y * 196.0,
            1.0,
            mq::Color::new(0.25, 0.65, 0.65, 0.16),
        );
    }
    mq::draw_circle(cx, cy, 4.0, mq::Color::new(0.45, 0.95, 0.85, 0.7));
}

fn draw_main_menu(meta: &MetaProgress, selected: usize, screen: mq::Vec2) {
    let time = mq::get_time() as f32;
    draw_menu_background(screen, time);
    let summary = ProfileSummary::from_meta(meta);
    let accent = mq::Color::new(0.35, 0.92, 0.82, 1.0);

    mq::draw_text(
        "ARENA SURVIVOR",
        screen.x * 0.075,
        screen.y * 0.17,
        58.0,
        mq::WHITE,
    );
    mq::draw_text(
        "ВХОД В ПРОФИЛЬ",
        screen.x * 0.078,
        screen.y * 0.17 + 34.0,
        20.0,
        accent,
    );
    mq::draw_text(
        "процедурная арена • шесть героев • бесконечные волны",
        screen.x * 0.078,
        screen.y * 0.17 + 60.0,
        15.0,
        mq::Color::new(0.55, 0.64, 0.74, 1.0),
    );

    let card_x = screen.x * 0.075;
    let card_w = 430.0;
    let button_h = 58.0;
    let gap = 12.0;
    let buttons_y = screen.y * 0.36;
    let button_rects = main_menu_rects(screen);
    panel(
        card_x - 16.0,
        buttons_y - 20.0,
        card_w + 32.0,
        button_h * 4.0 + gap * 3.0 + 40.0,
        mq::Color::new(0.25, 0.35, 0.42, 1.0),
    );
    mq::draw_text(
        "ГЛАВНОЕ МЕНЮ",
        card_x,
        buttons_y - 4.0,
        14.0,
        mq::Color::new(0.62, 0.72, 0.80, 1.0),
    );

    for (index, option) in menu::MAIN_MENU_OPTIONS.iter().enumerate() {
        let y = button_rects[index].y;
        let hot = pointer_hover(button_rects[index]);
        let active = index == selected;
        let fill = if active || hot {
            mq::Color::new(0.10, 0.24, 0.26, 1.0)
        } else {
            mq::Color::new(0.07, 0.10, 0.14, 1.0)
        };
        mq::draw_rectangle(card_x, y, card_w, button_h, fill);
        mq::draw_rectangle_lines(
            card_x,
            y,
            card_w,
            button_h,
            if active { 2.5 } else { 1.2 },
            if active {
                accent
            } else {
                mq::Color::new(0.22, 0.28, 0.34, 1.0)
            },
        );
        if active {
            mq::draw_rectangle(card_x, y, 6.0, button_h, accent);
            let pulse = (time * 3.0).sin() * 0.5 + 0.5;
            mq::draw_rectangle_lines(
                card_x - 3.0,
                y - 3.0,
                card_w + 6.0,
                button_h + 6.0,
                1.5,
                fade(accent, 0.18 + pulse * 0.16),
            );
        }
        mq::draw_text(
            format!("{}", index + 1),
            card_x + 20.0,
            y + button_h * 0.5 + 7.0,
            18.0,
            if active {
                accent
            } else {
                mq::Color::new(0.45, 0.52, 0.60, 1.0)
            },
        );
        mq::draw_text(
            *option,
            card_x + 58.0,
            y + button_h * 0.5 + 8.0,
            24.0,
            if active {
                mq::WHITE
            } else {
                mq::Color::new(0.70, 0.76, 0.84, 1.0)
            },
        );
        if *option == "ВЫХОД" {
            mq::draw_text(
                "закрыть игру",
                card_x + card_w - 132.0,
                y + button_h * 0.5 + 6.0,
                13.0,
                mq::Color::new(0.55, 0.58, 0.64, 1.0),
            );
        }
    }

    // Мини-карточка профиля справа.
    let info_x = screen.x * 0.56;
    let info_y = screen.y * 0.26;
    let info_w = screen.x * 0.36;
    panel(
        info_x,
        info_y,
        info_w,
        250.0,
        mq::Color::new(0.30, 0.42, 0.50, 1.0),
    );
    mq::draw_text(
        "ПРОФИЛЬ ИГРОКА",
        info_x + 20.0,
        info_y + 32.0,
        18.0,
        mq::Color::new(0.75, 0.85, 0.92, 1.0),
    );
    mq::draw_text(
        format!("золото: {}", summary.gold),
        info_x + 20.0,
        info_y + 62.0,
        17.0,
        color(COLOR_COIN),
    );
    mq::draw_text(
        format!("забегов: {}", summary.runs),
        info_x + 20.0,
        info_y + 88.0,
        15.0,
        mq::Color::new(0.70, 0.78, 0.86, 1.0),
    );
    mq::draw_text(
        format!(
            "рекорд: волна {} | убийств {}",
            summary.best_wave, summary.best_kills
        ),
        info_x + 20.0,
        info_y + 112.0,
        15.0,
        mq::Color::new(0.70, 0.78, 0.86, 1.0),
    );
    mq::draw_text(
        format!(
            "достижения: {}/{}",
            summary.achievements, summary.achievements_total
        ),
        info_x + 20.0,
        info_y + 142.0,
        15.0,
        mq::Color::new(0.72, 0.86, 0.80, 1.0),
    );
    progress_bar(
        info_x + 20.0,
        info_y + 152.0,
        info_w - 40.0,
        10.0,
        summary.achievement_percent() as f32 / 100.0,
        mq::Color::new(0.35, 0.86, 0.72, 1.0),
    );
    mq::draw_text(
        format!(
            "герои: {}/{} | трофеи: {}/2",
            summary.heroes, summary.heroes_total, summary.trophies
        ),
        info_x + 20.0,
        info_y + 190.0,
        15.0,
        mq::Color::new(0.72, 0.78, 0.90, 1.0),
    );
    mq::draw_text(
        format!("версия {}", env!("CARGO_PKG_VERSION")),
        info_x + 20.0,
        info_y + 222.0,
        13.0,
        mq::Color::new(0.45, 0.52, 0.60, 1.0),
    );

    mq::draw_text(
        "W/S или 1-4 — выбор | ENTER — войти | M — звук | F11 — полный экран",
        screen.x * 0.075,
        screen.y - 26.0,
        15.0,
        mq::Color::new(0.48, 0.56, 0.66, 1.0),
    );
}

fn draw_weapon_glyph(kind: WeaponKind, center: Vec2, size: f32, tint: mq::Color) {
    match kind {
        WeaponKind::Pistol => {
            mq::draw_line(
                center.x - size * 0.5,
                center.y,
                center.x + size * 0.55,
                center.y,
                3.0,
                tint,
            );
            mq::draw_rectangle(
                center.x - size * 0.5,
                center.y - size * 0.28,
                size * 0.34,
                size * 0.56,
                tint,
            );
        }
        WeaponKind::Shotgun => {
            for offset in [-0.18f32, 0.18] {
                mq::draw_line(
                    center.x - size * 0.5,
                    center.y + size * offset,
                    center.x + size * 0.6,
                    center.y + size * offset,
                    2.6,
                    tint,
                );
            }
        }
        WeaponKind::Orbit => {
            mq::draw_circle_lines(center.x, center.y, size * 0.5, 1.8, tint);
            for angle in [0.0f32, 2.1, 4.2] {
                mq::draw_circle(
                    center.x + angle.cos() * size * 0.5,
                    center.y + angle.sin() * size * 0.5,
                    size * 0.17,
                    tint,
                );
            }
        }
        WeaponKind::Aura => {
            mq::draw_circle_lines(center.x, center.y, size * 0.55, 2.2, tint);
            mq::draw_circle_lines(center.x, center.y, size * 0.30, 1.5, tint);
        }
        WeaponKind::Knife => {
            for offset in [-0.22f32, 0.22] {
                mq::draw_triangle(
                    mq::vec2(center.x + size * 0.62, center.y + size * offset),
                    mq::vec2(
                        center.x - size * 0.15,
                        center.y + size * offset - size * 0.18,
                    ),
                    mq::vec2(
                        center.x - size * 0.15,
                        center.y + size * offset + size * 0.18,
                    ),
                    tint,
                );
            }
        }
        WeaponKind::Lightning => {
            let points = [
                (0.55, -0.35),
                (0.12, -0.05),
                (0.32, 0.02),
                (-0.12, 0.38),
                (-0.02, 0.10),
                (-0.45, 0.06),
            ];
            for pair in points.windows(2) {
                mq::draw_line(
                    center.x + pair[0].0 * size,
                    center.y + pair[0].1 * size,
                    center.x + pair[1].0 * size,
                    center.y + pair[1].1 * size,
                    2.5,
                    tint,
                );
            }
        }
        WeaponKind::Boomerang => {
            mq::draw_line(
                center.x - size * 0.42,
                center.y + size * 0.30,
                center.x,
                center.y - size * 0.42,
                3.0,
                tint,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.42,
                center.x + size * 0.42,
                center.y + size * 0.30,
                3.0,
                tint,
            );
        }
        WeaponKind::Mine => {
            mq::draw_rectangle(
                center.x - size * 0.38,
                center.y - size * 0.38,
                size * 0.76,
                size * 0.76,
                tint,
            );
            mq::draw_circle(
                center.x,
                center.y,
                size * 0.15,
                mq::Color::new(1.0, 0.4, 0.3, 1.0),
            );
        }
    }
}

fn draw_hero_icon(character: CharacterKind, center: Vec2, size: f32, time: f32) {
    let accent = color(character.starting_weapon().color());
    let body = color(COLOR_PLAYER);
    mq::draw_circle(
        center.x,
        center.y,
        size * 0.62,
        mq::Color::new(0.04, 0.06, 0.10, 0.9),
    );
    mq::draw_circle_lines(center.x, center.y, size * 0.62, 1.8, accent);
    let pulse = 1.0 + (time * 2.2).sin() * 0.03;
    mq::draw_circle(center.x, center.y, size * 0.34 * pulse, body);
    match character {
        CharacterKind::Ranger => {
            // Капюшон и лук.
            mq::draw_triangle(
                mq::vec2(center.x, center.y - size * 0.62),
                mq::vec2(center.x - size * 0.34, center.y + size * 0.1),
                mq::vec2(center.x + size * 0.34, center.y + size * 0.1),
                shade(body, 0.65, 1.0),
            );
            mq::draw_line(
                center.x + size * 0.36,
                center.y - size * 0.34,
                center.x + size * 0.36,
                center.y + size * 0.34,
                2.2,
                accent,
            );
        }
        CharacterKind::Juggernaut => {
            // Широкие плечи и щит.
            mq::draw_circle(
                center.x - size * 0.36,
                center.y + size * 0.05,
                size * 0.20,
                shade(body, 0.7, 1.0),
            );
            mq::draw_circle(
                center.x + size * 0.36,
                center.y + size * 0.05,
                size * 0.20,
                shade(body, 0.7, 1.0),
            );
            mq::draw_rectangle(
                center.x + size * 0.2,
                center.y - size * 0.3,
                size * 0.34,
                size * 0.6,
                accent,
            );
        }
        CharacterKind::Oracle => {
            // Мантия и нимб.
            mq::draw_triangle(
                mq::vec2(center.x, center.y - size * 0.1),
                mq::vec2(center.x - size * 0.46, center.y + size * 0.55),
                mq::vec2(center.x + size * 0.46, center.y + size * 0.55),
                shade(body, 0.8, 1.0),
            );
            mq::draw_circle_lines(center.x, center.y - size * 0.36, size * 0.28, 2.0, accent);
        }
        CharacterKind::Arcanist => {
            // Остроконечная шляпа и сфера.
            mq::draw_triangle(
                mq::vec2(center.x, center.y - size * 0.72),
                mq::vec2(center.x - size * 0.4, center.y - size * 0.1),
                mq::vec2(center.x + size * 0.4, center.y - size * 0.1),
                accent,
            );
            mq::draw_circle(
                center.x + size * 0.42,
                center.y + size * 0.22,
                size * 0.14,
                accent,
            );
        }
        CharacterKind::Vanguard => {
            // Шлем и копьё.
            mq::draw_circle_lines(center.x, center.y, size * 0.34, 2.0, accent);
            mq::draw_line(
                center.x - size * 0.55,
                center.y + size * 0.4,
                center.x + size * 0.55,
                center.y - size * 0.42,
                2.8,
                shade(body, 1.2, 1.0),
            );
        }
        CharacterKind::Engineer => {
            // Очки и гаечный ключ.
            mq::draw_circle_lines(
                center.x - size * 0.16,
                center.y - size * 0.12,
                size * 0.14,
                2.0,
                accent,
            );
            mq::draw_circle_lines(
                center.x + size * 0.16,
                center.y - size * 0.12,
                size * 0.14,
                2.0,
                accent,
            );
            mq::draw_line(
                center.x + size * 0.40,
                center.y + size * 0.34,
                center.x + size * 0.62,
                center.y + size * 0.10,
                3.0,
                shade(body, 0.8, 1.0),
            );
        }
    }
}

fn draw_profile(meta: &MetaProgress, screen: mq::Vec2) {
    let time = mq::get_time() as f32;
    draw_menu_background(screen, time);
    let summary = ProfileSummary::from_meta(meta);
    let left_x = screen.x * 0.06;
    let left_w = screen.x * 0.42;
    let top = screen.y * 0.13;

    mq::draw_text("ПРОФИЛЬ ИГРОКА", left_x, screen.y * 0.09, 38.0, mq::WHITE);
    mq::draw_text(
        format!("локальный профиль • версия {}", env!("CARGO_PKG_VERSION")),
        left_x + 2.0,
        screen.y * 0.09 + 22.0,
        14.0,
        mq::Color::new(0.52, 0.62, 0.72, 1.0),
    );
    let profile_actions = profile_action_rects(screen);
    draw_action_button(
        profile_actions.1,
        "МАСТЕРСКАЯ",
        mq::Color::new(0.95, 0.78, 0.40, 1.0),
        false,
    );
    draw_action_button(
        profile_actions.0,
        "НАЗАД",
        mq::Color::new(0.35, 0.92, 0.82, 1.0),
        false,
    );

    // Сводка.
    let summary_h = 258.0;
    panel(
        left_x,
        top,
        left_w,
        summary_h,
        mq::Color::new(0.30, 0.42, 0.50, 1.0),
    );
    mq::draw_text(
        "СВОДКА",
        left_x + 18.0,
        top + 26.0,
        15.0,
        mq::Color::new(0.75, 0.85, 0.92, 1.0),
    );
    let rows = [
        ("золото", format!("{}", summary.gold)),
        ("забегов", format!("{}", summary.runs)),
        ("лучшая волна", format!("{}", summary.best_wave)),
        ("лучшие убийства", format!("{}", summary.best_kills)),
        ("лучший уровень", format!("{}", summary.best_level)),
        (
            "лучшее время",
            format!(
                "{}:{:02}",
                summary.best_seconds / 60,
                summary.best_seconds % 60
            ),
        ),
        (
            "героев открыто",
            format!("{}/{}", summary.heroes, summary.heroes_total),
        ),
        (
            "достижения",
            format!(
                "{}/{} ({}%)",
                summary.achievements,
                summary.achievements_total,
                summary.achievement_percent()
            ),
        ),
    ];
    for (index, (label, value)) in rows.iter().enumerate() {
        let y = top + 44.0 + index as f32 * 22.0;
        mq::draw_text(
            *label,
            left_x + 18.0,
            y,
            14.0,
            mq::Color::new(0.58, 0.66, 0.76, 1.0),
        );
        let size = mq::measure_text(value, None, 15, 1.0);
        mq::draw_text(
            value,
            left_x + left_w - size.width - 18.0,
            y,
            15.0,
            mq::WHITE,
        );
    }
    mq::draw_text(
        summary.next_goal(),
        left_x + 18.0,
        top + summary_h - 18.0,
        13.0,
        mq::Color::new(0.90, 0.78, 0.40, 1.0),
    );

    // Трофеи.
    let trophy_y = top + summary_h + 16.0;
    panel(
        left_x,
        trophy_y,
        left_w,
        76.0,
        mq::Color::new(0.34, 0.32, 0.48, 1.0),
    );
    mq::draw_text(
        "ТРОФЕИ ТАЙНЫХ БОССОВ",
        left_x + 18.0,
        trophy_y + 22.0,
        13.0,
        mq::Color::new(0.78, 0.74, 0.92, 1.0),
    );
    for (index, name) in TROPHY_NAMES.iter().enumerate() {
        let unlocked = summary.has_trophy(index);
        let tint = if unlocked {
            mq::Color::new(1.0, 0.82, 0.35, 1.0)
        } else {
            mq::Color::new(0.42, 0.46, 0.54, 1.0)
        };
        mq::draw_text(
            if unlocked { "[x]" } else { "[ ]" },
            left_x + 18.0,
            trophy_y + 44.0 + index as f32 * 22.0,
            14.0,
            tint,
        );
        mq::draw_text(
            *name,
            left_x + 56.0,
            trophy_y + 44.0 + index as f32 * 22.0,
            14.0,
            tint,
        );
    }

    // Арсенал: постоянная прокачка оружия.
    let arms_y = trophy_y + 76.0 + 16.0;
    let arms_h = (screen.y - 60.0 - arms_y).max(130.0);
    panel(
        left_x,
        arms_y,
        left_w,
        arms_h,
        mq::Color::new(0.40, 0.36, 0.26, 1.0),
    );
    mq::draw_text(
        "АРСЕНАЛ",
        left_x + 18.0,
        arms_y + 22.0,
        14.0,
        mq::Color::new(0.95, 0.84, 0.60, 1.0),
    );
    let gold_text = format!("золото: {}", meta.gold);
    let gold_size = mq::measure_text(&gold_text, None, 14, 1.0);
    mq::draw_text(
        &gold_text,
        left_x + left_w - gold_size.width - 18.0,
        arms_y + 22.0,
        14.0,
        color(COLOR_COIN),
    );
    progress_bar(
        left_x + 18.0,
        arms_y + 30.0,
        left_w - 36.0,
        6.0,
        summary.weapon_percent() as f32 / 100.0,
        mq::Color::new(0.95, 0.74, 0.30, 1.0),
    );
    let column_w = (left_w - 36.0) / 2.0;
    for (index, kind) in WeaponKind::ALL.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = left_x + 18.0 + col as f32 * column_w;
        let row_height = ((arms_h - 44.0) / 4.0).clamp(18.0, 30.0);
        let y = arms_y + 40.0 + row as f32 * row_height;
        let level = meta.weapon_level(*kind);
        let tint = color(kind.color());
        mq::draw_circle(x + 8.0, y + 8.0, 8.0, shade(tint, 1.0, 0.30));
        draw_weapon_glyph(*kind, Vec2::new(x + 8.0, y + 8.0), 16.0, tint);
        mq::draw_text(
            format!("{}. {}", index + 1, kind.name()),
            x + 22.0,
            y + 8.0,
            11.5,
            mq::Color::new(0.80, 0.84, 0.90, 1.0),
        );
        let level_text = format!("{level}/{}", WEAPON_MAX_LEVEL);
        let level_size = mq::measure_text(&level_text, None, 12, 1.0);
        mq::draw_text(
            &level_text,
            x + column_w - level_size.width - 46.0,
            y + 8.0,
            11.5,
            if level > 0 {
                mq::Color::new(1.0, 0.86, 0.40, 1.0)
            } else {
                mq::Color::new(0.48, 0.52, 0.60, 1.0)
            },
        );
        if let Some(cost) = meta.weapon_upgrade_cost(*kind) {
            let cost_text = cost.to_string();
            let cost_size = mq::measure_text(&cost_text, None, 12, 1.0);
            let affordable = meta.gold >= cost;
            mq::draw_text(
                &cost_text,
                x + column_w - cost_size.width - 8.0,
                y + 8.0,
                11.5,
                if affordable {
                    color(COLOR_COIN)
                } else {
                    mq::Color::new(0.42, 0.46, 0.52, 1.0)
                },
            );
        } else {
            let max_size = mq::measure_text("MAX", None, 12, 1.0);
            mq::draw_text(
                "MAX",
                x + column_w - max_size.width - 8.0,
                y + 8.0,
                11.5,
                mq::Color::new(0.55, 0.85, 0.60, 1.0),
            );
        }
    }

    // Правая колонка: достижения и мастерская.
    let right_x = screen.x * 0.52;
    let right_w = screen.x * 0.42;
    let right_h = (screen.y - 44.0 - top).max(420.0);
    panel(
        right_x,
        top,
        right_w,
        right_h,
        mq::Color::new(0.30, 0.44, 0.40, 1.0),
    );
    mq::draw_text(
        "ДОСТИЖЕНИЯ",
        right_x + 18.0,
        top + 26.0,
        15.0,
        mq::Color::new(0.75, 0.90, 0.82, 1.0),
    );
    progress_bar(
        right_x + 18.0,
        top + 34.0,
        right_w - 36.0,
        6.0,
        summary.achievement_percent() as f32 / 100.0,
        mq::Color::new(0.35, 0.86, 0.72, 1.0),
    );
    for (index, achievement) in Achievement::ALL.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = right_x + 18.0 + col as f32 * (right_w / 2.0 - 10.0);
        let y = top + 58.0 + row as f32 * 29.0;
        let unlocked = meta.unlocked(*achievement);
        let tint = if unlocked {
            mq::Color::new(0.72, 0.95, 0.84, 1.0)
        } else {
            mq::Color::new(0.44, 0.50, 0.58, 1.0)
        };
        mq::draw_text(if unlocked { "[x]" } else { "[ ]" }, x, y, 13.0, tint);
        mq::draw_text(achievement.name(), x + 32.0, y, 12.0, tint);
    }
    mq::draw_text(
        "МАСТЕРСКАЯ",
        right_x + 18.0,
        top + right_h - 118.0,
        14.0,
        mq::Color::new(0.90, 0.84, 0.66, 1.0),
    );
    progress_bar(
        right_x + 18.0,
        top + right_h - 108.0,
        right_w - 36.0,
        6.0,
        summary.upgrade_percent() as f32 / 100.0,
        mq::Color::new(0.95, 0.74, 0.30, 1.0),
    );
    for (index, upgrade) in MetaUpgrade::ALL.iter().enumerate() {
        let col = index % 5;
        let row = index / 5;
        let x = right_x + 18.0 + col as f32 * ((right_w - 36.0) / 5.0);
        let y = top + right_h - 76.0 + row as f32 * 38.0;
        let level = meta.level(*upgrade);
        mq::draw_text(
            format!("{}", level),
            x,
            y,
            15.0,
            if level > 0 {
                mq::Color::new(1.0, 0.86, 0.40, 1.0)
            } else {
                mq::Color::new(0.46, 0.50, 0.58, 1.0)
            },
        );
        mq::draw_text(
            upgrade.name(),
            x,
            y + 17.0,
            10.0,
            mq::Color::new(0.62, 0.68, 0.76, 1.0),
        );
    }

    mq::draw_text(
        "1-8 — улучшить оружие | ESC — назад | TAB — мастерская | M — звук",
        left_x,
        screen.y - 22.0,
        14.0,
        mq::Color::new(0.48, 0.56, 0.66, 1.0),
    );
}

fn draw_text_clipped(text: &str, x: f32, y: f32, size: f32, color: mq::Color, max_width: f32) {
    let width = mq::measure_text(text, None, size as u16, 1.0).width;
    if width <= max_width {
        mq::draw_text(text, x, y, size, color);
        return;
    }
    let mut clipped = String::new();
    for character in text.chars() {
        let mut probe = clipped.clone();
        probe.push(character);
        if mq::measure_text(format!("{probe}..."), None, size as u16, 1.0).width > max_width {
            break;
        }
        clipped.push(character);
    }
    clipped.push_str("...");
    mq::draw_text(&clipped, x, y, size, color);
}

fn draw_title(meta: &MetaProgress, selected: usize, difficulty: Difficulty, screen: mq::Vec2) {
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);
    text_center(
        "ARENA SURVIVOR: DOMINION",
        screen.y * 0.09,
        48.0,
        mq::WHITE,
        screen,
    );
    text_center(
        "выбери героя | собери билд | покори арену",
        screen.y * 0.09 + 32.0,
        20.0,
        mq::Color::new(0.55, 0.65, 0.75, 1.0),
        screen,
    );

    let (card_width, card_height, _gap) = hero_card_size();
    let card_rects = hero_card_rects(screen);
    let start_y = screen.y * 0.17;

    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let x = card_rects[index].x;
        let y = card_rects[index].y;
        let active = index == selected;
        let unlocked = character.is_unlocked(meta);
        let border = if !unlocked {
            mq::Color::new(0.30, 0.32, 0.38, 1.0)
        } else if active {
            mq::Color::new(0.30, 0.85, 0.80, 1.0)
        } else {
            mq::Color::new(0.20, 0.24, 0.30, 1.0)
        };
        mq::draw_rectangle(
            x,
            y,
            card_width,
            card_height,
            mq::Color::new(0.08, 0.10, 0.15, 1.0),
        );
        mq::draw_rectangle_lines(
            x,
            y,
            card_width,
            card_height,
            if active { 3.0 } else { 1.5 },
            border,
        );
        if active {
            let pulse = (mq::get_time() as f32 * 3.0).sin() * 0.5 + 0.5;
            mq::draw_rectangle_lines(
                x - 4.0,
                y - 4.0,
                card_width + 8.0,
                card_height + 8.0,
                1.0,
                fade(border, 0.18 + pulse * 0.18),
            );
            glow(
                Vec2::new(x + card_width * 0.5, y + card_height * 0.5),
                card_width * 0.45,
                fade(border, 0.05),
                3,
            );
        }
        draw_hero_icon(
            *character,
            Vec2::new(x + card_width - 30.0, y + 24.0),
            26.0,
            mq::get_time() as f32 + index as f32,
        );
        mq::draw_text(format!("{}", index + 1), x + 12.0, y + 26.0, 20.0, border);
        mq::draw_text(
            character.name(),
            x + 42.0,
            y + 26.0,
            20.0,
            if unlocked { mq::WHITE } else { border },
        );
        draw_text_clipped(
            character.tagline(),
            x + 12.0,
            y + 48.0,
            14.0,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
            card_width - 64.0,
        );
        mq::draw_text(
            format!("старт: {}", character.starting_weapon().name()),
            x + 12.0,
            y + 70.0,
            15.0,
            color(character.starting_weapon().color()),
        );
        let mut stats = Stats::default();
        character.apply(&mut stats);
        arena::hero_traits::HeroTrait::for_character(*character).apply(&mut stats);
        mq::draw_text(
            format!(
                "HP {:.0} | броня {:.0} | мощь {:.0}%",
                stats.max_hp,
                stats.armor,
                stats.might * 100.0
            ),
            x + 12.0,
            y + 93.0,
            13.0,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );
        let signature = arena::hero_traits::HeroTrait::for_character(*character);
        mq::draw_text(
            signature.name,
            x + 12.0,
            y + 115.0,
            13.0,
            mq::Color::new(0.40, 0.88, 0.78, 1.0),
        );
        draw_text_clipped(
            signature.description,
            x + 12.0,
            y + 133.0,
            11.0,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
            card_width - 24.0,
        );
        if !unlocked {
            let requirement = match character {
                CharacterKind::Arcanist => "открытие: волна 10",
                CharacterKind::Vanguard => "открытие: победа",
                CharacterKind::Engineer => "открытие: 3 реликвии",
                _ => "",
            };
            draw_text_clipped(
                requirement,
                x + 12.0,
                y + 151.0,
                12.0,
                mq::Color::new(0.95, 0.68, 0.35, 1.0),
                card_width - 24.0,
            );
        }
    }

    let diff_y = start_y + card_height * 2.0 + 10.0 + 22.0;
    let diff_color = match difficulty {
        Difficulty::Normal => mq::Color::new(0.30, 0.85, 0.80, 1.0),
        Difficulty::Cursed => mq::Color::new(0.98, 0.75, 0.30, 1.0),
        Difficulty::Nightmare => mq::Color::new(0.95, 0.35, 0.35, 1.0),
    };
    text_center(
        &format!(
            "сложность: {} (Q / E) - {}",
            difficulty.name(),
            difficulty.description()
        ),
        diff_y,
        18.0,
        diff_color,
        screen,
    );
    text_center(
        "ENTER - начать | P - профиль | TAB - мастерская | Esc - в меню",
        diff_y + 30.0,
        20.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "золото: {} | достижения: {}/14",
            meta.gold,
            meta.unlocked_count()
        ),
        diff_y + 58.0,
        17.0,
        color(COLOR_COIN),
        screen,
    );
    if meta.records.runs > 0 {
        text_center(
            &format!(
                "рекорд: волна {} | убийств {} | забегов {}",
                meta.records.best_wave, meta.records.best_kills, meta.records.runs
            ),
            diff_y + 82.0,
            15.0,
            mq::Color::new(0.62, 0.68, 0.78, 1.0),
            screen,
        );
    }
    text_center(
        "долгие цели: слияния • легендарные находки • Кошмар • 10 забегов",
        diff_y + 105.0,
        13.0,
        mq::Color::new(0.72, 0.62, 0.88, 1.0),
        screen,
    );
    let actions = title_action_rects(screen);
    let labels = ["ИГРАТЬ", "ПРОФИЛЬ", "МАСТЕРСКАЯ", "НАЗАД"];
    let tints = [
        mq::Color::new(0.35, 0.92, 0.82, 1.0),
        mq::Color::new(0.55, 0.80, 1.0, 1.0),
        mq::Color::new(0.95, 0.78, 0.40, 1.0),
        mq::Color::new(0.70, 0.72, 0.80, 1.0),
    ];
    for (index, label) in labels.iter().enumerate() {
        draw_action_button(actions[index], label, tints[index], false);
    }
    text_center(
        "1-6 / клик — герой | C — продолжить забег | Enter — старт | Esc — назад",
        screen.y - 10.0,
        11.0,
        mq::Color::new(0.45, 0.52, 0.62, 1.0),
        screen,
    );
}

fn draw_meta_shop(meta: &MetaProgress, message: &str, screen: mq::Vec2) {
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);

    text_center(
        "ПОСТОЯННЫЕ УЛУЧШЕНИЯ",
        screen.y * 0.10,
        40.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!("золото: {}", meta.gold),
        screen.y * 0.10 + 40.0,
        24.0,
        color(COLOR_COIN),
        screen,
    );

    let row_height = 43.0;
    let start_y = screen.y * 0.20;
    let left = screen.x * 0.16;
    let width = screen.x * 0.68;

    for (index, upgrade) in MetaUpgrade::ALL.iter().enumerate() {
        let y = start_y + index as f32 * row_height;
        let level = meta.level(*upgrade);
        let maxed = meta.maxed(*upgrade);
        let cost = upgrade.cost(level);
        let affordable = !maxed && meta.gold >= cost;
        let row_color = if affordable {
            mq::Color::new(0.09, 0.13, 0.18, 1.0)
        } else {
            mq::Color::new(0.06, 0.07, 0.09, 1.0)
        };
        mq::draw_rectangle(left, y, width, row_height - 6.0, row_color);
        if affordable {
            mq::draw_rectangle_lines(
                left,
                y,
                width,
                row_height - 6.0,
                1.5,
                mq::Color::new(0.30, 0.85, 0.80, 0.8),
            );
        }
        mq::draw_text(
            format!("{}", index + 1),
            left + 12.0,
            y + 25.0,
            20.0,
            if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.35, 0.40, 0.48, 1.0)
            },
        );
        mq::draw_text(upgrade.name(), left + 44.0, y + 22.0, 19.0, mq::WHITE);
        mq::draw_text(
            upgrade.description(),
            left + 44.0,
            y + 38.0,
            13.0,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );

        for pip in 0..MetaUpgrade::MAX_LEVEL {
            let pip_x = left + width * 0.52 + pip as f32 * 15.0;
            let pip_color = if pip < level {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.18, 0.22, 0.28, 1.0)
            };
            mq::draw_rectangle(pip_x, y + 11.0, 10.0, 18.0, pip_color);
        }

        let label = if maxed {
            "МАКС".to_string()
        } else {
            format!("{} зол.", cost)
        };
        let label_color = if maxed {
            mq::Color::new(0.55, 0.62, 0.72, 1.0)
        } else if affordable {
            color(COLOR_COIN)
        } else {
            mq::Color::new(0.45, 0.35, 0.30, 1.0)
        };
        let measured = mq::measure_text(&label, None, 18, 1.0);
        mq::draw_text(
            &label,
            left + width - measured.width - 12.0,
            y + 27.0,
            17.0,
            label_color,
        );
    }

    if !message.is_empty() {
        text_center(
            message,
            start_y + MetaUpgrade::ALL.len() as f32 * row_height + 16.0,
            19.0,
            color(COLOR_COIN),
            screen,
        );
    }

    text_center(
        "1-0 - купить | TAB / ESC / ENTER - назад",
        screen.y - 22.0,
        19.0,
        mq::Color::new(0.55, 0.62, 0.72, 1.0),
        screen,
    );
}

fn draw_background_stars(screen: mq::Vec2) {
    for index in 0..90 {
        let x = (index as f32 * 613.7) % screen.x;
        let y = (index as f32 * 271.3) % screen.y;
        let alpha = 0.05 + ((index % 5) as f32) * 0.015;
        mq::draw_circle(x, y, 1.4, mq::Color::new(0.7, 0.8, 1.0, alpha));
    }
}

// ------------------------------------------------------------------- забег

fn draw_weather(game: &Game, screen: Vec2, time: f32) {
    let biome = biomes::for_wave(game.wave);
    let width = screen.x;
    let height = screen.y;
    let base_y = screen.y * 0.18;
    for index in 0..72 {
        let seed = index as f32;
        let depth = 0.35 + (seed % 4.0) * 0.16;
        match biome.kind {
            biomes::BiomeKind::FrozenSanctum => {
                let x = (seed * 173.0 + time * 14.0 * depth) % width;
                let y = (seed * 71.0 + time * 34.0 * depth) % height;
                mq::draw_circle(
                    x,
                    y,
                    1.4 + depth * 1.6,
                    mq::Color::new(0.85, 0.95, 1.0, 0.20 + depth * 0.30),
                );
            }
            biomes::BiomeKind::AshenFoundry | biomes::BiomeKind::CrimsonCitadel => {
                let x = (seed * 151.0 + (time * 9.0 + seed).sin() * 24.0) % width;
                let y = height - ((seed * 61.0 + time * (22.0 + depth * 20.0)) % height);
                let tint = if biome.kind == biomes::BiomeKind::AshenFoundry {
                    mq::Color::new(1.0, 0.62, 0.25, 0.30 + depth * 0.35)
                } else {
                    mq::Color::new(1.0, 0.35, 0.42, 0.28 + depth * 0.35)
                };
                mq::draw_circle(x, y, 1.2 + depth * 1.3, tint);
            }
            biomes::BiomeKind::VerdantRift => {
                let x = (seed * 197.0 + (time * 12.0 + seed * 0.8).sin() * 30.0) % width;
                let y = (seed * 83.0 + (time * 8.0 + seed).cos() * 26.0) % height;
                mq::draw_circle(
                    x,
                    y,
                    1.5 + depth * 1.5,
                    mq::Color::new(0.45, 0.95, 0.55, 0.16 + depth * 0.22),
                );
            }
            biomes::BiomeKind::SunkenArchive => {
                let x = (seed * 139.0 + (time * 10.0 + seed).sin() * 18.0) % width;
                let y = height - ((seed * 47.0 + time * (18.0 + depth * 16.0)) % height);
                mq::draw_circle_lines(
                    x,
                    y,
                    2.0 + depth * 3.0,
                    1.0,
                    mq::Color::new(0.55, 0.90, 1.0, 0.18 + depth * 0.24),
                );
            }
            biomes::BiomeKind::VoidCore => {
                let angle = seed * 2.3 + time * (0.25 + depth * 0.2);
                let radius = 120.0 + (seed * 37.0) % 420.0;
                let x = width * 0.5 + angle.cos() * radius;
                let y = height * 0.5 + angle.sin() * radius * 0.6;
                mq::draw_circle(
                    x,
                    y,
                    1.4 + depth * 1.8,
                    mq::Color::new(0.72, 0.45, 1.0, 0.14 + depth * 0.22),
                );
            }
            biomes::BiomeKind::CrystalAbyss | biomes::BiomeKind::StormSpire => {
                if biome.kind == biomes::BiomeKind::StormSpire {
                    let x = (seed * 167.0 + time * 60.0 * depth) % width;
                    let y = (seed * 59.0 + time * 130.0 * depth) % height;
                    mq::draw_line(
                        x,
                        y,
                        x - 6.0 * depth,
                        y + 22.0 * depth,
                        1.0,
                        mq::Color::new(0.75, 0.85, 1.0, 0.10 + depth * 0.18),
                    );
                } else {
                    let x = (seed * 181.0 + (time * 16.0 + seed).sin() * 12.0) % width;
                    let y = (seed * 67.0 + time * (26.0 + depth * 22.0)) % height;
                    let shimmer = (time * 3.0 + seed).sin() * 0.5 + 0.5;
                    draw_triangle(
                        Vec2::new(x, y),
                        Vec2::new(x + 2.0 + depth * 2.0, y + 5.0 + depth * 3.0),
                        Vec2::new(x - 2.0 - depth * 2.0, y + 5.0 + depth * 3.0),
                        mq::Color::new(0.65, 0.90, 1.0, 0.12 + shimmer * 0.20),
                    );
                }
            }
        }
    }
    if biome.kind == biomes::BiomeKind::StormSpire {
        let flash = (time * 0.9).sin().powi(24);
        if flash > 0.02 {
            mq::draw_rectangle(
                0.0,
                0.0,
                width,
                height,
                mq::Color::new(0.85, 0.90, 1.0, flash * 0.10),
            );
        }
    }
    let _ = base_y;
}

fn draw_run(game: &Game, screen: mq::Vec2, muted: bool) {
    let screen_size = to_math(screen);
    mq::clear_background(mq::Color::new(0.02, 0.03, 0.05, 1.0));
    draw_run_backdrop(screen_size, mq::get_time() as f32);
    draw_arena(game, screen_size);
    draw_aura(game, screen_size);
    draw_pickups(game, screen_size);
    draw_particles(game, screen_size);
    draw_bullets(game, screen_size);
    draw_enemies(game, screen_size);
    draw_enemy_bullets(game, screen_size);
    draw_mines(game, screen_size);
    draw_hazards(game, screen_size);
    draw_boss_beams(game, screen_size);
    draw_orbs(game, screen_size);
    draw_player(game, screen_size);
    draw_float_texts(game, screen_size);
    draw_weather(game, screen_size, mq::get_time() as f32);
    draw_vignette(screen_size);

    draw_hud(game, screen);
    draw_ability(game, screen);
    draw_minimap(game, screen);
    draw_low_hp_vignette(game, screen);
    if game.flash > 0.0 {
        mq::draw_rectangle(
            0.0,
            0.0,
            screen.x,
            screen.y,
            mq::Color::new(1.0, 0.85, 0.85, game.flash * 0.22),
        );
    }

    if muted {
        let text = "звук: выкл (M)";
        let size = mq::measure_text(text, None, 15, 1.0);
        mq::draw_text(
            text,
            screen.x - size.width - 22.0,
            screen.y - 64.0,
            15.0,
            mq::Color::new(0.55, 0.55, 0.62, 1.0),
        );
    }

    match &game.state {
        State::LevelUp(choices) => draw_level_up(game, choices, screen),
        State::Shop => draw_intermission_shop(game, screen),
        State::GameOver => draw_end_screen(game, false, screen),
        State::Victory => draw_end_screen(game, true, screen),
        State::Paused => draw_pause_screen(screen),
        State::Playing => {}
    }
    draw_crosshair();
}

/// Красная рамка при низком HP.
fn draw_low_hp_vignette(game: &Game, screen: mq::Vec2) {
    let hp = game.hp_fraction();
    if hp >= 0.35 {
        return;
    }
    let pulse = ((mq::get_time() as f32 * 4.0).sin() * 0.5 + 0.5) * 0.25;
    let strength = (0.35 - hp) / 0.35;
    let alpha = 0.15 + pulse * strength;
    let color = mq::Color::new(0.9, 0.1, 0.15, alpha);
    mq::draw_rectangle_lines(2.0, 2.0, screen.x - 4.0, screen.y - 4.0, 10.0, color);
    mq::draw_rectangle(
        0.0,
        screen.y - 60.0,
        screen.x,
        60.0,
        mq::Color::new(0.6, 0.05, 0.1, alpha * 0.5),
    );
}

#[derive(Debug, Clone, Copy)]
struct UiRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl UiRect {
    fn contains(self, point: (f32, f32)) -> bool {
        point.0 >= self.x
            && point.0 <= self.x + self.w
            && point.1 >= self.y
            && point.1 <= self.y + self.h
    }
}

fn pointer_click() -> Option<(f32, f32)> {
    if mq::is_mouse_button_pressed(mq::MouseButton::Left) {
        Some(mq::mouse_position())
    } else {
        None
    }
}

fn pointer_hover(rect: UiRect) -> bool {
    rect.contains(mq::mouse_position())
}

fn pause_action_rects(screen: mq::Vec2) -> [UiRect; 4] {
    let width = 560.0;
    let height = 330.0;
    let x = (screen.x - width) / 2.0;
    let y = (screen.y - height) / 2.0;
    [
        UiRect {
            x: x + 20.0,
            y: y + 98.0,
            w: width - 40.0,
            h: 30.0,
        },
        UiRect {
            x: x + 20.0,
            y: y + 130.0,
            w: width - 40.0,
            h: 30.0,
        },
        UiRect {
            x: x + 20.0,
            y: y + 162.0,
            w: width - 40.0,
            h: 30.0,
        },
        UiRect {
            x: x + 20.0,
            y: y + 194.0,
            w: width - 40.0,
            h: 30.0,
        },
    ]
}

fn end_action_rects(screen: mq::Vec2) -> (UiRect, UiRect, UiRect) {
    let width = 156.0;
    let height = 40.0;
    let gap = 16.0;
    let total = width * 3.0 + gap * 2.0;
    let x = (screen.x - total) / 2.0;
    let y = screen.y * 0.38 + 200.0;
    (
        UiRect {
            x,
            y,
            w: width,
            h: height,
        },
        UiRect {
            x: x + width + gap,
            y,
            w: width,
            h: height,
        },
        UiRect {
            x: x + (width + gap) * 2.0,
            y,
            w: width,
            h: height,
        },
    )
}

fn draw_action_button(rect: UiRect, label: &str, accent: mq::Color, hot: bool) {
    let hover = hot || pointer_hover(rect);
    mq::draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if hover {
            mq::Color::new(0.10, 0.22, 0.24, 0.98)
        } else {
            mq::Color::new(0.06, 0.09, 0.13, 0.95)
        },
    );
    mq::draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if hover { 2.0 } else { 1.2 },
        if hover {
            accent
        } else {
            mq::Color::new(0.30, 0.40, 0.48, 1.0)
        },
    );
    if hover {
        glow(
            Vec2::new(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5),
            rect.w * 0.5,
            fade(accent, 0.10),
            2,
        );
    }
    let measured = mq::measure_text(label, None, 16, 1.0);
    mq::draw_text(
        label,
        rect.x + (rect.w - measured.width) / 2.0,
        rect.y + 26.0,
        16.0,
        if hover {
            mq::WHITE
        } else {
            mq::Color::new(0.78, 0.86, 0.92, 1.0)
        },
    );
}

fn draw_pause_screen(screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );
    let width = 560.0;
    let height = 330.0;
    let x = (screen.x - width) / 2.0;
    let y = (screen.y - height) / 2.0;
    panel(x, y, width, height, mq::Color::new(0.35, 0.85, 0.78, 1.0));
    mq::draw_text("ПАУЗА", x + 24.0, y + 52.0, 40.0, mq::WHITE);
    mq::draw_text(
        "забег сохранён — можно вернуться к охоте",
        x + 26.0,
        y + 78.0,
        14.0,
        mq::Color::new(0.58, 0.68, 0.76, 1.0),
    );
    let buttons = pause_action_rects(screen);
    let entries = [
        ("ПРОДОЛЖИТЬ", "Esc / P"),
        ("ЗАНОВО", "R"),
        ("В ПРОФИЛЬ ИГРОКА", "Q"),
        ("В ГЛАВНОЕ МЕНЮ", "E"),
    ];
    for (index, (label, key)) in entries.iter().enumerate() {
        let rect = buttons[index];
        draw_action_button(rect, label, mq::Color::new(0.35, 0.92, 0.82, 1.0), false);
        mq::draw_text(
            *key,
            rect.x + rect.w - 64.0,
            rect.y + 26.0,
            13.0,
            mq::Color::new(0.55, 0.72, 0.72, 1.0),
        );
    }
    mq::draw_text(
        "M — звук | F11 — полный экран | клик мышью тоже работает",
        x + 24.0,
        y + height - 22.0,
        13.0,
        mq::Color::new(0.62, 0.70, 0.78, 1.0),
    );
}

fn draw_toasts(toasts: &[(String, f32)], screen: mq::Vec2) {
    for (index, (text, life)) in toasts.iter().enumerate() {
        let alpha = life.clamp(0.0, 1.0);
        let color = mq::Color::new(0.98, 0.85, 0.35, alpha);
        let measured = mq::measure_text(text, None, 20, 1.0);
        mq::draw_text(
            text,
            (screen.x - measured.width) / 2.0,
            36.0 + index as f32 * 28.0,
            20.0,
            color,
        );
    }
}

fn fade(c: mq::Color, alpha: f32) -> mq::Color {
    mq::Color::new(c.r, c.g, c.b, c.a * alpha.clamp(0.0, 1.0))
}

fn shade(c: mq::Color, factor: f32, alpha: f32) -> mq::Color {
    mq::Color::new(
        (c.r * factor).clamp(0.0, 1.0),
        (c.g * factor).clamp(0.0, 1.0),
        (c.b * factor).clamp(0.0, 1.0),
        alpha,
    )
}

fn safe_dir(v: Vec2) -> Vec2 {
    if v.len_sq() > 1e-8 {
        v.normalized()
    } else {
        Vec2::new(1.0, 0.0)
    }
}

fn draw_triangle(a: Vec2, b: Vec2, c: Vec2, color: mq::Color) {
    mq::draw_triangle(
        mq::vec2(a.x, a.y),
        mq::vec2(b.x, b.y),
        mq::vec2(c.x, c.y),
        color,
    );
}

fn draw_shadow(pos: Vec2, radius: f32, alpha: f32) {
    mq::draw_circle(
        pos.x,
        pos.y + radius * 0.85,
        radius * 1.05,
        mq::Color::new(0.0, 0.0, 0.0, alpha),
    );
}

fn draw_health_bar(pos: Vec2, radius: f32, fraction: f32, accent: mq::Color) {
    let width = radius * 2.0;
    let x = pos.x - radius;
    let y = pos.y - radius - 10.0;
    mq::draw_rectangle(
        x - 1.0,
        y - 1.0,
        width + 2.0,
        6.0,
        mq::Color::new(0.03, 0.04, 0.06, 0.9),
    );
    mq::draw_rectangle(x, y, width, 4.0, mq::Color::new(0.10, 0.12, 0.16, 1.0));
    let filled = width * fraction.clamp(0.0, 1.0);
    mq::draw_rectangle(x, y, filled, 4.0, shade(accent, 0.65, 1.0));
    mq::draw_rectangle(x, y, filled, 2.0, mix(accent, mq::WHITE, 0.25));
    for tick in 1..4 {
        let tx = x + width * tick as f32 / 4.0;
        mq::draw_line(tx, y, tx, y + 4.0, 1.0, mq::Color::new(0.0, 0.0, 0.0, 0.35));
    }
    if filled > 0.0 {
        mq::draw_circle(x + filled, y + 2.0, 2.2, fade(mq::WHITE, 0.65));
    }
}

fn draw_eye(pos: Vec2, direction: Vec2, radius: f32, color: mq::Color) {
    let eye = pos + direction * radius * 0.42;
    mq::draw_circle(eye.x, eye.y, radius * 0.28, color);
    mq::draw_circle(
        eye.x + direction.x * radius * 0.10,
        eye.y + direction.y * radius * 0.10,
        radius * 0.12,
        mq::Color::new(0.02, 0.02, 0.03, 1.0),
    );
}

fn draw_enemy_model(
    pos: Vec2,
    radius: f32,
    kind: EnemyKind,
    dir: Vec2,
    body: mq::Color,
    time: f32,
) {
    let angle = dir.y.atan2(dir.x);
    let dark = shade(body, 0.55, 1.0);
    let light = shade(body, 1.25, 1.0);
    match kind {
        EnemyKind::Chaser => {
            let rotation = angle + std::f32::consts::FRAC_PI_2;
            mq::draw_poly(pos.x, pos.y, 3, radius * 1.15, rotation, body);
            mq::draw_poly(pos.x, pos.y, 3, radius * 0.62, rotation, dark);
            draw_eye(pos, dir, radius, light);
            let perp = Vec2::new(-dir.y, dir.x);
            for side in [-1.0, 1.0] {
                mq::draw_line(
                    pos.x - dir.x * radius * 0.2,
                    pos.y - dir.y * radius * 0.2,
                    pos.x - dir.x * radius * 0.9 + perp.x * side * radius * 0.5,
                    pos.y - dir.y * radius * 0.9 + perp.y * side * radius * 0.5,
                    2.0,
                    dark,
                );
            }
        }
        EnemyKind::Runner => {
            let rotation = angle + std::f32::consts::FRAC_PI_4;
            mq::draw_poly(pos.x, pos.y, 4, radius * 1.2, rotation, body);
            mq::draw_poly(pos.x, pos.y, 4, radius * 0.55, rotation, light);
            draw_eye(pos, dir, radius, mq::WHITE);
            let perp = Vec2::new(-dir.y, dir.x);
            for offset in [0.9f32, 1.4, 1.9] {
                let start = pos - dir * radius * offset;
                mq::draw_line(
                    start.x + perp.x * radius * 0.25,
                    start.y + perp.y * radius * 0.25,
                    start.x - perp.x * radius * 0.25,
                    start.y - perp.y * radius * 0.25,
                    1.5,
                    shade(body, 1.0, 0.35),
                );
            }
        }
        EnemyKind::Tank => {
            mq::draw_poly(pos.x, pos.y, 6, radius, std::f32::consts::FRAC_PI_6, body);
            mq::draw_poly(pos.x, pos.y, 6, radius * 0.68, 0.0, dark);
            for plate in 0..3 {
                let a = time * 0.4 + plate as f32 * std::f32::consts::TAU / 3.0;
                let plate_pos = pos + Vec2::new(a.cos(), a.sin()) * radius * 0.42;
                mq::draw_circle(plate_pos.x, plate_pos.y, radius * 0.16, light);
            }
            draw_eye(pos, dir, radius, light);
        }
        EnemyKind::Elite => {
            mq::draw_poly(pos.x, pos.y, 8, radius, time * 0.18, dark);
            mq::draw_poly(pos.x, pos.y, 8, radius * 0.72, -time * 0.12, body);
            draw_eye(pos, dir, radius, light);
            for spike in 0..3 {
                let a = -std::f32::consts::FRAC_PI_2 + (spike as f32 - 1.0) * 0.55 + time * 0.2;
                let tip = pos + Vec2::new(a.cos(), a.sin()) * radius * 1.35;
                let left = pos + Vec2::new(a.cos() + 0.22, a.sin() + 0.12) * radius * 0.95;
                let right = pos + Vec2::new(a.cos() - 0.22, a.sin() - 0.12) * radius * 0.95;
                draw_triangle(tip, left, right, light);
            }
        }
        EnemyKind::Boss => {
            mq::draw_poly(
                pos.x,
                pos.y,
                10,
                radius * 1.08,
                time * 0.08,
                shade(body, 0.72, 1.0),
            );
            mq::draw_poly(pos.x, pos.y, 6, radius * 0.78, -time * 0.05, body);
            mq::draw_circle(pos.x, pos.y, radius * 0.44, dark);
            draw_eye(pos, dir, radius, mq::Color::new(1.0, 0.92, 0.55, 1.0));
            for side in [-1.0, 1.0] {
                let base = pos + Vec2::new(side * radius * 0.55, -radius * 0.55);
                let tip = base + Vec2::new(side * radius * 0.35, -radius * 0.62);
                let inner = base + Vec2::new(-side * radius * 0.18, -radius * 0.1);
                draw_triangle(base, tip, inner, light);
            }
        }
        EnemyKind::EmberHound => {
            let body_pos = pos - dir * radius * 0.18;
            mq::draw_circle(body_pos.x, body_pos.y, radius * 0.82, body);
            let head = pos + dir * radius * 0.55;
            mq::draw_circle(head.x, head.y, radius * 0.5, light);
            draw_eye(
                head,
                dir,
                radius * 0.9,
                mq::Color::new(0.1, 0.05, 0.02, 1.0),
            );
            let perp = Vec2::new(-dir.y, dir.x);
            for side in [-1.0, 1.0] {
                let ear = head + perp * side * radius * 0.25;
                let tip = ear + perp * side * radius * 0.3 - dir * radius * 0.15;
                draw_triangle(ear, tip, ear + dir * radius * 0.2, dark);
            }
            for leg in 0..2 {
                let offset = if leg == 0 { -0.55 } else { 0.45 };
                let paw = body_pos + Vec2::new(offset * radius, radius * 0.75);
                mq::draw_line(
                    body_pos.x + offset * radius * 0.3,
                    body_pos.y + radius * 0.3,
                    paw.x,
                    paw.y,
                    2.5 * (radius / 13.0).max(0.6),
                    dark,
                );
            }
            mq::draw_circle(pos.x, pos.y, radius * 1.6, shade(body, 1.0, 0.10));
        }
        EnemyKind::BriarGuard => {
            mq::draw_poly(pos.x, pos.y, 8, radius, time * 0.10, dark);
            mq::draw_circle(pos.x, pos.y, radius * 0.62, body);
            for spike in 0..8 {
                let a = spike as f32 * std::f32::consts::TAU / 8.0 + time * 0.10;
                let base = pos + Vec2::new(a.cos(), a.sin()) * radius * 0.85;
                let tip = pos + Vec2::new(a.cos(), a.sin()) * radius * 1.25;
                let perp = Vec2::new(-a.sin(), a.cos()) * radius * 0.16;
                draw_triangle(base + perp, tip, base - perp, body);
            }
            draw_eye(pos, dir, radius, light);
        }
        EnemyKind::FrostWisp => {
            mq::draw_circle(pos.x, pos.y, radius * 1.9, shade(body, 1.0, 0.12));
            mq::draw_circle(pos.x, pos.y, radius * 0.85, body);
            mq::draw_circle(pos.x, pos.y, radius * 0.38, mq::WHITE);
            for shard in 0..3 {
                let a = time * 1.4 + shard as f32 * std::f32::consts::TAU / 3.0;
                let base = pos + Vec2::new(a.cos(), a.sin()) * radius;
                let tip = pos + Vec2::new(a.cos(), a.sin()) * radius * 1.5;
                let perp = Vec2::new(-a.sin(), a.cos()) * radius * 0.14;
                draw_triangle(base + perp, tip, base - perp, light);
            }
        }
        EnemyKind::RiftStalker => {
            let rotation = angle + std::f32::consts::FRAC_PI_4;
            mq::draw_poly(pos.x, pos.y, 4, radius * 1.1, rotation, body);
            mq::draw_poly(pos.x, pos.y, 4, radius * 0.55, rotation, dark);
            draw_eye(pos, dir, radius, mq::Color::new(0.95, 0.75, 1.0, 1.0));
            let perp = Vec2::new(-dir.y, dir.x);
            for side in [-1.0, 1.0] {
                let start = pos + dir * radius * 0.6 + perp * side * radius * 0.35;
                let tip = start + dir * radius * 0.55 + perp * side * radius * 0.25;
                mq::draw_line(start.x, start.y, tip.x, tip.y, 2.0, light);
            }
            mq::draw_circle(pos.x, pos.y, radius * 1.5, shade(body, 1.0, 0.10));
        }
        EnemyKind::ArchiveSentinel => {
            mq::draw_circle(pos.x, pos.y, radius, dark);
            mq::draw_circle(pos.x, pos.y, radius * 0.72, body);
            mq::draw_circle_lines(pos.x, pos.y, radius * 0.95, 2.0, shade(body, 1.3, 0.9));
            for node in 0..4 {
                let a = time * 0.9 + node as f32 * std::f32::consts::TAU / 4.0;
                let node_pos = pos + Vec2::new(a.cos(), a.sin()) * radius * 0.95;
                mq::draw_circle(node_pos.x, node_pos.y, radius * 0.12, light);
            }
            draw_eye(pos, dir, radius * 0.9, mq::Color::new(0.85, 1.0, 1.0, 1.0));
        }
        EnemyKind::CrimsonDuelist => {
            let rotation = angle + std::f32::consts::FRAC_PI_4;
            mq::draw_poly(pos.x, pos.y, 4, radius * 1.15, rotation, body);
            mq::draw_poly(pos.x, pos.y, 4, radius * 0.5, rotation, light);
            draw_eye(pos, dir, radius, mq::WHITE);
            let blade_start = pos + dir * radius * 0.4;
            let blade_end = blade_start + dir * radius * 1.5;
            mq::draw_line(
                blade_start.x,
                blade_start.y,
                blade_end.x,
                blade_end.y,
                2.0,
                mq::Color::new(1.0, 0.85, 0.90, 0.95),
            );
            let perp = Vec2::new(-dir.y, dir.x);
            draw_triangle(
                pos - dir * radius * 0.8,
                pos - dir * radius * 1.5 + perp * radius * 0.4,
                pos - dir * radius * 1.5 - perp * radius * 0.4,
                shade(body, 0.6, 0.85),
            );
        }
    }
}

fn mix(a: mq::Color, b: mq::Color, t: f32) -> mq::Color {
    let t = t.clamp(0.0, 1.0);
    mq::Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn draw_vertical_gradient(x: f32, y: f32, w: f32, h: f32, top: mq::Color, bottom: mq::Color) {
    let bands = 24;
    for band in 0..bands {
        let t0 = band as f32 / bands as f32;
        let band_color = mix(top, bottom, t0);
        mq::draw_rectangle(x, y + h * t0, w, h / bands as f32 + 1.0, band_color);
    }
}

fn glow(center: Vec2, radius: f32, color: mq::Color, layers: u32) {
    for layer in 0..layers {
        let t = (layer + 1) as f32 / layers as f32;
        mq::draw_circle(
            center.x,
            center.y,
            radius * (0.35 + t * 0.9),
            fade(color, color.a * (1.0 - t) * 0.5),
        );
    }
}

fn glow_line(a: Vec2, b: Vec2, color: mq::Color, width: f32) {
    for step in 0..3 {
        let grow = step as f32;
        mq::draw_line(
            a.x,
            a.y,
            b.x,
            b.y,
            width + grow * 4.0,
            fade(color, color.a * (0.28 - step as f32 * 0.08)),
        );
    }
    mq::draw_line(a.x, a.y, b.x, b.y, width, color);
}

fn draw_run_backdrop(screen: Vec2, time: f32) {
    draw_vertical_gradient(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.030, 0.045, 0.085, 1.0),
        mq::Color::new(0.005, 0.010, 0.018, 1.0),
    );
    // Туманности.
    for (index, (cx, cy, radius, tint)) in [
        (0.18, 0.22, 360.0, mq::Color::new(0.10, 0.28, 0.42, 0.10)),
        (0.78, 0.72, 420.0, mq::Color::new(0.34, 0.12, 0.38, 0.08)),
        (0.62, 0.18, 280.0, mq::Color::new(0.08, 0.32, 0.30, 0.07)),
    ]
    .iter()
    .enumerate()
    {
        let drift = (time * 0.03 + index as f32 * 1.7).sin() * 40.0;
        mq::draw_circle(screen.x * cx + drift, screen.y * cy, *radius, *tint);
    }
    // Параллакс-звёзды.
    for index in 0..120 {
        let seed = index as f32;
        let depth = 0.3 + (seed % 4.0) * 0.2;
        let x = (seed * 613.7 + time * 6.0 * depth) % screen.x;
        let y = (seed * 271.3 + time * 1.5 * depth) % screen.y;
        let twinkle = (time * 2.0 + seed * 0.7).sin() * 0.5 + 0.5;
        mq::draw_circle(
            x,
            y,
            (0.6 + depth) * 1.1,
            mq::Color::new(0.72, 0.82, 1.0, 0.04 + twinkle * 0.10 * depth),
        );
    }
}

fn draw_vignette(screen: Vec2) {
    let bands = 10;
    for band in 0..bands {
        let t = band as f32 / bands as f32;
        let alpha = 0.20 * (1.0 - t) * (1.0 - t);
        let thickness = 44.0;
        mq::draw_rectangle(
            0.0,
            screen.y * t * 0.18,
            screen.x,
            thickness * (1.0 - t),
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
        mq::draw_rectangle(
            0.0,
            screen.y - thickness * (1.0 - t) - screen.y * t * 0.18,
            screen.x,
            thickness * (1.0 - t),
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
        mq::draw_rectangle(
            screen.x * t * 0.10,
            0.0,
            thickness * (1.0 - t),
            screen.y,
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
        mq::draw_rectangle(
            screen.x - thickness * (1.0 - t) - screen.x * t * 0.10,
            0.0,
            thickness * (1.0 - t),
            screen.y,
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
    }
}

fn draw_arena(game: &Game, screen: Vec2) {
    let biome = biomes::for_wave(game.wave);
    let scale = game.camera.scale(screen);
    let center = screen_pos(&game.camera, Vec2::ZERO, screen);
    mq::draw_circle(
        center.x,
        center.y,
        620.0 * scale.max(0.6),
        color_alpha(biome.grid, 0.16),
    );
    mq::draw_circle(
        center.x,
        center.y,
        380.0 * scale.max(0.6),
        color_alpha(biome.grid, 0.10),
    );

    // Медленно дрейфующая пыль арены.
    let time = mq::get_time() as f32;
    for mote in 0..42 {
        let seed = mote as f32;
        let wx = (seed * 137.3).sin() * ARENA_HALF.x * 0.92;
        let wy = (seed * 71.7 + time * 0.05).cos() * ARENA_HALF.y * 0.92;
        let mote_pos = screen_pos(&game.camera, Vec2::new(wx, wy), screen);
        let pulse = (time * 1.6 + seed * 2.3).sin() * 0.5 + 0.5;
        mq::draw_circle(
            mote_pos.x,
            mote_pos.y,
            (1.0 + pulse * 1.6) * scale.max(0.6),
            color_alpha(biome.border, 0.05 + pulse * 0.10),
        );
    }

    // Плитка пола внутри арены.
    let floor_corner = screen_pos(
        &game.camera,
        Vec2::new(-ARENA_HALF.x, -ARENA_HALF.y),
        screen,
    );
    let floor_size =
        screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, ARENA_HALF.y), screen) - floor_corner;
    let cells = 16.0;
    let cell_w = floor_size.x / cells;
    let cell_h = floor_size.y / cells;
    for row in 0..cells as i32 {
        for col in 0..cells as i32 {
            if (row + col) % 2 == 0 {
                mq::draw_rectangle(
                    floor_corner.x + col as f32 * cell_w,
                    floor_corner.y + row as f32 * cell_h,
                    cell_w + 0.5,
                    cell_h + 0.5,
                    color_alpha(biome.grid, 0.035),
                );
            }
        }
    }

    let step = 100.0;
    let mut x = -ARENA_HALF.x;
    let mut index = 0;
    while x <= ARENA_HALF.x {
        let top = screen_pos(&game.camera, Vec2::new(x, -ARENA_HALF.y), screen);
        let bottom = screen_pos(&game.camera, Vec2::new(x, ARENA_HALF.y), screen);
        let major = index % 4 == 0;
        glow_line(
            top,
            bottom,
            color_alpha(biome.grid, if major { 0.55 } else { 0.16 }),
            if major { 1.6 } else { 1.0 },
        );
        x += step;
        index += 1;
    }
    let mut y = -ARENA_HALF.y;
    let mut index = 0;
    while y <= ARENA_HALF.y {
        let left = screen_pos(&game.camera, Vec2::new(-ARENA_HALF.x, y), screen);
        let right = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, y), screen);
        let major = index % 4 == 0;
        glow_line(
            left,
            right,
            color_alpha(biome.grid, if major { 0.55 } else { 0.16 }),
            if major { 1.6 } else { 1.0 },
        );
        y += step;
        index += 1;
    }

    mq::draw_circle_lines(
        center.x,
        center.y,
        120.0 * scale,
        2.0,
        color_alpha(biome.border, 0.35),
    );
    mq::draw_circle_lines(
        center.x,
        center.y,
        60.0 * scale,
        1.5,
        color_alpha(biome.border, 0.22),
    );
    let rune_time = mq::get_time() as f32;
    for rune in 0..8 {
        let angle = rune_time * 0.25 + rune as f32 * std::f32::consts::TAU / 8.0;
        let direction = Vec2::from_angle(angle);
        let inner = center + direction * 92.0 * scale;
        let outer = center + direction * 112.0 * scale;
        glow_line(inner, outer, color_alpha(biome.border, 0.30), 1.5);
    }
    glow(center, 130.0 * scale, color_alpha(biome.border, 0.06), 3);

    let corner = screen_pos(
        &game.camera,
        Vec2::new(-ARENA_HALF.x, -ARENA_HALF.y),
        screen,
    );
    let size = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, ARENA_HALF.y), screen) - corner;
    mq::draw_rectangle_lines(
        corner.x - 8.0,
        corner.y - 8.0,
        size.x + 16.0,
        size.y + 16.0,
        18.0,
        color_alpha(biome.border, 0.08),
    );
    mq::draw_rectangle_lines(
        corner.x - 3.0,
        corner.y - 3.0,
        size.x + 6.0,
        size.y + 6.0,
        8.0,
        color_alpha(biome.border, 0.16),
    );
    mq::draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 3.0, color(biome.border));
    mq::draw_rectangle_lines(
        corner.x + 6.0,
        corner.y + 6.0,
        size.x - 12.0,
        size.y - 12.0,
        1.0,
        color_alpha(biome.border, 0.25),
    );
    let bracket = 46.0;
    for (bx, by, sx, sy) in [
        (corner.x, corner.y, 1.0, 1.0),
        (corner.x + size.x, corner.y, -1.0, 1.0),
        (corner.x, corner.y + size.y, 1.0, -1.0),
        (corner.x + size.x, corner.y + size.y, -1.0, -1.0),
    ] {
        mq::draw_line(bx, by, bx + bracket * sx, by, 3.0, color(biome.border));
        mq::draw_line(bx, by, bx, by + bracket * sy, 3.0, color(biome.border));
    }
}

fn draw_aura(game: &Game, screen: Vec2) {
    if let Some(radius) = game.aura_visual_radius() {
        let pos = screen_pos(&game.camera, game.player.pos, screen);
        let scale = game.camera.scale(screen);
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius * scale,
            2.0,
            mq::Color::new(0.95, 0.45, 0.71, 0.35),
        );
    }
}

fn draw_pickups(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for pickup in &game.pickups {
        let base = screen_pos(&game.camera, pickup.pos, screen);
        let bob = (time * 3.0 + pickup.pos.x * 0.02).sin() * 2.5;
        let pos = mq::vec2(base.x, base.y + bob);
        mq::draw_circle(
            base.x,
            base.y + 8.0 * scale,
            9.0 * scale,
            mq::Color::new(0.0, 0.0, 0.0, 0.25),
        );
        mq::draw_circle_lines(pos.x, pos.y, 17.0 * scale, 1.0, fade(mq::WHITE, 0.12));
        match pickup.kind {
            PickupKind::Gem { .. } => {
                mq::draw_poly(pos.x, pos.y, 4, 6.5 * scale, time * 2.0, color(COLOR_GEM));
                mq::draw_circle(pos.x, pos.y, 12.0 * scale, color_alpha(COLOR_GEM, 0.15));
            }
            PickupKind::Coin { .. } => {
                mq::draw_circle(pos.x, pos.y, 6.5 * scale, color(COLOR_COIN));
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    3.0 * scale,
                    mq::Color::new(0.75, 0.55, 0.05, 1.0),
                );
            }
            PickupKind::Medkit { .. } => {
                let r = 10.0 * scale;
                mq::draw_rectangle(pos.x - r, pos.y - r, r * 2.0, r * 2.0, mq::WHITE);
                mq::draw_rectangle(
                    pos.x - r * 0.25,
                    pos.y - r * 0.8,
                    r * 0.5,
                    r * 1.6,
                    mq::Color::new(0.85, 0.15, 0.20, 1.0),
                );
                mq::draw_rectangle(
                    pos.x - r * 0.8,
                    pos.y - r * 0.25,
                    r * 1.6,
                    r * 0.5,
                    mq::Color::new(0.85, 0.15, 0.20, 1.0),
                );
            }
            PickupKind::Magnet => {
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    10.0 * scale,
                    mq::Color::new(0.38, 0.65, 0.98, 1.0),
                );
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    15.0 * scale,
                    2.0,
                    mq::Color::new(0.65, 0.85, 1.0, 0.8),
                );
            }
            PickupKind::Bomb => {
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    11.0 * scale,
                    mq::Color::new(0.15, 0.15, 0.18, 1.0),
                );
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    6.0 * scale,
                    mq::Color::new(0.95, 0.35, 0.25, 1.0),
                );
            }
            PickupKind::Chest => {
                let w = 26.0 * scale;
                let h = 18.0 * scale;
                mq::draw_rectangle(
                    pos.x - w / 2.0,
                    pos.y - h / 2.0,
                    w,
                    h,
                    mq::Color::new(0.55, 0.35, 0.12, 1.0),
                );
                mq::draw_rectangle(
                    pos.x - w / 2.0,
                    pos.y - h / 2.0,
                    w,
                    h * 0.35,
                    mq::Color::new(0.85, 0.65, 0.25, 1.0),
                );
                mq::draw_rectangle(
                    pos.x - 2.0,
                    pos.y - 2.0,
                    4.0,
                    6.0,
                    mq::Color::new(1.0, 0.9, 0.4, 1.0),
                );
            }
        }
    }
}

fn draw_enemy_bullets(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for bullet in &game.enemy_bullets {
        let pos = screen_pos(&game.camera, bullet.pos, screen);
        let radius = bullet.radius * scale;
        mq::draw_circle(
            pos.x,
            pos.y,
            radius * 2.2,
            mq::Color::new(0.95, 0.25, 0.55, 0.20),
        );
        mq::draw_circle(pos.x, pos.y, radius, mq::Color::new(0.98, 0.35, 0.65, 1.0));
        mq::draw_circle(
            pos.x,
            pos.y,
            radius * 0.45,
            mq::Color::new(1.0, 0.85, 0.95, 1.0),
        );
    }
}

fn draw_mines(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for mine in &game.mines {
        let pos = screen_pos(&game.camera, mine.pos, screen);
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            mine.radius * scale,
            1.5,
            mq::Color::new(0.98, 0.45, 0.52, 0.30),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            7.0 * scale,
            mq::Color::new(0.20, 0.16, 0.18, 1.0),
        );
        let armed = mine.arm <= 0.0;
        let blink = if armed {
            0.35 + 0.65 * ((time * 6.0).sin() * 0.5 + 0.5)
        } else {
            0.25
        };
        mq::draw_circle(
            pos.x,
            pos.y,
            3.0 * scale,
            mq::Color::new(1.0, 0.35 * blink, 0.35 * blink, 1.0),
        );
    }
}

fn draw_boss_beams(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for beam in &game.boss_beams {
        let direction = Vec2::from_angle(beam.angle);
        let start = screen_pos(&game.camera, beam.origin, screen);
        let end = screen_pos(&game.camera, beam.origin + direction * beam.length, screen);
        if beam.warn > 0.0 {
            let alpha = 0.35 + (1.0 - (beam.warn / 1.15).clamp(0.0, 1.0)) * 0.45;
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                2.0 * scale,
                mq::Color::new(1.0, 0.82, 0.28, alpha),
            );
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                8.0 * scale,
                mq::Color::new(1.0, 0.45, 0.12, alpha * 0.18),
            );
        } else {
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                beam.width * scale,
                mq::Color::new(0.62, 0.18, 1.0, 0.22),
            );
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                beam.width * 0.36 * scale,
                mq::Color::new(0.92, 0.78, 1.0, 0.92),
            );
        }
    }
}

fn draw_hazards(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for hazard in &game.hazards {
        let pos = screen_pos(&game.camera, hazard.pos, screen);
        let radius = hazard.radius * scale;
        let pulse = ((time * 9.0).sin() * 0.5 + 0.5) * 0.25 + 0.35;
        mq::draw_circle(
            pos.x,
            pos.y,
            radius,
            mq::Color::new(0.95, 0.15, 0.20, pulse * 0.45),
        );
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius,
            2.5,
            mq::Color::new(1.0, 0.30, 0.30, 0.9),
        );
        let shrink = (hazard.warn / 1.15).clamp(0.0, 1.0);
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius * shrink,
            2.0,
            mq::Color::new(1.0, 0.85, 0.55, 0.85),
        );
    }
}

fn draw_minimap(game: &Game, screen: mq::Vec2) {
    let width = 150.0;
    let height = 100.0;
    let x = screen.x - width - 20.0;
    let y = 84.0;
    draw_vertical_gradient(
        x,
        y,
        width,
        height,
        mq::Color::new(0.05, 0.07, 0.11, 0.85),
        mq::Color::new(0.02, 0.03, 0.06, 0.85),
    );
    mq::draw_rectangle_lines(
        x - 4.0,
        y - 4.0,
        width + 8.0,
        height + 8.0,
        8.0,
        mq::Color::new(0.20, 0.60, 0.58, 0.10),
    );
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.5,
        mq::Color::new(0.30, 0.55, 0.55, 0.9),
    );
    let scale_x = width / (2.0 * ARENA_HALF.x);
    let scale_y = height / (2.0 * ARENA_HALF.y);
    let to_map = |world: Vec2| {
        mq::vec2(
            x + (world.x + ARENA_HALF.x) * scale_x,
            y + (world.y + ARENA_HALF.y) * scale_y,
        )
    };

    for (_, enemy) in game.enemies.iter() {
        let point = to_map(enemy.pos);
        let (radius, color) = match enemy.kind {
            EnemyKind::Boss => (3.5, mq::Color::new(1.0, 0.25, 0.30, 1.0)),
            EnemyKind::Elite => (2.5, mq::Color::new(1.0, 0.62, 0.20, 1.0)),
            _ => (1.2, mq::Color::new(0.75, 0.35, 0.35, 0.85)),
        };
        mq::draw_circle(point.x, point.y, radius, color);
    }
    let player = to_map(game.player.pos);
    let pulse = (mq::get_time() as f32 * 4.0).sin() * 0.5 + 0.5;
    mq::draw_circle(
        player.x,
        player.y,
        3.0 + pulse * 1.2,
        mq::Color::new(0.35, 0.95, 0.90, 0.35),
    );
    mq::draw_circle(
        player.x,
        player.y,
        2.4,
        mq::Color::new(0.55, 1.0, 0.95, 1.0),
    );
}

fn draw_particles(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for particle in &game.particles.list {
        let pos = screen_pos(&game.camera, particle.pos, screen);
        let life = (particle.life / particle.max_life).clamp(0.0, 1.0);
        mq::draw_circle(
            pos.x,
            pos.y,
            particle.size * scale * (0.4 + 0.8 * life),
            color_alpha(particle.color, life),
        );
    }
}

fn draw_bullets(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let spin = mq::get_time() as f32 * 9.0;
    for bullet in &game.bullets {
        let pos = screen_pos(&game.camera, bullet.pos, screen);
        let dir = safe_dir(Vec2::new(bullet.vel.x, bullet.vel.y));
        glow_line(
            pos - dir * 22.0 * scale,
            pos,
            color_alpha(bullet.color, 0.30),
            bullet.radius * scale * 0.8,
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            bullet.radius * scale * 2.6,
            color_alpha(bullet.color, 0.18),
        );
        if bullet.boomerang {
            mq::draw_poly(
                pos.x,
                pos.y,
                4,
                bullet.radius * scale * 1.4,
                spin,
                color(bullet.color),
            );
        } else {
            mq::draw_circle(pos.x, pos.y, bullet.radius * scale, color(bullet.color));
        }
    }
}

fn draw_enemies(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    let player = screen_pos(&game.camera, game.player.pos, screen);
    for (_, enemy) in game.enemies.iter() {
        let pos = screen_pos(&game.camera, enemy.pos, screen);
        let radius = enemy.kind.radius() * scale;
        let body = if enemy.hit_flash > 0.0 {
            mq::WHITE
        } else if enemy.enraged {
            mq::Color::new(0.98, 0.30, 0.30, 1.0)
        } else {
            color(enemy.kind.color())
        };
        let dir = safe_dir(Vec2::new(player.x - pos.x, player.y - pos.y));
        let phase = enemy.pos.x * 0.013 + enemy.pos.y * 0.017;
        let hop = match enemy.kind {
            EnemyKind::Runner
            | EnemyKind::FrostWisp
            | EnemyKind::Chaser
            | EnemyKind::EmberHound
            | EnemyKind::CrimsonDuelist => (time * 8.0 + phase).sin().abs() * 3.0 * scale,
            EnemyKind::Boss => (time * 2.2 + phase).sin() * 2.5 * scale,
            _ => 0.0,
        };

        draw_shadow(pos, radius, 0.28 * scale.min(1.5));
        let pos = Vec2::new(pos.x, pos.y - hop);
        glow(
            pos,
            radius
                * if enemy.kind == EnemyKind::Boss {
                    2.6
                } else {
                    1.7
                },
            color_alpha(
                enemy.kind.color(),
                if enemy.kind == EnemyKind::Boss {
                    0.14
                } else {
                    0.08
                },
            ),
            3,
        );
        if enemy.hit_flash > 0.0 {
            mq::draw_circle_lines(pos.x, pos.y, radius * 1.25, 2.0, fade(mq::WHITE, 0.55));
        }

        if enemy.kind == EnemyKind::Boss {
            mq::draw_circle(
                pos.x,
                pos.y,
                radius * 1.8,
                color_alpha(enemy.kind.color(), 0.10),
            );
            let pulse = 2.0 + (time * 4.0).sin() * 2.0;
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                radius * 1.5 + pulse,
                2.0,
                color_alpha(enemy.kind.color(), 0.45),
            );
            if enemy.enraged {
                let radius_ring = radius * 1.8 + (time * 7.0).sin().abs() * 5.0;
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    radius_ring,
                    3.0,
                    mq::Color::new(1.0, 0.28, 0.28, 0.85),
                );
            }
        }

        if enemy.kind == EnemyKind::Elite {
            let affix_color = match enemy.affix {
                Some(EliteAffix::Swift) => mq::Color::new(0.30, 0.85, 1.0, 0.9),
                Some(EliteAffix::Bulwark) => mq::Color::new(0.75, 0.78, 0.88, 0.95),
                Some(EliteAffix::Ravager) => mq::Color::new(1.0, 0.28, 0.22, 0.95),
                None => mq::Color::new(1.0, 0.65, 0.2, 0.7),
            };
            mq::draw_circle_lines(pos.x, pos.y, radius * 1.5, 2.5, affix_color);
            let pip = match enemy.affix {
                Some(EliteAffix::Swift) => 3,
                Some(EliteAffix::Bulwark) => 4,
                Some(EliteAffix::Ravager) => 5,
                None => 2,
            };
            mq::draw_poly(
                pos.x,
                pos.y - radius - 10.0,
                pip,
                4.0 * scale,
                0.0,
                affix_color,
            );
        }

        let breathe = if enemy.kind == EnemyKind::Boss || enemy.kind == EnemyKind::Elite {
            1.0 + (time * 2.6 + phase).sin() * 0.025
        } else {
            1.0
        };
        draw_enemy_model(pos, radius * breathe, enemy.kind, dir, body, time);

        if enemy.hp < enemy.max_hp {
            let fraction = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
            draw_health_bar(
                pos,
                radius,
                fraction,
                if enemy.enraged {
                    mq::Color::new(1.0, 0.35, 0.35, 1.0)
                } else {
                    mq::Color::new(0.35, 0.92, 0.50, 1.0)
                },
            );
        }
    }
}

fn draw_orbs(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for (index, orb) in game.orbit_positions().iter().enumerate() {
        let pos = screen_pos(&game.camera, *orb, screen);
        let pulse = 1.0 + (time * 4.0 + index as f32 * 1.1).sin() * 0.15;
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            13.0 * scale * pulse,
            1.0,
            mq::Color::new(0.62, 0.85, 1.0, 0.28),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            16.0 * scale * pulse,
            mq::Color::new(0.38, 0.65, 0.98, 0.16),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            9.0 * scale * pulse,
            mq::Color::new(0.42, 0.70, 1.0, 0.55),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            5.0 * scale * pulse,
            mq::Color::new(0.80, 0.92, 1.0, 1.0),
        );
    }
}

fn draw_player(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let pos = screen_pos(&game.camera, game.player.pos, screen);
    let blink = if game.player.invuln > 0.0 {
        0.45 + 0.55 * (game.player.invuln * 30.0).sin().abs()
    } else {
        1.0
    };
    let radius = PLAYER_RADIUS * scale;
    let accent = game
        .weapons
        .first()
        .map(|weapon| color(weapon.kind.color()))
        .unwrap_or(color(COLOR_PLAYER));
    // Корпус всегда бирюзовый, чтобы игрок не сливался с врагами; цвет оружия
    // остаётся акцентом плаща и наплечников.
    let body_c = color(COLOR_PLAYER);
    let time = mq::get_time() as f32;

    // Оружие всегда смотрит туда, куда реально ушёл последний выстрел:
    // по курсору при ЛКМ, иначе — по автоматически выбранной цели.
    let aim = safe_dir(Vec2::new(game.aim_dir.x, game.aim_dir.y));
    let back = Vec2::new(-aim.x, -aim.y);

    draw_shadow(pos, radius, 0.30);
    glow(pos, radius * 3.0, color_alpha(COLOR_PLAYER, 0.12), 4);
    // Покачивание корпуса и развевающийся плащ.
    let bob = (time * 9.0).sin() * radius * 0.05;
    let sway = (time * 6.0).sin() * radius * 0.18;
    let pos = pos + Vec2::new(0.0, bob);

    if game.dash_timer > 0.0 {
        let dash_dir = safe_dir(Vec2::new(game.dash_dir.x, game.dash_dir.y));
        for step in 1..4 {
            let trail = pos - dash_dir * radius * step as f32 * 0.7;
            mq::draw_circle(
                trail.x,
                trail.y,
                radius * (0.9 - step as f32 * 0.18),
                color_alpha(COLOR_PLAYER, 0.16 * blink),
            );
        }
    }

    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 2.1,
        color_alpha(COLOR_PLAYER, 0.08 * blink),
    );
    mq::draw_circle(pos.x, pos.y, radius * 1.55, fade(accent, 0.10 * blink));

    let perp = Vec2::new(-aim.y, aim.x);
    draw_triangle(
        pos + back * radius * 0.2,
        pos + back * radius * 1.5 + perp * (radius * 0.95 + sway),
        pos + back * radius * 1.5 - perp * (radius * 0.95 - sway),
        fade(shade(accent, 0.55, 1.0), 0.9 * blink),
    );

    let stride = (time * 11.0).sin() * 0.5;
    for side in [-1.0f32, 1.0] {
        let base = pos + perp * side * radius * 0.32;
        let foot = base
            + back * (radius * 0.55 + stride * side * radius * 0.5)
            + perp * side * radius * 0.12;
        mq::draw_line(
            base.x,
            base.y,
            foot.x,
            foot.y,
            (radius * 0.30).max(2.0),
            shade(accent, 0.75, 0.9 * blink),
        );
    }

    // Тёмный контур делает силуэт читаемым на любом биоме.
    mq::draw_circle(pos.x, pos.y, radius * 1.22, fade(mq::BLACK, 0.45 * blink));
    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 1.10,
        fade(shade(body_c, 0.72, 1.0), blink),
    );
    mq::draw_circle(pos.x, pos.y, radius, fade(shade(body_c, 1.05, 1.0), blink));
    mq::draw_circle(
        pos.x - radius * 0.30,
        pos.y - radius * 0.34,
        radius * 0.34,
        fade(mq::WHITE, 0.16 * blink),
    );
    mq::draw_circle_lines(
        pos.x,
        pos.y,
        radius * 1.10,
        2.0,
        fade(mq::WHITE, 0.45 * blink),
    );
    for side in [-1.0f32, 1.0] {
        let shoulder = pos + perp * side * radius * 0.92;
        mq::draw_circle(
            shoulder.x,
            shoulder.y,
            radius * 0.30,
            fade(shade(body_c, 0.55, 1.0), blink),
        );
    }
    let head = pos + aim * radius * 0.26;
    mq::draw_circle(
        head.x,
        head.y,
        radius * 0.52,
        fade(shade(body_c, 1.55, 1.0), blink),
    );
    mq::draw_circle_lines(
        head.x,
        head.y,
        radius * 0.52,
        1.5,
        fade(mq::WHITE, 0.35 * blink),
    );
    let visor_end = head + aim * radius * 0.40 + perp * radius * 0.16;
    mq::draw_line(
        head.x + perp.x * radius * 0.20,
        head.y + perp.y * radius * 0.20,
        visor_end.x,
        visor_end.y,
        2.2,
        fade(mq::Color::new(0.55, 1.0, 0.95, 1.0), blink),
    );

    let weapon = game
        .weapons
        .first()
        .map(|weapon| weapon.kind)
        .unwrap_or(WeaponKind::Pistol);
    let kick = game.muzzle_flash.min(1.0) * radius * 0.28;
    let hand = pos + aim * radius * 0.25 + perp * radius * 0.66 - aim * kick;
    let muzzle = hand + aim * radius * 1.05;
    match weapon {
        WeaponKind::Pistol => {
            mq::draw_line(
                hand.x,
                hand.y,
                muzzle.x,
                muzzle.y,
                3.5,
                shade(accent, 1.1, 1.0),
            );
            mq::draw_circle(
                muzzle.x,
                muzzle.y,
                3.0 * scale,
                fade(mq::WHITE, 0.9 * blink),
            );
        }
        WeaponKind::Shotgun => {
            for offset in [-0.14f32, 0.14] {
                let shift = perp * radius * offset;
                mq::draw_line(
                    hand.x + shift.x,
                    hand.y + shift.y,
                    muzzle.x + shift.x,
                    muzzle.y + shift.y,
                    2.8,
                    shade(accent, 1.1, 1.0),
                );
            }
        }
        WeaponKind::Knife => {
            for offset in [0.0f32, 0.28, -0.28] {
                let direction = safe_dir(aim + perp * offset);
                let start = hand + direction * radius * 0.15;
                let end = start + direction * radius * 1.05;
                draw_triangle(
                    end,
                    start + perp * 3.0,
                    start - perp * 3.0,
                    fade(mq::WHITE, 0.9 * blink),
                );
            }
        }
        WeaponKind::Boomerang => {
            let spin = time * 8.0;
            let tip = hand + aim * radius * 0.85;
            let a = hand + aim * radius * 0.25 + perp * radius * 0.35;
            let b = hand + aim * radius * 0.25 - perp * radius * 0.35;
            draw_triangle(a, b, tip, shade(accent, 1.1, 1.0));
            mq::draw_circle(pos.x, pos.y, radius * 1.8, fade(accent, 0.05));
            let _ = spin;
        }
        WeaponKind::Lightning => {
            mq::draw_line(
                hand.x,
                hand.y,
                hand.x + aim.x * radius * 0.6,
                hand.y + aim.y * radius * 0.6,
                2.5,
                shade(accent, 0.8, 1.0),
            );
            mq::draw_circle(
                hand.x + aim.x * radius * 0.9,
                hand.y + aim.y * radius * 0.9,
                radius * 0.24,
                fade(mq::Color::new(0.95, 0.95, 0.55, 1.0), blink),
            );
            mq::draw_circle_lines(
                hand.x + aim.x * radius * 0.9,
                hand.y + aim.y * radius * 0.9,
                radius * 0.36,
                1.5,
                fade(mq::WHITE, 0.5 * blink),
            );
        }
        WeaponKind::Aura => {
            mq::draw_circle_lines(pos.x, pos.y, radius * 1.9, 1.5, fade(accent, 0.5 * blink));
        }
        WeaponKind::Orbit => {
            mq::draw_circle(hand.x, hand.y, radius * 0.28, fade(accent, 0.95 * blink));
        }
        WeaponKind::Mine => {
            mq::draw_rectangle(
                hand.x - radius * 0.20,
                hand.y - radius * 0.26,
                radius * 0.40,
                radius * 0.52,
                shade(accent, 0.9, blink),
            );
            mq::draw_circle(
                hand.x,
                hand.y - radius * 0.3,
                radius * 0.10,
                fade(mq::Color::new(1.0, 0.4, 0.3, 1.0), blink),
            );
        }
    }

    if game.shooting {
        let end = muzzle + aim * radius * 22.0;
        glow_line(
            muzzle,
            end,
            fade(mq::Color::new(0.45, 1.0, 0.85, 1.0), 0.30),
            1.2,
        );
        mq::draw_circle(
            end.x,
            end.y,
            3.5,
            fade(mq::Color::new(0.75, 1.0, 0.95, 1.0), 0.8),
        );
        mq::draw_circle_lines(
            end.x,
            end.y,
            7.0,
            1.0,
            fade(mq::Color::new(0.45, 1.0, 0.85, 1.0), 0.4),
        );
    }
    if game.muzzle_flash > 0.0 {
        mq::draw_circle(
            muzzle.x,
            muzzle.y,
            6.0 + game.muzzle_flash * 9.0,
            color_alpha(Rgba::rgb(253, 224, 71), game.muzzle_flash * 0.8),
        );
        mq::draw_circle_lines(
            muzzle.x,
            muzzle.y,
            4.0 + game.muzzle_flash * 12.0,
            1.5,
            fade(mq::WHITE, game.muzzle_flash * 0.6),
        );
    }
    // Пульс готовности рывка вокруг игрока.
    if game.ability_ready() {
        let pulse = (time * 3.0).sin() * 0.5 + 0.5;
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius * (1.5 + pulse * 0.25),
            1.0,
            fade(mq::Color::new(0.35, 0.95, 0.80, 1.0), 0.10 + pulse * 0.10),
        );
    }
}

fn draw_float_texts(game: &Game, screen: Vec2) {
    for text in &game.float_texts.list {
        let pos = screen_pos(&game.camera, text.pos, screen);
        let life = (text.life / text.max_life).clamp(0.0, 1.0);
        let size = 20.0 + (1.0 - life) * 6.0;
        mq::draw_text(
            &text.text,
            pos.x,
            pos.y,
            size,
            color_alpha(text.color, life),
        );
    }
}

fn draw_profiler(
    screen: mq::Vec2,
    frame_dt: f64,
    update_ms: f32,
    draw_ms: f32,
    game: Option<&Game>,
) {
    let fps = if frame_dt > 0.0 {
        (1.0 / frame_dt) as f32
    } else {
        0.0
    };
    let width = 300.0;
    let height = 110.0;
    let x = screen.x - width - 22.0;
    let y = screen.y - height - 120.0;
    mq::draw_rectangle(x, y, width, height, mq::Color::new(0.02, 0.03, 0.06, 0.88));
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.5,
        mq::Color::new(0.35, 0.55, 0.65, 0.9),
    );
    let white = mq::Color::new(0.85, 0.92, 0.98, 1.0);
    mq::draw_text(format!("FPS {:.0}", fps), x + 10.0, y + 24.0, 17.0, white);
    mq::draw_text(
        format!("update {:.2} ms", update_ms),
        x + 10.0,
        y + 46.0,
        15.0,
        mq::Color::new(0.62, 0.86, 0.95, 1.0),
    );
    mq::draw_text(
        format!("draw   {:.2} ms", draw_ms),
        x + 10.0,
        y + 66.0,
        15.0,
        mq::Color::new(0.70, 0.86, 0.70, 1.0),
    );
    if let Some(game) = game {
        mq::draw_text(
            format!(
                "врагов {} | пуль {} | зон {}",
                game.enemies.len(),
                game.bullets.len() + game.enemy_bullets.len(),
                game.hazards.len()
            ),
            x + 10.0,
            y + 88.0,
            13.0,
            mq::Color::new(0.60, 0.66, 0.76, 1.0),
        );
    }
}

fn draw_ability(game: &Game, screen: mq::Vec2) {
    let x = 22.0;
    let y = screen.y - 214.0;
    let size = 56.0;
    let ready = game.ability_ready();
    let accent = if ready {
        mq::Color::new(0.35, 0.95, 0.80, 1.0)
    } else {
        mq::Color::new(0.40, 0.46, 0.55, 1.0)
    };
    if ready {
        glow(
            Vec2::new(x + size * 0.5, y + size * 0.5),
            size * 0.95,
            fade(accent, 0.22),
            3,
        );
    }
    mq::draw_rectangle(x, y, size, size, mq::Color::new(0.07, 0.10, 0.15, 0.92));
    mq::draw_rectangle_lines(x, y, size, size, 2.0, accent);
    let progress = game.ability_progress();
    mq::draw_rectangle(
        x + 3.0,
        y + size - (size - 6.0) * progress - 3.0,
        size - 6.0,
        (size - 6.0) * progress,
        mq::Color::new(0.30, 0.85, 0.72, 0.45),
    );
    mq::draw_text("РЫВОК", x + 5.0, y + 22.0, 15.0, mq::WHITE);
    mq::draw_text(
        if ready { "SPACE" } else { "..." },
        x + 5.0,
        y + 42.0,
        13.0,
        accent,
    );
}

fn draw_hud(game: &Game, screen: mq::Vec2) {
    let white = mq::WHITE;
    let dim = mq::Color::new(0.62, 0.68, 0.78, 1.0);
    // Панели HUD: мягкие градиенты сверху и снизу.
    draw_vertical_gradient(
        0.0,
        0.0,
        screen.x,
        176.0,
        mq::Color::new(0.02, 0.03, 0.06, 0.78),
        mq::Color::new(0.02, 0.03, 0.05, 0.0),
    );
    mq::draw_rectangle(
        0.0,
        176.0,
        screen.x,
        1.0,
        mq::Color::new(0.30, 0.60, 0.58, 0.28),
    );
    draw_vertical_gradient(
        0.0,
        screen.y - 118.0,
        screen.x,
        118.0,
        mq::Color::new(0.02, 0.03, 0.05, 0.0),
        mq::Color::new(0.02, 0.03, 0.06, 0.72),
    );
    mq::draw_rectangle(
        0.0,
        screen.y - 118.0,
        screen.x,
        1.0,
        mq::Color::new(0.30, 0.60, 0.58, 0.25),
    );

    let biome = biomes::for_wave(game.wave);
    mq::draw_text(biome.name, 22.0, 84.0, 16.0, color(biome.accent));
    let arena_event = arena::arena_events::for_wave(game.wave, biome.kind);
    mq::draw_text(
        format!("СОБЫТИЕ: {}", arena_event.name),
        22.0,
        122.0,
        14.0,
        color(biome.accent),
    );
    mq::draw_text(
        arena_event.description,
        22.0,
        139.0,
        12.0,
        mq::Color::new(0.72, 0.78, 0.88, 1.0),
    );
    let contract = &game.contract;
    let contract_line = if contract.completed {
        format!(
            "КОНТРАКТ: {} | ВЫПОЛНЕНО | +{} зол.",
            contract.title(),
            contract.reward
        )
    } else {
        format!(
            "КОНТРАКТ: {} | {} | {}",
            contract.title(),
            contract.progress_text(),
            contract.description()
        )
    };
    mq::draw_text(
        &contract_line,
        22.0,
        158.0,
        13.0,
        if contract.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.65, 0.73, 0.84, 1.0)
        },
    );

    if !game.gear.is_empty() {
        let gear_names = game
            .gear
            .iter()
            .enumerate()
            .map(|(index, item)| {
                format!(
                    "{} [{}]",
                    item.name(),
                    ItemRarity::from_tier(*game.gear_quality.get(index).unwrap_or(&0)).name()
                )
            })
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("ЭКИПИРОВКА: {}", gear_names),
            22.0,
            166.0,
            13.0,
            mq::Color::new(0.42, 0.92, 0.72, 1.0),
        );
        if let Some(set_name) = game.active_gear_set_name() {
            mq::draw_text(
                set_name,
                22.0,
                184.0,
                12.0,
                mq::Color::new(1.0, 0.78, 0.30, 1.0),
            );
        }
    }

    let room = &game.secret_room;
    mq::draw_text(
        format!(
            "ТАЙНАЯ КОМНАТА: {}",
            if !room.active {
                "откроется при смене биома".to_string()
            } else {
                format!(
                    "{} | {}/{}{}",
                    room.name,
                    room.progress,
                    room.target,
                    if room.completed {
                        " | НАГРАДА ПОЛУЧЕНА"
                    } else {
                        ""
                    }
                )
            }
        ),
        22.0,
        202.0,
        12.0,
        if room.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.72, 0.82, 0.94, 1.0)
        },
    );

    let trial = &game.realm_trial;
    mq::draw_text(
        format!(
            "ИСПЫТАНИЕ: {} | {}/{}{}",
            trial.name,
            trial.progress,
            trial.target,
            if trial.completed {
                " | ВЫПОЛНЕНО"
            } else {
                ""
            }
        ),
        22.0,
        238.0,
        12.0,
        if trial.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.72, 0.82, 0.94, 1.0)
        },
    );

    let fusions = game.active_fusions();
    if !fusions.is_empty() {
        let names = fusions
            .iter()
            .map(|fusion| fusion.name())
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("СЛИЯНИЕ: {}", names),
            22.0,
            202.0,
            12.0,
            mq::Color::new(0.80, 0.58, 1.0, 1.0),
        );
    }

    if !game.relics.is_empty() {
        let relic_names = game
            .relics
            .iter()
            .map(|relic| relic.name())
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("РЕЛИКВИИ: {}", relic_names),
            22.0,
            126.0,
            13.0,
            mq::Color::new(0.78, 0.68, 1.0, 1.0),
        );
        let resonances = game.active_relic_resonances();
        if !resonances.is_empty() {
            let label = resonances
                .iter()
                .map(|item| item.name())
                .collect::<Vec<_>>()
                .join(" / ");
            mq::draw_text(
                format!("РЕЗОНАНС: {}", label),
                22.0,
                146.0,
                13.0,
                mq::Color::new(0.48, 0.90, 0.82, 1.0),
            );
        }
    }

    // Здоровье.
    let hp_width = 250.0;
    mq::draw_rectangle(
        22.0,
        20.0,
        hp_width,
        16.0,
        mq::Color::new(0.08, 0.08, 0.12, 1.0),
    );
    let hp_fill = hp_width * game.hp_fraction();
    draw_vertical_gradient(
        22.0,
        20.0,
        hp_fill,
        16.0,
        mq::Color::new(0.98, 0.42, 0.38, 1.0),
        mq::Color::new(0.72, 0.14, 0.20, 1.0),
    );
    mq::draw_rectangle(22.0, 20.0, hp_fill, 4.0, fade(mq::WHITE, 0.22));
    if hp_fill > 0.0 {
        mq::draw_circle(
            22.0 + hp_fill,
            28.0,
            3.0,
            fade(mq::Color::new(1.0, 0.75, 0.60, 1.0), 0.8),
        );
    }
    for tick in 1..5 {
        let tx = 22.0 + hp_width * tick as f32 / 5.0;
        mq::draw_line(tx, 20.0, tx, 36.0, 1.0, mq::Color::new(0.0, 0.0, 0.0, 0.35));
    }
    mq::draw_text(
        format!("HP {:.0}/{:.0}", game.player.hp.ceil(), game.player.max_hp),
        22.0,
        58.0,
        20.0,
        white,
    );

    // Волна и таймер.
    let wave_text = if game.endless {
        format!("ВОЛНА {} | БЕСКОНЕЧНО", game.wave)
    } else {
        format!("ВОЛНА {} / {}", game.wave, WAVES_TO_WIN)
    };
    let wave_size = mq::measure_text(&wave_text, None, 22, 1.0);
    mq::draw_text(
        &wave_text,
        (screen.x - wave_size.width) / 2.0,
        36.0,
        22.0,
        white,
    );
    let shown_time = if game.endless {
        game.elapsed
    } else {
        game.time_left()
    };
    let timer_text = format!(
        "{:02}:{:02}",
        (shown_time / 60.0) as u32,
        (shown_time % 60.0) as u32
    );
    let timer_size = mq::measure_text(&timer_text, None, 20, 1.0);
    mq::draw_text(
        &timer_text,
        (screen.x - timer_size.width) / 2.0,
        62.0,
        20.0,
        dim,
    );

    // Полоса босса.
    if let Some(fraction) = game.boss_hp_fraction() {
        let bar_width = screen.x * 0.5;
        let x = (screen.x - bar_width) / 2.0;
        mq::draw_rectangle(
            x,
            76.0,
            bar_width,
            12.0,
            mq::Color::new(0.10, 0.05, 0.08, 1.0),
        );
        draw_vertical_gradient(
            x,
            76.0,
            bar_width * fraction,
            12.0,
            mq::Color::new(1.0, 0.35, 0.35, 1.0),
            mq::Color::new(0.62, 0.08, 0.18, 1.0),
        );
        mq::draw_rectangle(x, 76.0, bar_width * fraction, 3.0, fade(mq::WHITE, 0.25));
        for tick in 1..4 {
            let tx = x + bar_width * tick as f32 / 4.0;
            mq::draw_line(tx, 76.0, tx, 88.0, 1.0, mq::Color::new(0.0, 0.0, 0.0, 0.4));
        }
        let boss_name = game
            .boss
            .and_then(|entity| game.enemies.get(entity))
            .and_then(|enemy| enemy.boss_archetype)
            .map(|archetype| archetype.profile().name)
            .unwrap_or("БОСС");
        mq::draw_text(
            boss_name,
            x,
            72.0,
            15.0,
            mq::Color::new(1.0, 0.55, 0.55, 1.0),
        );
        if let Some(enemy) = game.boss.and_then(|entity| game.enemies.get(entity)) {
            let phase = match enemy.boss_phase {
                1 => "ФАЗА I",
                2 => "ФАЗА II — ЯРОСТЬ",
                _ => "ФАЗА III — КАТАКЛИЗМ",
            };
            let phase_color = if enemy.boss_phase >= 3 {
                mq::Color::new(1.0, 0.28, 0.22, 1.0)
            } else if enemy.boss_phase == 2 {
                mq::Color::new(1.0, 0.68, 0.24, 1.0)
            } else {
                mq::Color::new(0.75, 0.78, 0.86, 1.0)
            };
            let phase_size = mq::measure_text(phase, None, 12, 1.0);
            mq::draw_text(
                phase,
                x + bar_width - phase_size.width,
                72.0,
                12.0,
                phase_color,
            );
        }
    }

    // Счётчики.
    let counters = format!(
        "убийств {} | золото {} | ур. {}",
        game.kills,
        game.gold_earned(),
        game.level
    );
    let counters_size = mq::measure_text(&counters, None, 18, 1.0);
    mq::draw_text(
        &counters,
        screen.x - counters_size.width - 22.0,
        34.0,
        18.0,
        white,
    );
    let fps = format!("{} fps", mq::get_fps());
    let fps_size = mq::measure_text(&fps, None, 15, 1.0);
    mq::draw_text(&fps, screen.x - fps_size.width - 22.0, 56.0, 15.0, dim);

    // Оружие и пассивки: две строки чипов.
    let mut wx = 22.0;
    let weapons_y = screen.y - 92.0;
    for weapon in &game.weapons {
        let text = format!("{} {}", weapon.display_name(), weapon.level);
        let size = mq::measure_text(&text, None, 15, 1.0);
        let chip_width = size.width + 18.0;
        if wx + chip_width > screen.x - 20.0 {
            break;
        }
        let border = if weapon.evolved {
            mq::Color::new(0.98, 0.85, 0.30, 1.0)
        } else {
            color_alpha(weapon.kind.color(), 0.8)
        };
        mq::draw_rectangle(
            wx,
            weapons_y,
            chip_width,
            24.0,
            mq::Color::new(0.08, 0.10, 0.14, 0.9),
        );
        mq::draw_rectangle_lines(wx, weapons_y, chip_width, 24.0, 1.5, border);
        mq::draw_text(&text, wx + 9.0, weapons_y + 17.0, 15.0, mq::WHITE);
        wx += chip_width + 7.0;
    }

    let mut px = 22.0;
    let passives_y = screen.y - 64.0;
    for passive in game.passives.iter() {
        let text = format!("{} {}", passive.kind.name(), passive.level);
        let size = mq::measure_text(&text, None, 14, 1.0);
        let chip_width = size.width + 14.0;
        if px + chip_width > screen.x - 20.0 {
            break;
        }
        mq::draw_rectangle(
            px,
            passives_y,
            chip_width,
            22.0,
            mq::Color::new(0.07, 0.09, 0.12, 0.9),
        );
        mq::draw_rectangle_lines(
            px,
            passives_y,
            chip_width,
            22.0,
            1.0,
            mq::Color::new(0.35, 0.40, 0.50, 0.9),
        );
        mq::draw_text(
            &text,
            px + 7.0,
            passives_y + 16.0,
            14.0,
            mq::Color::new(0.70, 0.78, 0.88, 1.0),
        );
        px += chip_width + 7.0;
    }

    let synergies = game.active_synergies();
    if !synergies.is_empty() {
        let names = synergies
            .iter()
            .take(3)
            .map(|item| item.name())
            .collect::<Vec<_>>()
            .join(" / ");
        let extra = synergies.len().saturating_sub(3);
        let label = if extra > 0 {
            format!("СИНЕРГИИ: {} +{}", names, extra)
        } else {
            format!("СИНЕРГИИ: {}", names)
        };
        mq::draw_text(
            &label,
            22.0,
            screen.y - 112.0,
            14.0,
            mq::Color::new(0.98, 0.82, 0.38, 1.0),
        );
    }
    let momentum = &game.momentum;
    if let Some(label) = momentum.label() {
        mq::draw_text(
            format!(
                "{} | серия {} | бонус урона +{:.0}% | {:.0}с",
                label,
                momentum.streak,
                (momentum.damage_multiplier() - 1.0) * 100.0,
                momentum.overdrive
            ),
            22.0,
            screen.y - 132.0,
            14.0,
            mq::Color::new(1.0, 0.58, 0.30, 1.0),
        );
    }

    // Полоса опыта.
    let xp_y = screen.y - 34.0;
    let xp_width = screen.x - 44.0;
    mq::draw_rectangle(
        22.0,
        xp_y,
        xp_width,
        12.0,
        mq::Color::new(0.08, 0.10, 0.14, 1.0),
    );
    let xp_fill = xp_width * game.xp_fraction();
    draw_vertical_gradient(
        22.0,
        xp_y,
        xp_fill,
        12.0,
        mq::Color::new(0.55, 1.0, 0.90, 1.0),
        mq::Color::new(0.18, 0.62, 0.58, 1.0),
    );
    mq::draw_rectangle(22.0, xp_y, xp_fill, 3.0, fade(mq::WHITE, 0.20));
    if xp_fill > 0.0 {
        glow(
            Vec2::new(22.0 + xp_fill, xp_y + 6.0),
            12.0,
            fade(mq::Color::new(0.55, 1.0, 0.90, 1.0), 0.28),
            3,
        );
    }
    for tick in 1..8 {
        let tx = 22.0 + xp_width * tick as f32 / 8.0;
        mq::draw_line(
            tx,
            xp_y,
            tx,
            xp_y + 12.0,
            1.0,
            mq::Color::new(0.0, 0.0, 0.0, 0.30),
        );
    }
    mq::draw_text(
        format!("ОПЫТ {:.0}/{:.0}", game.xp, game.xp_next),
        22.0,
        xp_y - 7.0,
        15.0,
        dim,
    );

    let hint = "WASD - движение | мышь/ЛКМ - прицел | Space - рывок | Esc - пауза";
    let hint_size = mq::measure_text(hint, None, 15, 1.0);
    mq::draw_text(
        hint,
        screen.x - hint_size.width - 22.0,
        screen.y - 46.0,
        15.0,
        mq::Color::new(0.42, 0.48, 0.58, 1.0),
    );
}

fn draw_crosshair() {
    let (x, y) = mq::mouse_position();
    let color = mq::Color::new(0.85, 0.90, 0.95, 0.65);
    mq::draw_line(x - 8.0, y, x + 8.0, y, 1.5, color);
    mq::draw_line(x, y - 8.0, x, y + 8.0, 1.5, color);
    mq::draw_circle_lines(x, y, 12.0, 1.5, color);
}

fn draw_intermission_shop(game: &Game, screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.03, 0.06, 0.88),
    );
    text_center(
        "АРСЕНАЛ МЕЖДУ ВОЛНАМИ",
        screen.y * 0.18,
        42.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "волна {} завершена | золото: {}",
            game.wave, game.earned_gold
        ),
        screen.y * 0.18 + 34.0,
        20.0,
        color(COLOR_COIN),
        screen,
    );
    if let Some(shop) = &game.shop {
        let card_width = 220.0;
        let card_height = 190.0;
        let gap = 16.0;
        let total = card_width * shop.offers.len() as f32
            + gap * shop.offers.len().saturating_sub(1) as f32;
        let start_x = (screen.x - total) / 2.0;
        let y = screen.y * 0.36;
        for (index, offer) in shop.offers.iter().enumerate() {
            let x = start_x + index as f32 * (card_width + gap);
            let affordable = game.earned_gold >= offer.price as u64;
            let accent = if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.55, 0.35, 0.38, 1.0)
            };
            mq::draw_rectangle(
                x,
                y,
                card_width,
                card_height,
                mq::Color::new(0.08, 0.11, 0.17, 1.0),
            );
            mq::draw_rectangle_lines(x, y, card_width, card_height, 2.0, accent);
            mq::draw_text(format!("{}", index + 1), x + 14.0, y + 32.0, 26.0, accent);
            mq::draw_text(offer.item.name(), x + 48.0, y + 31.0, 18.0, mq::WHITE);
            let mut description_lines = [String::new(), String::new()];
            for word in offer.item.description().split_whitespace() {
                let candidate = if description_lines[0].is_empty() {
                    word.to_string()
                } else {
                    format!("{} {}", description_lines[0], word)
                };
                if mq::measure_text(&candidate, None, 13, 1.0).width <= card_width - 28.0 {
                    description_lines[0] = candidate;
                } else {
                    if !description_lines[1].is_empty() {
                        description_lines[1].push(' ');
                    }
                    description_lines[1].push_str(word);
                }
            }
            mq::draw_text(
                &description_lines[0],
                x + 14.0,
                y + 76.0,
                13.0,
                mq::Color::new(0.72, 0.78, 0.88, 1.0),
            );
            mq::draw_text(
                &description_lines[1],
                x + 14.0,
                y + 94.0,
                13.0,
                mq::Color::new(0.72, 0.78, 0.88, 1.0),
            );
            mq::draw_text(
                format!("{} золота", offer.price),
                x + 14.0,
                y + 142.0,
                19.0,
                color(COLOR_COIN),
            );
            mq::draw_text("нажмите для покупки", x + 14.0, y + 174.0, 13.0, accent);
        }
        text_center(
            &format!(
                "R - обновить товары ({} золота) | S - начать следующую волну",
                shop.reroll_cost(game.stats.reroll_discount)
            ),
            y + card_height + 52.0,
            18.0,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
            screen,
        );
    }
}

fn draw_level_up(game: &Game, choices: &[Choice], screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );
    text_center("НОВЫЙ УРОВЕНЬ", screen.y * 0.24, 52.0, mq::WHITE, screen);
    text_center(
        &format!(
            "уровень {} | рероллы {} | R - реролл | S - пропуск (+15 золота)",
            game.level, game.rerolls
        ),
        screen.y * 0.24 + 30.0,
        18.0,
        mq::Color::new(0.60, 0.68, 0.78, 1.0),
        screen,
    );

    let card_width = 280.0;
    let card_height = 170.0;
    let gap = 24.0;
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let card_y = screen.y * 0.36;

    for (index, choice) in choices.iter().enumerate() {
        let x = start_x + index as f32 * (card_width + gap);
        let accent = match choice {
            Choice::Evolve(_) | Choice::EvolveAlt(_) => mq::Color::new(0.98, 0.85, 0.30, 1.0),
            Choice::Weapon(kind) => color(kind.color()),
            Choice::Passive(_) => mq::Color::new(0.30, 0.85, 0.80, 1.0),
            Choice::Gold(_) => color(COLOR_COIN),
            Choice::Relic(kind) => color(kind.color()),
            Choice::Gear(_, tier) => match ItemRarity::from_tier(*tier) {
                ItemRarity::Common => mq::Color::new(0.30, 0.92, 0.72, 1.0),
                ItemRarity::Rare => mq::Color::new(0.25, 0.62, 1.0, 1.0),
                ItemRarity::Epic => mq::Color::new(0.72, 0.38, 1.0, 1.0),
                ItemRarity::Legendary => mq::Color::new(1.0, 0.72, 0.18, 1.0),
            },
        };
        mq::draw_rectangle(
            x,
            card_y,
            card_width,
            card_height,
            mq::Color::new(0.09, 0.12, 0.18, 1.0),
        );
        mq::draw_rectangle_lines(x, card_y, card_width, card_height, 2.5, accent);
        mq::draw_text(
            format!("{}", index + 1),
            x + 16.0,
            card_y + 38.0,
            28.0,
            accent,
        );
        mq::draw_text(choice.title(), x + 50.0, card_y + 36.0, 22.0, mq::WHITE);
        mq::draw_text(
            choice.description(),
            x + 16.0,
            card_y + 84.0,
            17.0,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
        );
        mq::draw_text(
            "нажмите, чтобы взять",
            x + 16.0,
            card_y + card_height - 18.0,
            15.0,
            mq::Color::new(0.45, 0.52, 0.62, 1.0),
        );
    }
}

fn draw_end_screen(game: &Game, victory: bool, screen: mq::Vec2) {
    let tint = if victory {
        mq::Color::new(0.03, 0.10, 0.06, 0.82)
    } else {
        mq::Color::new(0.10, 0.02, 0.03, 0.82)
    };
    mq::draw_rectangle(0.0, 0.0, screen.x, screen.y, tint);
    let title = if victory {
        "ПОБЕДА"
    } else {
        "ИГРА ОКОНЧЕНА"
    };
    text_center(title, screen.y * 0.38, 56.0, mq::WHITE, screen);
    let progress = if game.endless {
        format!("волна {} (бесконечно)", game.wave)
    } else {
        format!("волна {} / {}", game.wave, WAVES_TO_WIN)
    };
    text_center(
        &format!(
            "{} | убийств {} | {:.0} с | уровень {}",
            progress, game.kills, game.elapsed, game.level
        ),
        screen.y * 0.38 + 50.0,
        23.0,
        mq::Color::new(0.85, 0.88, 0.95, 1.0),
        screen,
    );
    text_center(
        &format!("золота заработано: {}", game.gold_earned()),
        screen.y * 0.38 + 88.0,
        25.0,
        color(COLOR_COIN),
        screen,
    );
    text_center(
        &format!(
            "урон нанесён: {:.0} | получено: {:.0} | собрано золота: {}",
            game.damage_dealt, game.damage_taken, game.gold_collected
        ),
        screen.y * 0.38 + 116.0,
        16.0,
        mq::Color::new(0.66, 0.72, 0.82, 1.0),
        screen,
    );
    let dps = if game.elapsed > 0.1 {
        game.damage_dealt / game.elapsed as f64
    } else {
        0.0
    };
    text_center(
        &format!(
            "DPS: {:.0} | потрачено в магазинах: {}",
            dps, game.gold_spent
        ),
        screen.y * 0.38 + 136.0,
        16.0,
        mq::Color::new(0.72, 0.80, 0.66, 1.0),
        screen,
    );
    let (menu, profile, again) = end_action_rects(screen);
    let accent = mq::Color::new(0.35, 0.92, 0.82, 1.0);
    draw_action_button(menu, "В МЕНЮ", accent, false);
    draw_action_button(profile, "В ПРОФИЛЬ", accent, false);
    draw_action_button(
        again,
        "ЕЩЁ РАЗ",
        mq::Color::new(1.0, 0.78, 0.35, 1.0),
        false,
    );
    text_center(
        "R — в меню | P — в профиль | ENTER — ещё раз | C — бесконечный режим",
        screen.y * 0.38 + 258.0,
        14.0,
        mq::Color::new(0.66, 0.72, 0.80, 1.0),
        screen,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_edges_accumulates_single_frame_presses() {
        let first = InputState {
            ability: true,
            ..InputState::default()
        };
        let pending = merge_edges(InputState::default(), &first);
        assert!(pending.ability);

        let second = InputState {
            toggle_pause: true,
            ..InputState::default()
        };
        let pending = merge_edges(pending, &second);
        assert!(pending.ability && pending.toggle_pause);

        let third = InputState {
            ability: true,
            ..InputState::default()
        };
        let pending = merge_edges(pending, &third);
        assert!(pending.ability && pending.toggle_pause);
    }

    #[test]
    fn merge_edges_keeps_upgrade_choice() {
        let input = InputState {
            choose_upgrade: Some(2),
            ..InputState::default()
        };
        let pending = merge_edges(InputState::default(), &input);
        assert_eq!(pending.choose_upgrade, Some(2));
        let pending = merge_edges(pending, &InputState::default());
        assert_eq!(pending.choose_upgrade, Some(2));
    }
}

```

---

## `src/math.rs`

```rust
//! Small vector, colour and shape types used by the simulation.
//!
//! Deliberately independent from the renderer: the game rules only need
//! arithmetic, so tests do not open a window.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

/// 2D vector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }

    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn len_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    /// Unit vector; zero input stays zero (no NaN).
    pub fn normalized(self) -> Vec2 {
        let len = self.len();
        if len > 1e-6 {
            Vec2::new(self.x / len, self.y / len)
        } else {
            Vec2::ZERO
        }
    }

    /// Clamp the vector length to `max`.
    pub fn clamped(self, max: f32) -> Vec2 {
        let len = self.len();
        if len > max && len > 1e-6 {
            self * (max / len)
        } else {
            self
        }
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn dist(self, other: Vec2) -> f32 {
        (self - other).len()
    }

    pub fn dist_sq(self, other: Vec2) -> f32 {
        (self - other).len_sq()
    }

    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }

    pub fn from_angle(angle: f32) -> Vec2 {
        Vec2::new(angle.cos(), angle.sin())
    }

    pub fn rotated(self, angle: f32) -> Vec2 {
        let (sin, cos) = angle.sin_cos();
        Vec2::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    pub fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }

    pub fn lerp(self, other: Vec2, t: f32) -> Vec2 {
        Vec2::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

impl Div<f32> for Vec2 {
    type Output = Vec2;
    fn div(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x / rhs, self.y / rhs)
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl MulAssign<f32> for Vec2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Straight RGBA colour, renderer-agnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
        Rgba { r, g, b, a: 255 }
    }

    pub fn with_alpha(self, a: u8) -> Rgba {
        Rgba { a, ..self }
    }
}

/// Circle useful for overlap tests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: Vec2, radius: f32) -> Circle {
        Circle { center, radius }
    }

    pub fn overlaps(&self, other: &Circle) -> bool {
        let radii = self.radius + other.radius;
        self.center.dist_sq(other.center) <= radii * radii
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        self.center.dist_sq(point) <= self.radius * self.radius
    }
}

/// Axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    pub fn from_center(center: Vec2, half_size: Vec2) -> Rect {
        Rect {
            min: center - half_size,
            max: center + half_size,
        }
    }

    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }

    /// Keep a point inside the rectangle, leaving `margin` to the edges.
    pub fn clamp_point(&self, point: Vec2, margin: f32) -> Vec2 {
        Vec2::new(
            clamp(point.x, self.min.x + margin, self.max.x - margin),
            clamp(point.y, self.min.y + margin, self.max.y - margin),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_arithmetic() {
        let a = Vec2::new(3.0, 4.0);
        assert_eq!(a.len(), 5.0);
        assert_eq!(a.normalized(), Vec2::new(0.6, 0.8));
        assert_eq!((a + a), Vec2::new(6.0, 8.0));
        assert_eq!((a - a), Vec2::ZERO);
        assert_eq!(a * 2.0, Vec2::new(6.0, 8.0));
        assert_eq!(a.dot(a), 25.0);
    }

    #[test]
    fn zero_vector_normalizes_without_nan() {
        let n = Vec2::ZERO.normalized();
        assert!(n.x.is_finite() && n.y.is_finite());
        assert_eq!(n, Vec2::ZERO);
    }

    #[test]
    fn rotation_and_clamp() {
        let rotated = Vec2::new(1.0, 0.0).rotated(std::f32::consts::FRAC_PI_2);
        assert!((rotated.x - 0.0).abs() < 1e-6);
        assert!((rotated.y - 1.0).abs() < 1e-6);

        let clamped = Vec2::new(10.0, 0.0).clamped(4.0);
        assert!((clamped.len() - 4.0).abs() < 1e-5);
        assert_eq!(Vec2::new(1.0, -1.0).clamped(100.0), Vec2::new(1.0, -1.0));
    }

    #[test]
    fn circle_overlap() {
        let a = Circle::new(Vec2::new(0.0, 0.0), 5.0);
        let b = Circle::new(Vec2::new(8.0, 0.0), 4.0);
        assert!(a.overlaps(&b));
        assert!(!a.overlaps(&Circle::new(Vec2::new(20.0, 0.0), 4.0)));
        assert!(a.contains_point(Vec2::new(3.0, 3.0)));
        assert!(!a.contains_point(Vec2::new(5.0, 5.0)));
    }

    #[test]
    fn rect_clamps_point() {
        let rect = Rect::from_center(Vec2::ZERO, Vec2::new(100.0, 50.0));
        assert!(rect.contains_point(Vec2::new(0.0, 0.0)));
        assert!(!rect.contains_point(Vec2::new(101.0, 0.0)));
        assert_eq!(
            rect.clamp_point(Vec2::new(200.0, 0.0), 10.0),
            Vec2::new(90.0, 0.0)
        );
    }
}

```

---

## `src/menu.rs`

```rust
//! Навигация главного меню: чистые функции, которые можно тестировать без окна.

/// Пункты главного меню входа.
pub const MAIN_MENU_OPTIONS: [&str; 4] = ["ИГРАТЬ", "ПРОФИЛЬ", "МАСТЕРСКАЯ", "ВЫХОД"];

/// Переместить выделение по кругу.
pub fn step_selection(current: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let len = len as isize;
    let mut next = (current as isize + delta) % len;
    if next < 0 {
        next += len;
    }
    next as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_wraps_around_both_directions() {
        assert_eq!(step_selection(0, 1, 4), 1);
        assert_eq!(step_selection(3, 1, 4), 0);
        assert_eq!(step_selection(0, -1, 4), 3);
        assert_eq!(step_selection(2, -3, 4), 3);
        assert_eq!(step_selection(5, 0, 4), 1);
        assert_eq!(step_selection(0, 1, 0), 0);
    }

    #[test]
    fn main_menu_has_entry_profile_and_exit() {
        assert_eq!(MAIN_MENU_OPTIONS.len(), 4);
        assert_eq!(MAIN_MENU_OPTIONS[0], "ИГРАТЬ");
        assert!(MAIN_MENU_OPTIONS.contains(&"ПРОФИЛЬ"));
        assert!(MAIN_MENU_OPTIONS.contains(&"ВЫХОД"));
    }
}

```

---

## `src/meta.rs`

```rust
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
}

impl Achievement {
    pub const ALL: [Achievement; 14] = [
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
    pub achievements: [bool; 14],
    /// Звук выключен игроком.
    pub muted: bool,
    /// Permanent trophies from the two hidden bosses (bits 0 and 1).
    pub secret_boss_mask: u8,
    /// Постоянное мастерство оружия (0..WEAPON_MAX_LEVEL).
    pub weapon_levels: [u8; 8],
}

/// Максимальный постоянный уровень мастерства оружия.
pub const WEAPON_MAX_LEVEL: u8 = 5;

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
    pub fn weapon_upgrade_cost(&self, kind: WeaponKind) -> Option<u64> {
        let level = self.weapon_level(kind);
        if level >= WEAPON_MAX_LEVEL {
            None
        } else {
            Some(120 + level as u64 * 180)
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
                other => {
                    if let Some(index) = other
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
}

```

---

## `src/momentum.rs`

```rust
//! Kill-chain momentum: rewards clean combat without permanent progression or save changes.

#[derive(Debug, Clone)]
pub struct KillMomentum {
    pub streak: u32,
    pub best_streak: u32,
    pub grace: f32,
    pub overdrive: f32,
    pub tier: u8,
}

impl Default for KillMomentum {
    fn default() -> Self {
        Self {
            streak: 0,
            best_streak: 0,
            grace: 0.0,
            overdrive: 0.0,
            tier: 0,
        }
    }
}

impl KillMomentum {
    pub fn update(&mut self, dt: f32) {
        self.grace = (self.grace - dt).max(0.0);
        self.overdrive = (self.overdrive - dt).max(0.0);
        if self.grace <= 0.0 {
            self.streak = 0;
        }
        if self.overdrive <= 0.0 {
            self.tier = 0;
        }
    }

    /// Returns true only when a new overdrive tier is reached.
    pub fn on_kill(&mut self) -> bool {
        self.streak = self.streak.saturating_add(1);
        self.best_streak = self.best_streak.max(self.streak);
        self.grace = 4.5;
        let next_tier = if self.streak >= 35 {
            4
        } else if self.streak >= 20 {
            3
        } else if self.streak >= 10 {
            2
        } else if self.streak >= 5 {
            1
        } else {
            0
        };
        if next_tier > self.tier {
            self.tier = next_tier;
            self.overdrive = match self.tier {
                1 => 5.0,
                2 => 7.0,
                3 => 9.0,
                _ => 12.0,
            };
            true
        } else {
            false
        }
    }

    pub fn damage_multiplier(&self) -> f32 {
        if self.overdrive <= 0.0 {
            return 1.0;
        }
        match self.tier {
            1 => 1.08,
            2 => 1.12,
            3 => 1.16,
            _ => 1.20,
        }
    }

    pub fn cooldown_multiplier(&self) -> f32 {
        if self.overdrive <= 0.0 {
            return 1.0;
        }
        match self.tier {
            1 => 0.97,
            2 => 0.93,
            3 => 0.90,
            _ => 0.86,
        }
    }

    pub fn label(&self) -> Option<&'static str> {
        if self.overdrive <= 0.0 {
            return None;
        }
        Some(match self.tier {
            1 => "РАЗГОН",
            2 => "НАТИСК",
            3 => "ЯРОСТЬ",
            _ => "КАТАКЛИЗМ",
        })
    }

    pub fn progress_to_next(&self) -> u32 {
        match self.streak {
            0..=4 => 5 - self.streak,
            5..=9 => 10 - self.streak,
            10..=19 => 20 - self.streak,
            20..=34 => 35 - self.streak,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_kills_trigger_first_overdrive() {
        let mut momentum = KillMomentum::default();
        for _ in 0..4 {
            assert!(!momentum.on_kill());
        }
        assert!(momentum.on_kill());
        assert_eq!(momentum.damage_multiplier(), 1.08);
    }

    #[test]
    fn chain_expires_after_grace_period() {
        let mut momentum = KillMomentum::default();
        for _ in 0..10 {
            momentum.on_kill();
        }
        momentum.update(5.0);
        assert_eq!(momentum.streak, 0);
        assert_eq!(momentum.overdrive, 2.0);
    }
}

```

---

## `src/particles.rs`

```rust
//! Particle bursts for hits, deaths and pickups.

use crate::math::{Rgba, Vec2};
use crate::rng::Rng;

/// One radial burst: how many, how fast, how big, how long, in which colours.
#[derive(Debug, Clone, Copy)]
pub struct Burst<'a> {
    pub count: usize,
    pub speed: f32,
    pub size: f32,
    pub life: f32,
    pub colors: &'a [Rgba],
}

impl<'a> Burst<'a> {
    pub fn new(count: usize, speed: f32, size: f32, life: f32, colors: &'a [Rgba]) -> Burst<'a> {
        Burst {
            count,
            speed,
            size,
            life,
            colors,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Rgba,
    pub drag: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Particles {
    pub list: Vec<Particle>,
    pub max: usize,
}

impl Particles {
    pub fn new(max: usize) -> Particles {
        Particles {
            list: Vec::new(),
            max: max.max(1),
        }
    }

    /// Spawn a radial burst; silently stops when the particle budget is full.
    pub fn spawn_burst(&mut self, pos: Vec2, burst: Burst<'_>, rng: &mut Rng) {
        for _ in 0..burst.count {
            if self.list.len() >= self.max {
                break;
            }
            let angle = rng.range_f32(0.0, std::f32::consts::TAU);
            let speed = rng.range_f32(burst.speed * 0.25, burst.speed);
            let life = rng.range_f32(burst.life * 0.5, burst.life);
            let color = rng
                .pick(burst.colors)
                .copied()
                .unwrap_or(Rgba::rgb(255, 255, 255));
            self.list.push(Particle {
                pos,
                vel: Vec2::from_angle(angle) * speed,
                life,
                max_life: life,
                size: burst.size * rng.range_f32(0.6, 1.4),
                color,
                drag: 2.2,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for particle in &mut self.list {
            particle.life -= dt;
            if particle.life > 0.0 {
                particle.pos += particle.vel * dt;
                let damping = (1.0 - particle.drag * dt).max(0.0);
                particle.vel *= damping;
            }
        }
        self.list.retain(|particle| particle.life > 0.0);
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_respects_budget() {
        let mut rng = Rng::new(5);
        let mut particles = Particles::new(10);
        particles.spawn_burst(
            Vec2::ZERO,
            Burst::new(100, 200.0, 3.0, 0.5, &[Rgba::rgb(255, 0, 0)]),
            &mut rng,
        );
        assert_eq!(particles.len(), 10);
    }

    #[test]
    fn particles_die_after_their_lifetime() {
        let mut rng = Rng::new(11);
        let mut particles = Particles::new(32);
        particles.spawn_burst(
            Vec2::ZERO,
            Burst::new(8, 100.0, 2.0, 0.2, &[Rgba::rgb(0, 255, 0)]),
            &mut rng,
        );
        assert_eq!(particles.len(), 8);
        particles.update(0.1);
        assert_eq!(particles.len(), 8);
        assert!(particles.list.iter().all(|particle| particle.life > 0.0));
        particles.update(0.2);
        assert!(particles.is_empty());
    }
}

```

---

## `src/profile.rs`

```rust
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
        assert_eq!(summary.achievement_percent(), 14);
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

```

---

## `src/relics.rs`

```rust
//! Run-only relics: rare one-time picks with meaningful trade-offs.
use crate::game::Stats;
use crate::math::Rgba;

/// A relic can be selected once per run. Three slots keep choices meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicKind {
    EmberCore,
    BastionSigil,
    ChronoGear,
    BloodChalice,
    HuntersLens,
    WindFeather,
    FortuneDie,
    CollectorsBell,
    TitanHeart,
    VoidPrism,
    GoldScarab,
    EchoCrown,
    LeviathanScale,
    PhoenixAsh,
    RiftCompass,
    BloodMoonIdol,
}
impl RelicKind {
    pub const ALL: [RelicKind; 16] = [
        Self::EmberCore,
        Self::BastionSigil,
        Self::ChronoGear,
        Self::BloodChalice,
        Self::HuntersLens,
        Self::WindFeather,
        Self::FortuneDie,
        Self::CollectorsBell,
        Self::TitanHeart,
        Self::VoidPrism,
        Self::GoldScarab,
        Self::EchoCrown,
        Self::LeviathanScale,
        Self::PhoenixAsh,
        Self::RiftCompass,
        Self::BloodMoonIdol,
    ];
    pub const MAX_SLOTS: usize = 3;
    pub fn name(self) -> &'static str {
        match self {
            Self::EmberCore => "Угольное сердце",
            Self::BastionSigil => "Печать бастиона",
            Self::ChronoGear => "Шестерня времени",
            Self::BloodChalice => "Кровавый кубок",
            Self::HuntersLens => "Линза охотника",
            Self::WindFeather => "Перо ветра",
            Self::FortuneDie => "Кость фортуны",
            Self::CollectorsBell => "Колокол сборщика",
            Self::TitanHeart => "Сердце титана",
            Self::VoidPrism => "Призма пустоты",
            Self::GoldScarab => "Золотой скарабей",
            Self::EchoCrown => "Корона эха",
            Self::LeviathanScale => "Чешуя левиафана",
            Self::PhoenixAsh => "Пепел феникса",
            Self::RiftCompass => "Компас разлома",
            Self::BloodMoonIdol => "Идол кровавой луны",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::EmberCore => "+14% мощи, но -8% максимального HP",
            Self::BastionSigil => "+2 брони, но -10% скорости",
            Self::ChronoGear => "-9% перезарядки, но -10% жадности",
            Self::BloodChalice => "+0.8 HP/с, но -10 максимального HP",
            Self::HuntersLens => "+8% крит. шанса, но -15% магнита",
            Self::WindFeather => "+28 скорости, но -1 брони",
            Self::FortuneDie => "+18% удачи, но -6% мощи",
            Self::CollectorsBell => "+35% магнита и +10% жадности, но +6% перезарядки",
            Self::TitanHeart => "+28 максимального HP, но -12 скорости",
            Self::VoidPrism => "+18% площади, но +8% перезарядки",
            Self::GoldScarab => "+28% жадности, но -8% мощи",
            Self::EchoCrown => "+5% мощи, +5% крит. шанса и +8% удачи",
            Self::LeviathanScale => "+24 максимального HP и +1 броня, но -8% скорости",
            Self::PhoenixAsh => "+1 HP/с и +12% мощи, но -12 максимального HP",
            Self::RiftCompass => "+16% площади и +12% магнита, но +6% перезарядки",
            Self::BloodMoonIdol => "+12% крит. шанса и +14% скорости, но -10% жадности",
        }
    }
    pub fn color(self) -> Rgba {
        match self {
            Self::EmberCore | Self::BloodChalice => Rgba::rgb(248, 113, 113),
            Self::BastionSigil | Self::TitanHeart => Rgba::rgb(148, 163, 184),
            Self::ChronoGear | Self::VoidPrism => Rgba::rgb(167, 139, 250),
            Self::HuntersLens | Self::WindFeather => Rgba::rgb(96, 165, 250),
            Self::FortuneDie | Self::GoldScarab => Rgba::rgb(250, 204, 21),
            Self::CollectorsBell | Self::EchoCrown | Self::PhoenixAsh => Rgba::rgb(74, 222, 128),
            Self::LeviathanScale => Rgba::rgb(34, 211, 238),
            Self::RiftCompass => Rgba::rgb(129, 140, 248),
            Self::BloodMoonIdol => Rgba::rgb(244, 63, 94),
        }
    }
    /// Apply a relic after character, meta, passive and synergy bonuses.
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::EmberCore => {
                stats.might += 0.14;
                stats.max_hp *= 0.92;
            }
            Self::BastionSigil => {
                stats.armor += 2.0;
                stats.move_speed *= 0.90;
            }
            Self::ChronoGear => {
                stats.cooldown = (stats.cooldown - 0.09).max(0.42);
                stats.greed *= 0.90;
            }
            Self::BloodChalice => {
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::HuntersLens => {
                stats.crit_chance += 0.08;
                stats.magnet *= 0.85;
            }
            Self::WindFeather => {
                stats.move_speed += 28.0;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::FortuneDie => {
                stats.luck += 0.18;
                stats.might = (stats.might - 0.06).max(0.5);
            }
            Self::CollectorsBell => {
                stats.magnet += 0.35;
                stats.greed += 0.10;
                stats.cooldown += 0.06;
            }
            Self::TitanHeart => {
                stats.max_hp += 28.0;
                stats.move_speed = (stats.move_speed - 12.0).max(80.0);
            }
            Self::VoidPrism => {
                stats.area += 0.18;
                stats.cooldown += 0.08;
            }
            Self::GoldScarab => {
                stats.greed += 0.28;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::EchoCrown => {
                stats.might += 0.05;
                stats.crit_chance += 0.05;
                stats.luck += 0.08;
            }
            Self::LeviathanScale => {
                stats.max_hp += 24.0;
                stats.armor += 1.0;
                stats.move_speed *= 0.92;
            }
            Self::PhoenixAsh => {
                stats.regen += 1.0;
                stats.might += 0.12;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::RiftCompass => {
                stats.area += 0.16;
                stats.magnet += 0.12;
                stats.cooldown += 0.06;
            }
            Self::BloodMoonIdol => {
                stats.crit_chance += 0.12;
                stats.move_speed += 14.0;
                stats.greed *= 0.90;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relic_catalog_has_sixteen_unique_choices() {
        for (index, relic) in RelicKind::ALL.iter().enumerate() {
            assert!(!RelicKind::ALL[index + 1..].contains(relic));
        }
        assert_eq!(RelicKind::ALL.len(), 16);
    }
    #[test]
    fn relics_have_names_and_descriptions() {
        for relic in RelicKind::ALL {
            assert!(!relic.name().is_empty());
            assert!(!relic.description().is_empty());
        }
    }
    #[test]
    fn offensive_relic_has_a_real_tradeoff() {
        let mut stats = Stats::default();
        RelicKind::EmberCore.apply(&mut stats);
        assert!(stats.might > 1.0);
        assert!(stats.max_hp < 100.0);
    }
    #[test]
    fn defensive_relic_changes_survivability() {
        let mut stats = Stats::default();
        RelicKind::BastionSigil.apply(&mut stats);
        assert_eq!(stats.armor, 2.0);
        assert!(stats.move_speed < 230.0);
    }
}

#[cfg(test)]
mod ascension_tests {
    use super::*;

    #[test]
    fn new_relics_apply_distinct_tradeoffs() {
        let base = Stats::default();
        let mut leviathan = base.clone();
        RelicKind::LeviathanScale.apply(&mut leviathan);
        assert!(leviathan.max_hp > base.max_hp && leviathan.armor > base.armor);
        assert!(leviathan.move_speed < base.move_speed);

        let mut phoenix = base.clone();
        RelicKind::PhoenixAsh.apply(&mut phoenix);
        assert!(phoenix.regen > base.regen && phoenix.might > base.might);
        assert!(phoenix.max_hp < base.max_hp);

        let mut compass = base.clone();
        RelicKind::RiftCompass.apply(&mut compass);
        assert!(compass.area > base.area && compass.magnet > base.magnet);
        assert!(compass.cooldown > base.cooldown);

        let mut idol = base.clone();
        RelicKind::BloodMoonIdol.apply(&mut idol);
        assert!(idol.crit_chance > base.crit_chance && idol.move_speed > base.move_speed);
        assert!(idol.greed < base.greed);
    }
}

```

---

## `src/rng.rs`

```rust
//! Deterministic RNG: the whole run can be reproduced from one seed.
//!
//! Implementing xorshift64* ourselves keeps the game dependency-free and makes
//! tests reproducible.

#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// Current internal state for deterministic run checkpoints.
    pub fn state(&self) -> u64 {
        self.state
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `[0, 1)`.
    pub fn next_f32(&mut self) -> f32 {
        // Use the top 24 bits so every value is exactly representable.
        ((self.next_u64() >> 40) as f32) / (1u32 << 24) as f32
    }

    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }

    /// Uniform integer in `[0, upper)`.
    pub fn range_usize(&mut self, upper: usize) -> usize {
        if upper == 0 {
            return 0;
        }
        (self.next_u64() % upper as u64) as usize
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.next_f32() < probability
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            items.get(self.range_usize(items.len()))
        }
    }

    /// Fisher-Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            let other = self.range_usize(index + 1);
            items.swap(index, other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..32 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn zero_seed_is_usable() {
        let mut rng = Rng::new(0);
        let first = rng.next_u64();
        let second = rng.next_u64();
        assert_ne!(first, 0);
        assert_ne!(first, second);
    }

    #[test]
    fn floats_stay_in_unit_interval() {
        let mut rng = Rng::new(7);
        for _ in 0..10_000 {
            let value = rng.next_f32();
            assert!((0.0..1.0).contains(&value), "{value}");
        }
        for _ in 0..1_000 {
            let value = rng.range_f32(-5.0, 5.0);
            assert!((-5.0..5.0).contains(&value), "{value}");
        }
    }

    #[test]
    fn shuffle_is_a_permutation() {
        let mut rng = Rng::new(3);
        let mut values: Vec<u32> = (0..50).collect();
        rng.shuffle(&mut values);
        values.sort_unstable();
        assert_eq!(values, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn pick_returns_none_for_empty_slice() {
        let mut rng = Rng::new(1);
        assert!(rng.pick::<u32>(&[]).is_none());
        assert_eq!(*rng.pick(&[9]).unwrap(), 9);
    }
}

```

---

## `src/run_save.rs`

```rust
//! Versioned run checkpoint format. Checkpoints are written only at safe wave intermissions.
use std::fs;
use std::path::Path;

use crate::characters::CharacterKind;
use crate::contracts::{ContractKind, RunContract};
use crate::game::{Difficulty, Game, PassiveKind, Pickup, PickupKind, State, WeaponKind};
use crate::gear::GearKind;
use crate::math::Vec2;
use crate::meta::MetaProgress;
use crate::momentum::KillMomentum;
use crate::relics::RelicKind;
use crate::rng::Rng;
use crate::shop::{IntermissionShop, ShopItem, ShopOffer};

pub const RUN_SAVE_VERSION: u32 = 5;

#[derive(Debug, Clone, PartialEq)]
pub struct RunCheckpoint {
    pub version: u32,
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    /// Internal deterministic RNG state, not the original seed.
    pub seed: u64,
    pub wave: u32,
    pub wave_timer: f32,
    pub elite_timer: f32,
    pub endless: bool,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub player_x: f32,
    pub player_y: f32,
    pub elapsed: f32,
    pub kills: u32,
    pub elite_kills: u32,
    pub boss_kills: u32,
    pub secret_room_progress: u32,
    pub secret_room_completed: bool,
    pub secret_room_active: bool,
    pub secret_boss_mask: u8,
    pub damage_dealt: f64,
    pub damage_taken: f64,
    pub xp_collected: f64,
    pub rerolls: u32,
    pub earned_gold: u64,
    pub gold_collected: u64,
    pub gold_spent: u64,
    pub ability_cooldown: f32,
    pub weapons: Vec<(WeaponKind, u32, bool, bool)>,
    pub passives: Vec<(PassiveKind, u32)>,
    pub relics: Vec<RelicKind>,
    pub gear: Vec<(GearKind, u8)>,
    pub shop_might_bonus: f32,
    pub shop_magnet_bonus: f32,
    pub shop_max_hp_bonus: f32,
    pub contract_kind: ContractKind,
    pub contract_progress: f32,
    pub contract_target: f32,
    pub contract_reward: u64,
    pub contract_completed: bool,
    pub momentum_streak: u32,
    pub momentum_best_streak: u32,
    pub momentum_grace: f32,
    pub momentum_overdrive: f32,
    pub momentum_tier: u8,
    pub pickups: Vec<(f32, f32, u8, f32)>,
    pub shop_offers: Vec<(usize, u32)>,
    pub shop_rerolls: u32,
}

impl RunCheckpoint {
    pub fn capture(game: &Game) -> Self {
        Self {
            version: RUN_SAVE_VERSION,
            character: game.character,
            difficulty: game.difficulty,
            seed: game.rng.state(),
            wave: game.wave,
            wave_timer: game.wave_timer,
            elite_timer: game.elite_timer,
            endless: game.endless,
            level: game.level,
            xp: game.xp,
            xp_next: game.xp_next,
            hp: game.player.hp,
            max_hp: game.player.max_hp,
            player_x: game.player.pos.x,
            player_y: game.player.pos.y,
            elapsed: game.elapsed,
            kills: game.kills,
            elite_kills: game.elite_kills,
            boss_kills: game.boss_kills,
            secret_room_progress: game.secret_room.progress,
            secret_room_completed: game.secret_room.completed,
            secret_room_active: game.secret_room.active,
            secret_boss_mask: game.secret_boss_mask,
            damage_dealt: game.damage_dealt,
            damage_taken: game.damage_taken,
            xp_collected: game.xp_collected,
            rerolls: game.rerolls,
            earned_gold: game.earned_gold,
            gold_collected: game.gold_collected,
            gold_spent: game.gold_spent,
            ability_cooldown: game.ability_cooldown,
            weapons: game
                .weapons
                .iter()
                .map(|w| (w.kind, w.level, w.evolved, w.evolved_alt))
                .collect(),
            passives: game.passives.iter().map(|p| (p.kind, p.level)).collect(),
            relics: game.relics.clone(),
            gear: game
                .gear
                .iter()
                .enumerate()
                .map(|(index, kind)| (*kind, *game.gear_quality.get(index).unwrap_or(&0)))
                .collect(),
            shop_might_bonus: game.shop_might_bonus,
            shop_magnet_bonus: game.shop_magnet_bonus,
            shop_max_hp_bonus: game.shop_max_hp_bonus,
            contract_kind: game.contract.kind,
            contract_progress: game.contract.progress,
            contract_target: game.contract.target,
            contract_reward: game.contract.reward,
            contract_completed: game.contract.completed,
            momentum_streak: game.momentum.streak,
            momentum_best_streak: game.momentum.best_streak,
            momentum_grace: game.momentum.grace,
            momentum_overdrive: game.momentum.overdrive,
            momentum_tier: game.momentum.tier,
            shop_offers: game
                .shop
                .as_ref()
                .map(|shop| {
                    shop.offers
                        .iter()
                        .map(|offer| {
                            (
                                ShopItem::CATALOG
                                    .iter()
                                    .position(|item| *item == offer.item)
                                    .unwrap_or(0),
                                offer.price,
                            )
                        })
                        .collect()
                })
                .unwrap_or_default(),
            shop_rerolls: game.shop.as_ref().map(|shop| shop.rerolls).unwrap_or(0),
            pickups: game
                .pickups
                .iter()
                .map(|pickup| {
                    let (kind, value) = match pickup.kind {
                        PickupKind::Gem { value } => (0, value),
                        PickupKind::Coin { gold } => (1, gold as f32),
                        PickupKind::Medkit { heal } => (2, heal),
                        PickupKind::Magnet => (3, 0.0),
                        PickupKind::Bomb => (4, 0.0),
                        PickupKind::Chest => (5, 0.0),
                    };
                    (pickup.pos.x, pickup.pos.y, kind, value)
                })
                .collect(),
        }
    }

    /// Restore a checkpoint at a safe wave intermission. Combat entities are intentionally
    /// absent because checkpoints are only captured after the boss encounter is cleared.
    pub fn restore(&self, meta: &MetaProgress) -> Game {
        let mut game = Game::new_with_difficulty(self.character, meta, self.difficulty, self.seed);
        game.enemies.clear();
        game.bullets.clear();
        game.enemy_bullets.clear();
        game.hazards.clear();
        game.mines.clear();
        game.pickups = self
            .pickups
            .iter()
            .map(|(x, y, kind, value)| Pickup {
                pos: Vec2::new(*x, *y),
                kind: match *kind {
                    0 => PickupKind::Gem { value: *value },
                    1 => PickupKind::Coin {
                        gold: (*value).max(0.0) as u32,
                    },
                    2 => PickupKind::Medkit { heal: *value },
                    3 => PickupKind::Magnet,
                    4 => PickupKind::Bomb,
                    _ => PickupKind::Chest,
                },
                collected: false,
            })
            .collect();
        game.weapons = self
            .weapons
            .iter()
            .map(|(kind, level, evolved, evolved_alt)| {
                let mut weapon = crate::game::Weapon::new(*kind);
                weapon.level = (*level).clamp(1, WeaponKind::MAX_LEVEL);
                weapon.evolved = *evolved;
                weapon.evolved_alt = *evolved_alt;
                weapon
            })
            .collect();
        game.passives = self
            .passives
            .iter()
            .map(|(kind, level)| crate::game::Passive {
                kind: *kind,
                level: (*level).clamp(1, PassiveKind::MAX_LEVEL),
            })
            .collect();
        game.relics = self
            .relics
            .iter()
            .copied()
            .take(RelicKind::MAX_SLOTS)
            .collect();
        game.gear = self
            .gear
            .iter()
            .take(GearKind::MAX_SLOTS)
            .map(|(kind, _)| *kind)
            .collect();
        game.gear_quality = self
            .gear
            .iter()
            .take(GearKind::MAX_SLOTS)
            .map(|(_, quality)| (*quality).min(3))
            .collect();
        game.shop_might_bonus = self.shop_might_bonus;
        game.shop_magnet_bonus = self.shop_magnet_bonus;
        game.shop_max_hp_bonus = self.shop_max_hp_bonus;
        game.recompute_stats(meta);
        game.wave = self.wave.max(1);
        game.wave_timer = self.wave_timer.max(1.0);
        game.elite_timer = self.elite_timer.max(0.0);
        game.endless = self.endless;
        game.level = self.level.max(1);
        game.xp = self.xp.max(0.0);
        game.xp_next = self.xp_next.max(1.0);
        game.elapsed = self.elapsed.max(0.0);
        game.kills = self.kills;
        game.elite_kills = self.elite_kills;
        game.boss_kills = self.boss_kills;
        game.secret_room =
            crate::secret_rooms::SecretRoom::for_biome(crate::biomes::for_wave(game.wave).kind);
        game.secret_room.progress = self.secret_room_progress.min(game.secret_room.target);
        game.secret_room.completed = self.secret_room_completed;
        game.secret_room.active = self.secret_room_active;
        game.secret_boss_mask = self.secret_boss_mask & 0b11;
        game.damage_dealt = self.damage_dealt;
        game.damage_taken = self.damage_taken;
        game.xp_collected = self.xp_collected;
        game.rerolls = self.rerolls;
        game.contract = RunContract {
            kind: self.contract_kind,
            progress: self.contract_progress,
            target: self.contract_target,
            reward: self.contract_reward,
            completed: self.contract_completed,
        };
        game.momentum = KillMomentum {
            streak: self.momentum_streak,
            best_streak: self.momentum_best_streak,
            grace: self.momentum_grace,
            overdrive: self.momentum_overdrive,
            tier: self.momentum_tier,
        };
        game.earned_gold = self.earned_gold;
        game.gold_collected = self.gold_collected;
        game.gold_spent = self.gold_spent;
        game.ability_cooldown = self
            .ability_cooldown
            .clamp(0.0, crate::game::ABILITY_COOLDOWN);
        game.player.pos.x = self.player_x;
        game.player.pos.y = self.player_y;
        game.player.hp = self.hp.clamp(1.0, game.player.max_hp);
        game.rng = Rng::new(self.seed);
        let offers = self
            .shop_offers
            .iter()
            .filter_map(|(index, price)| {
                ShopItem::CATALOG
                    .get(*index)
                    .copied()
                    .map(|item| ShopOffer {
                        item,
                        price: *price,
                    })
            })
            .collect();
        game.shop = Some(IntermissionShop {
            offers,
            rerolls: self.shop_rerolls,
            wave: game.wave,
        });
        game.state = State::Shop;
        game
    }

    pub fn to_text(&self) -> String {
        let mut out = format!(
            "run_version={}\ncharacter={}\ndifficulty={}\nseed={}\nwave={}\nwave_timer={}\nlevel={}\nxp={}\nxp_next={}\nhp={}\nmax_hp={}\nplayer_x={}\nplayer_y={}\nelapsed={}\nkills={}\nearned_gold={}\ngold_collected={}\nshop_might_bonus={}\nshop_magnet_bonus={}\nshop_max_hp_bonus={}\n",
            RUN_SAVE_VERSION, self.character.index(), self.difficulty.index(), self.seed, self.wave,
            self.wave_timer, self.level, self.xp, self.xp_next, self.hp, self.max_hp,
            self.player_x, self.player_y, self.elapsed, self.kills, self.earned_gold,
            self.gold_collected, self.shop_might_bonus, self.shop_magnet_bonus, self.shop_max_hp_bonus
        );
        out.push_str(&format!("elite_kills={}\nboss_kills={}\nsecret_room_progress={}\nsecret_room_completed={}\nsecret_room_active={}\nsecret_boss_mask={}\ndamage_dealt={}\ndamage_taken={}\nxp_collected={}\nrerolls={}\ncontract_kind={}\ncontract_progress={}\ncontract_target={}\ncontract_reward={}\ncontract_completed={}\nmomentum_streak={}\nmomentum_best_streak={}\nmomentum_grace={}\nmomentum_overdrive={}\nmomentum_tier={}\n", self.elite_kills, self.boss_kills, self.secret_room_progress, u8::from(self.secret_room_completed), u8::from(self.secret_room_active), self.secret_boss_mask & 0b11, self.damage_dealt, self.damage_taken, self.xp_collected, self.rerolls, contract_index(self.contract_kind), self.contract_progress, self.contract_target, self.contract_reward, u8::from(self.contract_completed), self.momentum_streak, self.momentum_best_streak, self.momentum_grace, self.momentum_overdrive, self.momentum_tier));
        out.push_str(&format!(
            "elite_timer={}\nendless={}\ngold_spent={}\nability_cooldown={}\n",
            self.elite_timer,
            u8::from(self.endless),
            self.gold_spent,
            self.ability_cooldown
        ));
        for (kind, level, evolved, evolved_alt) in &self.weapons {
            out.push_str(&format!(
                "weapon={},{},{},{}\n",
                weapon_index(*kind),
                level,
                u8::from(*evolved),
                u8::from(*evolved_alt)
            ));
        }
        for (kind, level) in &self.passives {
            out.push_str(&format!("passive={},{}\n", passive_index(*kind), level));
        }
        out.push_str(&format!("shop_rerolls={}\n", self.shop_rerolls));
        for (index, price) in &self.shop_offers {
            out.push_str(&format!("shop_offer={},{}\n", index, price));
        }
        for relic in &self.relics {
            out.push_str(&format!("relic={}\n", relic_index(*relic)));
        }
        for (item, quality) in &self.gear {
            out.push_str(&format!("gear={},{}\n", item.index(), quality));
        }
        for (x, y, kind, value) in &self.pickups {
            out.push_str(&format!("pickup={},{},{},{}\n", x, y, kind, value));
        }
        out
    }

    pub fn from_text(text: &str) -> Result<Self, String> {
        let mut fields = std::collections::BTreeMap::new();
        let mut weapons = Vec::new();
        let mut passives = Vec::new();
        let mut relics = Vec::new();
        let mut gear = Vec::new();
        let mut pickups = Vec::new();
        let mut shop_offers = Vec::new();
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "weapon" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() >= 3 {
                            let index: usize = parts[0].parse().map_err(|_| "Оружие: индекс")?;
                            let kind = *WeaponKind::ALL
                                .get(index)
                                .ok_or("Оружие: неизвестный тип")?;
                            let level = parts[1].parse().map_err(|_| "Оружие: уровень")?;
                            let evolved = parts[2].parse::<u8>().unwrap_or(0) != 0;
                            let evolved_alt = parts
                                .get(3)
                                .and_then(|part| part.parse::<u8>().ok())
                                .unwrap_or(0)
                                != 0;
                            weapons.push((kind, level, evolved, evolved_alt));
                        }
                    }
                    "passive" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() >= 2 {
                            let index: usize = parts[0].parse().map_err(|_| "Пассивка: индекс")?;
                            let kind = *PassiveKind::ALL
                                .get(index)
                                .ok_or("Пассивка: неизвестный тип")?;
                            let level = parts[1].parse().map_err(|_| "Пассивка: уровень")?;
                            passives.push((kind, level));
                        }
                    }
                    "relic" => {
                        let index: usize = value.parse().map_err(|_| "Реликвия: индекс")?;
                        relics.push(
                            *RelicKind::ALL
                                .get(index)
                                .ok_or("Реликвия: неизвестный тип")?,
                        );
                    }
                    "gear" => {
                        let parts: Vec<_> = value.split(',').collect();
                        let index: usize = parts[0].parse().map_err(|_| "Экипировка: индекс")?;
                        let quality = parts
                            .get(1)
                            .and_then(|part| part.parse::<u8>().ok())
                            .unwrap_or(0)
                            .min(3);
                        gear.push((
                            GearKind::from_index(index).ok_or("Экипировка: неизвестный тип")?,
                            quality,
                        ));
                    }
                    "shop_offer" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() == 2 {
                            shop_offers.push((
                                parts[0].parse().map_err(|_| "Магазин: индекс")?,
                                parts[1].parse().map_err(|_| "Магазин: цена")?,
                            ));
                        }
                    }
                    "pickup" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() == 4 {
                            pickups.push((
                                parts[0].parse().map_err(|_| "Пикап: X")?,
                                parts[1].parse().map_err(|_| "Пикап: Y")?,
                                parts[2].parse().map_err(|_| "Пикап: тип")?,
                                parts[3].parse().map_err(|_| "Пикап: значение")?,
                            ));
                        }
                    }
                    _ => {
                        fields.insert(key, value);
                    }
                }
            }
        }
        let number = |key: &'static str| -> Result<f32, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Нет поля {key}"))?
                .parse()
                .map_err(|_| format!("Некорректное поле {key}"))
        };
        let float64 = |key: &'static str| -> Result<f64, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Нет поля {key}"))?
                .parse()
                .map_err(|_| format!("Некорректное поле {key}"))
        };
        let int = |key: &'static str| -> Result<u64, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Нет поля {key}"))?
                .parse()
                .map_err(|_| format!("Некорректное поле {key}"))
        };
        let optional_int = |key: &'static str| -> u64 {
            fields.get(key).and_then(|v| v.parse().ok()).unwrap_or(0)
        };
        let optional_number = |key: &'static str| -> f32 {
            fields
                .get(key)
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
        };
        let version = int("run_version")? as u32;
        if version > RUN_SAVE_VERSION {
            return Err("Сохранение забега создано более новой версией".to_string());
        }
        let char_index = int("character")? as usize;
        let character = *CharacterKind::ALL
            .get(char_index)
            .ok_or("Неизвестный персонаж")?;
        let difficulty = Difficulty::from_index(int("difficulty")? as usize);
        Ok(Self {
            version,
            character,
            difficulty,
            seed: int("seed")?,
            wave: int("wave")? as u32,
            wave_timer: number("wave_timer")?,
            elite_timer: number("elite_timer")?,
            endless: int("endless")? != 0,
            level: int("level")? as u32,
            xp: number("xp")?,
            xp_next: number("xp_next")?,
            hp: number("hp")?,
            max_hp: number("max_hp")?,
            player_x: number("player_x")?,
            player_y: number("player_y")?,
            elapsed: number("elapsed")?,
            kills: int("kills")? as u32,
            elite_kills: int("elite_kills")? as u32,
            boss_kills: int("boss_kills")? as u32,
            secret_room_progress: fields
                .get("secret_room_progress")
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            secret_room_completed: fields
                .get("secret_room_completed")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                != 0,
            secret_room_active: fields
                .get("secret_room_active")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                != 0,
            secret_boss_mask: fields
                .get("secret_boss_mask")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                & 0b11,
            damage_dealt: float64("damage_dealt")?,
            damage_taken: float64("damage_taken")?,
            xp_collected: float64("xp_collected")?,
            rerolls: int("rerolls")? as u32,
            earned_gold: int("earned_gold")?,
            gold_collected: int("gold_collected")?,
            gold_spent: optional_int("gold_spent"),
            ability_cooldown: optional_number("ability_cooldown").max(0.0),
            weapons,
            passives,
            relics,
            gear,
            shop_might_bonus: number("shop_might_bonus")?,
            shop_magnet_bonus: number("shop_magnet_bonus")?,
            shop_max_hp_bonus: number("shop_max_hp_bonus")?,
            contract_kind: contract_from_index(int("contract_kind")? as usize)?,
            contract_progress: number("contract_progress")?,
            contract_target: number("contract_target")?,
            contract_reward: int("contract_reward")?,
            contract_completed: int("contract_completed")? != 0,
            momentum_streak: int("momentum_streak")? as u32,
            momentum_best_streak: int("momentum_best_streak")? as u32,
            momentum_grace: number("momentum_grace")?,
            momentum_overdrive: number("momentum_overdrive")?,
            momentum_tier: int("momentum_tier")? as u8,
            pickups,
            shop_offers,
            shop_rerolls: int("shop_rerolls")? as u32,
        })
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        if path.exists() {
            fs::copy(path, path.with_extension("bak"))?;
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, self.to_text())?;
        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(temp, path)
    }

    pub fn load(path: &Path) -> Option<Self> {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(checkpoint) = Self::from_text(&text) {
                return Some(checkpoint);
            }
        }
        fs::read_to_string(path.with_extension("bak"))
            .ok()
            .and_then(|text| Self::from_text(&text).ok())
    }

    pub fn clear(path: &Path) {
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(path.with_extension("bak"));
    }
}

fn contract_index(kind: ContractKind) -> usize {
    match kind {
        ContractKind::Exterminator => 0,
        ContractKind::EliteHunter => 1,
        ContractKind::BossBreaker => 2,
        ContractKind::Quartermaster => 3,
        ContractKind::Evolutionist => 4,
        ContractKind::Endurance => 5,
    }
}
fn contract_from_index(index: usize) -> Result<ContractKind, String> {
    match index {
        0 => Ok(ContractKind::Exterminator),
        1 => Ok(ContractKind::EliteHunter),
        2 => Ok(ContractKind::BossBreaker),
        3 => Ok(ContractKind::Quartermaster),
        4 => Ok(ContractKind::Evolutionist),
        5 => Ok(ContractKind::Endurance),
        _ => Err("Неизвестный контракт".to_string()),
    }
}
fn weapon_index(kind: WeaponKind) -> usize {
    WeaponKind::ALL
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(0)
}
fn passive_index(kind: PassiveKind) -> usize {
    PassiveKind::ALL
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(0)
}
fn relic_index(kind: RelicKind) -> usize {
    RelicKind::ALL
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_two_checkpoint_migrates_without_losing_legacy_weapon_state() {
        let legacy = "run_version=2\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\n";
        let restored = RunCheckpoint::from_text(legacy).expect("v2 checkpoint remains readable");
        assert!(restored.gear.is_empty());
        assert_eq!(restored.weapons, vec![(WeaponKind::Pistol, 8, true, false)]);

        let legacy_v3 = legacy
            .replace("run_version=2", "run_version=3")
            .replace("weapon=0,8,1\n", "weapon=0,8,1,1\ngear=0\n");
        let restored_v3 =
            RunCheckpoint::from_text(&legacy_v3).expect("v3 checkpoint remains readable");
        assert_eq!(restored_v3.gear, vec![(GearKind::WarDrum, 0)]);
        assert_eq!(
            restored_v3.weapons,
            vec![(WeaponKind::Pistol, 8, true, true)]
        );
    }

    #[test]
    fn checkpoint_roundtrip_preserves_build_and_progress() {
        let checkpoint = RunCheckpoint {
            version: RUN_SAVE_VERSION,
            character: CharacterKind::Ranger,
            difficulty: Difficulty::Cursed,
            seed: 99,
            wave: 7,
            wave_timer: 3.5,
            elite_timer: 2.0,
            endless: true,
            level: 8,
            xp: 12.0,
            xp_next: 45.0,
            hp: 72.0,
            max_hp: 110.0,
            player_x: 12.0,
            player_y: -7.0,
            elapsed: 123.0,
            kills: 77,
            elite_kills: 2,
            boss_kills: 1,
            secret_room_progress: 8,
            secret_room_completed: false,
            secret_room_active: true,
            secret_boss_mask: 1,
            damage_dealt: 1200.0,
            damage_taken: 80.0,
            xp_collected: 330.0,
            rerolls: 2,
            earned_gold: 28,
            gold_collected: 10,
            gold_spent: 7,
            ability_cooldown: 1.25,
            weapons: vec![(WeaponKind::Pistol, 5, true, true)],
            passives: vec![(PassiveKind::Might, 3)],
            relics: vec![RelicKind::EmberCore],
            gear: vec![(GearKind::WarDrum, 3)],
            shop_might_bonus: 0.08,
            shop_magnet_bonus: 0.0,
            shop_max_hp_bonus: 12.0,
            contract_kind: ContractKind::BossBreaker,
            contract_progress: 1.0,
            contract_target: 2.0,
            contract_reward: 110,
            contract_completed: false,
            momentum_streak: 12,
            momentum_best_streak: 24,
            momentum_grace: 3.0,
            momentum_overdrive: 5.0,
            momentum_tier: 2,
            pickups: vec![(3.0, 4.0, 0, 5.0)],
            shop_offers: vec![(0, 45), (8, 24)],
            shop_rerolls: 2,
        };
        let restored = RunCheckpoint::from_text(&checkpoint.to_text()).unwrap();
        assert_eq!(restored, checkpoint);
    }

    #[test]
    fn unsupported_future_checkpoint_is_rejected() {
        let text = "run_version=99\ncharacter=0\ndifficulty=0\nseed=1\nwave=1\nwave_timer=1\nlevel=1\nxp=0\nxp_next=25\nhp=100\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=0\nkills=0\nearned_gold=0\ngold_collected=0\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\n";
        assert!(RunCheckpoint::from_text(text).is_err());
    }

    #[test]
    fn optional_run_stats_are_defaulted_for_legacy_and_garbage() {
        let legacy = "run_version=2\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\n";
        let restored = RunCheckpoint::from_text(legacy).expect("старый файл читается");
        assert_eq!(restored.gold_spent, 0);
        assert_eq!(restored.ability_cooldown, 0.0);

        let garbage = legacy.replace("run_version=2", "run_version=5").replace(
            "shop_rerolls=0\n",
            "shop_rerolls=0\ngold_spent=abc\nability_cooldown=NaN\n",
        );
        let restored = RunCheckpoint::from_text(&garbage).expect("мусор не ломает чтение");
        assert_eq!(restored.gold_spent, 0);
        assert_eq!(restored.ability_cooldown, 0.0);
    }
}

```

---

## `src/secret_rooms.rs`

```rust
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
}

```

---

## `src/shop.rs`

```rust
//! Intermission shop catalogue and deterministic offer generation.
use crate::game::{Game, Passive, PassiveKind, WeaponKind};
use crate::rng::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopItem {
    Weapon(WeaponKind),
    Medkit,
    Vitality,
    Might,
    Magnet,
    GoldCache,
    RerollToken,
    Passive(PassiveKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopOffer {
    pub item: ShopItem,
    pub price: u32,
}

impl ShopItem {
    pub const CATALOG: [ShopItem; 22] = [
        Self::Weapon(WeaponKind::Pistol),
        Self::Weapon(WeaponKind::Shotgun),
        Self::Weapon(WeaponKind::Orbit),
        Self::Weapon(WeaponKind::Aura),
        Self::Weapon(WeaponKind::Knife),
        Self::Weapon(WeaponKind::Lightning),
        Self::Weapon(WeaponKind::Boomerang),
        Self::Weapon(WeaponKind::Mine),
        Self::Medkit,
        Self::Vitality,
        Self::Might,
        Self::Magnet,
        Self::GoldCache,
        Self::RerollToken,
        Self::Passive(PassiveKind::Might),
        Self::Passive(PassiveKind::Armor),
        Self::Passive(PassiveKind::Regen),
        Self::Passive(PassiveKind::Haste),
        Self::Passive(PassiveKind::Area),
        Self::Passive(PassiveKind::Cooldown),
        Self::Passive(PassiveKind::Magnet),
        Self::Passive(PassiveKind::Luck),
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Weapon(kind) => kind.name(),
            Self::Medkit => "Аптечка",
            Self::Vitality => "Кристалл жизни",
            Self::Might => "Боевой стимулятор",
            Self::Magnet => "Магнитный модуль",
            Self::GoldCache => "Золотой тайник",
            Self::RerollToken => "Жетон переброса",
            Self::Passive(kind) => kind.name(),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Weapon(_) => "получить оружие или усилить имеющееся",
            Self::Medkit => "восстановить 40% максимального HP",
            Self::Vitality => "+12 максимального HP и лечение на 12",
            Self::Might => "+8% мощи до конца забега",
            Self::Magnet => "+25% радиуса сбора до конца забега",
            Self::GoldCache => "получить 25 золота текущего забега",
            Self::RerollToken => "+1 реролл карточек улучшения",
            Self::Passive(kind) => kind.description(),
        }
    }

    pub fn base_price(self) -> u32 {
        match self {
            Self::Weapon(_) => 48,
            Self::Medkit => 24,
            Self::Vitality => 42,
            Self::Might => 46,
            Self::Magnet => 34,
            Self::GoldCache => 18,
            Self::RerollToken => 30,
            Self::Passive(PassiveKind::Armor) => 44,
            Self::Passive(PassiveKind::Regen) => 48,
            Self::Passive(PassiveKind::Cooldown) => 54,
            Self::Passive(PassiveKind::Might) => 52,
            Self::Passive(PassiveKind::Haste) => 42,
            Self::Passive(PassiveKind::Area) => 40,
            Self::Passive(PassiveKind::Magnet) => 36,
            Self::Passive(PassiveKind::Luck) => 46,
        }
    }
}

impl ShopOffer {
    pub fn for_wave(item: ShopItem, wave: u32, discount: f32) -> Self {
        let inflation = 1.0 + wave.saturating_sub(1) as f32 * 0.075;
        let price = (item.base_price() as f32 * inflation * (1.0 - discount.clamp(0.0, 0.35)))
            .round()
            .max(1.0) as u32;
        Self { item, price }
    }
}

#[derive(Debug, Clone)]
pub struct IntermissionShop {
    pub offers: Vec<ShopOffer>,
    pub rerolls: u32,
    pub wave: u32,
}

impl IntermissionShop {
    pub const SLOTS: usize = 4;

    pub fn new(wave: u32, luck: f32, discount: f32, rng: &mut Rng) -> Self {
        let mut shop = Self {
            offers: Vec::new(),
            rerolls: 0,
            wave,
        };
        shop.roll(luck, discount, rng);
        shop.rerolls = 0;
        shop
    }

    pub fn reroll_cost(&self, discount: f32) -> u32 {
        let step = ((self.wave as f32 * 0.35).floor() as u32).max(2);
        let base = (self.wave / 2 + step).saturating_add(step.saturating_mul(self.rerolls));
        ((base as f32) * (1.0 - discount.clamp(0.0, 0.45)))
            .ceil()
            .max(1.0) as u32
    }

    pub fn roll(&mut self, luck: f32, discount: f32, rng: &mut Rng) {
        let mut pool = ShopItem::CATALOG.to_vec();
        rng.shuffle(&mut pool);
        self.offers.clear();
        for item in pool.into_iter().take(Self::SLOTS) {
            let luck_bias = (luck.max(0.0) * 0.03).min(0.15);
            let mut offer = ShopOffer::for_wave(item, self.wave, discount);
            if matches!(item, ShopItem::Weapon(_)) && self.wave >= 4 {
                offer.price = ((offer.price as f32) * (1.0 - luck_bias)).round().max(1.0) as u32;
            }
            self.offers.push(offer);
        }
        self.rerolls = self.rerolls.saturating_add(1);
    }

    pub fn buy(&mut self, index: usize, game: &mut Game) -> Result<ShopItem, String> {
        let offer = *self
            .offers
            .get(index)
            .ok_or_else(|| "Такого товара нет".to_string())?;
        if game.earned_gold < offer.price as u64 {
            return Err(format!("Нужно {} золота", offer.price));
        }
        game.earned_gold -= offer.price as u64;
        match offer.item {
            ShopItem::Weapon(kind) => {
                if let Some(weapon) = game.weapons.iter_mut().find(|weapon| weapon.kind == kind) {
                    if weapon.level >= WeaponKind::MAX_LEVEL {
                        game.earned_gold += offer.price as u64;
                        return Err("Оружие уже максимального уровня".to_string());
                    }
                    weapon.level += 1;
                } else if game.weapons.len() < crate::game::MAX_WEAPONS {
                    game.weapons.push(crate::game::Weapon::new(kind));
                } else {
                    game.earned_gold += offer.price as u64;
                    return Err("Все слоты оружия заняты".to_string());
                }
            }
            ShopItem::Medkit => {
                game.player.hp =
                    (game.player.hp + game.player.max_hp * 0.40).min(game.player.max_hp);
            }
            ShopItem::Vitality => {
                game.shop_max_hp_bonus += 12.0;
            }
            ShopItem::Might => game.shop_might_bonus += 0.08,
            ShopItem::Magnet => game.shop_magnet_bonus += 0.25,
            ShopItem::GoldCache => game.earned_gold += 25,
            ShopItem::RerollToken => game.rerolls = game.rerolls.saturating_add(1),
            ShopItem::Passive(kind) => {
                if let Some(passive) = game
                    .passives
                    .iter_mut()
                    .find(|passive| passive.kind == kind)
                {
                    if passive.level >= PassiveKind::MAX_LEVEL {
                        game.earned_gold += offer.price as u64;
                        return Err("Пассивка уже максимального уровня".to_string());
                    }
                    passive.level += 1;
                } else {
                    game.passives.push(Passive { kind, level: 1 });
                }
            }
        }
        self.offers.remove(index);
        game.gold_spent += offer.price as u64;
        Ok(offer.item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shop_has_four_distinct_offers_and_wave_inflation() {
        let mut rng = Rng::new(44);
        let shop = IntermissionShop::new(1, 0.0, 0.0, &mut rng);
        assert_eq!(shop.offers.len(), 4);
        for (i, offer) in shop.offers.iter().enumerate() {
            assert!(!shop.offers[i + 1..]
                .iter()
                .any(|other| other.item == offer.item));
        }
        assert!(
            ShopOffer::for_wave(ShopItem::Medkit, 8, 0.0).price
                > ShopOffer::for_wave(ShopItem::Medkit, 1, 0.0).price
        );
    }

    #[test]
    fn passive_upgrades_are_part_of_the_catalog_without_shifting_legacy_items() {
        assert_eq!(ShopItem::CATALOG[0], ShopItem::Weapon(WeaponKind::Pistol));
        assert_eq!(ShopItem::CATALOG[13], ShopItem::RerollToken);
        assert_eq!(ShopItem::CATALOG.len(), 22);
        assert!(ShopItem::CATALOG[14..]
            .iter()
            .all(|item| matches!(item, ShopItem::Passive(_))));
    }

    #[test]
    fn discount_never_makes_an_offer_free() {
        assert!(ShopOffer::for_wave(ShopItem::Might, 1, 9.0).price >= 1);
    }

    #[test]
    fn purchasing_records_spent_gold() {
        let mut game = Game::new(
            crate::characters::CharacterKind::Ranger,
            &crate::meta::MetaProgress::default(),
            9,
        );
        game.earned_gold = 10_000;
        let mut shop =
            IntermissionShop::new(1, game.stats.luck, game.stats.shop_discount, &mut game.rng);
        assert!(!shop.offers.is_empty());
        let price = shop.offers[0].price;
        shop.buy(0, &mut game).expect("покупка в магазине");
        assert_eq!(game.gold_spent, price as u64);
    }
}

```

---

## `src/spatial.rs`

```rust
//! Uniform grid for broad-phase collision queries.
//!
//! Bullets and enemies are put into cells of a fixed size; a circle query only
//! visits the cells it touches, not the whole world. That is what keeps the
//! survivor arena at 60 fps with hundreds of entities.

use std::collections::HashMap;

use crate::ecs::Entity;
use crate::math::Vec2;

/// Верхняя граница пустых бакетов, которые `clear` держит для переиспользования.
const MAX_KEPT_CELLS: usize = 4096;

#[derive(Debug, Clone)]
pub struct SpatialHash {
    cell: f32,
    cells: HashMap<(i32, i32), Vec<Entity>>,
}

impl SpatialHash {
    pub fn new(cell: f32) -> SpatialHash {
        assert!(cell > 0.0, "cell size must be positive");
        SpatialHash {
            cell,
            cells: HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        for bucket in self.cells.values_mut() {
            bucket.clear();
        }
        // Пустые бакеты оставляем: их Vec переиспользуются. Полный сброс — только
        // если таблица разрослась (иначе после большой волны память не отдаётся).
        if self.cells.len() > MAX_KEPT_CELLS {
            self.cells.clear();
        }
    }

    pub fn insert(&mut self, point: Vec2, entity: Entity) {
        let key = self.cell_of(point);
        self.cells.entry(key).or_default().push(entity);
    }

    fn cell_of(&self, point: Vec2) -> (i32, i32) {
        (
            (point.x / self.cell).floor() as i32,
            (point.y / self.cell).floor() as i32,
        )
    }

    /// All entities whose inserted point is inside the circle `(point, radius)`'s
    /// bounding box; callers do the exact distance check.
    pub fn query(&self, point: Vec2, radius: f32) -> Vec<Entity> {
        let mut found = Vec::new();
        self.query_into(point, radius, &mut found);
        found
    }

    pub fn query_into(&self, point: Vec2, radius: f32, found: &mut Vec<Entity>) {
        found.clear();
        let min = self.cell_of(point - Vec2::new(radius, radius));
        let max = self.cell_of(point + Vec2::new(radius, radius));
        for x in min.0..=max.0 {
            for y in min.1..=max.1 {
                if let Some(bucket) = self.cells.get(&(x, y)) {
                    found.extend_from_slice(bucket);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecs::Slab;

    #[test]
    fn query_finds_only_nearby_entities() {
        let mut slab: Slab<Vec2> = Slab::new();
        let mut hash = SpatialHash::new(64.0);

        let mut inserted = Vec::new();
        for (x, y) in [(0.0, 0.0), (30.0, 0.0), (500.0, 500.0), (-500.0, 10.0)] {
            let id = slab.insert(Vec2::new(x, y));
            hash.insert(Vec2::new(x, y), id);
            inserted.push((id, Vec2::new(x, y)));
        }

        let found = hash.query(Vec2::new(0.0, 0.0), 40.0);
        assert_eq!(found.len(), 2, "only the two points near the origin");
        for entity in found {
            let position = *slab.get(entity).unwrap();
            assert!(position.dist(Vec2::ZERO) <= 40.0);
        }

        assert!(hash.query(Vec2::new(10_000.0, 10_000.0), 32.0).is_empty());
    }

    #[test]
    fn clear_forgets_everything_and_reinserts() {
        let mut slab: Slab<u8> = Slab::new();
        let mut hash = SpatialHash::new(32.0);
        let id = slab.insert(1);
        hash.insert(Vec2::new(5.0, 5.0), id);
        assert_eq!(hash.query(Vec2::new(5.0, 5.0), 10.0).len(), 1);

        hash.clear();
        assert!(hash.query(Vec2::new(5.0, 5.0), 10.0).is_empty());

        hash.insert(Vec2::new(-5.0, -5.0), id);
        assert_eq!(hash.query(Vec2::new(-5.0, -5.0), 10.0).len(), 1);
    }

    #[test]
    fn negative_coordinates_work() {
        let mut slab: Slab<u8> = Slab::new();
        let mut hash = SpatialHash::new(100.0);
        let id = slab.insert(1);
        hash.insert(Vec2::new(-150.0, -250.0), id);
        assert_eq!(hash.query(Vec2::new(-150.0, -250.0), 1.0).len(), 1);
    }
}

```

---

## `src/synergy.rs`

```rust
//! Build synergies: meaningful bonuses for committing to a coherent weapon/passive plan.
//! This module is deliberately derived from the current run only; it never touches save data.

use crate::game::{Passive, PassiveKind, Stats, Weapon, WeaponKind};
use crate::relics::RelicKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildSynergy {
    Frontline,
    Precision,
    Tempest,
    Demolition,
    Ranger,
    Arcane,
    Warden,
    Reaper,
    Collector,
    Arsenal,
    Ascended,
}

impl BuildSynergy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Frontline => "Передовая",
            Self::Precision => "Точный удар",
            Self::Tempest => "Гроза",
            Self::Demolition => "Подрывник",
            Self::Ranger => "Следопыт",
            Self::Arcane => "Арканум",
            Self::Warden => "Страж",
            Self::Reaper => "Жнец",
            Self::Collector => "Алхимик",
            Self::Arsenal => "Арсенал",
            Self::Ascended => "Вознесение",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Frontline => "Аура + Орбиты: +12% площади, +1 броня",
            Self::Precision => "Пистолет + Ножи: +8% крит. шанса, +6% мощи",
            Self::Tempest => "Молния + Бумеранг: -8% перезарядки, +10% удачи",
            Self::Demolition => "Мины + Дробовик: +12% площади, +8% мощи",
            Self::Ranger => "Пистолет + Бумеранг + Удача II: +12% крит. шанса",
            Self::Arcane => "Орбиты + Молния + Площадь II: +18% площади",
            Self::Warden => "Аура + Мины + Броня II: +12 HP, +1 броня",
            Self::Reaper => "Ножи + Дробовик + Мощь II: +14% мощи",
            Self::Collector => "Магнит III + Удача III: +15% золота, +20% магнита",
            Self::Arsenal => "5 видов оружия: +8% мощи, -4% перезарядки",
            Self::Ascended => "2 эволюции: +12% мощи, +10% площади",
        }
    }

    fn apply(self, stats: &mut Stats) {
        match self {
            Self::Frontline => {
                stats.area += 0.12;
                stats.armor += 1.0;
            }
            Self::Precision => {
                stats.crit_chance += 0.08;
                stats.might += 0.06;
            }
            Self::Tempest => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.5);
                stats.luck += 0.10;
            }
            Self::Demolition => {
                stats.area += 0.12;
                stats.might += 0.08;
            }
            Self::Ranger => {
                stats.crit_chance += 0.12;
                stats.move_speed += 10.0;
            }
            Self::Arcane => {
                stats.area += 0.18;
                stats.cooldown = (stats.cooldown - 0.06).max(0.5);
            }
            Self::Warden => {
                stats.max_hp += 12.0;
                stats.armor += 1.0;
            }
            Self::Reaper => {
                stats.might += 0.14;
                stats.regen += 0.2;
            }
            Self::Collector => {
                stats.greed += 0.15;
                stats.magnet += 0.20;
            }
            Self::Arsenal => {
                stats.might += 0.08;
                stats.cooldown = (stats.cooldown - 0.04).max(0.5);
            }
            Self::Ascended => {
                stats.might += 0.12;
                stats.area += 0.10;
                stats.crit_chance += 0.05;
            }
        }
        stats.crit_chance = stats.crit_chance.min(0.75);
    }
}

fn owns(weapons: &[Weapon], kind: WeaponKind) -> bool {
    weapons.iter().any(|weapon| weapon.kind == kind)
}

fn passive_level(passives: &[Passive], kind: PassiveKind) -> u32 {
    passives
        .iter()
        .find(|passive| passive.kind == kind)
        .map(|passive| passive.level)
        .unwrap_or(0)
}

/// Returns every active synergy in a stable order so the HUD and stat pipeline agree.
pub fn active(weapons: &[Weapon], passives: &[Passive]) -> Vec<BuildSynergy> {
    let mut result = Vec::with_capacity(11);
    let has = |a, b| owns(weapons, a) && owns(weapons, b);

    if has(WeaponKind::Aura, WeaponKind::Orbit) {
        result.push(BuildSynergy::Frontline);
    }
    if has(WeaponKind::Pistol, WeaponKind::Knife) {
        result.push(BuildSynergy::Precision);
    }
    if has(WeaponKind::Lightning, WeaponKind::Boomerang) {
        result.push(BuildSynergy::Tempest);
    }
    if has(WeaponKind::Mine, WeaponKind::Shotgun) {
        result.push(BuildSynergy::Demolition);
    }
    if has(WeaponKind::Pistol, WeaponKind::Boomerang)
        && passive_level(passives, PassiveKind::Luck) >= 2
    {
        result.push(BuildSynergy::Ranger);
    }
    if has(WeaponKind::Orbit, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Area) >= 2
    {
        result.push(BuildSynergy::Arcane);
    }
    if has(WeaponKind::Aura, WeaponKind::Mine) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::Warden);
    }
    if has(WeaponKind::Knife, WeaponKind::Shotgun)
        && passive_level(passives, PassiveKind::Might) >= 2
    {
        result.push(BuildSynergy::Reaper);
    }
    if passive_level(passives, PassiveKind::Magnet) >= 3
        && passive_level(passives, PassiveKind::Luck) >= 3
    {
        result.push(BuildSynergy::Collector);
    }
    if weapons.len() >= 5 {
        result.push(BuildSynergy::Arsenal);
    }
    if weapons.iter().filter(|weapon| weapon.evolved).count() >= 2 {
        result.push(BuildSynergy::Ascended);
    }
    result
}

/// Apply the build bonuses after character, meta and passive stats are calculated.
pub fn apply(weapons: &[Weapon], passives: &[Passive], stats: &mut Stats) {
    for synergy in active(weapons, passives) {
        synergy.apply(stats);
    }
}

/// A second layer of buildcraft: specific relic pairs resonate when carried together.
/// Resonances are derived from the run's relic inventory and are never serialized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicResonance {
    Bloodfire,
    Colossus,
    Timefracture,
    GoldenAge,
    LeviathanOath,
    BloodMoonRitual,
}

impl RelicResonance {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bloodfire => "Кровавое пламя",
            Self::Colossus => "Титанический бастион",
            Self::Timefracture => "Разлом времени",
            Self::GoldenAge => "Золотой век",
            Self::LeviathanOath => "Клятва левиафана",
            Self::BloodMoonRitual => "Ритуал кровавой луны",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Bloodfire => "+8% мощи, +0.5 HP/с, +10 максимального HP",
            Self::Colossus => "+1 броня, +18 максимального HP, +8% скорости",
            Self::Timefracture => "-7% перезарядки, +12% площади",
            Self::GoldenAge => "+18% жадности, +10% удачи, +4% мощи",
            Self::LeviathanOath => "+1 броня, +20 максимального HP, +8% площади",
            Self::BloodMoonRitual => "+8% крит. шанса, +8% мощи, +0.4 HP/с",
        }
    }

    fn apply(self, stats: &mut Stats) {
        match self {
            Self::Bloodfire => {
                stats.might += 0.08;
                stats.regen += 0.5;
                stats.max_hp += 10.0;
            }
            Self::Colossus => {
                stats.armor += 1.0;
                stats.max_hp += 18.0;
                stats.move_speed += 18.0;
            }
            Self::Timefracture => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.area += 0.12;
            }
            Self::GoldenAge => {
                stats.greed += 0.18;
                stats.luck += 0.10;
                stats.might += 0.04;
            }
            Self::LeviathanOath => {
                stats.armor += 1.0;
                stats.max_hp += 20.0;
                stats.area += 0.08;
            }
            Self::BloodMoonRitual => {
                stats.crit_chance += 0.08;
                stats.might += 0.08;
                stats.regen += 0.4;
            }
        }
    }
}

pub fn active_relic_resonances(relics: &[RelicKind]) -> Vec<RelicResonance> {
    let has = |kind| relics.contains(&kind);
    let mut result = Vec::with_capacity(6);
    if has(RelicKind::EmberCore) && has(RelicKind::BloodChalice) {
        result.push(RelicResonance::Bloodfire);
    }
    if has(RelicKind::BastionSigil) && has(RelicKind::TitanHeart) {
        result.push(RelicResonance::Colossus);
    }
    if has(RelicKind::ChronoGear) && has(RelicKind::VoidPrism) {
        result.push(RelicResonance::Timefracture);
    }
    if has(RelicKind::FortuneDie) && has(RelicKind::GoldScarab) {
        result.push(RelicResonance::GoldenAge);
    }
    if has(RelicKind::LeviathanScale) && has(RelicKind::RiftCompass) {
        result.push(RelicResonance::LeviathanOath);
    }
    if has(RelicKind::PhoenixAsh) && has(RelicKind::BloodMoonIdol) {
        result.push(RelicResonance::BloodMoonRitual);
    }
    result
}

pub fn apply_relic_resonances(relics: &[RelicKind], stats: &mut Stats) {
    for resonance in active_relic_resonances(relics) {
        resonance.apply(stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Weapon;

    #[test]
    fn relic_resonance_requires_both_matching_relics() {
        let relics = [RelicKind::EmberCore, RelicKind::BloodChalice];
        assert_eq!(
            active_relic_resonances(&relics),
            vec![RelicResonance::Bloodfire]
        );
        assert!(active_relic_resonances(&[RelicKind::EmberCore]).is_empty());
    }

    #[test]
    fn new_relic_pairs_unlock_their_resonances() {
        assert_eq!(
            active_relic_resonances(&[RelicKind::LeviathanScale, RelicKind::RiftCompass]),
            vec![RelicResonance::LeviathanOath]
        );
        assert_eq!(
            active_relic_resonances(&[RelicKind::PhoenixAsh, RelicKind::BloodMoonIdol]),
            vec![RelicResonance::BloodMoonRitual]
        );
    }

    #[test]
    fn relic_resonance_applies_stats_without_mutating_inventory() {
        let relics = [RelicKind::FortuneDie, RelicKind::GoldScarab];
        let mut stats = Stats::default();
        apply_relic_resonances(&relics, &mut stats);
        assert!(stats.greed > 1.0);
        assert!(stats.luck > 1.0);
        assert_eq!(relics.len(), 2);
    }

    #[test]
    fn precision_synergy_requires_both_weapons() {
        let weapons = vec![
            Weapon::new(WeaponKind::Pistol),
            Weapon::new(WeaponKind::Knife),
        ];
        assert!(active(&weapons, &[]).contains(&BuildSynergy::Precision));
    }

    #[test]
    fn collector_requires_both_passives_at_threshold() {
        let passives = vec![
            Passive {
                kind: PassiveKind::Magnet,
                level: 3,
            },
            Passive {
                kind: PassiveKind::Luck,
                level: 3,
            },
        ];
        assert!(active(&[], &passives).contains(&BuildSynergy::Collector));
    }

    #[test]
    fn bonuses_are_applied_without_changing_base_build() {
        let weapons = vec![
            Weapon::new(WeaponKind::Pistol),
            Weapon::new(WeaponKind::Knife),
        ];
        let mut stats = Stats::default();
        apply(&weapons, &[], &mut stats);
        assert!(stats.might > 1.0);
        assert!(stats.crit_chance > 0.05);
    }
}

```

---

## `src/time.rs`

```rust
//! Fixed-timestep accumulator.
//!
//! Simulation always advances in equal steps, independent of the frame rate.
//! A long hitch (window drag, breakpoint) is clamped instead of fast-forwarding
//! the whole game.

#[derive(Debug, Clone)]
pub struct FixedTimestep {
    step: f64,
    accumulator: f64,
    max_steps: u32,
    /// Seconds of simulation time that were intentionally dropped.
    pub dropped: f64,
}

impl FixedTimestep {
    pub fn new(step: f64, max_steps: u32) -> FixedTimestep {
        assert!(step > 0.0, "step must be positive");
        FixedTimestep {
            step,
            accumulator: 0.0,
            max_steps: max_steps.max(1),
            dropped: 0.0,
        }
    }

    pub fn step(&self) -> f64 {
        self.step
    }

    /// Feed real (wall clock) time; returns how many fixed steps to run.
    pub fn advance(&mut self, real_dt: f64) -> u32 {
        if !real_dt.is_finite() || real_dt <= 0.0 {
            return 0;
        }
        // A single huge frame should not stall the game with hundreds of steps.
        let allowed = self.step * self.max_steps as f64;
        if real_dt > allowed {
            self.dropped += real_dt - allowed;
        }
        self.accumulator += real_dt.min(allowed);

        let mut steps = 0;
        while self.accumulator >= self.step && steps < self.max_steps {
            self.accumulator -= self.step;
            steps += 1;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_steps_pass_through() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 5);
        assert_eq!(clock.advance(1.0 / 60.0), 1);
        assert_eq!(clock.advance(3.0 / 60.0), 3);
    }

    #[test]
    fn leftovers_accumulate() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 5);
        assert_eq!(clock.advance(0.5 / 60.0), 0);
        assert_eq!(clock.advance(0.5 / 60.0), 1);
    }

    #[test]
    fn huge_dt_is_clamped_and_counted() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 4);
        assert_eq!(clock.advance(10.0), 4);
        assert!(clock.dropped > 0.0);
        assert_eq!(clock.advance(1.0 / 60.0), 1, "state must stay usable");
    }

    #[test]
    fn invalid_dt_is_ignored() {
        let mut clock = FixedTimestep::new(1.0 / 60.0, 5);
        assert_eq!(clock.advance(f64::NAN), 0);
        assert_eq!(clock.advance(-1.0), 0);
        assert_eq!(clock.advance(0.0), 0);
    }
}

```

---

## `src/trials.rs`

```rust
//! Short, biome-bound trials. Progress is run-local and deterministic.
use crate::biomes::BiomeKind;
use crate::game::EnemyKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealmTrial {
    pub name: &'static str,
    pub description: &'static str,
    pub progress: u32,
    pub target: u32,
    pub reward: u64,
    pub completed: bool,
}

impl RealmTrial {
    pub fn for_biome(biome: BiomeKind) -> Self {
        let (name, description, target, reward) = match biome {
            BiomeKind::AshenFoundry => ("Испытание кузни", "Наберите 24 очка охоты", 24, 65),
            BiomeKind::VerdantRift => ("Зачистка разлома", "Наберите 28 очков охоты", 28, 75),
            BiomeKind::FrozenSanctum => ("Стойкость святилища", "Наберите 22 очка охоты", 22, 70),
            BiomeKind::VoidCore => ("Охота в пустоте", "Наберите 30 очков охоты", 30, 90),
            BiomeKind::SunkenArchive => ("Архивный дозор", "Наберите 26 очков охоты", 26, 85),
            BiomeKind::CrimsonCitadel => ("Кровавый поход", "Наберите 32 очка охоты", 32, 100),
            BiomeKind::CrystalAbyss => ("Эхо бездны", "Наберите 29 очков охоты", 29, 95),
            BiomeKind::StormSpire => ("Гроза шпиля", "Наберите 33 очка охоты", 33, 105),
        };
        Self {
            name,
            description,
            progress: 0,
            target,
            reward,
            completed: false,
        }
    }

    /// Regular enemy = 1, elite = 3, boss = 6 trial points.
    /// Returns true only once, on the frame the trial is completed.
    pub fn register_kill(&mut self, kind: EnemyKind) -> bool {
        if self.completed {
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
        if self.progress >= self.target {
            self.completed = true;
            true
        } else {
            false
        }
    }

    pub fn fraction(self) -> f32 {
        self.progress as f32 / self.target.max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_realm_has_a_distinct_trial_and_reward() {
        let trials: Vec<_> = [
            BiomeKind::AshenFoundry,
            BiomeKind::VerdantRift,
            BiomeKind::FrozenSanctum,
            BiomeKind::VoidCore,
            BiomeKind::SunkenArchive,
            BiomeKind::CrimsonCitadel,
        ]
        .into_iter()
        .map(RealmTrial::for_biome)
        .collect();
        for (index, trial) in trials.iter().enumerate() {
            assert!(!trial.name.is_empty() && !trial.description.is_empty());
            assert!(trial.target >= 20 && trial.reward >= 60);
            assert!(!trials[index + 1..]
                .iter()
                .any(|other| other.name == trial.name));
        }
    }

    #[test]
    fn elite_and_boss_kills_advance_trials_faster_and_reward_once() {
        let mut trial = RealmTrial::for_biome(BiomeKind::AshenFoundry);
        let target = trial.target;
        assert!(target >= 20, "цель испытания задаётся профилем биома");
        assert!(!trial.register_kill(EnemyKind::Elite));
        assert_eq!(trial.progress, 3);
        let mut completions = 0;
        for _ in 0..10 {
            if trial.register_kill(EnemyKind::Boss) {
                completions += 1;
            }
        }
        assert!(trial.completed);
        assert_eq!(completions, 1);
        assert_eq!(trial.progress, target);
        assert!(!trial.register_kill(EnemyKind::Boss));
    }
}

```

---

## `README.md`

```markdown
# Arena Survivor 5.18.0 — Wild Frontier

Репозиторий: <https://github.com/vasilisa202626-maker/arena-survivor>

## Что нового в 5.18.0 — Wild Frontier

- **Два новых биома**: «Кристальная бездна» и «Грозовой шпиль» — свои цвета, сетка,
  масштабирование врагов, опасности арены, испытания, тайные комнаты и сигнатурные
  стражи (Брудматер и Громовержец). Цикл биомов теперь 8 регионов.
- **Погода биомов**: пепел/угли, снег, споры, пузыри, кристаллические осколки,
  дождь и вспышки молний — рендер-эффекты, не влияющие на симуляцию.
- **Мышь и кнопки**: главное меню, карточки героев, кнопки «Играть/Профиль/Мастерская/
  Назад», пауза и экран итогов — всё кликабельно, с ховер-подсветкой. В профиле
  кликабельны «Назад», «Мастерская» и строки арсенала.
- **Фикс R после проигрыша**: R теперь выходит в главное меню (раньше `Game::update`
  сам перезапускал забег). На итогах: R — меню, P — профиль, Enter — ещё раз,
  кнопки дублируют это мышью.
- Демо-режимы `--demo crystal` и `--demo storm` для скриншотов новых биомов.

## Что нового в 5.17.0 — Radiant Arena

- **Освещение и свечение**: градиентный фон с туманностями и параллакс-звёздами,
  виньетка по краям, свечение сетки/границ арены, плитка пола, вращающиеся руны
  вокруг центральной эмблемы, дрейфующая пыль.
- **Сущности**: многослойное свечение игрока и врагов, контровой свет на герое,
  лазер прицела при удержании ЛКМ, кольца попаданий, градиентные HP-полосы с делениями.
- **Эффекты**: трассеры снарядов, подсветка и тени пикапов, пульс и кольца орбов,
  свечение готовности рывка.
- **HUD**: градиентные панели, HP/XP с градиентом и делениями, свечение полосы босса,
  рамка и пульс игрока на мини-карте, свечение активной карточки героя.
- **UI**: панели меню/профиля с градиентом и подсветкой кромки, свечение выбранного
  пункта; все изменения — только рендер, симуляция и детерминизм не затронуты.

## Что нового в 5.16.0 — Weapon Command

- **Ручное прицеливание**: удерживай **ЛКМ** — оружие стреляет по курсору; без ЛКМ
  работает авто-выбор ближайшей цели. Оружие в модели героя поворачивается по
  фактическому направлению последнего выстрела, с отдачей и вспышкой.
- **Прокачка оружия в профиле**: 8 видов оружия, 5 уровней мастерства каждый
  (+4% урона за уровень, суммируется с мощью и моментумом). Покупка за золото
  профиля клавишами **1–8** прямо на экране профиля; прогресс сохраняется в мете.
  Необязательные ключи сейва `weapon_N` — старые сохранения читаются.
- **Иконки героев** в карточках выбора: у каждого героя свой мини-силуэт
  (капюшон/лук, щит, мантия, шляпа, шлем, очки) цветом стартового оружия.
- **Больше анимаций**: покачивание и плащ героя, отдача и кольцо вспышки,
  прыжки лёгких врагов и дыхание боссов/элит, парящие пикапы, пульс орбов,
  дрейфующая пыль арены, пульс готовности рывка.
- Компактная раскладка title/профиля под логические 1120×630; подписи карточек
  обрезаются, не залезая на иконки.
- Тесты: 192 (190 lib + 2 bin) — ручной прицел, авто-цель, мастерство оружия,
  сохранение уровней оружия.

## Что нового в 5.15.0 — Dominion Profiles

- **Главное меню входа**: «Играть», «Профиль», «Мастерская», «Выход» с навигацией
  W/S, цифрами и Enter; живая мини-карточка профиля и эмблема арены на фоне.
- **Профиль игрока**: сводка (золото, забеги, рекорды, время, герои), прогресс
  достижений 14/14, уровень мастерской, трофеи тайных боссов и следующая цель.
- **Выход из миссии в профиль**: в паузе `Q` — выйти в профиль, `E` — в главное меню
  (золото и трофеи сохраняются), на экране итогов `R` — в профиль, `Esc` — в меню.
- **Новые процедурные модели**: игрок с контуром, плащом, наплечниками, визором,
  анимацией ног и оружием под стартовый вид; у каждого врага свой силуэт (треугольники,
  ромбы, гексагоны, шипы, псовые, вихри, стражи, дуэлянты); у боссов фазы, рога и
  кольца ярости; тени, HP-полосы, следы рывка и снарядов.
- **Арена**: градиент биома, мажорная/минорная сетка, центральная эмблема, угловые
  кронштейны и HUD-панели сверху/снизу для читаемости.
- **Скриншоты**: захват теперь по клиентской области окна (без рабочего стола и
  заголовка), добавлены кадры `menu` и `profile`.
- Тесты: 187 (185 lib + 2 bin) — меню, профиль, модели не ломают детерминизм.

## Что нового в 5.14.1 — фиксы по ревью

- **Ввод**: разовые нажатия (`Space`, выбор карточки, пауза) буферизуются и отдаются
  только первому шагу симуляции — больше не теряются на 144 Гц и не срабатывают дважды
  при 2+ шагах за кадр. `Space` на титуле не тратит рывок в первом кадре.
- **HUD**: индикатор рывка поднят и не перекрывает строки momentum/синергий.
- **Статистика**: рероллы магазина учитываются в «потрачено»; строка итогов больше не
  дублирует «собрано золота»; `gold_spent` и кулдаун рывка сохраняются в контрольной
  точке (необязательные ключи, старая версия файла читается).
- **Инфраструктура**: Issue-шаблоны переименованы в `.yml` (GitHub понимает формы
  только так), release-workflow проверяет, что тег совпадает с версией в `Cargo.toml`,
  и не скрывает отсутствие файлов.
- **Тесты**: 182 (180 lib + 2 bin), добавлены проверки ввода, контактного урона при
  рывке, реролла, чекпоинта и побитового детерминизма.

## Что нового в 5.14.0 — Active Dominion

- **Рывок** (`Space`): короткий рывок с неуязвимостью 0.35 с и кулдауном 5 с.
  В HUD слева внизу — индикатор готовности; бот использует рывок, когда окружён
  или на низком HP. Подсказка на титуле и в паузе обновлена.
- **Статистика забега**: на экране итогов добавлены DPS и «золото собрано /
  потрачено»; покупки в межволновом магазине учитываются отдельно.
- **Профайлер** (`F3`): FPS, время update/draw, число врагов, снарядов и зон.
- **Инфраструктура**: `docs/ARCHITECTURE.md`, `docs/determinism-audit.md`,
  `CONTRIBUTING.md`, шаблоны Issue/PR, GitHub Release workflow для Windows,
  golden-тест детерминизма, 195 тестов.

## Что нового в 5.13.0 — Boss Dominion

Шесть биомов теперь назначают собственного сигнатурного стража на обычных босс-волнах. Во второй фазе стражи получают расширенные наборы атак; третья фаза сохраняет уникальные финальные комбинации. Тайные боссы 24-й и 30-й волн не изменены. Подробности — в `CHANGELOG-5.13.0.md`.

## Что нового в 5.12.0 — Biome Bestiary

- Шесть биомных противников с отдельными профилями: Огнегончая, Терновый страж, Ледяной дух, Разломный охотник, Страж архива и Багровый дуэлянт.
- Виды привязаны к своим биомам и добавляются в обычные волны с третьей волны; шанс особого появления — 14%.
- Новые противники учитываются в испытаниях тайных комнат как обычные цели.
- У каждого вида свой цвет, размер, скорость, здоровье, урон и награда опытом.
- Форматы сохранений и контрольных точек не менялись; новые зависимости не добавлялись.

Подробности — в `CHANGELOG-5.12.0.md`.

## Что нового в 5.10.0 — World Dominion

- Шесть биомов теперь имеют собственные профили физических опасностей арены: частоту импульсов, число телеграфируемых зон, радиус, урон и длительность предупреждения.
- Опасные зоны создаются в ходе волны и используют существующую систему телеграфирования, эффектов и урона; все позиции генерируются игровым RNG с сидом.
- В каждом биоме есть отдельное испытание охоты. Обычный враг даёт 1 очко, элита — 3, босс — 6; за выполнение выдаётся разовая награда от 65 до 100 золота забега. Прогресс виден в HUD и сбрасывается при переходе в новый биом.
- При входе в новый биом (волны 5, 9, 13, 17...) с вероятностью 35% появляется тайный сундук. Он использует существующую таблицу наград сундуков и не требует нового формата сохранения.
- Добавлены тесты диапазонов профилей биомов и планирования опасных зон.
- Форматы сохранений и контрольных точек не менялись; зависимости не добавлялись.

## Что нового в 5.9.0 — Forgotten Realms

- Шесть биомов в ротации: Затонувший архив и Багровая цитадель расширяют прежний набор; новые зоны имеют собственные палитры и профили противников.
- Четыре новые реликвии с компромиссами характеристик; старые индексы сохранены, новые добавлены в конец каталога.
- В бесконечном режиме: тайные боссы Монарх затмения (волна 24) и Близнецы бездны (волна 30), с отдельными профилями и финальными атаками.
- Два новых резонанса реликвий: Клятва левиафана и Ритуал кровавой луны.
- Форматы сохранений не менялись; зависимости не добавлялись.

## Что нового в 5.8.0 — Heroic Ascension

- Все шесть героев получили отдельную именованную особенность с собственным набором стартовых бонусов; особенности показаны прямо на карточках выбора персонажа.
- За убийство босса каждый герой получает персональную награду: лечение, броню, максимальное HP, золото или магнит. Награды действуют в пределах текущего забега и могут накапливаться.
- Третья фаза всех семи архетипов боссов получила расширенный набор атак; окна предупреждения становятся короче по мере перехода фаз.
- Добавлены тесты особенностей, наград за боссов и финальных фаз.
- Форматы сохранений и зависимости не менялись.

---

## Что нового в 5.7.0 — Convergence Ascendant

- Каталог комбинированных эволюций расширен с четырёх до восьми пар.
- Новые слияния: Эгида авангарда (Аура + Пистолет), Громовой разлом (Мины + Молния), Покров ночи (Ножи + Орбиты) и Охотник осады (Дробовик + Бумеранг).
- Каждое слияние активируется только при наличии обоих эволюционировавших видов оружия; бонусы вычисляются из текущего билда и автоматически восстанавливаются после загрузки.
- Новые эффекты усиливают броню, мощь, площадь, критический шанс, скорость и удачу. Критический шанс от слияний ограничен общим пределом 75%.
- Форматы сохранений не менялись, новые зависимости не добавлены.
- Добавлен тест полного каталога восьми пар слияния.

---

## Что нового в 5.6.0 — Riftstorm

- Добавлена система из восьми детерминированных событий арены: Пепельный шторм, Буйный рост, Белая мгла, Всплеск пустоты, Кровавый прилив, Железный дождь, Эхо-шторм и Золотая охота.
- События меняют численность волн, здоровье, скорость и урон врагов, а также долю тяжёлых и быстрых противников.
- «Золотая охота» и некоторые другие события меняют частоту появления элитных противников.
- Выбор события зависит от номера волны и биома: один и тот же номер волны воспроизводится одинаково.
- Активное событие и его краткое описание отображаются в HUD.
- Система не использует RNG симуляции, не добавляет зависимостей и не меняет формат сохранений.
- Добавлены тесты каталога событий, диапазонов коэффициентов и интеграции с созданием волны.

События — это модификаторы правил спавна и состава врагов, а не новые визуальные погодные эффекты или физические препятствия.

---

# База обновления 5.5.0 — Dominion Reforged

## Что нового в 5.5.0

- Пересобран баланс персонажей ближнего боя: Оракул получил больше регенерации и площади, Авангард — больше здоровья, брони и устойчивости без чрезмерного штрафа к скорости.
- Джаггернаут стал мобильнее при сохранении роли тяжёлого бойца; Арканист получил более мягкий штраф к здоровью; Инженер — небольшую встроенную регенерацию и усиленную площадь.
- Сглажена кривая угрозы на средних и поздних волнах: HP обычных врагов растёт на 9.5% за волну вместо 11.5%, урон — на 2.5% вместо 3.5%, HP боссов — на 17% вместо 20% за номер волны.
- Бот адаптирует выбор пассивок к текущему здоровью, активнее выбирает защиту при низком HP и собирает более широкий арсенал до чрезмерной прокачки одного оружия.
- Добавлены регрессионные тесты на жизнеспособность характеристик героев, адаптивный выбор пассивок и кривую масштабирования.

Это крупный балансный релиз, а не гарантия окончательного баланса: результаты массовых прогонов и Windows-сборка должны быть подтверждены в целевом окружении.

---

# Базовая версия 5.4 — Dominion: Legendary Convergence

Репозиторий: <https://github.com/vasilisa202626-maker/arena-survivor>

Мини-движок и законченный survivor-like на Rust, полностью на русском: 5-минутные
забеги, автоатаки, **8 видов оружия с 16 вариантами эволюции**, пассивки, сундуки, элиты, боссы с тремя
фазами, залпами и телеграфируемыми зонами, **легендарные уровни качества предметов, комплекты экипировки и комбинированные эволюции**, **процедурная музыка и звук**, **бесконечный
режим**, золото, постоянные улучшения, рекорды и достижения. Ассетов нет — графика и
звук генерируются кодом.

![Бой](shot-weapons.png)

## Обновление 5.4 — Legendary Convergence

- **Качество экипировки:** четыре уровня — обычный, редкий, эпический и легендарный. Удача повышает шанс высокого качества; качество усиливает базовый эффект предмета. Редкость отображается в карточке выбора и HUD.
- **Комплекты:** три двухпредметных набора дают самостоятельный бонус при сборке пары: Арсенальный, Непробиваемый и Хроно-экономический.
- **Комбинированные эволюции:** четыре автоматических слияния двух эволюционировавших видов оружия. Слияние не заменяет и не удаляет оружие; оно вычисляется из билда и автоматически восстанавливается после продолжения забега.
- **Боссы:** добавлены Громовержец и Пожиратель бастиона. В бесконечном режиме ротация продолжается после финального боя; финальный босс остаётся на 15-й волне.
- **Награды сложности:** проклятая и кошмарная сложности повышают награду за босса; на Кошмаре значительно увеличивается бонусная награда золотом, включая финального босса.
- **Долгосрочные цели:** 14 постоянных достижений, включая слияния, легендарную экипировку, победу на Кошмаре, шесть боссов и десять завершённых забегов.
- **Сохранения:** контрольная точка забега v4 сохраняет качество экипировки. Старые v2/v3 читаются: качество отсутствующих предметов считается обычным. Мета-сейв не сбрасывается: новые достижения добавлены отдельными ключами, старые ключи и значения остаются.

## Обновление 5.3 — Arsenal Ascendant

- Каждое из восьми оружий теперь имеет две ветви эволюции: стандартную и альтернативную. Альтернативные формы меняют боевое поведение (пробитие, число снарядов, ширину залпа, радиус ауры/мин, число молниевых ударов и орбит).
- Добавлена экипировка из шести уникальных предметов с двумя слотами на забег: Боевой барабан, Катушка эгиды, Фазовые сапоги, Призматическая линза, Хроно-веретено и Двигатель наживы.
- Предметы экипировки дают базовый бонус и могут усиливаться от подходящего оружия/пассивки. Сочетания пересчитываются автоматически при изменении билда.
- Контрольная точка забега обновлена до версии 3: сохраняет экипировку и выбранную ветвь эволюции. Старые контрольные точки версии 2 читаются: отсутствие новых полей означает стандартную эволюцию и пустые слоты экипировки.

## Обновление 5.2 — Relic Resonance

- Четыре пары реликвий открывают отдельный резонанс, когда обе реликвии находятся в одном забеге: Кровавое пламя, Титанический бастион, Разлом времени и Золотой век.
- Резонансы дают дополнительный бонус поверх индивидуальных эффектов реликвий; бонус пересчитывается автоматически при получении реликвии и загрузке контрольной точки.
- HUD показывает активный резонанс рядом со списком реликвий. Никаких новых полей в сохранении: резонанс вычисляется из уже сохранённого списка реликвий.

## Обновление 5.1 — Boss Patterns & Quartermaster

- **Лучевой sweep**: Артиллерист и Предвестник фиксируют направление на игрока, предупреждают яркой линией 1.15 секунды, затем вращают опасный луч. Ширина, скорость вращения и длительность меняются по архетипу и фазе.
- **Удар Стража**: большая зона вокруг босса телеграфируется отдельно; её можно переждать на дистанции.
- **Веер Гонителя**: серия направленных снарядов оставляет заметный безопасный сектор — игрок должен читать направление атаки.
- **Минное поле Матриарха**: пять отдельных телеграфируемых зон образуют крест вокруг позиции игрока; каждая зона имеет окно для выхода.
- **Магазин Quartermaster**: каталог расширен с 14 до 22 позиций. Восемь пассивных улучшений можно купить напрямую; уровни ограничены обычным максимумом пассивки.
- Индексы прежних 14 товаров не менялись, поэтому уже записанные предложения магазина остаются совместимыми. Формат мета-сейва и run-checkpoint не менялся.

## Большое обновление 4.2 — Relic Forge

- **12 реликвий забега**: редкие одноразовые выборы с понятными названиями, описаниями и цветовой идентификацией.
- **Три слота на забег**: реликвии конкурируют с оружием и пассивками за выбор уровня, поэтому нельзя собрать всё сразу.
- **Сильные бонусы с ценой**: мощь против максимального HP, броня против скорости, перезарядка против жадности, крит против радиуса сбора и другие осмысленные компромиссы.
- **Реликвии входят в общий расчёт статов** и пересчитываются вместе с оружием, пассивками и синергиями. HUD показывает уже подобранные реликвии.
- Реликвии существуют только в рамках текущего забега; постоянная мета-прогрессия и файл сохранения не меняются.

## Большое обновление 4.1 — Ascension

- **11 билд-синергий**: сочетания оружия и пассивок дают ощутимые боевые бонусы; синергии рассчитываются из текущей сборки и показываются в HUD.
- **Цепочка убийств и Overdrive**: 5 / 10 / 20 / 35 убийств подряд запускают ступени временного усиления. Серия затухает, если долго не убивать врагов; бонусы не сохраняются между забегами.
- **4 биома арены**: Пепельная кузня, Зелёный разлом, Ледяное святилище и Ядро пустоты сменяются каждые четыре волны; у каждого свой состав врагов и множители HP/скорости/урона, а также палитра арены.
- **Элитные модификаторы**: Стремительный (быстрее), Бронированный (снижает входящий урон), Разрушитель (сильнее бьёт). Тип элиты читается по цвету и знаку над ней.
- **Контракт забега**: один из шести детерминированных побочных вызовов — зачистка, охота на элиту, убийство боссов, сбор опыта, эволюция или выживание. За выполнение выдаётся разовая награда в золоте забега.
- **Новый HUD**: отображаются биом, цель контракта, активные синергии и уровень боевого разгона.

Все четыре системы — локальные данные текущего забега. **Файлы, сериализация, ключи и структура мета-сохранения не менялись.** Нет сброса, миграции или перезаписи прогресса.

## Что нового в 4.0

- **Процедурная музыка**: зацикленный чиптюн-луп (Am–F–C–G, бас + арпеджио + хэты)
  синтезируется в WAV и играет фоном. `N` — музыка вкл/выкл, `M` — весь звук.
- **Два новых оружия**: **Бумеранг** (летит к цели и возвращается, пробивает) и **Мины**
  (оставляют взрывные мины под ногами). Теперь 8 оружий и **8 эволюций**:
  Циклон (Бумеранг + Магнит) и Минное поле (Мины + Площадь).
- **Опасные зоны босса**: босс телеграфирует круги под игроком — через ~1.2 с взрыв.
  В ярости зон больше и они чаще; урон проходит через броню.
- **Мини-карта** в углу: арена, враги, элиты, босс и игрок.
- **Статистика забега**: нанесённый и полученный урон, собранное золото — на экране итогов.
- **Вспышки экрана** при уроне, появлении босса и второй фазе.
- Новые демо-режимы: `--demo weapons` (все 8 оружий), `--demo hazard` (зоны босса).

## Что взято из жанра

Патч собран по столпам bullet heaven / survivor-like (Vampire Survivors, Brotato,
Halls of Torment и последователи):

| Механика | Как реализовано |
|---|---|
| Автоатака, игрок двигается и позиционируется | оружие стреляет само, прицел — мышь |
| Слоты оружия + эволюции | 8 оружий до 8 уровня, эволюция = макс. оружие + пассивка 3 уровня |
| Пассивки | 8 пассивок по 5 уровней |
| Карточки левелапа с reroll/skip | 3 варианта, 3 реролла, скип за золото |
| Сундуки с боссов/элит | апгрейд оружия, пассивка, лечение или золото |
| Элиты, боссы, фазы | элита каждые 30 с; боссы на 3/6/9/12, финальный на 15; фаза 2 при 50% HP; залпы и зоны |
| Мета-прогрессия | 8 улучшений, рекорды, достижения, сейв |
| Персонажи | Рейнджер, Джаггернаут, Оракул |
| Короткие забеги | 15 волн × 18 с + финальный босс, затем бесконечный режим |
| Экономика и пикапы | гемы, монеты, аптечки, магнит, бомба, сундуки |
| Сложность/проклятие | три уровня с бонусом к золоту |
| Звук | процедурные WAV-эффекты и музыкальный луп без ассетов |

Ссылки по жанру: [обзор bullet heaven (Game Rant)](https://gamerant.com/best-bullet-heaven-games-steam-ranked/),
[как Vampire Survivors породил жанр (Epic Games Store)](https://store.epicgames.com/news/vampire-survivors-built-genre-autoshooter-bullet-heaven?lang=tr),
[эволюции и предметы (MonsterVine)](https://monstervine.com/2024/09/vampire-survivors-review/).

## Экраны

| Титул | Все 8 оружий |
|---|---|
| ![Титул](shot-title.png) | ![Оружия](shot-weapons.png) |

| Босс и зоны | Пауза |
|---|---|
| ![Босс](shot-hazard.png) | ![Пауза](shot-pause.png) |

| Победа | Бесконечный режим |
|---|---|
| ![Победа](shot-victory.png) | ![Бесконечный режим](shot-endless.png) |

| Бой с боссом | Конец забега |
|---|---|
| ![Бой с боссом](shot-bossfight.png) | ![Конец забега](shot-gameover.png) |

## Управление

- **WASD / стрелки** — движение, **мышь** — прицел (атака автоматическая)
- **1 / 2 / 3** — карточка левелапа, **R** — реролл / рестарт, **S** — скип (+15 золота)
- **Esc / P** — пауза (там же рестарт, выход в меню, звук, полный экран)
- **Q / E** — сложность на титуле
- **C** — продолжить бесконечно после победы
- **ЛКМ** — прицельный огонь по курсору
- **Space** — рывок (неуязвимость, кулдаун 5 с)
- **M** — звук, **N** — музыка, **F3** — профайлер, **F11** — полный экран
- **Enter** — начать забег, **Tab** — магазин улучшений

## Сборка и запуск

```powershell
cargo build --release
cargo test            # 195 тестов: движок, звук, мета, геймплей, бот, харнесс
.\target\release\arena.exe
```

Демо-режимы (сразу открывают нужный экран):

```powershell
.\arena.exe --demo run
.\arena.exe --demo weapons
.\arena.exe --demo levelup
.\arena.exe --demo boss
.\arena.exe --demo bossfight
.\arena.exe --demo hazard
.\arena.exe --demo pause
.\arena.exe --demo victory
.\arena.exe --demo endless
.\arena.exe --demo gameover
.\arena.exe --demo meta
```

## Баланс и харнесс

Детерминированный headless-бот (`src/bot.rs`) гоняет забеги без окна, а `src/balance.rs`
считает метрики. Результат прогона — функция от `(seed, character, difficulty, meta)`:
после правки баланса прогоните харнесс на тех же сидах и сравните таблицы.

```powershell
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
cargo run --release --bin balance -- --seed-set 1000-1100 --difficulty normal
cargo run --release --bin balance -- --runs 50 --character oracle --difficulty nightmare --json
cargo run --release --bin balance -- --runs 100 --character oracle --kite-radius 60
cargo run --release --bin balance -- --character oracle --difficulty normal --seed-set 1-100 --policy melee --json
powershell -ExecutionPolicy Bypass -File .\scripts\test-balance-matrix.ps1
cargo run --release --bin balance -- --help
```

Параметры: `--runs N` (по умолчанию 100), `--seed N` (забег `i` берёт сид `seed + i`),
`--seed-set A-B` (включающий диапазон сидов; сам задаёт число забегов, не сочетается с
`--runs`/`--seed`), `--difficulty normal|cursed|nightmare`,
`--character ranger|juggernaut|oracle`, `--kite-radius PX` (радиус кайтинга бота,
по умолчанию 260 px; меньше — ближе к врагам, нужно для оружия ближнего боя),
`--policy kite|melee` (профили 260/90 px), `--json` (одна строка JSON для скриптов), `--help`. Сто забегов на «Обычной» —
2–3 секунды (Windows, release), 201 сид — около 6 секунд.

Политика бота по умолчанию не изменилась: `--runs 100 --seed 1` даёт ту же таблицу,
что и до появления флагов (проверяется регрессией базовой линии).

Как читать таблицу:

- `win_rate` — доля забегов, где убит финальный босс (лимит симуляции — 15 минут игры);
- `mean_waves` — средняя последняя достигнутая волна, `mean_seconds` — средняя
  длительность в игровых секундах (экраны левелапа время не тратят);
- `mean_kills`, `mean_level`, `mean_damage_dealt`, `mean_damage_taken` — средние за забег;
- гистограмма — на какой волне закончились забеги (волны без забегов пропущены).

Базовая линия **5.14.0** (Windows, матрица 48 прогонов: 6 героев × 3 сложности ×
2 набора сидов + Оракул с melee-политикой; 100–101 забег на точку, без мета).

«Обычная», стандартная политика:

| Герой | win_rate (сиды 1–100) | win_rate (1000–1100) | mean_waves |
|---|---|---|---|
| Рейнджер | 30% | 25.7% | 10.34 / 10.35 |
| Джаггернаут | 17% | 16.8% | 9.68 / 9.88 |
| Оракул | 12% | 11.9% | 8.00 / 8.13 |
| Арканист | 14% | 15.8% | 9.08 / 8.79 |
| Авангард | 10% | 7.9% | 7.23 / 7.44 |
| Инженер | 14% | 13.9% | 8.86 / 8.89 |

Итог по вилкам (цель — `TASK_BRIEF_2.md`):

- «Обычная»: 8–30%; цель 20–35%. **Рейнджер уверенно в цели** (25–30%),
  Джаггернаут/Арканист/Инженер/Оракул — 10–17%, Авангард пока 8–10%.
- «Проклятие»: 0–8%; цель 5–12%. Рейнджер 7–8% — в цели, остальные ниже.
- «Кошмар»: 0–1% — в цели 0–2%.
- Рывок дал **мягкий положительный эффект**: mean_waves выросли у Рейнджера,
  Джаггернаута, Оракула и Инженера (+0.2…+0.9 волны на обоих наборах сидов). Win-rate
  при n≈100 шумный: Рейнджер 16%→30%, Джаггернаут 20%→17%, Оракул 11%→12%,
  Арканист 22%→14%, Авангард 8%→10%, Инженер 14%→14%. «Заметно поднял» — преувеличение.
- Оракул с `--policy melee`: 5–14% побед, 7.1–7.7 волны.

Полная матрица — `scripts/test-balance-matrix.ps1` (48 батчей), детали —
`VALIDATION_STATUS_5.14.1.md`. Числа платформо-зависимы в последних знаках
(Windows, Rust 1.100; на Linux возможны отличия из-за libm).
Релизный exe собирается MSVC-тулчейном, а балансовые числа сняты на gnu-сборке:
из-за разной libm траектории и win-rate могут расходиться. Для воспроизведения
баланса собирайте тем же тулчейном или считайте числа статистикой, а не эталоном.

## Архитектура

| Модуль | Что внутри |
|---|---|
| `math` | `Vec2`, `Rgba`, окружности и прямоугольники |
| `ecs` | `Slab<T>` — сущности с generational id |
| `spatial` | uniform grid для широкой фазы коллизий |
| `time` | фиксированный шаг 60 Гц |
| `camera` | follow-камера + screen shake |
| `particles` | пул частиц |
| `floating` | всплывающие числа урона |
| `audio` | синтез WAV: осцилляторы, огибающие, шум, музыкальный луп + набор эффектов |
| `characters` | шесть персонажей (три открываются достижениями) |
| `meta` | золото, улучшения, рекорды, достижения, сейв |
| `game` | статы, 8 оружий и эволюции, пассивки, сложность, враги, мины, снаряды и зоны босса, пикапы, директор волн, карточки, события, бесконечный режим, статистика |
| `bot` | детерминированный headless-бот: кайтинг, лут, уклонение от зон босса, выбор карточек |
| `balance` | прогон забегов бота, агрегаты, таблица/JSON, разбор аргументов CLI (бинарник `src/bin/balance.rs`) |
| `arena_events`, `biomes`, `bosses`, `contracts`, `fusion`, `gear`, `momentum`, `relics`, `run_save`, `shop`, `synergy` | события арены, биомы, боссы и фазы, контракты, слияния оружия, экипировка, momentum/overdrive, реликвии, чекпоинты забега, магазин, синергии |
| `main` | экраны, ввод, рендер, мини-карта, звуковой банк и музыка, шрифт, демо-режим |

Ядро не знает про окно: симуляция и синтез звука тестируются headless.

## Окружение на этой машине

- Rust `stable-x86_64-pc-windows-gnu`, `RUSTUP_HOME=D:\rust\up`, `CARGO_HOME=D:\rust\cargo`.
- На этой машине локальный `.cargo/config.toml` (не в git) переносит сборку в
  `D:/rust/targets/arena`: mingw-линкер и длинные пути с кириллицей из OneDrive
  несовместимы. На чистой машине конфиг не нужен — сборка идёт в `./target`;
  пример лежит в `.cargo/config.toml.example`.
- Заглушка `D:/rust/mingw-extra/libimm32.a` для gnu-тулчейна (только эта машина).
- Аудио: feature `audio` у macroquad (quad-snd).
- Кириллический шрифт из `C:\Windows\Fonts\` (Segoe UI → Arial → Tahoma).

## Ограничения

- Незавершённый забег не сохраняется; рекорды и золото пишутся после итогов.
- Рендер — immediate mode без батчинга; музыка — простой луп без вариаций.


## Версия 5.11.0 — Hidden Dominion

В переходах между биомами открываются тайные комнаты-испытания с отдельными целями и наградами. Победы над двумя тайными боссами теперь дают постоянные трофеи: каждый открытый трофей добавляет 1,5% к мощи и удаче. Прогресс комнат и трофеи тайных боссов сохраняются. Подробности — в `CHANGELOG-5.11.0.md`.

```

---

## `AGENTS.md`

```markdown
﻿# AGENTS.md — инструкции для агента (Codex / любой coding agent)

Этот файл читается автоматически. Он короткий и обязательный. Подробности — в
[HANDOFF.md](HANDOFF.md), бэклог — в [NEXT_TASKS.md](NEXT_TASKS.md).

## Проект

`arena` — мини-движок и законченная survivor-like игра на Rust + macroquad
(Windows, gnu-тулчейн). 195 тестов, ~16 500 строк, UI на русском, ассетов нет:
графика — примитивы, звук и музыка синтезируются в WAV в рантайме.

## Быстрый старт

Окружение на этой машине уже настроено, но agent-сессии нужны явные переменные:

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo test                # 195 тестов, должны быть зелёными
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1   # баланс-харнесс
cargo build --release     # бинарник: D:\rust\targets\arena\release\arena.exe
```

На этой машине сборка перенаправлена в `D:/rust/targets/arena` локальным
`.cargo/config.toml` (он в `.gitignore` и в репозиторий не попадает). На чистой машине
ничего настраивать не нужно — Cargo соберёт в `./target`; переносимая версия конфига —
`.cargo/config.toml.example`.

Полная проверка одной командой:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
```

Свежие скриншоты всех экранов:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1
```

## Жёсткие правила

1. **Сначала тест, потом фича.** Любая новая логика в `src/game.rs`/`audio.rs`/`meta.rs`
   покрывается юнит-тестами в том же файле. `cargo test` должен оставаться зелёным.
2. **Ядро — только `std`.** `macroquad` разрешён только в `src/main.rs` (и в
   реэкспорте через `arena::` нельзя). Внешние крейты не добавлять: gnu-тулчейн без
   Windows SDK, `-lm`/`cc`-зависимости сломают сборку. Единственная зависимость —
   `macroquad` с фичей `audio`.
3. **Ноль предупреждений.** `cargo fmt --check` и `cargo clippy --all-targets` должны
   быть чистыми; не подавляй линты без причины.
4. **Детерминизм.** Симуляция идёт фиксированным шагом 60 Гц (`STEP`), весь рандом —
   через `Rng` с сидом. Не используй `rand`, время и порядок хеш-таблиц в игровой логике.
5. **Локализация.** Все новые пользовательские строки — на русском. UI-строки должны
   состоять из ASCII + кириллицы (шрифт Segoe UI); эмодзи и экзотические символы не
   добавлять.
6. **Кодировка — критично.** Не используй PowerShell `Get-Content`/`Set-Content` и
   `Out-File` для правки `.rs`/`.md`: в этой среде они перекодируют UTF-8 и портят
   кириллицу. Используй редактор/`apply_patch`/`python -Encoding utf-8`-safe инструменты.
7. **Сборка на этой машине идёт на D:** (локальный `.cargo/config.toml` → `D:/rust/targets/arena`):
   mingw-линкер не умеет длинные пути с кириллицей. Файл не коммитится; на другой машине
   сборка по умолчанию, менять ничего не нужно.
8. **Не ломай UX-контракт**: экраны/клавиши/демо-режимы перечислены в HANDOFF.md;
   меняя управление или формат сейва — обнови README и `HANDOFF.md`.

## Проверка перед сдачей (Definition of Done)

- [ ] `scripts/verify.ps1` проходит целиком (fmt, clippy, тесты, release).
- [ ] Новые/изменённые экраны обновлены скриншотами (`scripts/capture-screens.ps1`).
- [ ] README обновлён (если менялись механики/управление/версия).
- [ ] Версия в `Cargo.toml` поднята, коммит с осмысленным сообщением.
- [ ] Демо-режимы (`--demo ...`) не сломаны.

## Карта кода (кратко)

| Файл | Ответственность |
|---|---|
| `src/game.rs` | правила: статы, оружие/эволюции, пассивки, враги, боссы, снаряды, зоны, мины, пикапы, директор волн, карточки, бесконечный режим |
| `src/main.rs` | экраны, ввод, рендер, звуковой банк/музыка, шрифт, мини-карта, демо-режимы |
| `src/bot.rs` | детерминированный headless-бот (`Bot::decide`), им играют харнесс и демо-режимы |
| `src/balance.rs`, `src/bin/balance.rs` | прогон забегов бота, агрегаты, таблица/JSON; CLI-харнесс баланса (без macroquad) |
| `src/audio.rs` | синтез WAV (осцилляторы/шум/огибающие) + музыкальный луп и звуки |
| `src/meta.rs` | золото, постоянные улучшения, рекорды, достижения, сейв |
| `src/characters.rs` | шесть персонажей, три открываются достижениями |
| `src/ecs.rs`, `src/spatial.rs`, `src/time.rs` | сущности, grid, фиксированный шаг |
| `src/camera.rs`, `src/particles.rs`, `src/floating.rs`, `src/math.rs`, `src/rng.rs` | камера/тряска, частицы, текст урона, математика, сид |
| `src/profile.rs`, `src/menu.rs` | сводка профиля, арсенал и навигация главного меню (headless-тесты) |

Порядок систем в кадре (`Game::update`) и известные ограничения — в HANDOFF.md.

## Git

История линейная, тег `v5.18.0`. Сообщения коммитов: `arena <версия>: <что сделано>`
(примеры: `arena 4.0: procedural music, ...`). Работай в `main` и коммить по завершении
каждой задачи, чтобы изменения можно было ревьюить.

```

---

## `HANDOFF.md`

```markdown
# HANDOFF — Arena Survivor 5.18.0 (Wild Frontier)

## Состояние проверки (Windows, 2026-12-11)

- Версия 5.18.0, тег `v5.18.0`; **195 тестов** (192 lib + 2 bin), fmt/clippy/release — зелёные.
- Биомы: добавлены `CrystalAbyss` («Кристальная бездна») и `StormSpire` («Грозовой шпиль»);
  цикл `for_wave` — 8 регионов (волны 25 и 29 в бесконечном режиме). Свои scaling,
  hazard_profile, enemy_mix, испытание, тайная комната, страж и бестиарий; события арены
  с новыми смещениями.
- Мышь: клики в главном меню, титуле (карточки + кнопки), профиле (назад/мастерская/
  арсенал), паузе и на итогах; ховер-подсветка. R после проигрыша — в главное меню
  (рестарт по R удалён из `Game::update`), Enter — новый забег.
- Погода биомов в `draw_weather` (рендер): пепел, снег, споры, пузыри, кристаллы, дождь,
  молнии; демо `--demo crystal|storm` и 15 скриншотов.


## Состояние проверки (Windows, 2026-12-10)

- Версия 5.17.0, тег `v5.17.0`; **192 теста**, fmt/clippy/release — зелёные.
- Графика: градиентный бэкдроп с туманностями и параллаксом, виньетка, свечение арены,
  плитка/руны, многослойные свечения сущностей, лазер прицела, трассеры, тени/подсветка
  пикапов, свечение HUD-полос и мини-карты, градиентные панели меню/профиля.
- Изменения только в `main.rs` (рендер); симуляция, детерминизм и сохранения не менялись.


## Состояние проверки (Windows, 2026-12-10)

- Версия 5.16.0, тег `v5.16.0`; **192 теста** (190 lib + 2 bin), fmt/clippy/release — зелёные.
- Прицеливание: `InputState.shoot` (ЛКМ), `Game.aim_dir`; при ЛКМ огонь по курсору,
  без ЛКМ — авто-цель; модель оружия смотрит по `aim_dir`.
- Профиль: арсенал 8 оружий × 5 уровней мастерства (+4% урона за уровень), покупка
  за золото клавишами 1–8, ключи `weapon_N` в мета-сейве (старые файлы совместимы).
- Анимации: плащ/покачивание/отдача героя, прыжки врагов, дыхание боссов, пикапы,
  орбы, пыль арены; иконки героев в выборе; раскладка под 1120×630.


## Состояние проверки (Windows, 2026-12-10)

- Версия 5.15.0, тег `v5.15.0`; **187 тестов** (185 lib + 2 bin), fmt/clippy/release — зелёные.
- Экраны: `MainMenu` (вход) → `Title` (герой/сложность) → забег; `Profile` — из меню,
  с титула (`P`), после выхода из забега (`Q` в паузе) и с итогов (`R`).
- Модели: `draw_player`/`draw_enemies` переписаны на процедурные силуэты, у каждого
  вида врага свой силуэт; арена получила градиент, сетку двух уровней, эмблему и HUD-панели.
- Скриншоты: захват по клиентской области окна; добавлены `shot-menu.png` и `shot-profile.png`.
- Профиль/меню: `src/profile.rs` (агрегация мета-прогресса, следующая цель) и
  `src/menu.rs` (навигация) — headless-тесты, рендер в `main.rs`.


## Состояние проверки (Windows, 2026-12-10)

- Версия 5.14.1, тег `v5.14.1`; **182 теста** (180 lib + 2 bin),
  `cargo fmt --check`, `cargo clippy --all-targets` и `cargo build --release` — зелёные.
- 5.14.0: рывок (`Space`), DPS/«потрачено» на итогах, профайлер `F3`, golden-тест
  детерминизма, docs/ARCHITECTURE + determinism-audit, CONTRIBUTING, Issue/PR-шаблоны,
  GitHub Release workflow.
- 5.14.1 по ревью Claude: разовые нажатия буферизуются и отдаются только первому шагу
  симуляции (фикс потери ввода на 144 Гц и двойного `toggle_pause`); HUD рывка поднят
  и больше не перекрывает momentum/синергии; `had_run` не даёт стартовому `Space`
  сжечь рывок; `gold_spent` учитывает рероллы; `gold_spent` и `ability_cooldown`
  сохранены в чекпоинт необязательными ключами без смены версии; шаблоны Issue
  переименованы в `.yml`; release-workflow валидирует тег против `Cargo.toml`.
- Детерминизм: отчёт и состояние через 600 шагов сравниваются побитово; `HashMap`
  в `spatial.rs` — только lookup; `SystemTime::now()` — только выбор сида в `main.rs`.
- Подробности — `CHANGELOG.md`, `docs/` и `VALIDATION_STATUS_5.14.1.md`.


## Изменения 5.8.0

- Добавлен модуль `hero_traits.rs`: шесть героев имеют уникальные пассивные характеристики и подписи способностей.
- За убийство босса каждый герой получает персональную run-local награду; отдельные флаги сейва не нужны.
- Карточки выбора персонажа показывают имя и описание особенности.
- В третьей фазе каждого босса расширяется пул атак и сокращается время предупреждения.
- Постоянные награды за боссов восстанавливаются по `boss_kills`, который уже есть в checkpoint; форматы мета-сейва и run-checkpoint не менялись.
- Подробности и точные значения — в `CHANGELOG-5.8.0.md`.

## Изменения 5.7.0

- Каталог слияний расширен до восьми комбинаций: четыре прежних и четыре новых.
- Новые пары: Аура + Пистолет, Мины + Молния, Ножи + Орбиты, Дробовик + Бумеранг.
- Все пары требуют двух эволюционировавших оружий; слияния производны, не сериализуются и пересчитываются из инвентаря.
- Новые слияния дают стат-бонусы; критический шанс после применения ограничивается 75%.
- Постоянные награды за боссов восстанавливаются по `boss_kills`, который уже есть в checkpoint; форматы мета-сейва и run-checkpoint не менялись.

## Состояние кандидата 5.7.0

| Параметр | Значение |
|---|---|
| Версия | 5.7.0 |
| Зависимости | Без изменений: только macroquad 0.4 с audio |
| Сохранения | Форматы без изменений |
| Проверки | Добавлены unit-тесты; Cargo toolchain в текущем окружении отсутствует |


Репозиторий: <https://github.com/vasilisa202626-maker/arena-survivor>

## Изменения 5.6.0

- Добавлен модуль `arena_events.rs` с восемью детерминированными событиями арены.
- Событие меняет множители HP/скорости/урона, количество спавнов, вероятности тяжёлых/быстрых врагов и интервал элит.
- Событие выбирается из номера волны и биома, без дополнительного обращения к `Rng`.
- HUD показывает имя и описание события.
- Форматы `save.txt` и `run.txt` не менялись; миграция не требуется.
- Новые тесты покрывают каталог, коэффициенты и применение события при создании волны.

## Состояние кандидата 5.6.0

| Параметр | Значение |
|---|---|
| Версия | 5.6.0 |
| Зависимости | Без изменений: только macroquad 0.4 с audio |
| Сохранения | Форматы без изменений |
| Проверки | Исходники и тесты добавлены; Cargo toolchain в текущем окружении отсутствует |

## Изменения 5.5.0

- Перебалансированы все шесть героев: Оракул и Авангард получили sustain для ближнего боя; смягчены штрафы Джаггернаута и Арканиста; Инженер получил небольшую регенерацию.
- Сглажены коэффициенты волн: обычные враги +9.5% HP и +2.5% урона за волну; боссы +17% HP за номер волны.
- Бот адаптирует веса пассивок к здоровью, сильнее учитывает защиту при низком HP и раньше собирает широкий набор оружия.
- Добавлены регрессионные тесты новых правил.
- Баланс-матрица расширена с 24 до 48 батчей: все 6 героев на трёх сложностях и двух наборах сидов, плюс ближние профили Оракула и Авангарда.

## Состояние кандидата

| Параметр | Значение |
|---|---|
| Версия | 5.5.0 |
| Ветка | локальный патч 5.5.0; Git-история не включена в исходный ZIP |
| База | PR #11, Arsenal Ascendant 5.3; интегрировано в main на Windows |
| Проверки | базовая 5.4 проверялась ранее; патч 5.5.0 ожидает fmt/clippy/test/release и новую матрицу 48 батчей |
| Зависимости | только macroquad 0.4 с фичей audio |
| Сохранения | мета-формат v2 с миграцией старых ключей и резервной копией |

## Состав Dominion

- Межволновый магазин: появляется после таймера и зачистки обычной волны либо после убийства босса. Четыре предложения, покупка по клавишам 1–4, переброс R, завершение S. В ассортименте оружие, лечение, максимальное HP, мощь, магнит, золото, жетон переброса и восемь пассивных усилений.
- Боссы: семь архетипов. В кампании Громовержец появляется на волне 9 и использует ускоренный вращающийся луч; Пожиратель бастиона — на волне 12, призывает танков и размечает расширенное минное поле. Страж, Гонитель, Артиллерист и Матриарх сохраняют свои профили; Предвестник остаётся финальным боссом 15-й волны. HUD показывает номер и название фазы.
- Персонажи: Рейнджер, Джаггернаут, Оракул, Арканист, Авангард, Инженер. Три последних открываются достижениями.
- Мета: 10 постоянных улучшений, 14 достижений. Новые улучшения дают скидку магазина и скидку переброса.
- Забег: версия 4 контрольной точки, автосохранение в безопасном магазине между волнами, C в главном меню — продолжить. Сохраняются герой, сложность, волна, таймер, опыт, HP, позиция, золото, оружие с ветвью эволюции, пассивки, реликвии, экипировка, магазинные бонусы и пикапы.

## Экипировка и ветви эволюции

- 8 базовых оружий имеют стандартную и альтернативную ветви эволюции. Альтернативный выбор хранится отдельным флагом `evolved_alt` в записи оружия.
- 6 run-only предметов экипировки, два слота. Каждый предмет даёт стат-бонус и может получить дополнительную синергию с определёнными типами оружия/пассивок.
- Checkpoint v4 записывает `gear=index,quality` и четвёртое поле в строке `weapon=`. Парсер принимает v2/v3: отсутствующее качество считается обычным, старые записи оружия сохраняют стандартную ветвь эволюции.

## Legendary Convergence 5.4

- Четыре уровня качества экипировки: обычный / редкий / эпический / легендарный. Вероятность улучшается от удачи; качество масштабирует эффект.
- Три двухпредметных комплекта: War Drum + Prism Lens, Aegis Coil + Phase Boots, Chrono Spindle + Greed Engine.
- Четыре слияния: Пистолет + Молния, Дробовик + Мины, Орбиты + Аура, Ножи + Бумеранг. Оба оружия должны быть эволюционированы; бонусы производны и восстанавливаются при загрузке.
- Боссы: добавлены Громовержец и Пожиратель бастиона; увеличенный бонус золотом на Проклятой и Кошмаре.
- 6 новых достижений записываются отдельными ключами `ach_*`; массив расширен, старые ключи и золото не меняются.

## Резонансы реликвий

- Четыре пары: EmberCore + BloodChalice (Кровавое пламя), BastionSigil + TitanHeart (Титанический бастион), ChronoGear + VoidPrism (Разлом времени), FortuneDie + GoldScarab (Золотой век).
- Эффекты вычисляются на лету из списка реликвий; они не занимают новый слот, не меняют формат run.txt и не пишутся в meta save.
- HUD показывает названия активных резонансов.

## Сохранения и миграция

- Старый save.txt остаётся читаемым: прежние ключи и восемь уровней улучшений загружаются; два новых уровня и два новых достижения по умолчанию равны нулю.
- Перед заменой save.txt копируется в save.txt.bak; затем временный файл заменяет основной.
- Забег хранится отдельно в run.txt, с версией и копией run.bak.
- Контрольная точка делается только в магазине после зачистки/босса. При восстановлении сохраняются контракт, статистика убийств/урона, серия Momentum, пикапы, текущие предложения магазина и счётчик перебросов. Текущий бой не сериализуется, поскольку точка создаётся после зачистки.

## Ручная проверка, которую отложили

1. Старый save.txt с восемью апгрейдами и достижениями открывается без потери золота, уровней, рекордов и звука.
2. Повторная запись создаёт .bak; повреждённый основной файл позволяет загрузить резервную копию.
3. Обычная волна открывает магазин после таймера и зачистки; босс открывает магазин после победы.
4. Покупки оружия, аптечки, HP, мощи, магнита, золота и жетона применяются корректно; скидки влияют на цены.
5. Все пять босс-профилей появляются на ожидаемых волнах; переходы фаз 2/3 корректно отображаются.
6. Арканист, Авангард и Инженер открываются соответствующими достижениями.
7. Нажать C после перезапуска: герой, волна, HP, оружие, пассивки, реликвии, золото и пикапы восстановлены.
8. Проверить низкое разрешение, полноэкранный режим и читаемость магазина.

**Статус 5.5.0:** исходники обновлены локально. В текущем окружении `cargo`, `rustc` и PowerShell недоступны, поэтому форматирование, clippy, тесты, balance matrix и Windows release build не запускались. Не считать релиз проверенным до выполнения `scripts/verify.ps1` и `scripts/test-balance-matrix.ps1` на целевой Windows-машине.


## Проверка 5.6.0

На целевой машине выполнить:

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
cargo build --release
```

Дополнительно пройти волны 1–15 на всех четырёх биомах и убедиться, что HUD показывает ожидаемые события, элиты появляются с частотой согласно событию, а старые `save.txt` и `run.txt` загружаются без миграции.

**Ограничение проверки:** в среде подготовки нет `cargo`, `rustc` и PowerShell. Компиляция, clippy, unit tests, баланс-матрица и Windows release build не запускались. Не считать кандидат проверенным до выполнения команд выше.


## 5.10.0 — World Dominion

- `Biome::hazard_profile` задаёт детерминированные параметры опасностей каждого из шести биомов.
- `Game::biome_hazard_timer` запускает телеграфируемые зоны в `update_director`; сами взрывы проходят через общий `update_hazards`.
- При входе в биом на волнах 5, 9, 13, 17... возможен тайный сундук (35%); награда использует существующую логику `open_chest`.
- Поля новых систем не сериализуются, формат checkpoint/meta save не менялся.
- `RealmTrial` (`src/trials.rs`) задаёт локальное испытание для каждого биома; очки начисляются в `kill_enemy`, разовая награда идёт в `earned_gold`, прогресс отображается в HUD. Состояние испытания run-local и не сериализуется.


## Состояние 5.11.0

Добавлен модуль `secret_rooms.rs`: детерминированные биомные испытания открываются на переходах волн 5, 9, 13 и далее с шагом 4. Завершение выдаёт золото и сундук. Два тайных босса отмечают постоянные трофеи в `MetaProgress.secret_boss_mask`; каждый трофей добавляет +1,5% мощи и удачи. Маска и прогресс комнаты включены в контрольные точки забега версии 5.11.0.


## Состояние 5.12.0

Добавлены шесть биомных разновидностей противников. Их параметры описаны через `EnemyKind`, а выбор вида при спавне привязан к `BiomeKind`; специальные враги занимают часть обычного состава волн с третьей волны. В испытаниях тайных комнат они засчитываются как обычные убийства. Сохранения не менялись.


## Состояние 5.14.1 (архив)

5.14.0 добавила рывок, DPS/«потрачено» на итогах и профайлер `F3`. 5.14.1 закрывает
находки ревью: буфер разовых нажатий (потеря ввода на 144 Гц, двойная пауза при 2+
шагах), `had_run` для стартового `Space`, HUD рывка ниже строк momentum, рероллы в
`gold_spent`, сохранение `gold_spent`/`ability_cooldown` в чекпоинте (необязательные
ключи, версия не менялась), Issue-шаблоны `.yml`, валидация тега в release-workflow.
Баланс и матрица — `VALIDATION_STATUS_5.14.1.md`.

```

---

## `CONTRIBUTING.md`

```markdown
# Contributing — Arena Survivor

Спасибо, что помогаешь проекту. Короткие правила, чтобы изменения не ломали игру.

## Сетап

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo test
cargo build --release
```

Полный гейт: `powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1`.

## Правила

1. **Сначала тест.** Новая логика в `src/game.rs`, `audio.rs`, `meta.rs`, `run_save.rs`,
   `bosses.rs`, `relics.rs`, `shop.rs` и т.д. — с юнит-тестом в том же модуле.
2. **Ядро — std-only.** `macroquad` только в `main.rs`. Никаких новых зависимостей.
3. **Детерминизм.** Рандом — только через `Rng`; читай
   [`docs/determinism-audit.md`](docs/determinism-audit.md).
4. **Совместимость сохранений.** Меняя `run_save.rs`/`meta.rs`, поднимай версию
   контрольной точки и добавляй миграцию; старые файлы должны читаться.
5. **UI на русском**, строки — ASCII + кириллица (шрифт Segoe UI).
6. **Ноль предупреждений.** `cargo fmt --check`, `cargo clippy --all-targets`.
7. **Демо-режимы** (`--demo ...`) не ломать: на них строятся скриншоты.
8. **Коммиты**: `arena <версия>: <что сделано>`; один PR — одна тема.

## Перед сдачей

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo build --release
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1   # если менялся UI
```

Обнови README/HANDOFF, если менялись механики, управление или версия.

## Ветки и PR

- Ветка от актуального `main`, короткое имя: `feat/..., fix/..., balance/...`.
- В описании PR: что изменено, зачем, как проверено, какие тесты добавлены.
- Балансные изменения — с таблицей «до/после» из харнесса на обоих наборах сидов.

```

---

## `CHANGELOG.md`

```markdown
# Changelog

Полные changelog'и по версиям лежат отдельными файлами:

- [5.13.0 — Boss Dominion](CHANGELOG-5.13.0.md)
- [5.12.0 — Biome Bestiary](CHANGELOG-5.12.0.md)
- [5.11.0 — Hidden Dominion](CHANGELOG-5.11.0.md)
- [5.10.0 — World Dominion](CHANGELOG-5.10.0.md)
- [5.9.0 — Forgotten Realms](CHANGELOG-5.9.0.md)
- [5.8.0 — Heroic Ascension](CHANGELOG-5.8.0.md)
- [5.7.0 — Convergence Ascendant](CHANGELOG-5.7.0.md)
- [5.6.0 — Riftstorm](CHANGELOG-5.6.0.md)
- [5.5.0 — Dominion Reforged](CHANGELOG-5.5.0.md)

## 5.18.0 — Wild Frontier

- Два биома: Кристальная бездна и Грозовой шпиль (scaling, опасности, испытания,
  тайные комнаты, стражи, бестиарий, события); цикл из 8 регионов.
- Погода биомов: пепел, снег, споры, пузыри, кристаллы, дождь и молнии.
- Мышь/кнопки: главное меню, титул, профиль, пауза, итоги, арсенал; ховер-подсветка.
- Фикс: R после проигрыша ведёт в меню (а не перезапускает забег); Enter — ещё раз.
- 195 тестов.

## 5.17.0 — Radiant Arena

- Градиентный фон с туманностями, параллакс-звёздами, виньеткой; свечение сетки,
  границ, плитка пола и руны арены.
- Свечение игрока/врагов, контровой свет, лазер прицела, кольца попаданий, трассеры,
  тени и подсветка пикапов, кольца орбов.
- Градиентные HP/XP/босс-полосы с делениями, свечение панелей HUD, мини-карта с пульсом.
- Градиентные панели меню/профиля, свечение выбранного пункта и активной карточки.
- Только рендер: 192 теста, детерминизм и сейвы не затронуты.

## 5.16.0 — Weapon Command

- Ручное прицеливание ЛКМ: огонь по курсору, оружие поворачивается по выстрелу.
- Арсенал в профиле: 8 оружий × 5 уровней мастерства (+4% урона), покупка за золото,
  сохранение `weapon_N`, совместимость со старыми сейвами.
- Иконки героев в выборе, больше анимаций (плащ, отдача, прыжки врагов, пикапы, орбы,
  пыль арены), компактная раскладка title/профиля под 1120×630.
- 192 теста.

## 5.15.0 — Dominion Profiles

- Главное меню входа (Играть/Профиль/Мастерская/Выход) с клавиатурной навигацией.
- Экран профиля игрока: сводка, достижения 14, мастерская, трофеи, следующая цель.
- Выход из забега в профиль (Q в паузе, R на итогах); E — в главное меню.
- Процедурные модели игрока и всех видов врагов, арена с градиентом/эмблемой, HUD-панели.
- Захват скриншотов по клиентской области; новые кадры menu/profile.
- 187 тестов (profile/menu headless).

## 5.14.1 — фиксы по ревью

- Ввод: накопление разовых нажатий до первого шага (144 Гц), без двойной паузы.
- HUD рывка больше не перекрывает momentum/синергии; `Space` на титуле не тратит рывок.
- `gold_spent` учитывает рероллы; «потрачено» и кулдаун рывка в чекпоинте (опционально).
- Issue-шаблоны `.yml`; release-workflow валидирует тег против `Cargo.toml`.
- Тесты: 182; побитовый тест детерминизма и тест буфера ввода.

## 5.14.0 — активная способность, статистика и инфраструктура

- **Рывок** (`Space`): короткий рывок с неуязвимостью 0.35 с, кулдаун 5 с;
  HUD-индикатор готовности; бот использует рывок, когда окружён или на низком HP.
- **Статистика забега**: DPS и «золото собрано / потрачено» на экране итогов;
  покупки в магазине учитываются в `gold_spent`.
- **Профайлер** (`F3`): FPS, время update/draw, число врагов/снарядов/зон.
- **Тесты**: рывок, использование рывка ботом, учёт потраченного золота,
  golden-тест детерминизма (`same_seed_reports_are_identical`), аудит детерминизма.
- **Инфраструктура**: `docs/ARCHITECTURE.md`, `docs/determinism-audit.md`,
  `CONTRIBUTING.md`, шаблоны Issue/PR, GitHub Release workflow для Windows-сборки.

```

---

## `VALIDATION_STATUS_5.18.0.md`

```markdown
# Статус проверки 5.18.0 — Wild Frontier

## Проверено на Windows (2026-12-11)

- `cargo fmt --check` — pass.
- `cargo clippy --all-targets` — pass (0 предупреждений).
- `cargo test` — **195 тестов** (192 lib + 2 bin), 0 падений.
- `cargo build --release` — pass.
- Скриншоты: 15/15 (добавлены `crystal` и `storm`).

## Новое

- Биомы: `CrystalAbyss` и `StormSpire`; цикл `for_wave` — 8 регионов. Для каждого:
  scaling, опасности, испытание, тайная комната, страж (`Broodmother`/`Stormcaller`),
  бестиарий и события арены.
- Погода биомов в рендере: пепел/угли, снег, споры, пузыри, кристаллические осколки,
  дождь и вспышки молний; демо `--demo crystal|storm`.
- Мышь: клики в главном меню, титуле, профиле, паузе и на итогах; кнопки с ховером.
- Фикс R: после проигрыша — выход в главное меню; Enter — новый забег; P — профиль.
- Тесты: `restart_input_is_ignored_on_game_over`, покрытие стражей всех 8 биомов,
  идентичность новых биомов.

## Примечание

Баланс новых биомов — стартовый (по аналогии с существующими), требует замера
матрицей после пользовательского тестирования. Погода/кнопки — только рендер/UI.

```

---

## `docs/ARCHITECTURE.md`

```markdown
# Architecture — Arena Survivor

Живой документ. Если меняешь структуру — обнови этот файл и `HANDOFF.md`.

## Слои

| Слой | Файлы | Знает про окно? |
|---|---|---|
| ядро/симуляция | `game.rs`, `bot.rs`, `balance.rs`, `biomes.rs`, `bosses.rs`, `contracts.rs`, `fusion.rs`, `gear.rs`, `hero_traits.rs`, `momentum.rs`, `relics.rs`, `run_save.rs`, `secret_rooms.rs`, `shop.rs`, `synergy.rs`, `trials.rs`, `arena_events.rs`, `meta.rs`, `characters.rs`, `rng.rs`, `ecs.rs`, `spatial.rs`, `time.rs`, `math.rs`, `particles.rs`, `floating.rs`, `camera.rs` | нет |
| синтез звука | `audio.rs` | нет (только байты WAV) |
| рендер/окно/ввод | `main.rs` | да (macroquad) |
| CLI-харнесс | `bin/balance.rs` | нет |

Правило: `macroquad` — только в `main.rs`. Ядро проверяется headless (`cargo test`).

## Экраны и навигация

`main.rs` хранит `Screen`: `MainMenu` (вход) → `Title` (выбор героя/сложности) →
забег; `MetaShop` (мастерская) и `Profile` (профиль игрока) — вспомогательные экраны
с возвратом. Из паузы `Q` выводит в профиль, `E` — в главное меню; с итогов `R` —
в профиль, `Esc` — в меню. Логика навигации/сводки профиля — `src/menu.rs` и
`src/profile.rs` (без macroquad, с тестами), отрисовка — `main.rs`.

## Кадр

Фиксированный шаг 60 Гц (`time.rs`), `main.rs` накапливает реальное время и делает
0..N шагов `Game::update(STEP, &InputState, &MetaProgress)`.

Порядок систем в `Game::update` (важен для детерминизма):

1. переходы состояний (`GameOver/Victory`, `Paused`, `Shop`, `LevelUp`);
2. кулдаун рывка: `update_ability` (кулдаун, инвул, событие) → `move_player`
   (обычное движение + смещение рывка), камера;
3. `rebuild_spatial` → `move_enemies` → `apply_hits` (урон **по врагам**);
4. `update_weapons`, `update_bullets`, `update_enemy_bullets`, `update_boss_beams`,
   `update_mines`, `update_hazards`, `update_pickups`;
5. контракт, `update_director`; если состояние ещё `Playing` — `contact_damage`
   (урон **по игроку**, проверяет `invuln`) и проверка смерти;
6. события для звука.

В `main.rs` разовые нажатия (`Space`, выбор карточки, пауза) копятся между кадрами и
отдаются только первому шагу симуляции: при 144 Гц в большинстве кадров 0 шагов, иначе
нажатие теряется, а при 2+ шагах — дублируется.

## Прицеливание и мастерство

- `InputState.shoot` — ЛКМ; `Game.aim_dir` — фактическое направление последнего выстрела.
  При ЛКМ оружие стреляет по курсору, без ЛКМ — по ближайшей цели; рендер оружия в
  `draw_player` использует `aim_dir`, а не позицию мыши.
- `MetaProgress.weapon_levels[8]` — постоянное мастерство оружия (0..5). `Game::new`
  копирует его в `weapon_mastery`, `weapon_mastery_mult()` даёт +4% урона за уровень.
  Ключи сейва `weapon_N` необязательны, старые файлы читаются.

## Детерминизм

- Весь рандом — через `Rng` (xorshift-подобный, сид задаётся при старте). Никаких
  `rand`, `thread_rng`, времени в игровой логике.
- `HashMap` встречается только как **lookup** в `spatial.rs`: порядок обхода задаётся
  координатными циклами и порядком вставки (порядок `Slab`), а не итерацией хэш-таблицы.
- `SystemTime::now()` — только в `main.rs` для выбора сида нового забега.
- Демо-режимы и харнесс используют фиксированные сиды, поэтому воспроизводимы.
- Golden-проверки: `balance::tests::same_seed_reports_and_state_are_bitwise_identical`
и `bot`-тесты.

Подробнее: [`determinism-audit.md`](determinism-audit.md).

## Сохранения

- Мета: `%LOCALAPPDATA%\arena\save.txt`, формат `key=value`, парсер терпим к мусору.
- Забег: `%LOCALAPPDATA%\arena\run.txt`, версия контрольной точки в `run_save.rs`
  (`RUN_SAVE_VERSION`), чтение старых версий — через миграцию/опциональные поля.
- Трофеи тайных боссов — `secret_boss_mask` в мета-сейве.
- Формат — обычный текст (не serde/bincode), чтобы сохранять совместимость вручную.

## Как добавить контент

- **Оружие**: `WeaponKind` в `game.rs` (name/evolved/description/evolution_passive/
  base_damage/base_cooldown/color) + ветка в `update_weapons` + при необходимости
  слияние в `fusion.rs`. Обязательно тест.
- **Враг**: `EnemyKind` (профиль, цвет, радиус) + спавн в `spawn_wave`/биоме
  (`biomes.rs`). Тест на профиль/спавн.
- **Биом**: `BiomeKind` в `biomes.rs` (цвета, scaling, пул врагов, опасности,
  испытание в `trials.rs`, комната в `secret_rooms.rs`).
- **Босс**: `BossArchetype` в `bosses.rs` (профиль + фазы/атаки) и выбор в `spawn_boss`.
- **Реликвия/гир/слияние**: `relics.rs`/`gear.rs`/`fusion.rs`, не забыть про
  совместимость индексов контрольных точек.

## Инструменты

- `cargo test` — юнит-тесты ядра.
- `scripts/verify.ps1` — fmt + clippy + tests + release build.
- `scripts/capture-screens.ps1` — демо-экраны (`--demo ...`) в PNG.
- `scripts/test-balance-matrix.ps1` — матрица 6 героев × 3 сложности × 2 набора сидов.
- `F3` в игре — профайлер: FPS, update/draw ms, количество сущностей.
- `Space` — рывок с неуязвимостью и кулдауном 5 с (HUD внизу слева).

```

---

## `docs/determinism-audit.md`

```markdown
# Аудит детерминизма

Цель: одинаковый `(seed, character, difficulty, meta)` всегда даёт одинаковый забег.

## Проверено

- [x] В `src/` (кроме `main.rs`) нет `rand`, `thread_rng`, `Instant::now`,
  `SystemTime::now` — весь рандом идёт через `Rng`.
- [x] `Rng` создаётся из сида; `Game::new_with_difficulty(..., seed)` не читает
  глобальное состояние.
- [x] Порядок обхода `Slab` (ECS) детерминирован: сущности перебираются по индексам,
  без хэш-таблиц.
- [x] `spatial.rs` использует `HashMap` **только для lookup** по ключу-ячейке.
  Порядок результата задаётся циклами `x`/`y` и порядком вставки сущностей в ячейку,
  а не итерацией `HashMap`. `clear()` и `retain()` порядком не влияют.
- [x] Игровое время — `elapsed` внутри `Game`, шаг фиксированный (`STEP = 1/60`).
  `mq::get_time()` используется только для рендера/анимаций в `main.rs`.
- [x] `SystemTime::now()` — только `next_seed()` в `main.rs` при старте нового забега
  (это источник сида, а не часть симуляции).
- [x] Бот (`bot.rs`) детерминирован: весь рандом — из переданного `Rng`, решения —
  функции состояния игры.
- [x] Харнесс использует фиксированные сиды, отчёт — функция от аргументов.
- [x] Golden-тесты: `balance::tests::same_seed_reports_and_state_are_bitwise_identical`
  (отчёт + отпечаток состояния через 600 шагов), тесты бота, тесты спавна.

## Как перепроверить

```powershell
Select-String -Path src\*.rs -Pattern "thread_rng|rand::|SystemTime|Instant::now" -Encoding UTF8
Select-String -Path src\*.rs -Pattern "HashMap|HashSet" -Encoding UTF8
cargo test
cargo run --release --bin balance -- --runs 5 --seed 4242 --json
cargo run --release --bin balance -- --runs 5 --seed 4242 --json
```

Два последних прогона должны дать побайтово одинаковый JSON.

## Правила для изменений

1. Новый рандом — только `Rng` из `Game.rng`; не создавать локальные генераторы в
   игровой логике.
2. Не итерировать `HashMap`/`HashSet` в симуляции. Если нужен детерминированный
   порядок — `BTreeMap`, `Vec` или сортировка по `Entity`.
3. Не использовать реальное время в `Game::update`.
4. Любая новая система — тест с фиксированным сидом (достаточно повторить прогон
   дважды и сравнить отчёт).
5. Числа баланса платформо-зависимы в последних знаках (`sin`/`cos` из libm), поэтому
   сравнивать прогоны только на одной платформе.

```

---

## `.github/workflows/rust-ci.yml`

```yaml
name: Rust quality gate

on:
  pull_request:
    branches: [main]
  push:
    branches: [main]

permissions:
  contents: read

concurrency:
  group: rust-ci-${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

jobs:
  verify:
    name: Format, lint, test, release build
    runs-on: ubuntu-latest
    timeout-minutes: 20
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Install stable Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Cache Cargo
        uses: Swatinem/rust-cache@v2

      # macroquad с фичей audio на Linux тянет alsa-sys: нужны заголовки ALSA.
      - name: Install Linux audio build dependencies
        run: sudo apt-get update && sudo apt-get install -y libasound2-dev pkg-config

      - name: Check formatting
        run: cargo fmt --all -- --check

      - name: Run Clippy
        run: cargo clippy --all-targets -- -D warnings

      - name: Run tests
        run: cargo test --all-targets

      - name: Build release
        run: cargo build --release

```

---

## `.github/workflows/release.yml`

```yaml
name: Windows release build

on:
  push:
    tags:
      - "v*"
  workflow_dispatch:

permissions:
  contents: write

jobs:
  build-windows:
    name: Build arena.exe and attach to release
    runs-on: windows-latest
    timeout-minutes: 30
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Install stable Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Cache Cargo
        uses: Swatinem/rust-cache@v2

      - name: Validate tag matches Cargo version
        shell: pwsh
        env:
          REF_TYPE: ${{ github.ref_type }}
          REF_NAME: ${{ github.ref_name }}
        run: |
          if ($env:REF_TYPE -ne "tag") {
            throw "Release workflow must run from a version tag (vX.Y.Z), got '$env:REF_NAME'"
          }
          $tag = $env:REF_NAME.TrimStart("v")
          $version = (Select-String -Path Cargo.toml -Pattern '^version = "([^"]+)"').Matches[0].Groups[1].Value
          if ($tag -ne $version) {
            throw "Tag $tag does not match Cargo.toml version $version"
          }

      - name: Quality gate
        shell: pwsh
        run: |
          cargo fmt --check
          cargo clippy --all-targets -- -D warnings
          cargo test

      - name: Build release
        run: cargo build --release --bin arena

      - name: Package
        shell: pwsh
        run: |
          New-Item -ItemType Directory -Force -Path dist | Out-Null
          Copy-Item target/release/arena.exe dist/arena.exe
          Copy-Item README.md dist/README.md
          Copy-Item AGENTS.md dist/AGENTS.md
          Copy-Item HANDOFF.md dist/HANDOFF.md
          Compress-Archive -Path dist/* -DestinationPath dist/arena-windows.zip -Force

      - name: Attach to GitHub Release
        uses: softprops/action-gh-release@v2
        with:
          files: |
            dist/arena.exe
            dist/arena-windows.zip
          fail_on_unmatched_files: true

```

---

## `scripts/capture-screens.ps1`

```powershell
﻿# Автоматические скриншоты всех экранов через демо-режимы.
# Запуск: powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1
# Параметры:
#   -Demos @("title","run","hazard")  какие демо снять (по умолчанию все)
#   -NoBuild                          не пересобирать release-бинарник
# Результат: shot-<demo>.png в корне проекта + screenshot.png (копия run).
#
# Важно: stdout/stderr игры перенаправляются в файлы. Без этого PowerShell/DSh
# виснет, ожидая закрытия pipe, потому что GUI-процесс живёт до Stop-Process.
param(
    [string[]]$Demos = @(
        "menu", "profile", "title", "run", "crystal", "storm", "weapons", "levelup", "bossfight",
        "hazard", "pause", "victory", "endless", "gameover", "meta"
    ),
    [switch]$NoBuild
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = "D:\rust\up" }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = "D:\rust\cargo" }
if ((Test-Path "D:\rust\cargo\bin") -and ($env:PATH -notlike "*D:\rust\cargo\bin*")) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

if (-not $NoBuild) {
    Write-Host "== building release ==" -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
}
$exe = Join-Path $root "arena.exe"
$release = "D:\rust\targets\arena\release\arena.exe"
if (Test-Path $release) {
    Copy-Item $release $exe -Force
} elseif (-not (Test-Path $exe)) {
    throw "arena.exe not found: build it first"
}
if (-not (Test-Path $exe)) { throw "arena.exe not found: build it first" }

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class CaptureWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[CaptureWin32]::SetProcessDPIAware() | Out-Null

$tempOut = Join-Path $env:TEMP "arena-capture-out.txt"
$tempErr = Join-Path $env:TEMP "arena-capture-err.txt"
$captured = 0

function Capture-Demo {
    param([string]$Demo)

    $process = Start-Process -FilePath $exe -ArgumentList @("--demo", $Demo) -PassThru `
        -RedirectStandardOutput $tempOut -RedirectStandardError $tempErr

    for ($i = 0; $i -lt 120; $i++) {
        Start-Sleep -Milliseconds 150
        $process.Refresh()
        if ($process.HasExited) { break }
        if ($process.MainWindowHandle -ne 0) { break }
    }
    Start-Sleep -Seconds 3
    $process.Refresh()

    if ($process.HasExited -or $process.MainWindowHandle -eq 0) {
        Write-Warning "no window for demo '$Demo' (exited=$($process.HasExited))"
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
        return $false
    }

    # Другие окна (браузер, чат) могут перекрывать игру: поднимаем окно поверх всех
    # и отдаём ему фокус, иначе CopyFromScreen снимет чужой интерфейс.
    [CaptureWin32]::ShowWindow($process.MainWindowHandle, 9) | Out-Null
    [CaptureWin32]::SetWindowPos($process.MainWindowHandle, [IntPtr](-1), 60, 60, 0, 0, 0x0003) | Out-Null
    [CaptureWin32]::BringWindowToTop($process.MainWindowHandle) | Out-Null
    [CaptureWin32]::SetForegroundWindow($process.MainWindowHandle) | Out-Null
    Start-Sleep -Milliseconds 700

    $rect = New-Object CaptureWin32+RECT
    [CaptureWin32]::GetClientRect($process.MainWindowHandle, [ref]$rect) | Out-Null
    $origin = New-Object CaptureWin32+POINT
    [CaptureWin32]::ClientToScreen($process.MainWindowHandle, [ref]$origin) | Out-Null
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    if ($width -le 0 -or $height -le 0) {
        Write-Warning "empty window rect for '$Demo'"
        Stop-Process -Id $process.Id -Force
        return $false
    }

    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, (New-Object System.Drawing.Size $width, $height))
    $file = Join-Path $root ("shot-{0}.png" -f $Demo)
    $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $bitmap.Dispose()

    [CaptureWin32]::SetWindowPos($process.MainWindowHandle, [IntPtr](-2), 0, 0, 0, 0, 0x0003) | Out-Null
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
    Write-Host ("captured {0} ({1}x{2})" -f (Split-Path $file -Leaf), $width, $height) -ForegroundColor Green
    return $true
}

foreach ($demo in $Demos) {
    if (Capture-Demo -Demo $demo) { $captured++ }
    Start-Sleep -Milliseconds 400
}

$runShot = Join-Path $root "shot-run.png"
if (Test-Path $runShot) { Copy-Item $runShot (Join-Path $root "screenshot.png") -Force }

Remove-Item $tempOut, $tempErr -Force -ErrorAction SilentlyContinue
Write-Host ""
Write-Host ("screenshots captured: {0}/{1}" -f $captured, $Demos.Count) -ForegroundColor Cyan
if ($captured -eq 0) { exit 1 }
exit 0

```

---

## `scripts/test-balance-matrix.ps1`

```powershell
﻿$ErrorActionPreference = "Stop"

# Полная матрица: все 6 персонажей × 3 сложности × 2 набора сидов.
# Оракул и Авангард дополнительно прогоняются с ближней политикой.
$characters = @("ranger", "juggernaut", "oracle", "arcanist", "vanguard", "engineer")
$difficulties = @("normal", "cursed", "nightmare")
$seedSets = @("1-100", "1000-1100")

$timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$outputPath = Join-Path $PSScriptRoot "..\balance-results-$timestamp.jsonl"
$results = [System.Collections.Generic.List[string]]::new()

foreach ($character in $characters) {
    foreach ($difficulty in $difficulties) {
        foreach ($seedSet in $seedSets) {
            Write-Host "Баланс: $character / $difficulty / $seedSet / kite"
            $output = & cargo run --release --quiet --bin balance -- --character $character --difficulty $difficulty --seed-set $seedSet --policy kite --json
            if ($LASTEXITCODE -ne 0) {
                throw "Харнесс завершился с ошибкой: $character / $difficulty / $seedSet / kite"
            }
            $results.Add(($output -join "").Trim())
        }
    }
}

foreach ($character in @("oracle", "vanguard")) {
    foreach ($difficulty in $difficulties) {
        foreach ($seedSet in $seedSets) {
            Write-Host "Баланс: $character / $difficulty / $seedSet / melee"
            $output = & cargo run --release --quiet --bin balance -- --character $character --difficulty $difficulty --seed-set $seedSet --policy melee --json
            if ($LASTEXITCODE -ne 0) {
                throw "Харнесс завершился с ошибкой: $character / $difficulty / $seedSet / melee"
            }
            $results.Add(($output -join "").Trim())
        }
    }
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$fullOutputPath = [System.IO.Path]::GetFullPath($outputPath)
[System.IO.File]::WriteAllLines($fullOutputPath, $results, $utf8NoBom)
Write-Host ""
Write-Host "Готово: $fullOutputPath"
Write-Host "Записано JSON-строк: $($results.Count) (ожидается 48)"

```

---

## `scripts/verify.ps1`

```powershell
﻿# Полный quality gate проекта arena.
# Запуск: powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
# Параметр -SkipBuild пропускает release-сборку (для быстрой проверки логики).
param([switch]$SkipBuild)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Окружение этой машины (не перезаписываем, если уже задано).
if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = "D:\rust\up" }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = "D:\rust\cargo" }
if ((Test-Path "D:\rust\cargo\bin") -and ($env:PATH -notlike "*D:\rust\cargo\bin*")) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

Write-Host "== project: $root" -ForegroundColor Cyan
cargo --version
rustc --version

$failed = @()
function Invoke-Step {
    param([string]$Name, [scriptblock]$Command)
    Write-Host ""
    Write-Host "== $Name ==" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name" -ForegroundColor Red
        $script:failed += $Name
    }
}

Invoke-Step "cargo fmt --check" { cargo fmt --check }
Invoke-Step "cargo clippy --all-targets" { cargo clippy --all-targets }
Invoke-Step "cargo test" { cargo test }
if (-not $SkipBuild) {
    Invoke-Step "cargo build --release" { cargo build --release }
}

$exe = "D:\rust\targets\arena\release\arena.exe"
if (Test-Path $exe) {
    $size = [math]::Round((Get-Item $exe).Length / 1MB, 2)
    Write-Host ""
    Write-Host "binary: $exe ($size MB)" -ForegroundColor DarkGray
}

Write-Host ""
if ($failed.Count -gt 0) {
    Write-Host ("FAILED STEPS: " + ($failed -join ", ")) -ForegroundColor Red
    exit 1
}
Write-Host "ALL CHECKS PASSED" -ForegroundColor Green
exit 0

```
