# Проверка Arena Survivor 5.6.0 — Riftstorm

## Проверено в среде подготовки

- Архив 5.5.0 распакован; прочитаны инструкции проекта, HANDOFF, README и затронутые исходные модули.
- Добавлен модуль `src/arena_events.rs` с восемью профилями событий.
- События детерминированы номером волны и биомом и не потребляют RNG симуляции.
- Интегрированы множители HP, скорости, урона, количества спавнов, состава типов врагов и интервала элит.
- Активное событие и описание выведены в HUD.
- Версия Cargo package и lock-файла обновлена до 5.6.0.
- README, HANDOFF и CHANGELOG обновлены.
- Форматы `save.txt` и `run.txt` не изменялись.
- ZIP будет проверен на CRC и отсутствие каталога `target` после упаковки.

## Не проверено

В текущем окружении отсутствуют `cargo`, `rustc`, `rustfmt`, `clippy` и PowerShell. Поэтому компиляция, форматирование, unit-тесты, балансировочные прогоны и Windows release build не запускались. Не считать сборку проверенной.

## Обязательная проверка на Windows

Из каталога `arena` выполнить:

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
powershell -ExecutionPolicy Bypass -File .\scripts\test-balance-matrix.ps1
cargo build --release
```

Дополнительно проверить все восемь событий в HUD, волны на границах биомов (1/5/9/13), частоту элит в «Золотой охоте», максимальный размер волны и загрузку старых `save.txt`/`run.txt`.
