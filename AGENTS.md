# AGENTS.md — инструкции для агента (Codex / любой coding agent)

Этот файл читается автоматически. Он короткий и обязательный. Подробности — в
[HANDOFF.md](HANDOFF.md), план — в [PLAN_7.3-8.0.md](PLAN_7.3-8.0.md), правила сдачи патчей — в [GEMINI_LESSONS.md](GEMINI_LESSONS.md).

## Проект

`arena` — мини-движок и survivor-like игра на Rust + macroquad
(Windows, gnu-тулчейн). 302 теста; V8-кандидат 8.0.0-alpha.1 НЕ принят — см. [V8_REVIEW.md](V8_REVIEW.md), следующая задача [TASK_V8_FINISH.md](TASK_V8_FINISH.md), UI на русском, ассетов нет:
графика — примитивы, звук и музыка синтезируются в WAV в рантайме.

## Быстрый старт

Окружение на этой машине уже настроено, но agent-сессии нужны явные переменные:

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo test                # 302 теста (V8-alpha), должны быть зелёными
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1   # баланс-харнесс
cargo build --release     # бинарник: D:\rust\targets\arena\release\arena.exe
```

На этой машине сборка перенаправлена в `D:/rust/targets/arena` локальным
`.cargo/config.toml` (он в `.gitignore` и в репозиторий не попадает). На чистой машине
ничего настраивать не нужно — Cargo соберёт в `./target`; переносимая версия конфига —
`.cargo/config.toml.example`.

Полная проверка одной командой:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
```

Свежие скриншоты всех экранов:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1
```

## Жёсткие правила

1. **Сначала тест, потом фича.** Любая новая логика в `src/game.rs`/`audio.rs`/`meta.rs`
   покрывается юнит-тестами в том же файле. `cargo test` должен оставаться зелёным.
2. **Ядро — только `std`.** `macroquad` разрешён только в `src/main.rs` (и в
   реэкспорте через `arena::` нельзя). Внешние крейты не добавлять: gnu-тулчейн без
   Windows SDK, `-lm`/`cc`-зависимости сломают сборку. Единственная зависимость —
   `macroquad` с фичей `audio`.
3. **Ноль предупреждений.** `cargo fmt --check` и `cargo clippy --all-targets` должны
   быть чистыми; не подавляй линты без причины.
4. **Детерминизм.** Симуляция идёт фиксированным шагом 60 Гц (`STEP`), весь рандом —
   через `Rng` с сидом. Не используй `rand`, время и порядок хеш-таблиц в игровой логике.
5. **Локализация.** Все новые пользовательские строки — на русском. UI-строки должны
   состоять из ASCII + кириллицы (шрифт Segoe UI); эмодзи и экзотические символы не
   добавлять.
6. **Кодировка — критично.** Не используй PowerShell `Get-Content`/`Set-Content` и
   `Out-File` для правки `.rs`/`.md`: в этой среде они перекодируют UTF-8 и портят
   кириллицу. Используй редактор/`apply_patch`/`python -Encoding utf-8`-safe инструменты.
7. **Сборка на этой машине идёт на D:** (локальный `.cargo/config.toml` → `D:/rust/targets/arena`):
   mingw-линкер не умеет длинные пути с кириллицей. Файл не коммитится; на другой машине
   сборка по умолчанию, менять ничего не нужно.
8. **Не ломай UX-контракт**: экраны/клавиши/демо-режимы перечислены в HANDOFF.md;
   меняя управление или формат сейва — обнови README и `HANDOFF.md`.

## Проверка перед сдачей (Definition of Done)

- [ ] `scripts/verify.ps1` проходит целиком (fmt, clippy, тесты, release).
- [ ] Новые/изменённые экраны обновлены скриншотами (`scripts/capture-screens.ps1`).
- [ ] README обновлён (если менялись механики/управление/версия).
- [ ] Версия в `Cargo.toml` поднята, коммит с осмысленным сообщением.
- [ ] Демо-режимы (`--demo ...`) не сломаны.

## Карта кода (кратко)

| Файл | Ответственность |
|---|---|
| `src/game.rs` | правила: статы, оружие/эволюции, пассивки, враги, боссы, снаряды, зоны, мины, пикапы, директор волн, карточки, бесконечный режим |
| `src/main.rs` | экраны, ввод, рендер, звуковой банк/музыка, шрифт, мини-карта, демо-режимы |
| `src/bot.rs` | детерминированный headless-бот (`Bot::decide`), им играют харнесс и демо-режимы |
| `src/balance.rs`, `src/bin/balance.rs` | прогон забегов бота, агрегаты, таблица/JSON; CLI-харнесс баланса (без macroquad) |
| `src/audio.rs` | синтез WAV (осцилляторы/шум/огибающие) + музыкальный луп и звуки |
| `src/meta.rs` | золото, постоянные улучшения, рекорды, достижения, сейв |
| `src/characters.rs` | семь героев, часть открывается достижениями |
| `src/ecs.rs`, `src/spatial.rs`, `src/time.rs` | сущности, grid, фиксированный шаг |
| `src/camera.rs`, `src/particles.rs`, `src/floating.rs`, `src/math.rs`, `src/rng.rs` | камера/тряска, частицы, текст урона, математика, сид |
| `src/profile.rs`, `src/menu.rs` | сводка профиля, арсенал и навигация главного меню (headless-тесты) |

Порядок систем в кадре (`Game::update`) и известные ограничения — в HANDOFF.md.

## Git

История линейная, тег `v7.4.0` (последний принятый релиз); 8.0.0-alpha.1 — кандидат. Сообщения коммитов: `arena <версия>: <что сделано>`
(примеры: `arena 4.0: procedural music, ...`). Работай в `main` и коммить по завершении
каждой задачи, чтобы изменения можно было ревьюить.


## V8 visual candidate

- Presentation-only helpers live in `src/visual.rs` and must remain std-only.
- Never feed presentation time or visual variation into `Game::update`, combat, RNG or save data.
- HiDPI is requested by `window_conf`; validate on Windows at 100%, 125%, 150% and 200% DPI.
- Do not claim V8 acceptance until `MILESTONE_REPORT.md` blockers are closed.
