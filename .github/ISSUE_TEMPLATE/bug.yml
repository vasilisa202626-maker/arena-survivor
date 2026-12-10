name: Bug report
description: Что-то сломалось или ведёт себя не так
labels: ["bug"]
body:
  - type: markdown
    attributes:
      value: |
        Спасибо за репорт! Не вставляй личные данные и сохранения целиком.
  - type: textarea
    id: what
    attributes:
      label: Что произошло
      description: Опиши поведение и что ожидалось.
    validations:
      required: true
  - type: textarea
    id: steps
    attributes:
      label: Шаги воспроизведения
      placeholder: |
        1. Запустить arena.exe --demo ...
        2. ...
        3. ...
    validations:
      required: true
  - type: input
    id: version
    attributes:
      label: Версия
      placeholder: 5.14.0 / коммит
    validations:
      required: true
  - type: textarea
    id: logs
    attributes:
      label: Логи/скриншот
      description: stderr, скриншот или текст ошибки.
    validations:
      required: false
  - type: checkboxes
    id: checks
    attributes:
      label: Проверки
      options:
        - label: Воспроизводится на свежем `cargo build --release`
        - label: Не связано с личными сохранениями (`save.txt`, `run.txt`)
