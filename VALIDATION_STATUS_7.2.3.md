# Статус проверки 7.2.3 — Shop Cleanup (P0.2.3)

## Проверено на Windows (2026-12-11)

- Патч LF, без BOM; `git apply --check` прошёл.
- Сначала полная `cargo build --release` — pass (с первого раза).
- `cargo test` — **201 тест** (199 lib + 2 bin), 0 падений.
- `cargo clippy --all-targets` — 0 предупреждений; fmt — чисто.

## Что сделано

- `ShopItem`: 117 → 26 вариантов, `CATALOG`: 131 → 40 слотов (все уникальны).
- `RUN_SAVE_VERSION` 7 → 8.
- `V7_SHOP_MIGRATION: [u8; 131]`: 131 значение, min=0, max=39, 40 целей.
- Тест `v7_run_save_shop_offer_indices_migrate_safely`: индексы 0/38/51/130 →
  Medkit/ChronoCell/OverchargeCore/StormKit.
- Отдельный модуль `p0_2_3_shop_migration_tests` — устойчив к изменениям хвоста.

## Ограничения / следующий шаг

- Миграция best-effort: старый `*PackV2_*` заменяется ближайшим товаром, цена из сейва
  сохраняется.
- P0.2.4: контракты 114 → 36 по той же схеме.
- Правила для Gemini: `GEMINI_LESSONS.md` (P0.2.3 — пример правильного патча).
