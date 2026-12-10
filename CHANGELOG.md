# Changelog

Полные changelog'и по версиям лежат отдельными файлами:

- [5.13.0 — Boss Dominion](CHANGELOG-5.13.0.md)
- [5.12.0 — Biome Bestiary](CHANGELOG-5.12.0.md)
- [5.11.0 — Hidden Dominion](CHANGELOG-5.11.0.md)
- [5.10.0 — World Dominion](CHANGELOG-5.10.0.md)
- [5.9.0 — Forgotten Realms](CHANGELOG-5.9.0.md)
- [5.8.0 — Heroic Ascension](CHANGELOG-5.8.0.md)
- [5.7.0 — Convergence Ascendant](CHANGELOG-5.7.0.md)
- [5.6.0 — Riftstorm](CHANGELOG-5.6.0.md)
- [5.5.0 — Dominion Reforged](CHANGELOG-5.5.0.md)

## 5.14.1 — фиксы по ревью

- Ввод: накопление разовых нажатий до первого шага (144 Гц), без двойной паузы.
- HUD рывка больше не перекрывает momentum/синергии; `Space` на титуле не тратит рывок.
- `gold_spent` учитывает рероллы; «потрачено» и кулдаун рывка в чекпоинте (опционально).
- Issue-шаблоны `.yml`; release-workflow валидирует тег против `Cargo.toml`.
- Тесты: 182; побитовый тест детерминизма и тест буфера ввода.

## 5.14.0 — активная способность, статистика и инфраструктура

- **Рывок** (`Space`): короткий рывок с неуязвимостью 0.35 с, кулдаун 5 с;
  HUD-индикатор готовности; бот использует рывок, когда окружён или на низком HP.
- **Статистика забега**: DPS и «золото собрано / потрачено» на экране итогов;
  покупки в магазине учитываются в `gold_spent`.
- **Профайлер** (`F3`): FPS, время update/draw, число врагов/снарядов/зон.
- **Тесты**: рывок, использование рывка ботом, учёт потраченного золота,
  golden-тест детерминизма (`same_seed_reports_are_identical`), аудит детерминизма.
- **Инфраструктура**: `docs/ARCHITECTURE.md`, `docs/determinism-audit.md`,
  `CONTRIBUTING.md`, шаблоны Issue/PR, GitHub Release workflow для Windows-сборки.
