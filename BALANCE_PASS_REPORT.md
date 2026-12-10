# BALANCE_PASS_REPORT — Arena Survivor 4.0.1

## Scope

This is a candidate balance pass based on TASK_BRIEF_2.md and NEXT_TASKS.md.
It deliberately does not claim that target win rates have been reached: no Rust
toolchain or local game runtime was available in the editing environment. The
full benchmark matrix is supplied for the maintainer to run on the target
Windows toolchain.

## Protected systems

- No changes to `src/meta.rs`, save serialization, save parsing, save paths,
  persistent upgrades, achievements, or accumulated progress.
- No changes to the save format.
- Existing `run_one` / `run_batch` public wrappers and default 260 px bot
  policy remain unchanged.
- The previous README baseline is retained as historical data.

## Gameplay candidate changes

| Parameter | Previous | Candidate | Intended effect |
|---|---:|---:|---|
| Ordinary wave HP growth | +15% per wave | +11.5% | Smooth the wave 6–9 HP spike |
| Ordinary wave damage growth | +5% per wave | +3.5% | Reduce burst damage as enemy density rises |
| Boss HP growth | +25% per wave number | +20% | Reduce boss progression walls |
| XP threshold | `xp_next * 1.28 + 4` | `xp_next * 1.22 + 3` | More frequent early build choices |
| Orbit base damage | 8 | 10 | Strengthen Oracle's signature weapon |
| Orbit radius | 62 px | 70 px | Increase the orbit's control area |
| Orbit damage tick | 0.30 s | 0.24 s | Improve hit responsiveness |
| Orbit rotation | 1.8 rad/s | 2.2 rad/s | Reduce gaps between orbit passes |

These values are hypotheses for the first test pass, not measured optimum values.
If the Normal bot exceeds 40% wins or remains below 15%, adjust after examining
the wave histogram and damage metrics. Do not mark the balance task complete
until both seed sets satisfy the brief.

## Harness additions

- `--seed-set START-END`: inclusive seed range.
- `--policy kite`: standard 260 px policy.
- `--policy melee`: 90 px close-range calibration policy.
- `--kite-radius PX`: still allows precise custom policy comparisons.
- New parser tests cover the policy names and invalid values.
- `scripts/test-balance-matrix.ps1` runs 24 JSON batches:
  - 3 characters × 3 difficulties × 2 seed sets with standard policy;
  - Oracle × 3 difficulties × 2 seed sets with melee policy.
  Output is written to a timestamped JSONL file in the repository root.

## Run on Windows

From the repository root:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release
powershell -ExecutionPolicy Bypass -File .\scripts\test-balance-matrix.ps1
```

The matrix produces 24 JSON lines. Compare the standard-policy runs against
the historical baseline in README.md, using the same platform and seeds.
Oracle kite/melee comparisons isolate policy effects from weapon balance.

## Acceptance still pending

- [ ] All 24 matrix batches complete without errors.
- [ ] Normal bot win rate is 20–35%, mean wave 10–12, on both seed sets.
- [ ] Cursed bot win rate is 5–12% on both seed sets.
- [ ] Nightmare bot win rate is 0–2% on both seed sets.
- [ ] Normal deaths peak on waves 9–12.
- [ ] Oracle melee policy reaches the intended 30–60 kills and wave 9+ on Normal,
      or the remaining gap is explained by measured data.
- [ ] `cargo fmt`, Clippy, tests, and release build pass.
- [ ] Visual checks of `--demo hazard` and `--demo levelup` show no regressions.

## Verification status in authoring environment

Not run: `cargo fmt`, Clippy, `cargo test`, release build, or benchmark matrix.
The GitHub Actions workflow already present on main is intended to run the
quality gate after the pull request is opened. Do not interpret the existence
of the workflow as a passing result.

## Проверка на Windows (Arena Survivor 5.4.0, 10.12.2026)

Окружение: Windows x86_64, Rust 1.100.1, gnu-тулчейн. Прогнаны `cargo fmt --check`,
`cargo clippy --all-targets`, `cargo test` (141 тест), `cargo build --release`, а также
`scripts/test-balance-matrix.ps1` (24 батча, оба набора сидов).

### Итоги матрицы

| Сложность | win_rate (стандартная политика) | Цель | Статус |
|---|---|---|---|
| Обычная | 5–16% | 20–35% | ниже цели |
| Проклятие | 0–3% | 5–12% | ниже цели |
| Кошмар | 0–1% | 0–2% | в цели |

- Пик смертей на «Обычной» — волны 6–8 (ранний спайк остаётся), а не 9–12.
- Оракул/Авангард функциональны, но слабы: 3.8–4.2 волны, 0% побед. Профиль
  `--policy melee` даёт Оракулу 4.29 волны и 102 убийства — политика больше не
  «зависает», но цель «волна 9+» не достигнута.
- Побед у бота пока меньше целевой вилки; следующие шаги — сгладить HP/урон волн 5–8,
  разобраться с ранним магазинным давлением и усилить орбиты/ауру.

### Чек-лист приёмки

- [x] all 24 matrix batches complete without errors;
- [ ] Normal win rate 20–35%, wave 10–12, both seed sets — **нет** (5–16%, 8.4–9.6);
- [ ] Cursed 5–12% — **нет** (0–3%);
- [x] Nightmare 0–2% — да (0–1%);
- [ ] deaths peak waves 9–12 — **нет** (пик 6–8);
- [ ] Oracle melee reaches wave 9+ — **нет** (4.29), kills 30–60 — да (102);
- [x] fmt, Clippy, tests, release build pass;
- [x] visual checks `--demo hazard`/`--demo levelup` (скриншоты пересобраны).

Игровые правила и числа этим патчем больше не менялись; зафиксированы реальные
значения на одной платформе, чтобы следующая итерация баланса начиналась с данных.
