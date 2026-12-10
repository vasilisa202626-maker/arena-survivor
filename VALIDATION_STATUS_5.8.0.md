# Статус проверки 5.8.0 — Heroic Ascension

## Что проверено в среде подготовки

- Архив проекта будет проверен на целостность после упаковки.
- Сверены изменения версий Cargo.toml и Cargo.lock.
- Добавлены unit-тесты для особенностей героев, наград за боссов и фазовых планов.

## Что не удалось выполнить

В текущей среде отсутствуют `cargo`, `rustc`, `rustfmt`, `clippy` и PowerShell. Поэтому компиляция, `cargo test`, `cargo fmt --check`, Clippy, release-сборка и Windows smoke-test не запускались. Не считать этот архив подтверждённо собранным бинарным релизом.

## Проверка на Windows

Из корня `arena` выполнить:

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
```

После успешной проверки запустить игру, проверить выбор каждого героя, победу над обычным и финальным боссом, а также повторный запуск и загрузку старых сохранений.
