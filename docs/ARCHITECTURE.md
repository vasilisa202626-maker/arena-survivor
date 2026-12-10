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

## Кадр

Фиксированный шаг 60 Гц (`time.rs`), `main.rs` накапливает реальное время и делает
0..N шагов `Game::update(STEP, &InputState, &MetaProgress)`.

Порядок систем в `Game::update` (важен для детерминизма):

1. переходы состояний (`GameOver/Victory`, `Paused`, `Shop`, `LevelUp`);
2. таймеры, реген, кулдаун активной способности и рывок;
3. движение игрока, камера;
4. spatial-сетка → движение врагов → контактный урон/снаряды;
5. оружие (снаряды, ауры, орбиты, молнии, мины, слияния);
6. снаряды игрока/врагов, лучи боссов, мины, опасные зоны;
7. пикапы, контракты, испытания, тайные комнаты, магазин, директор волн;
8. смерть/победа, события для звука.

## Детерминизм

- Весь рандом — через `Rng` (xorshift-подобный, сид задаётся при старте). Никаких
  `rand`, `thread_rng`, времени в игровой логике.
- `HashMap` встречается только как **lookup** в `spatial.rs`: порядок обхода задаётся
  координатными циклами и порядком вставки (порядок `Slab`), а не итерацией хэш-таблицы.
- `SystemTime::now()` — только в `main.rs` для выбора сида нового забега.
- Демо-режимы и харнесс используют фиксированные сиды, поэтому воспроизводимы.
- Golden-проверки: `balance::tests::same_seed_reports_are_identical` и `bot`-тесты.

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
