$ErrorActionPreference = "Stop"

# Полная матрица: 3 персонажа × 3 сложности × 2 набора сидов.
# Дополнительно Оракул прогоняется с ближней политикой для отделения
# влияния кайтинга от силы орбитального оружия.
$characters = @("ranger", "juggernaut", "oracle")
$difficulties = @("normal", "cursed", "nightmare")
$seedSets = @("1-100", "1000-1100")
$policies = @("kite")

$timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$outputPath = Join-Path $PSScriptRoot "..\balance-results-$timestamp.jsonl"
$results = [System.Collections.Generic.List[string]]::new()

foreach ($character in $characters) {
    foreach ($difficulty in $difficulties) {
        foreach ($seedSet in $seedSets) {
            foreach ($policy in $policies) {
                Write-Host "Баланс: $character / $difficulty / $seedSet / $policy"
                $output = & cargo run --release --quiet --bin balance -- --character $character --difficulty $difficulty --seed-set $seedSet --policy $policy --json
                if ($LASTEXITCODE -ne 0) {
                    throw "Харнесс завершился с ошибкой: $character / $difficulty / $seedSet / $policy"
                }
                $results.Add(($output -join "").Trim())
            }
        }
    }
}

foreach ($difficulty in $difficulties) {
    foreach ($seedSet in $seedSets) {
        Write-Host "Баланс: oracle / $difficulty / $seedSet / melee"
        $output = & cargo run --release --quiet --bin balance -- --character oracle --difficulty $difficulty --seed-set $seedSet --policy melee --json
        if ($LASTEXITCODE -ne 0) {
            throw "Харнесс завершился с ошибкой: oracle / $difficulty / $seedSet / melee"
        }
        $results.Add(($output -join "").Trim())
    }
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllLines((Resolve-Path (Split-Path $outputPath -Parent)).Path + [System.IO.Path]::DirectorySeparatorChar + (Split-Path $outputPath -Leaf), $results, $utf8NoBom)
Write-Host ""
Write-Host "Готово: $outputPath"
Write-Host "Записано JSON-строк: $($results.Count)"
