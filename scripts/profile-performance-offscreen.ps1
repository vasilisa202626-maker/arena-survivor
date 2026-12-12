# 60-second 1440p/4K offscreen FPS profile. The game renders the stress scene
# into a physical RenderTarget of the requested size; the CSV contains measured
# frame times and the actual target width/height. Values are never synthesized.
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

if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = "D:\rust\up" }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = "D:\rust\cargo" }
if ((Test-Path "D:\rust\cargo\bin") -and ($env:PATH -notlike "*D:\rust\cargo\bin*")) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

$target = switch ($Resolution) {
    "2560x1440" { @{ Width = 2560; Height = 1440 } }
    "3840x2160" { @{ Width = 3840; Height = 2160 } }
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
if (-not $exe) { throw "arena.exe not found" }

$outputDirectory = Join-Path $root "performance-evidence"
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$csv = Join-Path $outputDirectory "fps-offscreen-$Resolution-$stamp.csv"
$report = Join-Path $outputDirectory "PERFORMANCE-REPORT-offscreen-$Resolution-$stamp.md"
$stdout = Join-Path $env:TEMP "arena-perf-offscreen-$stamp-out.txt"
$stderr = Join-Path $env:TEMP "arena-perf-offscreen-$stamp-err.txt"

$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)
$gpu = (Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join "; "
$gpuDriver = (Get-CimInstance Win32_VideoController | Select-Object -First 1 -ExpandProperty DriverVersion)
$os = (Get-CimInstance Win32_OperatingSystem).Caption
$ramGb = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1)
$dpi = 96
try {
    Add-Type -AssemblyName System.Windows.Forms
    $dpi = [math]::Round(([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width / 1920.0) * 96)
} catch { }

$env:ARENA_OFFSCREEN_WIDTH = "$($target.Width)"
$env:ARENA_OFFSCREEN_HEIGHT = "$($target.Height)"
$env:ARENA_WINDOW_WIDTH = "1920"
$env:ARENA_WINDOW_HEIGHT = "1080"
$env:ARENA_PERF_LOG = $csv
Remove-Item Env:\ARENA_FULLSCREEN -ErrorAction SilentlyContinue

Write-Host "== offscreen stress $Resolution for $Seconds s ==" -ForegroundColor Cyan
$process = Start-Process -FilePath $exe -ArgumentList @("--demo", "perf") -PassThru `
    -RedirectStandardOutput $stdout -RedirectStandardError $stderr
try {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $process.Refresh()
        if ($process.HasExited) {
            $err = if (Test-Path $stderr) { Get-Content $stderr -Raw } else { "" }
            throw "arena exited before the profile ended. $err"
        }
        Start-Sleep -Seconds 1
    }
} finally {
    $process.Refresh()
    if (-not $process.HasExited) {
        [void]$process.CloseMainWindow()
        if (-not $process.WaitForExit(3000)) { Stop-Process -Id $process.Id -Force }
    }
    Remove-Item Env:\ARENA_OFFSCREEN_WIDTH, Env:\ARENA_OFFSCREEN_HEIGHT,
        Env:\ARENA_WINDOW_WIDTH, Env:\ARENA_WINDOW_HEIGHT, Env:\ARENA_PERF_LOG -ErrorAction SilentlyContinue
}

if (-not (Test-Path $csv)) { throw "runtime CSV was not produced" }
$rows = @(Import-Csv $csv)
if ($rows.Count -lt [math]::Max(5, [math]::Floor($Seconds * 0.6))) {
    throw "not enough 1-second samples: $($rows.Count) for $Seconds seconds"
}
$sizes = @($rows | ForEach-Object { "$($_.width)x$($_.height)" } | Sort-Object -Unique)
if ($sizes.Count -ne 1 -or $sizes[0] -ne $Resolution) {
    throw "runtime reported [$($sizes -join ', ')], expected $Resolution"
}
if (@($rows | Where-Object { [int]$_.enemies -lt 100 -or [int]$_.bosses -lt 1 }).Count -gt 0) {
    throw "stress scene was not intact in every sample"
}

$totalFrames = ($rows | ForEach-Object { [long]$_.frame_count } | Measure-Object -Sum).Sum
$totalSeconds = ($rows | ForEach-Object { [double]$_.bucket_seconds } | Measure-Object -Sum).Sum
if ($totalFrames -le 0 -or $totalSeconds -le 0) { throw "invalid frame counters" }
$fpsAverage = $totalFrames / $totalSeconds
$fpsMin = ($rows | ForEach-Object { [double]$_.fps_min } | Measure-Object -Minimum).Minimum
$fpsMax = ($rows | ForEach-Object { [double]$_.fps_max } | Measure-Object -Maximum).Maximum
$frameMs = ($totalSeconds * 1000.0) / $totalFrames
$updateMs = ($rows | ForEach-Object { [double]$_.update_ms } | Measure-Object -Average).Average
$drawMs = ($rows | ForEach-Object { [double]$_.draw_ms } | Measure-Object -Average).Average
$minEnemies = ($rows | ForEach-Object { [int]$_.enemies } | Measure-Object -Minimum).Minimum
$maxEnemies = ($rows | ForEach-Object { [int]$_.enemies } | Measure-Object -Maximum).Maximum

$csvName = [System.IO.Path]::GetFileName($csv)
$lines = @(
    "# PERFORMANCE REPORT - $Resolution offscreen",
    "",
    "- Date: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')",
    "- Mode: real RenderTarget $Resolution; logical UI 1920x1080 rendered at target resolution",
    "- Stress: $minEnemies-$maxEnemies enemies + 1 boss, $Seconds s",
    "- CPU: $cpu",
    "- GPU: $gpu (driver $gpuDriver)",
    "- OS: $os; RAM: $ramGb GB; display DPI hint: $dpi",
    "- Samples: $($rows.Count) of 1 second; frames: $totalFrames",
    "",
    "| Metric | Value |",
    "|---|---:|",
    "| Avg FPS | $([math]::Round($fpsAverage,2)) |",
    "| Min FPS | $([math]::Round($fpsMin,2)) |",
    "| Max FPS | $([math]::Round($fpsMax,2)) |",
    "| Avg frame | $([math]::Round($frameMs,3)) ms |",
    "| Update | $([math]::Round($updateMs,3)) ms |",
    "| Draw | $([math]::Round($drawMs,3)) ms |",
    "",
    "Raw CSV: $csvName"
)
$body = $lines -join [Environment]::NewLine

$body | Set-Content -Path $report -Encoding UTF8
Write-Host "report: $report" -ForegroundColor Green
Write-Host ("avg {0:N2} FPS, min {1:N2}, max {2:N2}" -f $fpsAverage, $fpsMin, $fpsMax) -ForegroundColor Cyan
