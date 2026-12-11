# Автоматические скриншоты всех экранов через демо-режимы.
# Запуск: powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1
# Параметры:
#   -Demos @("title","run","hazard")  какие демо снять (по умолчанию все)
#   -NoBuild                          не пересобирать release-бинарник
# Результат: shot-<demo>.png в корне проекта + screenshot.png (копия run).
#
# Важно: stdout/stderr игры перенаправляются в файлы. Без этого PowerShell/DSh
# виснет, ожидая закрытия pipe, потому что GUI-процесс живёт до Stop-Process.
param(
    [string[]]$Demos = @(
        "menu", "profile", "title", "run", "curse", "crystal", "storm", "weapons", "levelup", "bossfight",
        "hazard", "pause", "victory", "endless", "gameover", "meta"
    ),
    [switch]$NoBuild,
    [ValidateSet("native", "4k", "1440p")]
    [string]$Resolution = "native"
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = "D:\rust\up" }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = "D:\rust\cargo" }
if ((Test-Path "D:\rust\cargo\bin") -and ($env:PATH -notlike "*D:\rust\cargo\bin*")) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

if (-not $NoBuild) {
    Write-Host "== building release ==" -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
}
$exe = Join-Path $root "arena.exe"
$release = "D:\rust\targets\arena\release\arena.exe"
if (Test-Path $release) {
    Copy-Item $release $exe -Force
} elseif (-not (Test-Path $exe)) {
    throw "arena.exe not found: build it first"
}
if (-not (Test-Path $exe)) { throw "arena.exe not found: build it first" }

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class CaptureWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[CaptureWin32]::SetProcessDPIAware() | Out-Null

$tempOut = Join-Path $env:TEMP "arena-capture-out.txt"
$tempErr = Join-Path $env:TEMP "arena-capture-err.txt"
$captured = 0

function Capture-Demo {
    param([string]$Demo)

    $launchArgs = @("--demo", $Demo)
    $expectedWidth = 0
    $expectedHeight = 0
    if ($Resolution -eq "4k") {
        $expectedWidth = 3840
        $expectedHeight = 2160
    } elseif ($Resolution -eq "1440p") {
        $expectedWidth = 2560
        $expectedHeight = 1440
    }
    if ($expectedWidth -gt 0) {
        $desktopWidth = [CaptureWin32]::GetSystemMetrics(0)
        $desktopHeight = [CaptureWin32]::GetSystemMetrics(1)
        if ($desktopWidth -ne $expectedWidth -or $desktopHeight -ne $expectedHeight) {
            Write-Warning "primary display must be $($expectedWidth)x$($expectedHeight); actual is $($desktopWidth)x$($desktopHeight)"
            return $false
        }
        $launchArgs += @("--width", "$expectedWidth", "--height", "$expectedHeight", "--fullscreen")
    }
    $process = Start-Process -FilePath $exe -ArgumentList $launchArgs -PassThru -RedirectStandardOutput $tempOut -RedirectStandardError $tempErr

    for ($i = 0; $i -lt 120; $i++) {
        Start-Sleep -Milliseconds 150
        $process.Refresh()
        if ($process.HasExited) { break }
        if ($process.MainWindowHandle -ne 0) { break }
    }
    Start-Sleep -Seconds 3
    $process.Refresh()

    if ($process.HasExited -or $process.MainWindowHandle -eq 0) {
        Write-Warning "no window for demo '$Demo' (exited=$($process.HasExited))"
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
        return $false
    }

    # Другие окна (браузер, чат) могут перекрывать игру: поднимаем окно поверх всех
    # и отдаём ему фокус, иначе CopyFromScreen снимет чужой интерфейс.
    [CaptureWin32]::ShowWindow($process.MainWindowHandle, 9) | Out-Null
    if ($expectedWidth -eq 0) {
        [CaptureWin32]::SetWindowPos($process.MainWindowHandle, [IntPtr](-1), 60, 60, 0, 0, 0x0003) | Out-Null
    }
    [CaptureWin32]::BringWindowToTop($process.MainWindowHandle) | Out-Null
    [CaptureWin32]::SetForegroundWindow($process.MainWindowHandle) | Out-Null
    Start-Sleep -Milliseconds 700

    $rect = New-Object CaptureWin32+RECT
    [CaptureWin32]::GetClientRect($process.MainWindowHandle, [ref]$rect) | Out-Null
    $origin = New-Object CaptureWin32+POINT
    [CaptureWin32]::ClientToScreen($process.MainWindowHandle, [ref]$origin) | Out-Null
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    if ($width -le 0 -or $height -le 0) {
        Write-Warning "empty window rect for '$Demo'"
        Stop-Process -Id $process.Id -Force
        return $false
    }
    if ($expectedWidth -gt 0 -and ($width -ne $expectedWidth -or $height -ne $expectedHeight)) {
        Write-Warning "actual client framebuffer for '$Demo' is $($width)x$($height), expected $($expectedWidth)x$($expectedHeight)"
        Stop-Process -Id $process.Id -Force
        return $false
    }

    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, (New-Object System.Drawing.Size $width, $height))
    $file = Join-Path $root ("shot-{0}.png" -f $Demo)
    $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $bitmap.Dispose()

    [CaptureWin32]::SetWindowPos($process.MainWindowHandle, [IntPtr](-2), 0, 0, 0, 0, 0x0003) | Out-Null
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
    Write-Host ("captured {0} ({1}x{2})" -f (Split-Path $file -Leaf), $width, $height) -ForegroundColor Green
    return $true
}

foreach ($demo in $Demos) {
    if (Capture-Demo -Demo $demo) { $captured++ }
    Start-Sleep -Milliseconds 400
}

$runShot = Join-Path $root "shot-run.png"
if (Test-Path $runShot) { Copy-Item $runShot (Join-Path $root "screenshot.png") -Force }

Remove-Item $tempOut, $tempErr -Force -ErrorAction SilentlyContinue
Write-Host ""
Write-Host ("screenshots captured: {0}/{1}" -f $captured, $Demos.Count) -ForegroundColor Cyan
if ($captured -eq 0) { exit 1 }
exit 0
