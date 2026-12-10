# Проверка Arena Survivor 5.5.0

## Что проверено в этой сессии

- ZIP распакован; прочитаны `AGENTS.md`, `HANDOFF.md`, README и исходники игровых систем.
- Изменения внесены в `characters.rs`, `game.rs`, `bot.rs`, Cargo metadata и балансировочный PowerShell-скрипт.
- Версия пакета и lock-файла синхронизирована на 5.5.0.
- Проверены вручную ключевые ожидаемые значения новых коэффициентов: волна 9 — обычные HP 1.76x, обычный урон 1.225x, HP босса 2.53x (Normal).
- Баланс-матрица теперь формирует 48 прогонов вместо 24.

## Что НЕ проверено

В текущем окружении отсутствуют `cargo`, `rustc`, `rustfmt`, `clippy` и PowerShell. Команда `cargo test` завершилась сообщением `cargo: command not found`. Поэтому нельзя заявлять, что код скомпилирован или что тесты прошли.

## Обязательная проверка на Windows с Rust toolchain

Из корня `arena` выполнить:

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo run --release --bin balance -- --runs 100 --difficulty normal --seed 1
powershell -ExecutionPolicy Bypass -File .\scripts\test-balance-matrix.ps1
cargo build --release
```

Если форматирование или clippy найдут замечания, сначала исправить их. После balance matrix сравнить win rate и среднюю достигнутую волну всех шести героев; коэффициенты сложности не считать окончательно откалиброванными до этих результатов. Проверить загрузку старых `save.txt` и `run.txt`: формат не менялся, но регрессию нужно подтвердить вручную.
