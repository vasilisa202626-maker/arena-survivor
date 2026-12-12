# PERFORMANCE REPORT — V8 / F2

## Цель F2

Подключить `Quality` и `Viewport` к реальному рендеру, иметь контролируемый
render-scale, ограничивать косметические частицы/погоду и записывать фактические
показатели кадра на 1440p и 4K. Отчёт не содержит заранее заданных или
синтетических FPS.

## Реализовано в коде

- `src/visual.rs`:
  - Low / Medium / High / Ultra: render scale 0.65 / 0.80 / 0.92 / 1.00.
  - Бюджет косметических частиц 180 / 360 / 620 / 900.
  - Бюджет фоновой погоды 18 / 36 / 54 / 72.
  - `render_dimensions()` сохраняет aspect ratio, округляет размеры render target
    и защищает от нулевых размеров.
  - `Viewport::safe_margin_pixels()` переводит безопасное поле из логических
    единиц в физические пиксели.
- `src/main.rs`:
  - Качество Low/Medium/High рендерит игровое поле через кэшируемый off-screen
    `RenderTarget`; HUD, оверлеи и меню рисуются в нативном framebuffer.
  - Ultra по умолчанию использует нативное разрешение без render-scale.
  - F4 циклически переключает качество.
  - HP HUD, боковые информационные строки, способность, чипы оружия, счётчики
    и профайлер учитывают масштаб и safe area.
  - `--width`, `--height`, `--fullscreen`, `--quality` позволяют задать
    тестовую конфигурацию при старте.
  - F3 включает экранный профайлер: frame FPS, update/draw ms, количество врагов,
    снарядов, зон, частиц и выбранное качество.
- `scripts/capture-screens.ps1`:
  - Для 1440p/4K требует соответствующее реальное разрешение основного дисплея,
    запускает полноэкранный режим и отвергает кадр с неправильным размером client
    framebuffer. Больше не растягивает маленькое окно до размеров 4K.
- `scripts/measure-performance.ps1`:
  - Запускает длительный реальный runtime capture на выбранном разрешении.
  - Проверяет размер primary display, actual framebuffer, присутствие 100+ врагов,
    босса и минимум 100 raw frame samples.
  - Сохраняет CSV покадровых измерений и Markdown summary.

## Методика замера

Пример для Windows PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1 -Resolution 1440p -Demos @("title","run","bossfight")
powershell -ExecutionPolicy Bypass -File .\scripts\capture-screens.ps1 -Resolution 4k -Demos @("title","run","bossfight")
powershell -ExecutionPolicy Bypass -File .\scripts\measure-performance.ps1 -Resolution 1440p -Quality ultra -Seconds 30
powershell -ExecutionPolicy Bypass -File .\scripts\measure-performance.ps1 -Resolution 4k -Quality ultra -Seconds 30
```

Перед каждым запуском переключите основной монитор Windows в указанное разрешение.
Скрипты намеренно завершаются ошибкой, если нативное разрешение или реальный размер
framebuffer не совпадает с запрошенным. Для скриншотов создаются `shot-*.png`;
для замеров — `performance/perf-<resolution>-<quality>.csv` и одноимённый `.md`.

### Контролируемая сцена бенчмарка

`--demo perf` создаёт фиксированную сцену из 112 врагов десяти визуальных типов,
одного босса волны 30 и полной вспышки косметических частиц. Сцена заморожена на
время замера: это benchmark отрисовки, а не benchmark AI/боевой симуляции. Она
использует отдельный визуальный RNG и не меняет gameplay RNG, сохранения или баланс.
Первые 3 секунды — warm-up; дальше записываются все кадры в течение заданного
интервала. Profiler overlay отключён в capture-режиме, чтобы не добавлять overhead
самого диагностического окна.

CSV хранит frame time, update-loop time, draw time, FPS и нагрузку кадра. Summary
считает average FPS, 1% low как `1000 / p99 frame time`, p50/p95/p99, update/draw
p95, максимум количества сущностей/частиц и наличие босса. При несовпадении
заданного разрешения с фактическим framebuffer CSV/summary не принимаются.

## Целевые бюджеты

| Качество | Render scale | Частицы | Погода |
|---|---:|---:|---:|
| Низкое | 0.65 | 180 | 18 |
| Среднее | 0.80 | 360 | 36 |
| Высокое | 0.92 | 620 | 54 |
| Ультра | 1.00 | 900 | 72 |

Это ограничения/пресеты рендера, а не обещание FPS.

## Фактические результаты

| Разрешение | Качество | Средний FPS | 1% low | p95 frame ms | Снимки |
|---|---|---:|---:|---:|---|
| 2560×1440 | Ultra | **не измерено** | **не измерено** | **не измерено** | **не захвачены** |
| 3840×2160 | Ultra | **не измерено** | **не измерено** | **не измерено** | **не захвачены** |

Среда разработки/CI не предоставляет интерактивный Windows desktop или GPU целевого
ПК. Поэтому никакие числовые FPS или runtime screenshots здесь не выдумываются.
После выполнения PowerShell-скриптов на Windows фактические CSV и summary должны
быть добавлены к evidence-пакету F2.

## Ограничения, оставшиеся на проверку

- Проверить DPI Windows 100/125/150/200% на реальном мониторе; `high_dpi=true`
  сам по себе не доказывает корректное физическое масштабирование.
- Проверить визуальную резкость render target при всех четырёх качествах.
- Выполнить capture на целевой GPU и подтвердить показатели 1440p/4K при сцене
  112 врагов + боссе.
- Render target решает render-scale, но отдельный batching/инстансинг draw calls
  в этом патче не заявляется.

## Проверка кода в CI

Для текущего дерева F1 + F2 выполнен GitHub Actions quality gate на Linux:
- `cargo fmt --all -- --check` — pass.
- `cargo clippy --all-targets -- -D warnings` — pass.
- `cargo test --all-targets` — **309 passed** (303 lib + 6 bin), 0 failed.
- `cargo build --release` — pass.

CI run: https://github.com/vasilisa202626-maker/arena-survivor/actions/runs/48758096424

## Статус

**Реализация F2 и кодовые проверки завершены в отдельной ветке. Фактические
Windows/GPU замеры и скриншоты пока не выполнены.** Проверки кода/CI и ручной
runtime acceptance — разные этапы.
