# Changelog

## 9.1.0 — V10 Menu UX

- Reworked Boot/Splash, Main Menu, Play Setup, Loadout, Profile, Codex, Arsenal, Achievements, Workshop and Settings into one visual system.
- Unified Pause, Level Up, intermission Shop and Victory/Defeat presentations; added confirmations for purchases, exit and leaving a run.
- Added mouse and keyboard focus coordination plus bounded BackStack navigation.
- Added std-only responsive UI metrics, focus-ring and motion preference primitives in src/ui.rs.
- Added optional meta.sav preferences for music, fullscreen, resolution, reduced motion and camera shake; save_version=2 and RUN_SAVE_VERSION unchanged.
- No gameplay balance, characters.rs, game rules or RNG changes; no new dependencies.
- Runtime verification and 4K/performance acceptance: not run in the preparation environment.


## 8.0.0 — Top-1 Visual Overhaul foundation

- Package version raised to 8.0.0.
- Enabled HiDPI window mode and changed the default desktop canvas to 1920×1080.
- Added `src/visual.rs` with 24 biome accent definitions, class-phased hero motion,
  boss phase envelopes, pulse envelope, quality presets, and logical viewport math.
- Integrated presentation-only hero and boss animation envelopes in the renderer.
- Added headless tests for palettes, quality presets, motion bounds, boss phases,
  pulse envelopes, and viewport geometry.
- No new dependencies, third-party assets, gameplay RNG changes, or save format changes.

This candidate is partial. See `MILESTONE_REPORT.md` for unverified and unfinished
acceptance criteria.


---

# Changelog

Полные changelog'и по версиям лежат отдельными файлами:

- 5.13.0 — Boss Dominion
- 5.12.0 — Biome Bestiary
- 5.11.0 — Hidden Dominion
- 5.10.0 — World Dominion
- 5.9.0 — Forgotten Realms
- 5.8.0 — Heroic Ascension
- 5.7.0 — Convergence Ascendant
- 5.6.0 — Riftstorm
- 5.5.0 — Dominion Reforged

## 7.4.0 — Milestone M2 (Depth & UX)

- 30 боссов: уникальные 3-фазные прогрессии без клонов `*_FINAL`, `BossMechanic` и пороги фаз на HUD.
- 24 биома: декларативный `BIOME_CATALOG`, уникальные опасности и модификаторы боя.
- Кодекс в профиле (24 биома / 30 боссов / 48 реликвий / 40 снаряжения) с сохранением открытий в `meta.sav`.
- Туториал первого забега (`src/tutorial.rs`), тултипы магазина и левелапа, итоги с реликвиями и проклятием.
- Приёмка на Windows: 254 теста, fmt/clippy/release зелёные; матрица 54 батча —
  Обычная 28.9%, Проклятие 5.4%, Кошмар 0.0%.
- Слияние с фичами Клода: все 30 боссов достижимы (вторые стражи), одношаговые фазы,
  биомный кулдаун и замедление от опасных зон; исправлены недоделки main.
- Проклятия до 5 стаков, ежедневный забег и 250 модульных тестов.
- Сборка/тесты Rust в VM: **не проверено**.

## 7.3.0 — Milestone M1 (Content & Balance)

- `EliteAffix` 61 → 24, `ArenaEventKind` 142 → 44, `BiomeKind` 142 → 24, `BossArchetype` 145 → 30.
- Полное покрытие всех 24 биомов в `trials.rs`, `secret_rooms.rs`, `bosses.rs`, `arena_events.rs`, `game.rs`, `main.rs`.
- Баланс героев (`characters.rs`) и `Difficulty::Cursed` (`game.rs`), добавлен `BALANCE_RATIONALE.md`.
- Декларативные тесты `ALL` и уникальности, `SAVE_COMPATIBILITY.md`, `MILESTONE_REPORT.md`.
- Приёмка на Windows: 205 тестов, fmt/clippy/release зелёные; матрица 54 батча —
  Обычная 26.7%, Проклятие 8.7%, Кошмар 0.9% (цели достигнуты).
- Доводка после поставки: Oracle/Vanguard/Engineer, Normal damage 1.05,
  Cursed HP 1.55; исправлены дубли описаний событий и недостижимый `_` в погоде.

## 7.2.5 — Mutator Cleanup

- RunMutator 60 → 24 (20 базовых + 4 Trial), ALL: [Self; 24].
- Миграция run_save v9 → v10 (V9_MUTATOR_MIGRATION[60]); тест старых индексов.
- Патч собрался с первого раза; 203 теста.

## 7.2.4 — Contract Cleanup

- ContractKind 114 → 36 (34 базовых + 2 волновых), `for_seed seed % 36`.
- Миграция run_save v8 → v9 (V8_CONTRACT_MIGRATION[114]); тест старых индексов.
- Патч собрался с первого раза; 202 теста.

## 7.2.3 — Shop Cleanup

- ShopItem 117 → 26, CATALOG 131 → 40; удалены *PackV2_* и дубли Tier-2/3.
- Миграция run_save v7 → v8 (V7_SHOP_MIGRATION[131]); тест старых индексов.
- Патч пришёл LF/без артефактов, собрался сразу; 201 тест.

## 7.2.2 — Gear Cleanup

- Снаряжение 356 → 40, миграция run_save v6 → v7 (V6_GEAR_MIGRATION[356]).
- Исправлены артефакты патча: CRLF/LF, удалённый тест, `if if`, осиротевшие тела.
- Добавлены правила сдачи патчей `GEMINI_LESSONS.md`; 200 тестов.

## 7.2.1 — Relic Cleanup

- Реликвии 366 → 48, дубликаты удалены; резонансы V2 (200) убраны.
- Миграция run_save v5 → v6 через V5_RELIC_MIGRATION[366]; старые сейвы читаются.
- Тест миграции и проверка диапазонов; 199 тестов.

## 7.2.0 — Clean Century

- Чистая сборка 7.x: синтаксис matches!, wave в контрактах, синергии на реальных
  вариантах, достижения 80 с ручным Default, тесты волн 1..=142, clippy-чистота.
- Приёмка: исправлены earned_earned_gold/Lightningit, borrow run_save, достижения в main,
  погода 142 биомов; калибровка сложности заменена на проверенную матрицей.
- 198 тестов; матрица 48 батчей: Обычная 23.7%, Проклятие 12.3%, Кошмар 0.7%.

## 5.18.0 — Wild Frontier

- Два биома: Кристальная бездна и Грозовой шпиль (scaling, опасности, испытания,
  тайные комнаты, стражи, бестиарий, события); цикл из 8 регионов.
- Погода биомов: пепел, снег, споры, пузыри, кристаллы, дождь и молнии.
- Мышь/кнопки: главное меню, титул, профиль, пауза, итоги, арсенал; ховер-подсветка.
- Фикс: R после проигрыша ведёт в меню (а не перезапускает забег); Enter — ещё раз.
- 195 тестов.

## 5.17.0 — Radiant Arena

- Градиентный фон с туманностями, параллакс-звёздами, виньеткой; свечение сетки,
  границ, плитка пола и руны арены.
- Свечение игрока/врагов, контровой свет, лазер прицела, кольца попаданий, трассеры,
  тени и подсветка пикапов, кольца орбов.
- Градиентные HP/XP/босс-полосы с делениями, свечение панелей HUD, мини-карта с пульсом.
- Градиентные панели меню/профиля, свечение выбранного пункта и активной карточки.
- Только рендер: 192 теста, детерминизм и сейвы не затронуты.

## 5.16.0 — Weapon Command

- Ручное прицеливание ЛКМ: огонь по курсору, оружие поворачивается по выстрелу.
- Арсенал в профиле: 8 оружий × 5 уровней мастерства (+4% урона), покупка за золото,
  сохранение `weapon_N`, совместимость со старыми сейвами.
- Иконки героев в выборе, больше анимаций (плащ, отдача, прыжки врагов, пикапы, орбы,
  пыль арены), компактная раскладка title/профиля под 1120×630.
- 192 теста.

## 5.15.0 — Dominion Profiles

- Главное меню входа (Играть/Профиль/Мастерская/Выход) с клавиатурной навигацией.
- Экран профиля игрока: сводка, достижения 14, мастерская, трофеи, следующая цель.
- Выход из забега в профиль (Q в паузе, R на итогах); E — в главное меню.
- Процедурные модели игрока и всех видов врагов, арена с градиентом/эмблемой, HUD-панели.
- Захват скриншотов по клиентской области; новые кадры menu/profile.
- 187 тестов (profile/menu headless).

## 5.14.1 — фиксы по ревью

- Ввод: накопление разовых нажатий до первого шага (144 Гц), без двойной паузы.
- HUD рывка больше не перекрывает momentum/синергии; `Space` на титуле не тратит рывок.
- `gold_spent` учитывает рероллы; «потрачено» и кулдаун рывка в чекпоинте (опционально).
- Issue-шаблоны `.yml`; release-workflow валидирует тег против `Cargo.toml`.
- Тесты: 182; побитовый тест детерминизма и тест буфера ввода.

## 5.14.0 — активная способность, статистика и инфраструктура

- **Рывок** (`Space`): короткий рывок с неуязвимостью 0.35 с, кулдаун 5 с;
  HUD-индикатор готовности; бот использует рывок, когда окружён или на низком HP.
- **Статистика забега**: DPS и «золото собрано / потрачено» на экране итогов;
  покупки в магазине учитываются в `gold_spent`.
- **Профайлер** (`F3`): FPS, время update/draw, число врагов/снарядов/зон.
- **Тесты**: рывок, использование рывка ботом, учёт потраченного золота,
  golden-тест детерминизма (`same_seed_reports_are_identical`), аудит детерминизма.
- **Инфраструктура**: `docs/ARCHITECTURE.md`, `docs/determinism-audit.md`,
  `CONTRIBUTING.md`, шаблоны Issue/PR, GitHub Release workflow для Windows-сборки.
