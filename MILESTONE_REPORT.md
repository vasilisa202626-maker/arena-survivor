# Отчёт по Milestone M2 — Arena Survivor 7.4.0 (Depth & UX)

- **Базовый коммит**: `d5e7689` (`baseline 7.3.0 (f478b87)`)
- **Целевая версия**: `7.4.0` (7 линейных коммитов в `arena-7.4.0.bundle`)

## Таблица «было → стало» по M2.1–M2.7

| Этап | Было (7.3.0) | Стало (7.4.0) | Коммит | Файлы |
| --- | --- | --- | --- | --- |
| M2.1 Боссы (30) | Клоны `*_FINAL` у 21 босса | 30 уникальных 3-фазных прогрессий в `BOSS_CATALOG`, 10 `BossMechanic`, 4 новых `BossAttack`, маркеры порогов на HUD | M2.1 | `src/bosses.rs`, `src/game.rs`, `src/main.rs` |
| M2.2 Биомы (24) | Отдельные `match` по цвету и профилям | Декларативный `BIOME_CATALOG`, 24 уникальных `hazard_profile`, `effect_info()`, `combat_modifiers()`, HUD эффекта | M2.2 | `src/biomes.rs`, `src/game.rs`, `src/main.rs` |
| M2.3 Кодекс | Не было | Раздел **КОДЕКС** (24/30/48/40) в профиле + битовые маски открытий в `meta.sav` | M2.3 | `src/codex.rs`, `src/lib.rs`, `src/meta.rs`, `src/relics.rs`, `src/main.rs` |
| M2.4 Туториал и UX | Не было туториала и тултипов, `1/142` в профиле | `TutorialState` (4 шага + `F1`), тултипы карточек левелапа/магазина, итоги с реликвиями/проклятием | M2.4 | `src/tutorial.rs`, `src/lib.rs`, `src/main.rs` |
| M2.5 Проклятия / Daily | Базовые счётчики | `MAX_CURSE_STACKS = 5`, `curse_summary()`, исправлено `/24` в профиле, тесты daily-серии | M2.5 | `src/game.rs`, `src/main.rs` |
| M2.6 Тесты | 205 тестов | **250 `#[test]`** (+40 новых модульных тестов) | M2.6 | `src/bosses.rs`, `src/biomes.rs`, `src/codex.rs`, `src/tutorial.rs`, `src/meta.rs`, `src/run_save.rs`, `src/game.rs` |
| M2.7 Релиз 7.4.0 | `7.3.0` | `Cargo.toml` 7.4.0, `README/HANDOFF/AGENTS/CHANGELOG`, `SAVE_COMPATIBILITY.md`, `UX_NOTES.md`, `MILESTONE_REPORT.md` | M2.7 | Документация и бандл |

## Совместимость сейвов
- `RUN_SAVE_VERSION` остаётся **10**, `save_version` в `meta.sav` остаётся **2**.
- Новые поля `codex_biomes`, `codex_bosses`, `codex_relics`, `codex_gear`, `tutorial_seen` опциональны; старые `meta.sav` и `run.txt` читаются без миграции. Подробности — в `SAVE_COMPATIBILITY.md`.

## Что проверено и что не проверено
- **Проверено в VM**:
  - Подсчёт `#[test]` по `src/`: **250** (`grep -rn "#\[test\]" src/ | wc -l`).
  - Отсутствие UTF-8 BOM во всех `.rs` и `.md` файлах.
  - Изоляция `macroquad`: вызовы/импорты только в `src/main.rs`.
  - Целостность `git bundle verify arena-7.4.0.bundle` (7 линейных коммитов от базового `7.3.0`).
- **Не проверено (в VM отсутствует Rust/Cargo)**:
  - `cargo fmt --check`: **не проверено**.
  - `cargo build --release`: **не проверено**.
  - `cargo test`: **не проверено**.
  - `cargo clippy --all-targets -- -D warnings`: **не проверено**.
  - 54-batch матрица баланса и снятие скриншотов: **не проверено**.

## Команды проверки на Windows
```powershell
git bundle verify arena-7.4.0.bundle
cargo fmt --check
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
powershell -ExecutionPolicy Bypass -File scripts/test-balance-matrix.ps1
powershell -ExecutionPolicy Bypass -File scripts/capture-screens.ps1
```


## Приёмка и слияние (Windows, 2026-12-11)

Статус: **принято после исправлений и слияния с фичами Клода**.

- Сборка Gemini падала (`profile_tab`/`codex_*` не объявлены, туториал, тултипы,
  `BossAttack: Hash`, тестовый `from_game`) — исправлено.
- Добавлены фичи Клода: `rival_for_biome`/`encounter(wave)` — все 30 боссов достижимы;
  `phase_for` — фаза не перескакивает; биомный кулдаун и замедление от зон.
- Проверка: **254 теста** (252 lib + 2 bin), clippy/fmt чисто.
- Матрица 54 батча: Обычная 28.9% (22.0–34.7), Проклятие 5.4% (1.0–12.9),
  Кошмар 0.0% — цели M2 достигнуты.
- Подробный отчёт: `VALIDATION_STATUS_7.4.0.md`.
