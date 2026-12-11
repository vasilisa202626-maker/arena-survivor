# Отчёт по Milestone M1 — Arena Survivor 7.3.0

- **Базовый коммит**: `5bb133c` (`baseline 7.2.5 (5360b50)`)
- **Целевая версия**: `7.3.0` (7 линейных коммитов в `arena-7.3.0.bundle`)

## Таблица «было / стало» по M1

| Категория | Было (7.2.5) | Стало (7.3.0) | Коммит | Файлы |
| --- | --- | --- | --- | --- |
| `EliteAffix` | 61 | 24 | M1.1 | `src/game.rs`, `src/main.rs` |
| `ArenaEventKind` | 142 | 44 | M1.2 | `src/arena_events.rs` |
| `BiomeKind` | 142 | 24 | M1.3 | `src/biomes.rs`, `src/arena_events.rs`, `src/bosses.rs`, `src/trials.rs`, `src/secret_rooms.rs`, `src/game.rs`, `src/main.rs` |
| `BossArchetype` | 145 | 30 (28 + 2 тайных) | M1.4 | `src/bosses.rs` |
| Баланс | Normal 23.7% (перекос 10–42%), Cursed 12.3% | Целевая корректировка героев и `Cursed` | M1.5 | `src/characters.rs`, `src/game.rs`, `BALANCE_RATIONALE.md` |
| Тесты / декларативность | Ручные подмножества | `BiomeKind::ALL` + тесты уникальности | M1.6 | `src/biomes.rs`, `src/trials.rs`, `src/secret_rooms.rs`, `src/bosses.rs`, `src/arena_events.rs` |
| Документация и релиз | `7.2.5` | `7.3.0` | M1.7 | `Cargo.toml`, `README.md`, `HANDOFF.md`, `AGENTS.md`, `CHANGELOG.md`, `SAVE_COMPATIBILITY.md`, `MILESTONE_REPORT.md` |

## Проверка (факты)
- `grep` по удалённым вариантам `EliteAffix` (37), `ArenaEventKind` (98), `BiomeKind` (118), `BossArchetype` (115) во всём `src/`: **0 оставшихся упоминаний**.
- Кодировка всех `.rs` и `.md` файлов: UTF-8 без BOM.
- Совместимость сейвов: `run_version = 10` и `meta.sav` не затронуты (`SAVE_COMPATIBILITY.md`).
- `cargo fmt --check`: **не проверено** (в VM отсутствует Rust/Cargo).
- `cargo build --release`: **не проверено** (в VM отсутствует Rust/Cargo).
- `cargo test`: **не проверено** (в VM отсутствует Rust/Cargo).
- `cargo clippy --all-targets`: **не проверено** (в VM отсутствует Rust/Cargo).
- 54-batch баланс-матрица: **не проверено** (в VM отсутствует Rust/Cargo).

## Команды проверки на целевой машине (Windows)
```powershell
git bundle verify arena-7.3.0.bundle
cargo fmt --check
cargo build --release
cargo test
cargo clippy --all-targets
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
```


## Приёмка на Windows (2026-12-11)

Статус: **принято после локальной доводки**.

- Сборка/тесты: **205 тестов** (203 lib + 2 bin), 0 падений; clippy/fmt — чисто.
- Счётчики подтверждены: Affix 24, Event 44, Biome 24, Boss 30.
- Матрица 54 батча: Обычная 26.7% (20.8–35.0), Проклятие 8.7% (5.0–13.9),
  Кошмар 0.9% (0–2) — цели M1 достигнуты.
- Исправлено: дубли описаний событий «Солярис», недостижимый `_` в погоде;
  баланс доведён (Oracle/Vanguard/Engineer, Normal damage 1.05, Cursed HP 1.55).
- Полный отчёт: `VALIDATION_STATUS_7.3.0.md`.
