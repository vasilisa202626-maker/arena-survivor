# Validation status — 5.10.0

## Completed
- Archive integrity checked with `zipfile.testzip()` after packaging.
- Reviewed changed Rust sections and confirmed no new dependencies or save fields.
- Added unit tests for biome hazard profile bounds and scheduled hazard creation.
- Added `RealmTrial` tests for distinct biome trials, weighted kills, and one-time rewards.

## Run on Windows (2026-12-10)

- `cargo fmt --check` — pass.
- `cargo clippy --all-targets` — pass (0 warnings).
- `cargo test` — **164 passed**, 0 failed.
- `cargo build --release` — pass.
- `scripts/test-balance-matrix.ps1` — 48/48 батчей, файл `balance-results-*.jsonl`.
- Интеграционные правки при переносе: тест залпа босса переведён на архетип с Volley,
  тест испытаний — на профильную цель 24 очка, исправлены clippy-предупреждения.

### Матрица 5.10.0 (Windows, standard policy)

| Сложность | win_rate (6 героев, 2 набора сидов) | Цель | Статус |
|---|---|---|---|
| Обычная | 10–26% | 20–35% | Рейнджер/Джаггернаут в цели, остальные ниже |
| Проклятие | 0–12% | 5–12% | Рейнджер/Джаггернаут в цели |
| Кошмар | 0–1% | 0–2% | в цели |

Оракул с melee-политикой: 4–12% побед, 7.1–7.8 волны.

The current execution environment does not provide `cargo`, `rustc`, `rustfmt`, or `clippy`. Run `scripts/verify.ps1` on the configured Windows development machine before treating this archive as a verified release.
