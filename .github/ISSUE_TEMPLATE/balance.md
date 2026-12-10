name: Balance report
description: Наблюдение по балансу (сложность, герой, оружие)
labels: ["balance"]
body:
  - type: dropdown
    id: difficulty
    attributes:
      label: Сложность
      options: ["Обычная", "Проклятие", "Кошмар", "Бесконечный режим"]
    validations:
      required: true
  - type: input
    id: character
    attributes:
      label: Герой
      placeholder: Рейнджер / Джаггернаут / Оракул / Арканист / Авангард / Инженер
    validations:
      required: true
  - type: textarea
    id: observation
    attributes:
      label: Наблюдение
      description: Где погиб/что показалось слишком сильным или слабым.
    validations:
      required: true
  - type: textarea
    id: data
    attributes:
      label: Данные харнесса (если есть)
      description: Вывод `scripts/test-balance-matrix.ps1` или `--runs 100 --json`.
    validations:
      required: false
  - type: checkboxes
    id: honest
    attributes:
      label: Подтверждение
      options:
        - label: Это наблюдение с реального прогона, а не оценка «на глаз»
