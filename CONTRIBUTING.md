# Contributing — Arena Survivor

Спасибо, что помогаешь проекту. Короткие правила, чтобы изменения не ломали игру.

## Сетап

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo test
cargo build --release
```

Полный гейт: `powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1`.

## Правила

1. **Сначала тест.** Новая логика в `src/game.rs`, `audio.rs`, `meta.rs`, `run_save.rs`,
   `bosses.rs`, `relics.rs`, `shop.rs` и т.д. — с юнит-тестом в том же модуле.
2. **Ядро — std-only.** `macroquad` только в `main.rs`. Никаких новых зависимостей.
3. **Детерминизм.** Рандом — только через `Rng`; читай
   [`docs/determinism-audit.md`](docs/determinism-audit.md).
4. **Совместимость сохранений.** Меняя `run_save.rs`/`meta.rs`, поднимай версию
   контрольной точки и добавляй миграцию; старые файлы должны читаться.
5. **UI на русском**, строки — ASCII + кириллица (шрифт Segoe UI).
6. **Ноль предупреждений.** `cargo fmt --check`, `cargo clippy --all-targets`.
7. **Демо-режимы** (`--demo ...`) не ломать: на них строятся скриншоты.
8. **Коммиты**: `arena <версия>: <что сделано>`; один PR — одна тема.

## Перед сдачей

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo build --release
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1   # если менялся UI
```

Обнови README/HANDOFF, если менялись механики, управление или версия.

## Ветки и PR

- Ветка от актуального `main`, короткое имя: `feat/..., fix/..., balance/...`.
- В описании PR: что изменено, зачем, как проверено, какие тесты добавлены.
- Балансные изменения — с таблицей «до/после» из харнесса на обоих наборах сидов.
