# FINAL ACCEPTANCE — Arena Survivor 9.0.0 (V9 renderer)

**Вердикт: принято как 9.0.0; патч 9.0.1 исправляет заголовок окна.** Не AAA sprite/skeletal
production, но все шесть направлений V9 реализованы, собраны и проверены на Windows.

## База и результат

- Ветка: `v9.0.0-work`, финальный коммит после верификации.
- Тег: `v9.0.0`; `main` содержит V9 fast-forward.
- Предыдущий релиз: `v8.0.0` (`fc1294a`).
- Новых крейтов нет; macroquad только в `src/main.rs`; `src/visual.rs` — std-only;
  игровые правила, сейвы, RNG и `src/characters.rs` не менялись.

## Реализовано

| Направление | Результат |
|---|---|
| Враги | 11 отдельных anatomy/silhouette-конструкций; старый arrow/triangle base убран из authoritative render path |
| Герои | 7 class-specific моделей, portrait из той же модели, 7 действий, включая Victory |
| Боссы | 30 per-archetype конструкций и 30 telegraph-паттернов, фазовые изменения |
| Биомы | 24 scene motif, 24 weather dispatch, floor patterns; боковые landmark-«деревья» удалены |
| UI | Единый menu frame, enamel-панели/кнопки, 40 gear icons, 7 портретов |
| VFX | 8 weapon discharge, 28 fusion compositions, boss telegraphs |
| Assets | CC0 SVG reference atlas (148 glyphs) + stdlib-генератор; runtime не грузит атлас |

## Проверки на Windows (2026-12-12)

- `scripts/verify.ps1` — **ALL CHECKS PASSED** (fmt, clippy `-D warnings`, tests, release).
- `cargo test` — **330 тестов** (323 lib + 7 bin), 0 падений.
- `cargo clippy --all-targets -- -D warnings` — чисто.
- Баланс 54 батча: Обычная **28.9%** (22.0–34.7), Проклятие **5.4%** (1.0–12.9), Кошмар **0.0%**.
- 4K: **18/18** PNG 3840×2160 (`screenshots-4k/`).
- 1440p: **18/18** PNG 2560×1440 (`screenshots-1440p/`).
- 60с профили: 1440p avg **59.88 FPS**, 4K avg **59.88 FPS** (VSync cap);
  CSV/отчёты — `performance-evidence/`.
- CI `Rust quality gate` и Windows release на теге — success.

## Ограничения (не скрываю)

- Модели/анимации/биомы/VFX — **процедурные** (macroquad-примитивы), не
  hand-painted sprite sheets и не skinned skeletal rig.
- 30 боссов — 30 разных shape-branch конструкций, а не импортированные high-res meshes.
- UI-компоненты унифицированы, но не каждый логический экран полностью
  переверстан заново.
- SVG reference atlas — дизайн-референс, не runtime texture atlas; mesh batching
  не заявляется.
- 4K/1440p сняты через offscreen RenderTarget (физический дисплей 1920×1200),
  это реальный рендер в целевом разрешении, не апскейл.
- История сохранена; bundle не «8–12 переписанных коммитов», а фактическая линейная
  история V9.

## Артефакты

`arena-9.0.0-final.zip`, `arena-9.0.0.bundle`, `MILESTONE_REPORT_V9.md`,
`screenshots-4k/`, `screenshots-1440p/`, `performance-evidence/`.


## 9.0.1

- Исправлен заголовок окна: `Arena Survivor 9.0.1: V9 Renderer` (в 9.0.0 оставался 8.0.0).
- Игровая логика, баланс, сейвы и тесты не менялись.
