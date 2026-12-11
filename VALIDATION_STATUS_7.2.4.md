# Статус проверки 7.2.4 — Contract Cleanup (P0.2.4)

## Проверено на Windows (2026-12-11)

- Патч LF, без BOM; `git apply --check` прошёл.
- Сначала полная `cargo build --release` — pass (с первого раза).
- `cargo test` — **202 теста** (200 lib + 2 bin), 0 падений.
- `cargo clippy --all-targets` — 0 предупреждений; fmt — чисто.

## Что сделано

- `ContractKind`: 36 вариантов, все уникальны; `for_seed` = `seed % 36`.
- `RUN_SAVE_VERSION` 8 → 9.
- `V8_CONTRACT_MIGRATION: [u8; 114]`: 114 значений, min=0, max=35, 36 целей.
- Тест `v8_run_save_contract_indices_migrate_safely`: 0/36/40/113.
- Отдельный `mod p0_2_4_contract_migration_tests`.

## Ограничения / следующий шаг

- Миграция best-effort: снятый `*V2_*` контракт заменяется базовым той же категории;
  `contract_target` из старого сейва сохраняется.
- P0.2.5: мутаторы 60 → 24 по той же схеме.
- `GEMINI_LESSONS.md` — P0.2.3/P0.2.4 примеры правильных патчей.
