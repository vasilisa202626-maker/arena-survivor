# Статус проверки 7.2.2 — Gear Cleanup (P0.2.2)

## Проверено на Windows (2026-12-11)

- Патч нормализован в LF; последний хунк с тестом вырезан и тест добавлен вручную.
- Исправлен `if     if has(...)` в `apply_gear_set`.
- Сначала полная `cargo build --release` — pass.
- `cargo test` — **200 тестов** (198 lib + 2 bin), 0 падений.
- `cargo clippy --all-targets` — 0 предупреждений; fmt — чисто.

## Что сделано

- `GearKind::ALL`: 40 записей, все имена уникальны.
- `RUN_SAVE_VERSION` 6 → 7.
- `V6_GEAR_MIGRATION: [u8; 356]`: 356 значений, min=0, max=39, все цели валидны.
- Тест `v6_run_save_gear_indices_migrate_safely`: индексы 0/27/56/355 →
  WarDrum/RunicShield/DawnBlade/GreedEngine.
- Комплекты/аффинити пересобраны под 40 предметов.

## Ограничения / следующий шаг

- Миграция best-effort: удалённый предмет маппится на ближайший сохранённый эффект.
- P0.2.3: товары магазина (117/132 → 40) по той же схеме.
- Правила для Gemini: `GEMINI_LESSONS.md`.
