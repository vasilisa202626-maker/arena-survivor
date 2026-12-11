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
        CharacterKind::Chronomancer => "chronomancer",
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
