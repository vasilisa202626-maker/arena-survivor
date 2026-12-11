$ErrorActionPreference = "Stop"

# Полная матрица: все 7 персонажей × 3 сложности × 2 набора сидов.
# Оракул и Авангард дополнительно прогоняются с ближней политикой.
$characters = @("ranger", "juggernaut", "oracle", "arcanist", "vanguard", "engineer", "chronomancer")
$difficulties = @("normal", "cursed", "nightmare")
$seedSets = @("1-100", "1000-1100")

$timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$outputPath = Join-Path $PSScriptRoot "..\balance-results-$timestamp.jsonl"
$results = [System.Collections.Generic.List[string]]::new()

foreach ($character in $characters) {
    foreach ($difficulty in $difficulties) {
        foreach ($seedSet in $seedSets) {
            Write-Host "Баланс: $character / $difficulty / $seedSet / kite"
            $output = & cargo run --release --quiet --bin balance -- --character $character --difficulty $difficulty --seed-set $seedSet --policy kite --json
            if ($LASTEXITCODE -ne 0) {
                throw "Харнесс завершился с ошибкой: $character / $difficulty / $seedSet / kite"
            }
            $results.Add(($output -join "").Trim())
        }
    }
}

foreach ($character in @("oracle", "vanguard")) {
    foreach ($difficulty in $difficulties) {
        foreach ($seedSet in $seedSets) {
            Write-Host "Баланс: $character / $difficulty / $seedSet / melee"
            $output = & cargo run --release --quiet --bin balance -- --character $character --difficulty $difficulty --seed-set $seedSet --policy melee --json
            if ($LASTEXITCODE -ne 0) {
                throw "Харнесс завершился с ошибкой: $character / $difficulty / $seedSet / melee"
            }
            $results.Add(($output -join "").Trim())
        }
    }
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$fullOutputPath = [System.IO.Path]::GetFullPath($outputPath)
[System.IO.File]::WriteAllLines($fullOutputPath, $results, $utf8NoBom)
Write-Host ""
Write-Host "Готово: $fullOutputPath"
Write-Host "Записано JSON-строк: $($results.Count) (ожидается 54)"
