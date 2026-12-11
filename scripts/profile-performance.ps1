# Reproducible Windows FPS profile for a real desktop resolution.
# The script does not synthesize screenshots or interpolate missing measurements.
# Run once after setting Windows display resolution to 2560x1440, then to 3840x2160:
# powershell -ExecutionPolicy Bypass -File .\scripts\profile-performance.ps1 -Resolution 2560x1440 -Seconds 60
# powershell -ExecutionPolicy Bypass -File .\scripts\profile-performance.ps1 -Resolution 3840x2160 -Seconds 60

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("2560x1440", "3840x2160")]
    [string]$Resolution,
    [ValidateRange(15, 600)]
    [int]$Seconds = 60,
    [switch]$NoBuild
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$target = switch ($Resolution) {
    "2560x1440" { @{ Width = 2560; Height = 1440 } }
    "3840x2160" { @{ Width = 3840; Height = 2160 } }
}
Add-Type @"
using System.Runtime.InteropServices;
public static class ArenaDpiInfo {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern uint GetDpiForSystem();
}
"@
[ArenaDpiInfo]::SetProcessDPIAware() | Out-Null
Add-Type -AssemblyName System.Windows.Forms

$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$dpiValue = [ArenaDpiInfo]::GetDpiForSystem()
$dpiScale = [math]::Round(($dpiValue / 96.0) * 100.0)
if ($screen.Width -ne $target.Width -or $screen.Height -ne $target.Height) {
    throw "Требуется реальное разрешение Windows $Resolution; сейчас primary display: $($screen.Width)x$($screen.Height). Измени разрешение Windows и запусти скрипт повторно."
}

if (-not $NoBuild) {
    Write-Host "== release build ==" -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
}

$exeCandidates = @(
    (Join-Path $root "target\release\arena.exe"),
    (Join-Path $root "arena.exe"),
    "D:\rust\targets\arena\release\arena.exe"
)
$exe = $exeCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $exe) { throw "arena.exe не найден. Собери проект или проверь путь к release-бинарнику." }

$outputDirectory = Join-Path $root "performance-evidence"
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$csv = Join-Path $outputDirectory "fps-$Resolution-$stamp.csv"
$report = Join-Path $outputDirectory "PERFORMANCE_REPORT-$Resolution-$stamp.md"
$stdout = Join-Path $env:TEMP "arena-perf-$stamp-out.txt"
$stderr = Join-Path $env:TEMP "arena-perf-$stamp-err.txt"

$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)
$gpu = (Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join "; "
$os = (Get-CimInstance Win32_OperatingSystem).Caption
$ramGb = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1)
$gpuDriver = (Get-CimInstance Win32_VideoController | Select-Object -First 1 -ExpandProperty DriverVersion)

$env:ARENA_FULLSCREEN = "1"
$env:ARENA_PERF_LOG = $csv
Write-Host "== running 110-enemy + 1-boss stress scene at $Resolution for $Seconds seconds ==" -ForegroundColor Cyan

$process = Start-Process -FilePath $exe -ArgumentList @("--demo", "perf") -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr
try {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $process.Refresh()
        if ($process.HasExited) {
            $errorText = if (Test-Path $stderr) { Get-Content $stderr -Raw } else { "" }
            throw "Arena exited before completing the profile. $errorText"
        }
        Start-Sleep -Seconds 1
    }
}
finally {
    $process.Refresh()
    if (-not $process.HasExited) {
        [void]$process.CloseMainWindow()
        if (-not $process.WaitForExit(3000)) {
            Stop-Process -Id $process.Id -Force
        }
    }
    Remove-Item Env:\ARENA_FULLSCREEN -ErrorAction SilentlyContinue
    Remove-Item Env:\ARENA_PERF_LOG -ErrorAction SilentlyContinue
}

if (-not (Test-Path $csv)) {
    $errorText = if (Test-Path $stderr) { Get-Content $stderr -Raw } else { "" }
    throw "Runtime CSV was not produced. $errorText"
}

$rows = @(Import-Csv $csv)
if ($rows.Count -lt [math]::Max(5, [math]::Floor($Seconds * 0.6))) {
    throw "Недостаточно реальных секундных замеров: $($rows.Count) из ожидаемых $Seconds. Отчёт не создан."
}

$observedSizes = @($rows | ForEach-Object { "$($_.width)x$($_.height)" } | Sort-Object -Unique)
if ($observedSizes.Count -ne 1 -or $observedSizes[0] -ne $Resolution) {
    throw "Игра сообщила фактическое разрешение [$($observedSizes -join ', ')], ожидалось $Resolution. Отчёт не создан."
}
if (@($rows | Where-Object { [int]$_.enemies -lt 100 -or [int]$_.bosses -lt 1 }).Count -gt 0) {
    throw "В части кадров не было одновременно 100+ врагов и хотя бы одного босса. Отчёт не создан."
}

$fps = @($rows | ForEach-Object { [double]$_.fps_avg })
$fpsSorted = @($fps | Sort-Object)
$totalFrames = ($rows | ForEach-Object { [long]$_.frame_count } | Measure-Object -Sum).Sum
$totalSampleSeconds = ($rows | ForEach-Object { [double]$_.bucket_seconds } | Measure-Object -Sum).Sum
if ($totalFrames -le 0 -or $totalSampleSeconds -le 0) {
    throw "Invalid frame count or elapsed sample duration in runtime CSV."
}
$fpsAverage = $totalFrames / $totalSampleSeconds
$fpsMinimum = ($rows | ForEach-Object { [double]$_.fps_min } | Measure-Object -Minimum).Minimum
$fpsMaximum = ($rows | ForEach-Object { [double]$_.fps_max } | Measure-Object -Maximum).Maximum
$medianIndex = [math]::Floor(($fpsSorted.Count - 1) / 2)
$fpsMedian = $fpsSorted[$medianIndex]
$frameAverage = ($totalSampleSeconds * 1000.0) / $totalFrames
$updateAverage = ($rows | ForEach-Object { [double]$_.update_ms } | Measure-Object -Average).Average
$drawAverage = ($rows | ForEach-Object { [double]$_.draw_ms } | Measure-Object -Average).Average
$peakEnemies = ($rows | ForEach-Object { [int]$_.enemies } | Measure-Object -Maximum).Maximum
$minimumEnemies = ($rows | ForEach-Object { [int]$_.enemies } | Measure-Object -Minimum).Minimum

$table = $rows | ForEach-Object {
    "| $($_.elapsed_seconds) | $($_.bucket_seconds) | $($_.frame_count) | $($_.fps_avg) | $($_.fps_min) | $($_.fps_max) | $($_.frame_ms_avg) | $($_.update_ms) | $($_.draw_ms) | $($_.enemies) | $($_.bosses) |"
}

$body = @"
# PERFORMANCE REPORT — $Resolution

## Реальный запуск

- Дата/время: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss K")
- Бинарник: $exe
- Сценарий: --demo perf — 110 рядовых врагов и 1 босс, качество Ultra.
- Длительность: $Seconds секунд; получено $($rows.Count) секундных корзин и $totalFrames кадров за $([math]::Round($totalSampleSeconds, 3)) секунд измерения.
- Фактическое разрешение, сообщённое игрой: $($observedSizes[0]).
- Дисплей Windows: $($screen.Width)x$($screen.Height).
- System DPI: $dpiValue DPI ($dpiScale%).
- ОС: $os
- CPU: $cpu
- GPU: $gpu
- GPU driver: $gpuDriver
- RAM: $ramGb GB

## Итоговые показатели

| Метрика | Значение |
|---|---:|
| Средний FPS (все кадры / всё время измерения) | $([math]::Round($fpsAverage, 2)) |
| Медианный FPS | $([math]::Round($fpsMedian, 2)) |
| Минимальный секундный FPS | $([math]::Round($fpsMinimum, 2)) |
| Максимальный секундный FPS | $([math]::Round($fpsMaximum, 2)) |
| Среднее время кадра | $([math]::Round($frameAverage, 3)) ms |
| Среднее update | $([math]::Round($updateAverage, 3)) ms |
| Среднее draw | $([math]::Round($drawAverage, 3)) ms |
| Врагов одновременно | $minimumEnemies–$peakEnemies |
| Боссов одновременно | 1 |

## Секундные измерения

| Время | Длительность корзины | Кадров | FPS avg | FPS min | FPS max | Frame ms | Update ms | Draw ms | Enemies | Bosses |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
$($table -join [Environment]::NewLine)

## Исходные данные

CSV: $(Split-Path $csv -Leaf)

Это runtime-замеры именно на указанном компьютере и дисплее. Результат нельзя переносить на другое железо.
"@

Set-Content -Path $report -Value $body -Encoding UTF8
Write-Host "FPS: average=$([math]::Round($fpsAverage, 2)), min=$([math]::Round($fpsMinimum, 2)), max=$([math]::Round($fpsMaximum, 2))" -ForegroundColor Green
Write-Host "CSV: $csv"
Write-Host "Report: $report"
Write-Host "No FPS values were invented or extrapolated."
