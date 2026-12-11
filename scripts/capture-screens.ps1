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
        "menu", "profile", "title", "loadout", "run", "curse", "crystal", "storm", "weapons", "levelup", "bossfight",
        "hazard", "pause", "victory", "endless", "gameover", "meta", "perf"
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
using System.Runtime.InteropServices;
public static class ArenaDpiInfo {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern uint GetDpiForSystem();
}
"@
[ArenaDpiInfo]::SetProcessDPIAware() | Out-Null
Add-Type -AssemblyName System.Windows.Forms
$dpiValue = [ArenaDpiInfo]::GetDpiForSystem()
$dpiScale = [math]::Round(($dpiValue / 96.0) * 100.0)
if ($Resolution -ne "native") {
    $expected = if ($Resolution -eq "4k") { @{ Width = 3840; Height = 2160 } } else { @{ Width = 2560; Height = 1440 } }
    $display = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    if ($display.Width -ne $expected.Width -or $display.Height -ne $expected.Height) {
        throw "Set Windows primary display to $($expected.Width)x$($expected.Height) before capturing. Current: $($display.Width)x$($display.Height)."
    }
    $env:ARENA_FULLSCREEN = "1"
} else {
    Remove-Item Env:\ARENA_FULLSCREEN -ErrorAction SilentlyContinue
}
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
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[CaptureWin32]::SetProcessDPIAware() | Out-Null

$tempOut = Join-Path $env:TEMP "arena-capture-out.txt"
$tempErr = Join-Path $env:TEMP "arena-capture-err.txt"
$captured = 0
$capturedDemos = [System.Collections.Generic.List[string]]::new()

function Capture-Demo {
    param([string]$Demo)

    $process = Start-Process -FilePath $exe -ArgumentList @("--demo", $Demo) -PassThru `
        -RedirectStandardOutput $tempOut -RedirectStandardError $tempErr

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
    if ($Resolution -eq "native") {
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
    if ($Resolution -ne "native") {
        $expectedWidth = if ($Resolution -eq "4k") { 3840 } else { 2560 }
        $expectedHeight = if ($Resolution -eq "4k") { 2160 } else { 1440 }
        if ($width -ne $expectedWidth -or $height -ne $expectedHeight) {
            Write-Warning "actual client image for '$Demo' is $($width)x$($height), expected $($expectedWidth)x$($expectedHeight); capture rejected"
            Stop-Process -Id $process.Id -Force
            return $false
        }
    }

    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, (New-Object System.Drawing.Size $width, $height))
    $suffix = if ($Resolution -eq "native") { "" } else { "-$Resolution" }
    $file = Join-Path $root ("shot-{0}{1}.png" -f $Demo, $suffix)
    $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $bitmap.Dispose()

    [CaptureWin32]::SetWindowPos($process.MainWindowHandle, [IntPtr](-2), 0, 0, 0, 0, 0x0003) | Out-Null
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
    Write-Host ("captured {0} ({1}x{2})" -f (Split-Path $file -Leaf), $width, $height) -ForegroundColor Green
    return $true
}

foreach ($demo in $Demos) {
    if (Capture-Demo -Demo $demo) {
        $captured++
        $capturedDemos.Add($demo)
    }
    Start-Sleep -Milliseconds 400
}

$suffix = if ($Resolution -eq "native") { "" } else { "-$Resolution" }
$runShot = Join-Path $root ("shot-run{0}.png" -f $suffix)
if (Test-Path $runShot) { Copy-Item $runShot (Join-Path $root "screenshot.png") -Force }
$display = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$manifest = @(
    "Captured: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss K')",
    "Requested mode: $Resolution",
    "Primary display: $($display.Width)x$($display.Height)",
    "System DPI: $dpiValue DPI ($dpiScale%)",
    "Requested demos: $($Demos -join ', ')",
    "Successfully captured: $($capturedDemos -join ', ')",
    "Capture count: $captured/$($Demos.Count)"
)
Set-Content -Path (Join-Path $root "capture-manifest-$Resolution.txt") -Value $manifest -Encoding UTF8
Remove-Item Env:\ARENA_FULLSCREEN -ErrorAction SilentlyContinue

Remove-Item $tempOut, $tempErr -Force -ErrorAction SilentlyContinue
Write-Host ""
Write-Host ("screenshots captured: {0}/{1}" -f $captured, $Demos.Count) -ForegroundColor Cyan
if ($captured -eq 0) { exit 1 }
exit 0
