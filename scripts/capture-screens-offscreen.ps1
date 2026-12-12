# Offscreen 1440p/4K capture. Renders the game into a real RenderTarget of the
# requested physical size, then exports the target texture. No OS screen grab,
# no upscaling of a smaller frame.
param(
    [ValidateSet("1440p", "4k")]
    [string]$Resolution = "4k",
    [string[]]$Demos = @(
        "menu", "profile", "title", "loadout", "run", "curse", "crystal", "storm",
        "weapons", "levelup", "bossfight", "hazard", "pause", "victory", "endless",
        "gameover", "meta", "perf"
    ),
    [ValidateRange(30, 240)]
    [int]$DelayFrames = 90,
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
    "1440p" { @{ Width = 2560; Height = 1440 } }
    "4k" { @{ Width = 3840; Height = 2160 } }
}
$outputDirectory = Join-Path $root "screenshots-$Resolution"
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null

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

Add-Type -AssemblyName System.Drawing
$captured = 0
$manifest = [System.Collections.Generic.List[string]]::new()
$manifest.Add("Captured: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')")
$manifest.Add("Requested: $Resolution ($($target.Width)x$($target.Height)) offscreen RenderTarget")
$manifest.Add("Window: 1920x1080 (offscreen target is independent)")
$manifest.Add("DelayFrames: $DelayFrames")

foreach ($demo in $Demos) {
    $file = Join-Path $outputDirectory ("shot-{0}-{1}.png" -f $demo, $Resolution)
    Remove-Item $file -Force -ErrorAction SilentlyContinue
    $env:ARENA_OFFSCREEN_WIDTH = "$($target.Width)"
    $env:ARENA_OFFSCREEN_HEIGHT = "$($target.Height)"
    $env:ARENA_CAPTURE_PATH = $file
    $env:ARENA_CAPTURE_DELAY = "$DelayFrames"
    $env:ARENA_WINDOW_WIDTH = "1920"
    $env:ARENA_WINDOW_HEIGHT = "1080"
    Remove-Item Env:\ARENA_FULLSCREEN -ErrorAction SilentlyContinue

    $stdout = Join-Path $env:TEMP "arena-offscreen-$demo-out.txt"
    $stderr = Join-Path $env:TEMP "arena-offscreen-$demo-err.txt"
    $process = Start-Process -FilePath $exe -ArgumentList @("--demo", $demo) -PassThru `
        -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    try {
        if (-not $process.WaitForExit(60000)) {
            Stop-Process -Id $process.Id -Force
            throw "demo '$demo' did not finish within 60s"
        }
        if (-not (Test-Path $file)) {
            $err = if (Test-Path $stderr) { Get-Content $stderr -Raw } else { "" }
            throw "demo '$demo' produced no PNG. $err"
        }
        $image = [System.Drawing.Image]::FromFile($file)
        try {
            if ($image.Width -ne $target.Width -or $image.Height -ne $target.Height) {
                throw "demo '$demo' PNG is $($image.Width)x$($image.Height), expected $($target.Width)x$($target.Height)"
            }
            $manifest.Add(("OK {0} {1}x{2} {3} bytes" -f $demo, $image.Width, $image.Height, (Get-Item $file).Length))
        } finally {
            $image.Dispose()
        }
        $captured++
        Write-Host ("captured {0} ({1}x{2})" -f (Split-Path $file -Leaf), $target.Width, $target.Height) -ForegroundColor Green
    } finally {
        Remove-Item Env:\ARENA_OFFSCREEN_WIDTH, Env:\ARENA_OFFSCREEN_HEIGHT,
            Env:\ARENA_CAPTURE_PATH, Env:\ARENA_CAPTURE_DELAY,
            Env:\ARENA_WINDOW_WIDTH, Env:\ARENA_WINDOW_HEIGHT -ErrorAction SilentlyContinue
    }
}

$manifest.Add("Capture count: $captured/$($Demos.Count)")
$manifestPath = Join-Path $outputDirectory "capture-manifest-$Resolution.txt"
$manifest | Set-Content -Path $manifestPath -Encoding UTF8
Write-Host "captured: $captured/$($Demos.Count); manifest: $manifestPath" -ForegroundColor Cyan
if ($captured -ne $Demos.Count) { throw "not all screenshots were captured" }
