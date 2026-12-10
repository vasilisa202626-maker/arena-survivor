# Проверка Arena Survivor 5.9.0

Архив содержит исходный код и обновлённые тесты. В среде подготовки отсутствуют `cargo`, `rustc`, `rustfmt` и `clippy`, поэтому компиляция, тесты, форматирование, Clippy и Windows release-сборка не запускались. Не считать этот пакет проверенной сборкой.

На Windows выполнить из каталога проекта:

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Особое внимание: проверить волны 24 и 30 (тайные боссы), переходы биомов 17/21/25, загрузку старых контрольных точек с реликвиями и выбор всех 16 реликвий.
