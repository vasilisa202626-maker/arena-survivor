# Validation status — 5.11.0

- ZIP integrity and source-file presence are checked by the packaging step.
- Rust compilation, `cargo test`, `cargo fmt --check`, Clippy, release build and Windows runtime were **not run** in this environment because `cargo`, `rustc`, `rustfmt` and PowerShell are unavailable.
- Run `powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1` on the configured Windows development machine before treating this as a verified release.
- New tests cover biome room definitions, one-time room completion, permanent hidden-boss trophy persistence and checkpoint round-trip fields.
