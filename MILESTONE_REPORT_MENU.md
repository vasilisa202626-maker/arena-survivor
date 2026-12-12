# Milestone Report — Menu UX V10 / 9.1.0

## Основание и рамки

- Repository: vasilisa202626-maker/arena-survivor
- Base: main 646f2661d7a0ae9aa02ba8c4b89ca754b5fe6996 / tag v9.0.1
- Delivery branch: v10-menu-ux
- Package version: 9.1.0
- Release tag: не создавался.
- main и v9.0.1 не изменены.

V10 меняет только presentation/UI flow и optional user preferences. characters.rs, баланс, RNG, игровые правила и формат run-checkpoint не входят в область изменения.

## Реализованные области

| Область | Состояние в коде |
|---|---|
| Boot / Splash | краткая заставка с переходом в Main Menu и индикацией локального сохранения |
| Main Menu | 7 направлений, состояние Continue учитывает наличие checkpoint, pointer/keyboard |
| Play Setup | новый экран выбора 7 героев, характеристик, сложности и мутатора, действия Start/Loadout/Back |
| Loadout | 7 героев, 2 слота, каталог 40 предметов, фильтр, страницы, сравнение и equip/remove |
| Profile | четыре раздела: Summary, Codex, Arsenal, Achievements; фильтры достижений |
| Codex | каталоги 24 биомов / 30 боссов / 48 реликвий / 40 gear, детали и открытия |
| Workshop | карточки постоянных улучшений, цена/максимум/доступность и confirm перед списанием |
| Settings | музыка, эффекты, качество, fullscreen, разрешение, camera shake, reduced motion |
| Pause | сводка забега и Continue / Settings / Profile / Menu |
| Level Up | карточки, focus, tooltip, мышь/клавиатура, reroll/skip |
| Intermission Shop | предложения, доступность по золоту, tooltip, reroll/continue |
| Victory / Defeat | отдельная итоговая композиция, статистика, награда, рекорды/daily context, actions |
| Back stack | ограниченная std-only история экранов, отмена модальных действий и сохранение контекста |

## Архитектурные изменения

- src/ui.rs — std-only BackStack, FocusRing, UiMetrics, MotionPreference, ButtonState.
- src/main.rs — единая macroquad-точка входа для UI, экранов и hit-test.
- src/menu.rs — семь пунктов главного меню.
- src/meta.rs — новые необязательные ключи только для UX-настроек.
- src/lib.rs — экспорт ui без новых зависимостей.

## Сохранения и инварианты

meta.sav остаётся в текстовом формате save_version=2. Новые поля — необязательные ключи с безопасными значениями по умолчанию: music_enabled, fullscreen, resolution_index, reduced_motion, camera_shake. run.txt / RUN_SAVE_VERSION не менялись.

В diff от указанной базы не должно быть src/characters.rs, игровых балансовых модулей или игровых генераторов случайных чисел. В Cargo.toml внешняя зависимость остаётся прежней: macroquad 0.4 (audio). Новые crates не добавлялись.

## Проверка и упаковка

- Branch workflow `format-v10` успешно выполнил rustfmt для `src/main.rs`, `src/menu.rs`, `src/ui.rs` и `src/meta.rs`.
- GitHub Actions quality gate на финальном кодовом SHA `90c3c63540a213530ddb3d88e88bb81ef82e0b74` прошёл: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, `cargo build --release --locked`. Тестовые логи и результаты отдельных тестов не включаются в поставку.
- Source ZIP, полный Git bundle и SHA256SUMS были собраны workflow packaging на том же SHA; архивы и bundle дополнительно проверены после скачивания.
- 4K визуальная приёмка и performance profiling не запускались и остаются владельцу проекта.
- Веточная workflow-упаковка сохраняет полный Git history от базового commit. Tag не создавался.


## Известные ограничения

- UI сохраняет русский язык как единственный язык интерфейса; переключатель локализации не реализован.
- Основные меню, экран выбора и оверлеи обновлены; некоторые legacy-дисплеи достижений/кодекса остаются text-first, а не отдельными full-screen художественными каталогами.
- UiMetrics задаёт общий масштаб и safe-area ориентиры; финальная визуальная проверка размещения на конкретных мониторах остаётся у владельца.
- Нулевые аллокации всего кадра не заявляются: hitbox arrays и CodexEntryView коллекции кешируются, но форматирование динамических подписей создаёт временные строки.

## Приёмка

Статус этого отчёта — scope/implementation handoff, не подтверждение runtime-приёмки. Не создавать v9.1.0 или 9.1.0 tag до отдельного решения владельца.

## Windows verification + auto-fit (2026-12-12)

- `cargo build --release` — pass.
- `cargo test` — **338 тестов** (328 lib + 7 bin), 0 падений.
- `cargo clippy --all-targets -- -D warnings` — чисто.
- Окно само подстраивается: на мониторе 1920×1200 клиент 1766×993 (16:9, 92%),
  меню и hitbox не выходят за экран. Фиксированные 1920/1440p/4K при старте убраны.
- 2K/4K runtime больше не тестируются по решению владельца; acceptance — нативное
  разрешение машины.
- Тег v9.1.0 создаётся после merge; main не менялся на ветке.

