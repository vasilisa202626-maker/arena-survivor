# Отчёт по Milestone M2 — Arena Survivor 7.4.0 (Depth & UX)

- **Базовый коммит**: `d5e7689` (`baseline 7.3.0 (f478b87)`)
- **Целевая версия**: `7.4.0` (7 линейных коммитов в `arena-7.4.0.bundle`)

## Таблица «было → стало» по M2.1–M2.7

| Этап | Было (7.3.0) | Стало (7.4.0) | Коммит | Файлы |
| --- | --- | --- | --- | --- |
| M2.1 Боссы (30) | Клоны `*_FINAL` у 21 босса | 30 уникальных 3-фазных прогрессий в `BOSS_CATALOG`, 10 `BossMechanic`, 4 новых `BossAttack`, маркеры порогов на HUD | M2.1 | `src/bosses.rs`, `src/game.rs`, `src/main.rs` |
| M2.2 Биомы (24) | Отдельные `match` по цвету и профилям | Декларативный `BIOME_CATALOG`, 24 уникальных `hazard_profile`, `effect_info()`, `combat_modifiers()`, HUD эффекта | M2.2 | `src/biomes.rs`, `src/game.rs`, `src/main.rs` |
| M2.3 Кодекс | Не было | Раздел **КОДЕКС** (24/30/48/40) в профиле + битовые маски открытий в `meta.sav` | M2.3 | `src/codex.rs`, `src/lib.rs`, `src/meta.rs`, `src/relics.rs`, `src/main.rs` |
| M2.4 Туториал и UX | Не было туториала и тултипов, `1/142` в профиле | `TutorialState` (4 шага + `F1`), тултипы карточек левелапа/магазина, итоги с реликвиями/проклятием | M2.4 | `src/tutorial.rs`, `src/lib.rs`, `src/main.rs` |
| M2.5 Проклятия / Daily | Базовые счётчики | `MAX_CURSE_STACKS = 5`, `curse_summary()`, исправлено `/24` в профиле, тесты daily-серии | M2.5 | `src/game.rs`, `src/main.rs` |
| M2.6 Тесты | 205 тестов | **250 `#[test]`** (+40 новых модульных тестов) | M2.6 | `src/bosses.rs`, `src/biomes.rs`, `src/codex.rs`, `src/tutorial.rs`, `src/meta.rs`, `src/run_save.rs`, `src/game.rs` |
| M2.7 Релиз 7.4.0 | `7.3.0` | `Cargo.toml` 7.4.0, `README/HANDOFF/AGENTS/CHANGELOG`, `SAVE_COMPATIBILITY.md`, `UX_NOTES.md`, `MILESTONE_REPORT.md` | M2.7 | Документация и бандл |

## Совместимость сейвов
- `RUN_SAVE_VERSION` остаётся **10**, `save_version` в `meta.sav` остаётся **2**.
- Новые поля `codex_biomes`, `codex_bosses`, `codex_relics`, `codex_gear`, `tutorial_seen` опциональны; старые `meta.sav` и `run.txt` читаются без миграции. Подробности — в `SAVE_COMPATIBILITY.md`.

## Что проверено и что не проверено
- **Проверено в VM**:
  - Подсчёт `#[test]` по `src/`: **250** (`grep -rn "#\[test\]" src/ | wc -l`).
  - Отсутствие UTF-8 BOM во всех `.rs` и `.md` файлах.
  - Изоляция `macroquad`: вызовы/импорты только в `src/main.rs`.
  - Целостность `git bundle verify arena-7.4.0.bundle` (7 линейных коммитов от базового `7.3.0`).
- **Не проверено (в VM отсутствует Rust/Cargo)**:
  - `cargo fmt --check`: **не проверено**.
  - `cargo build --release`: **не проверено**.
  - `cargo test`: **не проверено**.
  - `cargo clippy --all-targets -- -D warnings`: **не проверено**.
  - 54-batch матрица баланса и снятие скриншотов: **не проверено**.

## Команды проверки на Windows
```powershell
git bundle verify arena-7.4.0.bundle
cargo fmt --check
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
powershell -ExecutionPolicy Bypass -File scripts/test-balance-matrix.ps1
powershell -ExecutionPolicy Bypass -File scripts/capture-screens.ps1
```


## Приёмка и слияние (Windows, 2026-12-11)

Статус: **принято после исправлений и слияния с фичами Клода**.

- Сборка Gemini падала (`profile_tab`/`codex_*` не объявлены, туториал, тултипы,
  `BossAttack: Hash`, тестовый `from_game`) — исправлено.
- Добавлены фичи Клода: `rival_for_biome`/`encounter(wave)` — все 30 боссов достижимы;
  `phase_for` — фаза не перескакивает; биомный кулдаун и замедление от зон.
- Проверка: **254 теста** (252 lib + 2 bin), clippy/fmt чисто.
- Матрица 54 батча: Обычная 28.9% (22.0–34.7), Проклятие 5.4% (1.0–12.9),
  Кошмар 0.0% — цели M2 достигнуты.
- Подробный отчёт: `VALIDATION_STATUS_7.4.0.md`.


---

## V8 candidate addendum

# MILESTONE REPORT — Arena Survivor 8.0.0

## База и поставка

- Заявленная базовая версия: 7.4.0.
- Заявленный базовый commit по TASK_V8: `2e4c92d`.
- Полученный архив содержит исходное дерево 7.4.0, но не содержит `.git`.
- Поэтому точную ancestry от `2e4c92d` подтвердить невозможно. Локальная Git-история
  будет создана как импортированная история от снимка исходников; bundle не должен
  трактоваться как доказательство ancestry исходного репозитория.
- Imported baseline commit: `aeda826` (synthetic root from the supplied source archive).
- Git bundle: 12 total linear commits, including the imported root; `git bundle verify` passes.
- Requested ancestry from `2e4c92d`: unavailable because the supplied archive has no `.git`.
- Cargo package version: 8.0.0.
- Новые зависимости: нет.
- Новые сторонние ассеты: нет.

## Было → стало

| Подсистема | Было | Стало в этой поставке | Статус |
|---|---|---|---|
| Окно | 1120×630, HiDPI off | 1920×1080, HiDPI on | Код изменён, не проверено |
| Визуальная архитектура | эффекты в `main.rs` | headless `visual.rs`: палитры, motion envelopes, viewport, quality presets | Частично |
| Герои | процедурные силуэты и idle | class-phased idle/run/dash/attack envelopes, подключённый hero motion | Частично |
| Боссы | дыхание и вращающаяся рамка | фазовая пульсация и ускоренный контур enraged | Частично |
| Биомы | 24 игровые схемы | 24 независимых presentation accents | Частично |
| UI | 7.4.0 | сохранён, но полный редизайн не завершён | Не завершено |
| Loadout | run-only gear | persistent pre-run equipment screen не добавлен | Не завершено |
| VFX | существующие эффекты | целевые quality/particle budgets и общая огибающая | Частично |
| Сейвы | meta v2 / run v10 | формат не менялся | Совместимость не проверена |
| Скриншоты | старые кадры 7.4.0 | новые 4K кадры не захвачены | Не выполнено |

## Изменённые файлы

- `Cargo.toml`: версия 8.0.0.
- `src/lib.rs`: подключён `visual`.
- `src/visual.rs`: presentation-only API и тесты.
- `src/main.rs`: 1920×1080, HiDPI, анимационные envelopes для героя и босса.

## Проверки

- `cargo fmt`: **не проверено** — `cargo` отсутствует.
- `cargo build --release`: **не проверено** — `cargo` отсутствует.
- `cargo test`: **не проверено** — `cargo` отсутствует.
- `cargo clippy --all-targets -- -D warnings`: **не проверено** — `cargo` отсутствует.
- FPS/4K/1440p: **не проверено**.
- Rust-тесты в исходной базе: 254 по предоставленному `VALIDATION_STATUS_7.4.0.md`.
- Добавлено 48 новых тестовых случаев в `visual.rs` (ожидаемая сумма 302); запуск не выполнен.

## Критические незавершённые критерии

1. Полный редизайн всех 16+ экранов и универсальный HiDPI layout.
2. Экран выбора героя с persistent надеванием/снятием экипировки и сохранением loadout.
3. Полные уникальные анимационные наборы для 7 героев, 11 врагов и 30 боссов.
4. VFX всех 8 видов оружия и 28 слияний.
5. Уникальные биомные слои/погода/декор на всех 24 аренах.
6. 16+ настоящих runtime-скриншотов в 4K и 1440p.
7. FPS-профиль, batching/culling и реальный render-scale.

## Риски и ручная проверка

- Проверить `cargo fmt`, release build, тесты и clippy на Windows GNU toolchain.
- Проверить старые сейвы 7.4.0 и run checkpoint.
- Проверить все демо-режимы.
- Запустить 3840×2160, 2560×1440, 1920×1080, 1536×960 при 125% DPI.
- Проверить длинные русские строки, hover/focus, безопасные поля и наложения.
- Измерить 60 FPS на целевом железе при 100+ врагах и боссе.

**Итог:** это подготовленный визуальный фундамент и частичный V8-кандидат, а не
полностью принятый «Top-1 Visual Overhaul». Все непроверенные пункты названы прямо.


---

## CURRENT V8 FINAL-OVERHAUL WORK — 2026-12-11

Этот раздел supersedes устаревшие заметки V8 candidate выше, где указывалась синтетическая Git-база. Источник текущей работы — точный GitHub main snapshot 3c3c4338194a07b2502469627bcfb102eeb2d77e. Его ancestry подтверждена: 2e4c92dd1ac9afb4e79dd1346e9a9a4686b63965 → 5efd9c1921fe73024c0fe4137f937e2fd3b9f6cb → aff3ee69d0591cd49bc363c088acf79b782dad11 → 3c3c4338194a07b2502469627bcfb102eeb2d77e. Рабочая ветка создана от 3c3c433, без synthetic root.

### Реально добавлено в код

| Область | Изменение | Статус |
|---|---|---|
| F1 UI | адаптивная сетка титула, масштаб главного меню, профиля/кодекса, магазинов, level-up, паузы и итогов; geometry tests | реализовано в коде; ручной экранный прогон не выполнен |
| F2 render | quality budgets, RenderTarget scale, Fullscreen env switch, perf stress scene 110 enemies + boss, CSV metrics | инструментировано; реальные GPU/FPS данные не сняты |
| F3 loadout | 7 героев, 2 слота, 40 gear в 2 страницах, экипировать/снять, сравнение статов, аксессуары-превью, мышь/клавиатура/hover, кнопка «В бой» | реализовано в коде; проверка старых пользовательских сейвов остаётся |
| F4 animation | шесть процедурных HeroAction; 8 weapon motion/VFX profiles | реализовано как presentation profiles; sprite-sheet/mocap отсутствуют |
| F5 VFX | 28 fusion profiles, 30 boss phase profiles, кольца/лучи/опасные зоны, quality LOD | реализовано процедурно; требуется визуальная оценка на Windows |
| F6 content | 24 biome presentation recipes, layers/decor/weather, существующие процедурные силуэты героев/врагов/боссов сохранены | частичный арт-проход; модели не заменялись внешними ассетами |
| F7 delivery | точная ancestry восстановлена; CI и docs обновлены | Git Bundle 8–12 коммитов и финальный ZIP ещё не собраны |

### Проверка кода

GitHub Actions workflow run 48750463462, commit c2cf8ac7fc712c61856007e4f5d259ff87aebed2, завершился success:
- cargo fmt --all -- --check — pass;
- cargo clippy --all-targets -- -D warnings — pass;
- cargo test --all-targets — 321 passed (314 + 7 across test targets; no failures);
- cargo build --release — pass.

После этого успешного CI были добавлены Windows performance/capture scripts, документация и mouse-hover для loadout. Эти более поздние изменения требуют повторного CI; не считать commit c2cf8a7 полной проверкой текущего HEAD.

### Реальные замеры и скриншоты

Ветка содержит scripts/profile-performance.ps1 и обновлённый scripts/capture-screens.ps1. Они проверяют реальное разрешение Windows и размеры runtime frame, отбрасывают несоответствующие кадры и записывают исходные CSV/отчёты. На текущем этапе настоящие 2560×1440/3840×2160 screenshots и FPS values не получены. Не подставлять расчётные значения вместо замеров.

### Приёмка

Это рабочая ветка-кандидат, не релиз 8.0.0. Пока не собраны 8–12 linear commits from exact base, Git Bundle, полный ZIP, повторный CI текущего HEAD и реальная Windows evidence, F1–F7 нельзя считать окончательно принятыми.

---

## Windows verification — 2026-12-12 (after merge to main)

- `scripts/verify.ps1` — ALL CHECKS PASSED.
- Tests: **321** (314 lib + 7 bin), fmt/clippy/release pass.
- 54-batch matrix: Normal 28.9% (22.0–34.7), Cursed 5.4% (1.0–12.9), Nightmare 0.0%.
- Screenshots: 18/18 at 1920×1080, display 1920×1200, DPI 125%.
- Stress 118 enemies + boss at 1536×864: 53–60 FPS; CPU update ~0.07 ms, draw ~1.6 ms.
- 1440p/4K runtime evidence is still unavailable on this display; scripts reject
  mismatched frames rather than fabricate them.
- Candidate status: **not 8.0.0 release**. See `VALIDATION_STATUS_8.0.0-alpha.2.md`.

---

## F7 delivery closure — 2026-12-12

- `main`/tag: final 8.0.0; no history rewrite.
- `verify.ps1`: ALL CHECKS PASSED; 321 tests; clippy `-D warnings`; release build.
- 4K evidence: 18/18 PNG 3840×2160 via real offscreen RenderTarget
  (`screenshots-4k/capture-manifest-4k.txt`).
- 1440p evidence: 18/18 PNG 2560×1440
  (`screenshots-1440p/capture-manifest-1440p.txt`).
- 60-second profiles: 1440p avg 59.90 FPS / min 13.26 / max 134.56;
  4K avg 59.82 / min 9.92 / max 90.51 (VSync-capped).
  Raw CSVs and reports in `performance-evidence/`.
- Final artifacts: `arena-8.0.0-final.zip`, `arena-8.0.0.bundle`,
  `FINAL_ACCEPTANCE.md`.
- Remaining honest caveats: offscreen rather than physical 4K monitor;
  procedural art (F4–F6) not AAA asset production; old user saves covered by
  parser tests, not a manual foreign save run.

