name: Feature request
description: Новая механика, контент или улучшение
labels: ["enhancement"]
body:
  - type: textarea
    id: idea
    attributes:
      label: Идея
      description: Что добавить и зачем игроку.
    validations:
      required: true
  - type: dropdown
    id: area
    attributes:
      label: Область
      options:
        - Оружие / эволюции / слияния
        - Герои / особенности
        - Враги / боссы / биомы
        - Реликвии / гир / магазин
        - Мета / достижения / сохранения
        - UI / звук / полировка
        - Инфраструктура / тесты / CI
    validations:
      required: true
  - type: textarea
    id: acceptance
    attributes:
      label: Критерии приёмки
      description: Как понять, что готово (тесты, экран, метрика).
    validations:
      required: true
  - type: checkboxes
    id: constraints
    attributes:
      label: Ограничения проекта
      options:
        - label: Ядро остаётся std-only, `macroquad` — только в `main.rs`
        - label: Детерминизм сохраняется (Rng, без real-time в update)
        - label: Формат сохранений не ломается
