# Arena Survivor 7.1.0 (Compile-Safety & Aura Polish)

- Исправлены вызовы методов/полей в `src/main.rs`: `aim.angle()` (вместо `to_angle`) и `game.xp / game.xp_next.max(1.0)` (вместо `xp_to_next`).
- Обновлена отрисовка ауры (`draw_aura`): добавлено мягкое заполнение и вращающееся 12-гранное руническое кольцо по периметру.
