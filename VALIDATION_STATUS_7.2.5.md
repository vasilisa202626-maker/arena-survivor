# Статус проверки 7.2.5 — Mutator Cleanup (P0.2.5)

## Проверено на Windows (2026-12-11)

- Патч LF, без BOM; `git apply --check` прошёл.
- Сначала полная `cargo build --release` — pass (с первого раза).
- `cargo test` — **203 теста** (201 lib + 2 bin), 0 падений.
- `cargo clippy --all-targets` — 0 предупреждений; fmt — чисто.

## Что сделано

- `RunMutator`: 24 варианта, `ALL: [Self; 24]`.
- `RUN_SAVE_VERSION` 9 → 10.
- `V9_MUTATOR_MIGRATION: [u8; 60]`: 60 значений, min=0, max=23, 24 цели.
- Тест `v9_run_save_mutator_indices_migrate_safely`: 0/23/24/59.
- Отдельный `mod p0_2_5_mutator_migration_tests`.

## Ограничения / следующий шаг

- Миграция best-effort: TrialM5..M40 заменяются на TrialM1..M4 с тем же набором статов.
- P0.2.6: элитные аффиксы 61 → 24 по той же схеме.
- `GEMINI_LESSONS.md` — P0.2.3–P0.2.5 примеры правильных патчей.
