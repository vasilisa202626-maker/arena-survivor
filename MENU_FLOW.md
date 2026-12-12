# Menu Flow V10 — Arena Survivor 9.1.0

## Общая схема

~~~mermaid
flowchart TD
    Boot["Boot / Splash"] --> Main["Main Menu"]
    Main --> Setup["Play Setup"]
    Main --> Continue["Restore Checkpoint"]
    Main --> Daily["Daily Run"]
    Main --> Profile["Profile"]
    Main --> Workshop["Workshop"]
    Main --> Settings["Settings"]
    Main --> ExitConfirm["Confirm Exit"]
    Setup --> Loadout["Loadout"]
    Loadout --> Setup
    Setup --> Run["Arena Run"]
    Run --> Pause["Pause"]
    Pause --> Run
    Pause --> Settings
    Pause --> LeaveConfirm["Confirm Leave Run"]
    LeaveConfirm --> Pause
    LeaveConfirm --> Main
    LeaveConfirm --> Profile
    Run --> LevelUp["Level Up Overlay"]
    Run --> Shop["Intermission Shop"]
    Run --> Victory["Victory"]
    Run --> Defeat["Defeat"]
    LevelUp --> Run
    Shop --> Run
    Victory --> Run
    Victory --> Main
    Victory --> Profile
    Defeat --> Run
    Defeat --> Main
    Defeat --> Profile
    Profile --> Codex["Codex"]
    Profile --> Arsenal["Arsenal"]
    Profile --> Achievements["Achievements"]
    Workshop --> PurchaseConfirm["Confirm Purchase"]
    PurchaseConfirm --> Workshop
    Settings --> Main
    Settings --> Setup
    Settings --> Pause
~~~

## Экранная модель

| Экран / состояние | Назначение | Возврат |
|---|---|---|
| Boot / Splash | короткая заставка, обнаружение сохранённого профиля | автоматически в Main Menu |
| Main Menu | Играть, Продолжить, Ежедневно, Профиль, Мастерская, Настройки, Выход | Exit — только через confirm |
| Play Setup | 7 героев, сложность, мутатор, ежедневный запуск, загрузка checkpoint | Escape — BackStack |
| Loadout | герои, 2 слота, 40 gear, фильтр, страницы, сравнение характеристик | Escape — Play Setup |
| Profile | сводка, кодекс, мастерство оружия, достижения | Escape — предыдущий экран |
| Codex | 24 биома, 30 боссов, 48 реликвий, 40 gear; список/детали/открытия | вкладка внутри Profile |
| Arsenal | 8 базовых оружий и постоянный уровень мастерства | вкладка внутри Profile |
| Achievements | список достижений, фильтры Получено/Не получено/Все, детали | вкладка внутри Profile |
| Workshop | постоянные улучшения и цены/максимум/доступность | Escape/Tab — BackStack |
| Confirm Purchase | проверка согласия до траты золота | Cancel — Workshop |
| Settings | звук, музыка, качество, fullscreen, разрешение, shake, reduced motion | Apply или Cancel возвращают точно в предыдущий экран |
| Pause | краткая сводка забега и действия Continue/Settings/Profile/Menu | временные экраны не размораживают Game |
| Level Up | карточки выбора, tooltip, reroll, skip | выбор возвращает в забег |
| Intermission Shop | предложения волны, цена, доступность, tooltip, reroll/continue | покупка/продолжение возвращает в забег |
| Victory / Defeat | итоговая статистика, награда, ежедневный статус/рекорд, Again/Menu/Profile | кнопка или горячая клавиша |

## Горячие клавиши

| Контекст | Клавиши |
|---|---|
| Main Menu | W/S или ↑/↓ — фокус; 1–7 — прямой выбор; Enter/Space — открыть; Escape — подтверждение выхода |
| Play Setup | ←/→ или 1–7 — герой; Q/E — сложность; V — мутатор; D — daily; C — checkpoint; P — профиль; Tab — Workshop; O — Settings; Enter — старт; Escape — назад |
| Loadout | 1–7 — герой; Q/E — слот; V — фильтр; Tab — страница; стрелки — предмет; Enter — экипировать; Backspace — снять; F — старт; Escape — назад |
| Workshop | ↑/↓ — выбор; 1–0 — прямая позиция; Enter/Space — Confirm Purchase; Escape/Tab — назад |
| Confirm Purchase / Confirm Exit / Confirm Leave | ←/→ — Yes/No; Enter/Space — подтвердить; Escape — отменить; мышь — нажать кнопку |
| Profile | 1–4 — вкладка; C — следующая вкладка; Q/E или ←/→ — раздел кодекса; ↑/↓ — список; F — фильтр достижений; Escape — назад |
| Settings | ↑/↓ или Tab — фокус; ←/→ / Enter — переключить; мышь — выбрать; Apply/Cancel — соответствующая кнопка; Escape — отменить |
| Pause | Escape/P — продолжить; Tab — Settings; Q — профиль через подтверждение; E — меню через подтверждение; R — рестарт |
| Level Up | ↑/↓/←/→/Tab — карточка; 1–3 — прямой выбор; Enter/Space — выбрать; R — переброс; S — пропуск; мышь — выбрать/навести |
| Intermission Shop | ↑/↓/←/→/Tab — предложение; 1–4 — прямой выбор; Enter/Space — купить/продолжить фокус; R — обновить; S — следующая волна; мышь — купить |
| Victory / Defeat | Enter — ещё раз; R — меню; P — профиль; C — бесконечный режим после победы; мышь — кнопка |

## Back stack

Каждое открытие подэкрана из меню записывает Screen в BackStack. Возврат снимает вершину, а не создаёт новый экран по умолчанию, поэтому сохраняются выбранные герой, сложность, фильтр, вкладка и прокрутка. Splash→Main — системный переход и не попадает в историю.

Во время забега основная навигация меню приостановлена. Исключения — Settings и Confirm Leave Run, которые открываются только поверх Paused; Game остаётся в Paused. Confirm Leave Run хранит назначение (Menu/Profile), а при отмене возвращает обратно на Pause.

## Платёжные и destructive переходы

- Workshop сначала открывает Confirm Purchase; золото списывается только после Yes.
- Exit из Main Menu открывает Confirm Exit.
- Выход из Pause в Menu/Profile открывает Confirm Leave Run; заработанное золото зачисляется только при подтверждении.
- Settings работают на draft-копии: Cancel не меняет MetaProgress и не сохраняет частичные изменения.
