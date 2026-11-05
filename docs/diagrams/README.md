# Диаграммы WinBridge

Срез 2026-11-05. Graphviz DOT — редактируемый источник, SVG — результат рендеринга.

- [Акторы и runtime (SVG)](actors.svg), [исходник DOT](actors.dot).
- [Состояния задачи (SVG)](task-states.svg), [исходник DOT](task-states.dot).

Схема акторов совмещает внешние роли и компоненты runtime; это обзор взаимодействий,
а не строгая UML use-case диаграмма. MCP уже реализован. Worker инициирует до четырёх
соединений с controller, RPC идут по двусторонним сессиям. Browser demo и незавершённый
updater не входят в этот контур. Источники: [архитектура](../architecture.md),
[README](../../README.md), [handoff](../handoff.md).

Диаграмма задачи отражает [чистый reducer](../../crates/core/src/task.rs)
и [wire statuses](../../crates/protocol/src/lib.rs). `Completed(outcome)` допускается
из любого нетерминального состояния; конкретный исход выбирает исполнитель.
`Starting` — внутреннее состояние, которое передаётся как `running` без PID.
Workflow, приложение, соединение и updater имеют собственные жизненные циклы;
их состояния не следует смешивать со статусом задачи.

Повторная генерация при установленном Graphviz:

```bash
dot -Tsvg docs/diagrams/actors.dot -o docs/diagrams/actors.svg
dot -Tsvg docs/diagrams/task-states.dot -o docs/diagrams/task-states.svg
```
