# Статус проверки 5.13.0

## Проверено на Windows (2026-12-10)

- `cargo fmt --check` — pass.
- `cargo clippy --all-targets` — pass (0 предупреждений).
- `cargo test` — **172 теста**, 0 падений.
- `cargo build --release` — pass, exe 4.4 МБ.
- `scripts/test-balance-matrix.ps1` — 48/48 батчей, файл `balance-results-*.jsonl`.
- Скриншоты пересобраны (`scripts/capture-screens.ps1`, 11/11).

### Интеграционные правки

- `boss_fires_volleys_of_enemy_bullets`: залп есть только у архетипов с `Volley`
  в плане фазы — тест переведён на `Artillerist`.
- `trials`: тест добивает цель профиля (24 очка) и проверяет одноразовую награду.
- `secret_rooms`: цель Ашен-кузни 10 очков; тест добивает её боссами и проверяет кап.
- Clippy: `is_multiple_of`, needless borrows в HUD, field reassign в тестах fusion/hero_traits.

### Матрица 5.13.0 (Windows, standard policy)

| Сложность | win_rate (6 героев, 2 набора сидов) | Цель | Статус |
|---|---|---|---|
| Обычная | 5–23% | 20–35% | Рейнджер/Джаггернаут/Арканист близко на одном наборе |
| Проклятие | 0–5% | 5–12% | на границе |
| Кошмар | 0% | 0–2% | в цели |

Оракул с melee-политикой: 10–13% побед, 7.0–7.7 волны.

## Исходное состояние (от автора)

- ZIP целостность: проверяется при упаковке.
- Rust toolchain в среде автора отсутствовал: fmt/test/clippy/build не запускались.
