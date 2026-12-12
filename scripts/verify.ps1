# Полный quality gate проекта arena.
# Запуск: powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
# Параметр -SkipBuild пропускает release-сборку (для быстрой проверки логики).
param([switch]$SkipBuild)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Окружение этой машины (не перезаписываем, если уже задано).
if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = "D:\rust\up" }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = "D:\rust\cargo" }
if ((Test-Path "D:\rust\cargo\bin") -and ($env:PATH -notlike "*D:\rust\cargo\bin*")) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

Write-Host "== project: $root" -ForegroundColor Cyan
cargo --version
rustc --version

$failed = @()
function Invoke-Step {
    param([string]$Name, [scriptblock]$Command)
    Write-Host ""
    Write-Host "== $Name ==" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name" -ForegroundColor Red
        $script:failed += $Name
    }
}

Invoke-Step "cargo fmt --check" { cargo fmt --check }
Invoke-Step "cargo clippy --all-targets -- -D warnings" { cargo clippy --all-targets -- -D warnings }
Invoke-Step "cargo test" { cargo test }
if (-not $SkipBuild) {
    Invoke-Step "cargo build --release" { cargo build --release }
}

$exe = "D:\rust\targets\arena\release\arena.exe"
if (Test-Path $exe) {
    $size = [math]::Round((Get-Item $exe).Length / 1MB, 2)
    Write-Host ""
    Write-Host "binary: $exe ($size MB)" -ForegroundColor DarkGray
}

Write-Host ""
if ($failed.Count -gt 0) {
    Write-Host ("FAILED STEPS: " + ($failed -join ", ")) -ForegroundColor Red
    exit 1
}
Write-Host "ALL CHECKS PASSED" -ForegroundColor Green
exit 0
