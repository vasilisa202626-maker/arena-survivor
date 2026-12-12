# PERFORMANCE REPORT — Arena Survivor V8 final candidate

## Текущее подтверждённое состояние

- Quality управляет реальным render scale и бюджетами визуальных эффектов.
- Если render scale меньше 1.0, игровая сцена рисуется во временный RenderTarget уменьшенного размера и масштабируется на экран. Ultra использует native render target.
- Частицы, погода, звёздный фон, декор биома, кольца/лучи оружия и телеграфы боссов ограничиваются выбранным Quality.
- В --demo perf создаётся стресс-сцена с 110 обычными врагами и одним боссом на волне 48. Игра ежесекундно пишет фактические показатели FPS, frame time, update/draw, число врагов и боссов в CSV. Путь задаётся ARENA_PERF_LOG.
- scripts/profile-performance.ps1 запускает эту сцену в fullscreen и проверяет, что Windows и сам runtime сообщают одно из целевых разрешений 2560×1440 или 3840×2160. Отчёт не создаётся, если размер или состав стресс-сцены не совпал.
- scripts/capture-screens.ps1 -Resolution 1440p|4k проверяет физическое разрешение Windows и размеры клиентского кадра; снимки с другим размером отбрасываются.

## Целевые бюджеты

| Пресет | Render scale | Лимит частиц |
|---|---:|---:|
| Низкое | 0.65 | 180 |
| Среднее | 0.80 | 360 |
| Высокое | 0.92 | 620 |
| Ультра | 1.00 | 900 |

Это конфигурационные бюджеты, а не гарантии производительности.

## Фактические измерения

На этапе подготовки этой ветки не выполнялся runtime на реальном Windows GPU/мониторе. Поэтому FPS, время кадра, DPI и визуальные скриншоты 1440p/4K остаются **не измерены**. Пустые или расчётные значения не подставлялись.

Для снятия результатов на Windows:
1. Установить реальное разрешение дисплея 2560×1440.
2. Выполнить powershell -ExecutionPolicy Bypass -File scripts/profile-performance.ps1 -Resolution 2560x1440 -Seconds 60.
3. Повторить при 3840×2160 и сохранить оба созданных отчёта и CSV.
4. Для изображений выполнить powershell -ExecutionPolicy Bypass -File scripts/capture-screens.ps1 -Resolution 1440p, затем с -Resolution 4k.

## Ограничения

Отдельный batching-проход и spatial culling для рендера в этой ветке не добавлены. Стресс-сцена даёт повторяемую нагрузку, но реальную производительность нужно оценивать на целевом железе. Не заявлять 60 FPS без результата профиля.

## Windows sample (1920×1200 display, 125% DPI)

- Demo `perf`: 118 enemies + 1 boss, internal render 1536×864, Quality Ultra.
- CSV sample `V8_EVIDENCE/performance-stress-1920x1200.csv`:
  avg FPS ~53–60 (1 s buckets), min 13 FPS spike, update ~0.07 ms, draw ~1.6 ms.
- 1440p/4K and 60 FPS at 4K remain **not measured** (display max 1920×1200).

## F7 actual offscreen measurements (2026-12-12)

Display: primary 1920×1200; target rendered offscreen at physical 1440p/4K.
Logical layout 1920×1080 is rasterized into the target, so text/vector are real
target-resolution pixels (no upscale). Stress: 118 enemies + 1 boss, 60 s.

| Target | Avg FPS | Min FPS | Max FPS | Samples | Report |
|---|---:|---:|---:|---:|---|
| 2560×1440 | 59.90 | 13.26 | 134.56 | 60 | `performance-evidence/PERFORMANCE-REPORT-offscreen-2560x1440-20261212-092940.md` |
| 3840×2160 | 59.82 | 9.92 | 90.51 | 60 | `performance-evidence/PERFORMANCE-REPORT-offscreen-3840x2160-20261212-093048.md` |

VSync caps the average near 60 FPS; min/max are startup/timing spikes. Raw CSVs
are next to the reports. Physical 4K scanout was not available on this machine.

