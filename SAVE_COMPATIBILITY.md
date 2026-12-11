# Совместимость сохранений (7.2.5 → 7.3.0)

## Сводка по форматам `run.sav` и `meta.sav`
- Версия `run.sav`: остаётся **`run_version = 10`** (введена в `7.2.5` вместе с `V9_MUTATOR_MIGRATION[60]`).
- Версия `meta.sav`: без изменений.

## Почему для M1 не потребовалась новая миграция индексов
Все четыре сущности, сокращённые в M1 (`7.2.5 → 7.3.0`), **не сериализуются** в `run.sav` или `meta.sav` по числовому индексу:
1. `EliteAffix` (`61 → 24`, M1.1) — вычисляется детерминированно при спавне элиты в бою (`self.rng.next_u64() % 24`); 0 упоминаний в `src/run_save.rs` и `src/meta.rs`.
2. `ArenaEventKind` (`142 → 44`, M1.2) — вычисляется детерминированно из `(wave, biome)` через `arena_events::for_wave`; 0 упоминаний в `src/run_save.rs` и `src/meta.rs`.
3. `BiomeKind` (`142 → 24`, M1.3) — вычисляется детерминированно из `wave` через `biomes::for_wave`; 0 упоминаний в `src/run_save.rs` и `src/meta.rs`.
4. `BossArchetype` (`145 → 30`, M1.4) — вычисляется детерминированно из `wave` и `biome` через `BossArchetype::for_wave` / `for_biome`; 0 упоминаний в `src/run_save.rs` и `src/meta.rs` (маска тайных боссов `secret_boss_mask` по-прежнему кодирует только `EclipseMonarch` и `AbyssalTwin`).

## Ранее выполненные миграции (P0, уже в `7.2.5`)
- `RelicKind` (`366 → 48`), `GearKind` (`356 → 40`), `ShopItem` (`117 → 26`), `ContractKind` (`114 → 36`), `RunMutator` (`60 → 24`, `run_version 9 → 10`) сохранены полностью без изменений.
