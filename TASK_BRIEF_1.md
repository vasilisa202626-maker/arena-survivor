# TASK_BRIEF_1 — баланс-харнесс и headless-бот

Подробный бриф на первую задачу из [NEXT_TASKS.md](NEXT_TASKS.md) (P0 №1).
Сделай её отдельным коммитом, не меняя балансных чисел — цель сначала измерять.

## Контекст

`arena` — survivor-like на Rust + macroquad. Ядро (`src/lib.rs` + модули, кроме
`main.rs`) не знает про окно: `Game::update(dt, &InputState, &MetaProgress)` —
чистая симуляция с фиксированным шагом. Сейчас никакого баланс-инструментария нет:
единственный «бот» живёт в `src/main.rs` (`fn simulate`) и используется только для
демо-скриншотов, из тестов/CLI он недоступен, и он завязан на рендер.

Нужно вынести детерминированного headless-бота в библиотеку, построить на нём
харнесс, который прогоняет N забегов и печатает метрики, покрыть это тестами.

## Что сделать

### 1. `src/bot.rs` — детерминированный бот (std-only)

```rust
pub struct Bot { pub policy: BotPolicy }

pub struct BotPolicy {
    pub kite_radius: f32,      // держит дистанцию до ближайшего врага
    pub prefer_evolutions: bool,
    pub passive_weights: [f32; 8], // приоритеты пассивок по PassiveKind
}

impl Bot {
    pub fn new() -> Bot;
    /// Решение на текущий кадр: движение, прицел, выбор карточки.
    pub fn decide(&mut self, game: &Game, rng: &mut Rng) -> InputState;
    /// Выбор карточки левелапа по индексу (0..3).
    pub fn pick_choice(&mut self, game: &Game, choices: &[Choice]) -> Option<usize>;
}
```

Требования:
- бот читает только публичные поля/методы `Game` (`state`, `player`, `enemies`,
  `weapons`, `passives`, `wave`, ...) и заполняет `InputState`:
  `move_dir`, `aim`, `choose_upgrade`, `reroll`, `skip`;
- движение — кайтинг: к ближайшему врагу спиной, отдавать приоритет гемам/пикапам,
  не выходить за границы арены (`ARENA_HALF`);
- выбор карточки: эволюции первыми, затем оружие (не maxed), затем пассивки по
  весам, иначе золото; реролл — если все варианты «плохие» и есть заряды;
- детерминизм: всё случайное — из переданного `Rng`, никаких `rand`/времени.

### 2. `src/balance.rs` — прогон и агрегаты (std-only)

```rust
pub struct RunReport {
    pub seed: u64,
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    pub victory: bool,
    pub waves: u32,
    pub kills: u32,
    pub seconds: f32,
    pub level: u32,
    pub gold: u64,
    pub damage_dealt: f64,
    pub damage_taken: f64,
}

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

pub fn run_one(seed: u64, character: CharacterKind, difficulty: Difficulty, meta: &MetaProgress) -> RunReport;
pub fn run_batch(runs: u32, seed_base: u64, character: CharacterKind, difficulty: Difficulty, meta: &MetaProgress) -> BatchReport;
```

- шаг симуляции `1.0 / 60.0`, лимит времени (например 15 минут симуляции),
  выход по `State::Victory` / `State::GameOver`;
- на `State::LevelUp` бот выбирает карточку и продолжает;
- `run_batch` детерминирован: при одинаковых аргументах — одинаковый отчёт.

### 3. `src/bin/balance.rs` — CLI-харнесс

```text
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
cargo run --release --bin balance -- --runs 50 --character oracle --difficulty nightmare --json
```

- аргументы: `--runs`, `--seed`, `--difficulty normal|cursed|nightmare`,
  `--character ranger|juggernaut|oracle`, `--json` (машинный вывод), `--help`;
- печатает таблицу: `runs, win_rate, mean_waves, mean_seconds, mean_kills, mean_level,
  mean_damage_dealt, mean_damage_taken` + мини-гистограмму волн;
- никакого macroquad и рендера; только `arena::`.

### 4. Переиспользование в `src/main.rs`

Заменить локальный `simulate`-ИИ в `main.rs` на `arena::bot::Bot` (демо-режимы должны
работать как раньше; если кадры демо изменились — пересобери скриншоты
`scripts/capture-screens.ps1`).

### 5. Тесты (обязательно)

- `bot_determinism`: два прогона `run_one` с одинаковым сидом дают одинаковый отчёт.
- `bot_picks_evolution_when_available`: при готовой эволюции бот выбирает её.
- `bot_moves_away_from_nearest_enemy`: на кадре `move_dir` направлен от врага.
- `bot_skips_when_no_good_choice` / `bot_rerolls`: поведение на плохом пуле.
- `batch_aggregates_are_sane`: `win_rate` ∈ [0,1], средние не NaN, `runs == N`.
- `simulation_reaches_wave_1`: любой прогон доходит минимум до 1-й волны.
- не сломать существующие 74 теста.

### 6. Документация

- README: раздел «Баланс и харнесс» — команды запуска, как читать таблицу,
  базовая линия (100 прогонов, Normal) в таблице;
- HANDOFF: 2–3 строки про новые модули и бинарник.

## Приёмка

- [ ] `cargo test` — старые 74 + новые, всё зелёное.
- [ ] `cargo clippy --all-targets` и `cargo fmt --check` — чисто.
- [ ] `cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1`
  завершается за разумное время (ориентир: < 60 с) и печатает таблицу.
- [ ] Демо-режимы `--demo run|bossfight|weapons` работают, скриншоты свежие.
- [ ] README/HANDOFF обновлены, версия не поднимается (это инструментальный коммит).

## Ограничения

- Ядро — только `std`, без новых крейтов. `macroquad` — только `main.rs`;
  бинарник `balance` его не использует.
- Не трогай балансные константы (`base_damage`, `spawn_wave`, `EnemyKind`, `Difficulty`):
  подбор чисел — следующая задача, после того как харнесс покажет данные.
- Детерминизм обязателен: результат — функция от `(seed, character, difficulty, meta)`.

## Дальше (следующая задача, не эта)

После харнесса — «game feel»: hit-stop на убийствах/боссе, слоу-мо на левелапе,
тряска от попаданий, вспышки (часть уже есть: `Game::flash`), цифры урона, звуковая
полировка. Предложи изменения отдельным коммитом с демо-скриншотами.
