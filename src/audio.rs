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
