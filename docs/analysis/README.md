# Анализ архитектуры и сценариев

Эти отчёты описывают проверенные свойства кода, ограничения и предложения.
Предложения не означают, что соответствующие возможности уже реализованы.

Порядок исполнения этих предложений задаёт
[единый долгосрочный план A0–A9](../plans/architecture-transition/README.md)
с [повторным ревью](../plans/architecture-transition/review.md).

| Отчёт | Дата | Содержание |
| --- | --- | --- |
| [Стабильность, диагностика для агента и рефакторинг](project-review-2026-12-29.md) | 2026-12-29 | Разбор инцидента Store, шести Windows full, стоимости тестов и контекста. |
| [Автообновление worker/desktop](worker-self-update/README.md) | 2026-10-17 | Отдельный updater, безопасная подготовка постоянного src, maintenance/handoff, SQLite rollback boundary, tray и автоматические gates. Предложение вне очереди A0–A9. |
| [Техники консистентности](consistency-techniques/README.md) | 2026-10-13 | Idempotency, IDs, sequence, revision, fencing, outbox/inbox и reconciliation: нынешняя реализация, общие гарантии и порядок внедрения. |
| [Actor Model + FSM](actor-model-fsm/README.md) | 2026-10-13 | Типизированные переходы, совместимость контрактов, тесты от потребителя и план постепенного перехода с проверкой обеих сторон. |
| [Actor Model и Kameo](actor-model/README.md) | 2026-10-12 | Внутренние actors, отдельные project executors на Debian/Windows, контракты отчётов, переносимость и стоимость миграции. |
| [Консистентность и расширяемость](consistency-extensibility/README.md) | 2026-10-12 | Владение состоянием, несколько агентов и проектов, очередь и параллелизм, варианты архитектуры и стоимость развития. |
| [Netwatch через WinBridge](netwatch-agent-pipeline/README.md) | 2026-10-11 | Взгляд внешнего агента и разработчика WinBridge, Windows pipeline, тесты, ограничения и места расширения. |

Для использования готовых возможностей начните с
[руководства пользователя](../user-friendly-guide-v1/README.md).
