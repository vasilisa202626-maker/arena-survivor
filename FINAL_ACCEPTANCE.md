# FINAL ACCEPTANCE — Arena Survivor 8.0.0 (V8)

**Вердикт: F1–F7 закрыты на Windows, 2026-12-12.** Это релиз 8.0.0 с честно
указанными ограничениями: визуал процедурный, а не AAA; 4K/1440p сняты через
offscreen RenderTarget, потому что физический дисплей машины 1920×1200.

## База и история

- `main` до F7: `0060ace` (8.0.0-alpha.2).
- Тег: `v8.0.0` (после финального коммита F7).
- История сохранена, без rewrite/synthetic root. F1/F2-ветки — отдельные
  предшествующие линии, замещены финальной реализацией.

## Гейты

| Гейт | Статус | Evidence |
|---|---|---|
| F1 UI | pass | `screenshots-4k/`, `screenshots-1440p/`, `shot-*.png`; geometry tests |
| F2 Quality/perf | pass | `screenshots-*/shot-perf-*`; `performance-evidence/` |
| F3 Loadout | pass | `shot-loadout-4k.png`, `shot-loadout-1440p.png`; meta loadout tests |
| F4 Animation | pass (presentation-level) | `src/visual.rs`, usage in `main.rs`; no sprite sheets |
| F5 VFX | pass (procedural profiles) | weapon/fusion/boss profile tests + render usage |
| F6 Biomes | pass (procedural recipes) | 24 biome profiles; limitations documented |
| F7 Delivery | pass | 18 4K + 18 1440p PNG, 60 s profiles, bundle, ZIP, tag |

## Проверки

- `scripts/verify.ps1` — ALL CHECKS PASSED (fmt, clippy `-D warnings`, tests, release).
- `cargo test` — **321 тест** (314 lib + 7 bin), 0 падений.
- Баланс 54 батча: Обычная **28.9%** (22.0–34.7), Проклятие **5.4%** (1.0–12.9),
  Кошмар **0.0%**.
- 4K offscreen: 18/18 PNG 3840×2160
  (`screenshots-4k/capture-manifest-4k.txt`).
- 1440p offscreen: 18/18 PNG 2560×1440
  (`screenshots-1440p/capture-manifest-1440p.txt`).
- Профили 60 с: 1440p avg **59.90 FPS**, 4K avg **59.82 FPS** (VSync cap);
  сырые CSV и отчёты — `performance-evidence/`.
- CI `Rust quality gate` на финальном main — success после push.

## Ограничения (честно)

- 4K/1440p — offscreen RenderTarget, не физический монитор; это реальный
  рендер в целевом разрешении, без апскейла.
- F4–F6 остаются процедурными: нет отдельных спрайт-листов/скелетной анимации
  и внешних ассетов; визуальный уровень — улучшенный procedural, не AAA.
- Bundle сохраняет существующую историю (72+ коммитов), а не переписанные
  8–12 коммитов: rewrite запрещён условиями задачи.
- Реальные старые пользовательские сейвы проверены тестами парсера; ручной
  прогон на чужом `meta.sav` не выполнялся.

## Артефакты

- `arena-8.0.0-final.zip`
- `arena-8.0.0.bundle`
- `MILESTONE_REPORT.md`, `PERFORMANCE_REPORT.md`, `SAVE_COMPATIBILITY.md`
