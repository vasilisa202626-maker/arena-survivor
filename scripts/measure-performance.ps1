# Реальный замер времени кадра Arena Survivor на первичном дисплее.
# Перед запуском переключите Windows на требуемое нативное разрешение.
# Примеры:
#   powershell -ExecutionPolicy Bypass -File .\scripts\measure-performance.ps1 -Resolution 1440p
#   powershell -ExecutionPolicy Bypass -File .\scripts\measure-performance.ps1 -Resolution 4k -Quality ultra
param(
    [ValidateSet("1440p", "4k")]
    [string]$Resolution = "4k",
    [ValidateSet("low", "medium", "high", "ultra")]
    [string]$Quality = "ultra",
    [ValidateRange(5, 180)]
    [int]$Seconds = 30,
    [switch]$NoBuild
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = "D:\rust\up" }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = "D:\rust\cargo" }
if ((Test-Path "D:\rust\cargo\bin") -and ($env:PATH -notlike "*D:\rust\cargo\bin*")) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

$width = if ($Resolution -eq "4k") { 3840 } else { 2560 }
$height = if ($Resolution -eq "4k") { 2160 } else { 1440 }

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ArenaDisplayMetrics {
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
}
"@

$desktopWidth = [ArenaDisplayMetrics]::GetSystemMetrics(0)
$desktopHeight = [ArenaDisplayMetrics]::GetSystemMetrics(1)
if ($desktopWidth -ne $width -or $desktopHeight -ne $height) {
    throw "Нужно установить первичный дисплей в $($width)x$($height). Сейчас: $($desktopWidth)x$($desktopHeight). Замер не запущен."
}

if (-not $NoBuild) {
    Write-Host "== cargo build --release ==" -ForegroundColor Cyan
    cargo build --release --bin arena
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release --bin arena failed" }
}

$exe = Join-Path $root "target\release\arena.exe"
$alternateExe = "D:\rust\targets\arena\release\arena.exe"
if (-not (Test-Path $exe) -and (Test-Path $alternateExe)) {
    $exe = $alternateExe
}
if (-not (Test-Path $exe)) { throw "Release executable not found: $exe" }

$outputDir = Join-Path $root "performance"
New-Item -ItemType Directory -Force -Path $outputDir | Out-Null
$csvPath = Join-Path $outputDir ("perf-{0}-{1}.csv" -f $Resolution, $Quality)
$reportPath = [System.IO.Path]::ChangeExtension($csvPath, ".md")
$stdout = Join-Path $env:TEMP "arena-perf-out.txt"
$stderr = Join-Path $env:TEMP "arena-perf-err.txt"

$arguments = @(
    "--demo", "perf",
    "--quality", $Quality,
    "--width", "$width",
    "--height", "$height",
    "--fullscreen",
    "--perf-seconds", "$Seconds",
    "--perf-output", ('"' + $csvPath + '"')
)

Write-Host "== runtime render capture ==" -ForegroundColor Cyan
Write-Host ("Desktop: {0}x{1}; Quality: {2}; measured: {3}s + warm-up" -f $width, $height, $Quality, $Seconds)
$process = Start-Process -FilePath $exe -ArgumentList $arguments -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr

$timeoutMs = ($Seconds + 75) * 1000
if (-not $process.WaitForExit($timeoutMs)) {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
    throw "Benchmark timed out; partial captures are not accepted."
}
$process.Refresh()
if ($process.ExitCode -ne 0) {
    $errorText = if (Test-Path $stderr) { Get-Content $stderr -Raw } else { "" }
    throw "Arena exited with code $($process.ExitCode). $errorText"
}
if (-not (Test-Path $csvPath) -or -not (Test-Path $reportPath)) {
    $errorText = if (Test-Path $stderr) { Get-Content $stderr -Raw } else { "" }
    throw "Runtime capture files were not created. $errorText"
}

$report = Get-Content -LiteralPath $reportPath -Raw
if ($report -notmatch [regex]::Escape("- Resolution: $($width)x$($height) (actual framebuffer)")) {
    throw "Report framebuffer resolution does not match the requested resolution."
}
$enemyMatch = [regex]::Match($report, "- Max entities in sample: (\d+) enemies")
if (-not $enemyMatch.Success -or [int]$enemyMatch.Groups[1].Value -lt 100) {
    throw "Captured workload did not contain 100+ enemies."
}
if ($report -notmatch "- Boss present during capture: true") {
    throw "Boss was not present throughout the captured workload."
}
$sampleCount = (Get-Content -LiteralPath $csvPath).Count - 1
if ($sampleCount -lt 100) {
    throw "Too few raw frame samples: $sampleCount."
}

Write-Host ""
Write-Host "Performance capture verified:" -ForegroundColor Green
Write-Host $report
Write-Host ("Raw CSV: {0} ({1} samples)" -f $csvPath, $sampleCount) -ForegroundColor Green
Remove-Item $stdout, $stderr -Force -ErrorAction SilentlyContinue
