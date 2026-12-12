# MODEL GUIDE V9 — Procedural Art Production

**База аудита:** `fc1294a` / `v8.0.0`  
**Статус:** спецификация модели и rig API; не является свидетельством реализованных моделей.

## Production rule

Модель — не один draw call и не одна примитивная форма. Каждый персонаж/враг/босс состоит из именованных слоёв с локальными pivot, depth order, material recipe, silhouette mask и анимационными tracks. Общий renderer может переиспользовать технический rig, но не один и тот же визуальный prefab с заменой цвета.

## Рекомендуемая иерархия rig

```text
root
 ├─ shadow
 ├─ ground_contact / foot_L / foot_R
 ├─ pelvis
 │   ├─ torso
 │   │   ├─ chest_armor
 │   │   ├─ shoulder_L / arm_L / hand_L
 │   │   ├─ shoulder_R / arm_R / hand_R
 │   │   ├─ neck / head / face_or_visor
 │   │   └─ back_attachment / cloak_or_hair
 │   └─ belt / equipment
 ├─ held_weapon
 ├─ class_emitter
 └─ secondary_motion (straps, cloth, charms)
```

У каждого узла: parent index, local translation, rotation, scale, pivot, depth, material ID, optional sprite/mesh region, visibility/LOD flags. Риг должен иметь фиксированный порядок обхода, не аллоцировать память на каждом draw и не зависеть от симуляционного RNG.

## Pose clips

Клипы хранят keyframes с нормализованным временем [0,1], easing per segment и transform overrides для узлов. Минимальный набор: Idle, Run, Dash, Attack, Hurt, Death, Victory. Восьми-десяти ключевых поз достаточно только при выразительном follow-through; целевой диапазон — 8–12 фаз/ключей для hero signature actions. Интерполяция должна быть bounded и finite.

Attack обязана принимать visual-only параметры вида weapon family / direction / normalized phase. Она не читает damage, cooldown или combat RNG. Muzzle flash и trail являются отдельными effect events, которые renderer получает из уже существующего визуального состояния.

## Силуэтные семейства героев

| Герой | Масса/пропорция | Уникальный конструктивный маркер |
|---|---|---|
| Рейнджер | лёгкий, узкий | длинный split-coat, низкий профиль, пистолетная стойка |
| Джаггернаут | широкий, тяжёлый | массивные наплечники, бронеплиты, короткая шея |
| Оракул | высокий, текучий | парные фокусирующие реликвии и длинные ленты |
| Арканист | вертикальный, асимметричный | высокий ворот/капюшон, рунический фокус |
| Авангард | клиновидный, устойчивый | крупный щитовой модуль и тяжёлые ботинки |
| Инженер | асимметричный, утилитарный | рюкзак-инструментарий и механическая рука |
| Хрономант | диагональный, вытянутый | разнесённые временные кольца и ленты |

## Враги и боссы

Для каждого из 11 врагов должен быть отдельный silhouette sheet: front/side/attack, scale reference рядом с героем, locomotion pose, death pose. Нельзя использовать общий контур с hue shift.

30 боссов организуются в несколько технических rig families (например, biped, quadruped, crawler, floating, construct), но каждый получает уникальные пропорции, appendages, armor breakup, core placement и фазовую трансформацию. Family — это скелет/инструмент, не визуальный prefab.

Фазы 1/2/3 меняют не только tint: меняются открытые/закрытые пластины, поза, геометрия конечностей, ядро и вторичные части. Телеграфы (wind-up, ground zone, beam, ring, minefield) рендерятся независимыми слоями и имеют собственную геометрию опасности.

## 8 видов оружия

- Pistol: компактный корпус, затвор/ствол, точечная вспышка и короткий streak.
- Shotgun: тяжёлый двойной/широкий ствол, широкий конусный blast.
- Orbit: отдельные реликвии с орбитальными путями и читаемыми следами.
- Aura: локальный контурный импульс с мягким радиальным градиентом.
- Knife: читаемая клинковая форма, arc trail по направлению замаха.
- Lightning: ветвящийся разряд с узлами и коротким остаточным свечением.
- Boomerang: узнаваемый изогнутый корпус, вращение вокруг центра масс и возвратный trail.
- Mine: корпус с ножками/индикатором, arm state и геометрический blast.

28 fusion effects должны иметь собственную комбинацию формы, движения, цвета и impact language, а не только параметры количества частиц/радиуса.

## Quality / LOD

- LOD0: hero/boss foreground, полный rig и вторичные элементы.
- LOD1: обычные враги, основные части и крупные детали.
- LOD2: дальняя толпа — упрощённые сегменты, silhouette-preserving.
- LOD3: дальний декор — статичный baked/atlas representation.

Снижение Quality удаляет мелкие частицы и вторичную анимацию, но сохраняет телеграфы, тип врага, контур героя и босса. Culling выполняется до построения draw list. Batch keys: atlas/material/shader/blend/LOD. Сортировка должна сохранять depth order внутри модели.

## Acceptance checklist

- [ ] 7 героев: 7 distinct silhouette sheets, 7 portrait/icon sets.
- [ ] Каждый герой: 7 клипов, 8–12 ключей/фаз на ключевых движениях.
- [ ] 11 врагов: distinct silhouette + locomotion/attack/death/hit.
- [ ] 30 боссов: уникальные конструктивные признаки и 3 фазовых состояния.
- [ ] 8 weapons + 28 fusions: индивидуальные эффекты и скриншоты.
- [ ] Никаких triangle-arrow/circle placeholder персонажей.
- [ ] Unit tests: finite transforms, bounded clips, stable hierarchy, deterministic presentation output.
- [ ] Runtime captures доказывают, что модели реально подключены к игре.
