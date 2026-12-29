# Документация WinBridge

Начните с [краткого руководства пользователя](user-friendly-guide-v1/README.md):
готовые возможности, интерфейс и состояния, подключение проектов, инструменты MCP.

Текущее состояние описано в [handoff](handoff.md). Для обновления из Debian
см. [команды установленного updater](guides/installed-updates.md).
Для анализа прогонов см. [диагностику агента](guides/agent-diagnostics.md)
и [ход работ .203](agents/203.md).

[Ручной сценарий v1 от10 октября](user-friendly-guide-v1/winbridge-v1/README.md)
сохраняется как историческое введение, не как обязательный путь установки.

[Аналитические отчёты](analysis/README.md):
[консистентность, очередь и расширяемость](analysis/consistency-extensibility/README.md)
и [Netwatch через WinBridge](analysis/netwatch-agent-pipeline/README.md).
Готовые возможности отделены от предложений по развитию.

[Долгосрочный переход A0–A9](plans/architecture-transition/README.md): FSM,
consistency guards, очередь нескольких проектов, actors и versioned executors.
[Ревью плана](plans/architecture-transition/review.md) объясняет порядок и риски.

## Основные документы

| Документ | Для чего читать |
| --- | --- |
| [Архитектура](architecture.md) | Компоненты, владение задачами и текущие решения. |
| [UI/UX](ux.md) | Прозрачность действий, состояния и поведение интерфейса. |
| [Структура кода](structure.md) | Границы packages/modules и правила расширения. |
| [Roadmap](roadmap.md) | Текущие приоритеты и планы самообновления и архитектурного перехода. |
| [Handoff](handoff.md) | Текущее состояние установки, принятые проверки и следующий шаг. |
| [История апдейтера](history/updater/README.md) | Квитанции прошлых прогонов и прежние версии roadmap и handoff. |
| [Оптимизация скорости прогонов](plans/run-speed/README.md) | Эксперименты с профилями сборки и раздельным измерением времени сборки и тестов. |
| [Приёмка updater29 ноября](validation/updater-progress-204-2026-11-29.md) | Подтверждённый TEST, production, оставшиеся проверки и отложенные улучшения. |
| [Аудит документации29 ноября](validation/documentation-audit-204-2026-11-29.md) | Что сверено с кодом, исправленные инструкции и границы проверки. |

## Руководства — `guides/`

| Документ | Содержание |
| --- | --- |
| [Подключение проекта](guides/project-integration.md) | Регистрация, рецепты и полный цикл нового приложения. |
| [Место для сборок](guides/build-storage.md) | Измерения, повторное использование caches и безопасная очистка временных артефактов. |
| [Очередь и пауза A4.2](guides/queue-control.md) | Root quota, раздельные pause, квитанции и восстановление; native и installed checks пройдены. |
| [Общие ресурсы A4.3](guides/resource-scheduling.md) | Atomic sets и physical lifetime; native candidate проверен, installed update ожидается. |
| [Общие профили рецептов](guides/project-profiles.md) | Повторное использование команд несколькими проектами. |
| [Workflow и приложения](guides/workflows.md) | Импорт, сборка, запуск, готовность, логи и остановка. |
| [Delta-доставка](guides/snapshot-delta.md) | Передача изменений относительно проверенного snapshot. |
| [Возобновление доставки](guides/snapshot-resume.md) | Проверенные блоки и новый явный импорт после обрыва. |
| [MCP](guides/mcp.md) | Инструменты агента, запуск адаптера и правила повторных запросов. |
| [Внимание](guides/attention.md) | Уведомления о задачах, workflow и приложениях. |
| [Tray и уведомления](guides/companion.md) | Фоновый интерфейс, popup, звук и тихие часы. |
| [Диагностика desktop](guides/desktop-diagnostics.md) | Кнопки закрытия, тайм-ауты и передача журналов из Windows. |
| [История и диагностика](guides/history-diagnostics.md) | Поиск операций и подготовка отчёта. |
| [Настройки и хранение вывода](guides/settings-retention.md) | Конфигурация, ручной restart и очистка stdout/stderr. |
| [Общий work limit](guides/work-scheduling.md) | Учёт work slots и очередь проектов. |
| [Fenced requests](guides/fenced-requests.md) | Закреплённые context, journal incarnation и contract2. |
| [Recovery pair](guides/recovery-pair.md) | Явное восстановление task journal, отдельно от отката runtime. |
| [Разработка updater](guides/updater-development.md) | updater-dev по умолчанию, parallel-tests и обязательный full. |
| [Подготовка updater](guides/worker-update-preparation.md) | Действующие readonly проверки и их ограниченный scope. |
| [Оператор обновления](guides/installed-update-operator.md) | Prepare/Start/Observe и независимый launcher. |
| [Команды updater](guides/installed-updates.md) | Installed CLI/MCP, Save/Exit, abort и сохранение данных. |
| [Архивы updater](guides/updater-archive-retention.md) | Один recovery kit, три history и три diagnostic, active pins/.keep. |
| [Idle CPU worker](guides/worker-idle-diagnostics.md) | Контролируемые измерения вне очереди измеряемого worker. |
| [Диагностика журнала](guides/journal-recovery.md) | Candidate: чтение восстановленного журнала с сохраняющимся запретом исполнения. |

## Форматы и среда — `reference/`

- [Shared Folders](reference/shared-folders.md): соответствие Debian/Windows путей и границы shared/local данных.
- [Формат snapshot](reference/snapshot-format.md): manifest, ready marker и проверка файлов.

## Повторяемые проверки — `validation/`

Каталог содержит инструкции повторяемых сценариев **и датированные отчёты**
конкретных запусков. Таблица ниже — инструкции. Отчёт доказывает только свой
source/контракт/режим и не заменяет текущее состояние установленной пары.

| Инструкция | Что проверяет |
| --- | --- |
| [Windows worker](validation/windows-validation.md) | Команды, output, отмена дерева, IPC и восстановление. |
| [Сессия Debian ↔ Windows](validation/windows-session-validation.md) | Подготовка пары и связь через controller. |
| [Snapshot](validation/windows-snapshot-validation.md) | Доставка через shared, импорт и сборка. |
| [Автоматические workflow проверки](validation/windows-workflow-validation.md) | Назначение сценариев, параметры и отдельные режимы native gate. |
| [Изолированный Netwatch](validation/netwatch-validation.md) | Проверка реального приложения без изменения рабочего экземпляра. |
| [Измерения производительности](validation/performance-baseline.md) | Воспроизводимые измерения доставки, сборки и output. |

## История и решения

- [Checkpoint writer24 от25 октября](plans/worker-self-update/resume-2026-10-25-writer-verified.md) — исторические pins и native gate.
- [Завершённые этапы 0–7](done/stage0-7/README.md): промежуточные планы, ревью, измерения и отчёты Windows gates, распределённые по этапам.
- [Принятые решения](decisions/README.md): ADR с действующими архитектурными решениями.
- [Исторический контекст](context/README.md): исходное предложение и записи восстановления.
- `screenshots/`: изображения интерфейса, на которые ссылаются руководства и отчёты.

При расхождении со старым планом ориентируйтесь на текущие руководства,
архитектуру и актуальное состояние в handoff. Состояния и IDs прошлых запусков
в архиве относятся к описанным сессиям.
