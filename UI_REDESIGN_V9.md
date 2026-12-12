# UI REDESIGN V9 — Visual System & Screen Inventory

**Статус:** спецификация; runtime UI V9 не реализован и не проверен.

## Art direction

UI — интерфейс экспедиции в реликтовую цивилизацию: тёмная эмаль, металлические канты, гравированные разделители, бумажно-костяные заголовки и редкие янтарные акценты. Панель не должна выглядеть как прямоугольник с текстом: каждый компонент имеет материал, иерархию, состояние и смысловую пиктограмму.

## Layout system

- Базовая сетка 1920×1080; spacing кратен 8 logical units.
- Safe area: 48 units минимум; 4K не растягивает плотность UI, а сохраняет пропорции и увеличивает детализацию.
- Интерактивная зона не меньше 44×44 экранных пикселей.
- Визуальный центр и интерактивный hitbox используют одну геометрию.
- Поддержка длинного русского текста: перенос/clip с tooltip; не обрезать важные значения.
- Контраст текста и интерактивных элементов соответствует WCAG-подобному ориентиру; не использовать цвет как единственный сигнал.

## Component language

### Panels
Слои: shadow → body material → inner bevel → thin edge → corner engraving → header ornament. Разные панели используют один design token set, но не один и тот же визуальный шаблон без контекстной детали.

### Buttons
Состояния: idle, hover, pressed, focused, disabled. Hover меняет rim-light и внутреннюю яркость, pressed сдвигает inset, focus имеет отдельный внешний контур. Все состояния видимы без мыши — keyboard focus обязателен.

### Cards
Карточка имеет rarity frame, item silhouette icon, title, primary stat, secondary descriptor, ownership/equipped state. Редкость обозначается геометрией/эмблемой и цветом одновременно.

### Tooltips
Появляются с задержкой, не перекрывают целевой объект и не выходят за safe area. Включают название, назначение, стат/ограничение и управляющую подсказку.

### Typography
Четыре уровня: display, section, body, compact. Поставляемая кириллическая гарнитура должна иметь проверенную лицензию и fallback; системные Windows fonts не могут быть единственным источником.

## Screen inventory (18+)

| Экран/состояние | Обязательный визуальный контент |
|---|---|
| Main menu | крупный знак игры, hero vignette, навигация, версия/профиль |
| Title / hero select | 7 hero portraits, силуэтный preview, difficulty selector |
| Loadout | 40 item cards, rarity, 2 slots, stat comparison, hero preview |
| Player profile | progression, records, achievements, hero mastery |
| Codex overview | tabs, discovery progress, featured artwork |
| Codex biome detail | biome panorama, material palette, lore, hazards |
| Codex boss detail | boss portrait, phase strip, telegraph diagrams |
| Codex relic detail | relic icon, rarity, synergy |
| Workshop / meta shop | upgrade cards, cost, progression |
| Run HUD | health, XP, weapon loadout, objective, boss state |
| Level-up | 3–4 upgrade cards, rarity, comparison, reroll |
| Intermission shop | offers, currency, rarity, buy/skip |
| Pause | clear hierarchy, resume/options/exit |
| Victory | reward summary, boss art, progression |
| Defeat | run recap, cause/context, retry |
| Boss encounter | boss nameplate, phase markers, health and attack telegraph |
| Tutorial overlay | contextual instruction, key glyphs, dismiss state |
| Settings / graphics | quality, scale, audio, input, display and accessibility |

Если отдельные состояния уже объединены в одном enum, это не отменяет отдельной композиции/визуального acceptance capture.

## Loadout: required layout

- Верхняя полоса: 7 distinct hero portrait cards.
- Левая зона: large hero preview, body silhouette, held weapon, class aura.
- Две equipment slots с предметом, редкостью и действием снять/заменить.
- Правая зона: 40 карточек в страницах/виртуальном списке; все имеют собственные иконки.
- Панель сравнения: HP, armor, move speed, might, area, cooldown; base → candidate → delta.
- Недоступные предметы показывают условие открытия, а не только disabled tint.
- Клавиатурный фокус и hover совпадают с кликабельными областями.

## HUD / combat legibility

Центр экрана оставляется для игрового действия. HUD не закрывает героя, телеграфы или важные зоны. Боссовые предупреждения отделены от декоративных VFX формой, а не только красным цветом. При 100+ врагах UI сохраняет минимальный визуальный шум и приоритет информации.

## Acceptance

- [ ] 18+ states/screens captured at 1440p and 4K.
- [ ] 40 unique loadout icons and 7 hero portraits.
- [ ] All interactive controls have hover/focus/pressed/disabled states.
- [ ] Keyboard-only navigation tested.
- [ ] Russian long-string, 100/125/150/200% DPI, safe-area and 4K checks.
- [ ] Runtime capture evidence; geometry tests alone are insufficient.
