# Статус проверки — 5.12.0

- ZIP целостность: проверяется при упаковке.
- Rust compile / cargo test / cargo fmt / clippy: не запускались в среде без Rust toolchain.
- Windows release build: не запускалась.

Перед публикацией запустить в корне проекта:

```powershell
$env:RUSTUP_HOME="D:\rust\up"; $env:CARGO_HOME="D:\rust\cargo"
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
```

Особое внимание уделить exhaustive match для `EnemyKind`, отображению противников и регрессионным тестам испытаний комнат.
