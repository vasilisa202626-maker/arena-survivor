# Arena Survivor 7.2.0 (Clean Build, Clippy & Balance Sync)

- `src/game.rs`: исправлен синтаксис `matches!` в `mutator_speed` (запятые заменены на `|`), передан `self.wave` в `contract.update`, откалиброваны множители `Difficulty` (`Normal 1.55/1.35`, `Cursed 2.05/1.75`, `Nightmare 2.40/1.90`).
- `src/contracts.rs`: добавлен параметр `wave: u32` в `Contract::update`, исправлены ссылки на `earned_gold`.
- `src/synergy.rs`: добавлен `has_w`, все несуществующие варианты `WeaponKind`/`PassiveKind` переведены на реальные варианты движка.
- `src/meta.rs`: массив `achievements` расширен с 32 до 80 с ручным `impl Default for MetaProgress`.
- `src/arena_events.rs`: тест цикла волн обновлён на `1..=142`.
- `src/main.rs`: убраны лишние `&format!("{}", ...)` в карточках магазина и уровня.
