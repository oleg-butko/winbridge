# Архитектура WinBridge

Оперативные версии, identities,
незавершённые попытки и scope native проверок находятся в [handoff](handoff.md).
Main, TEST и рабочая установка могут содержать разные builds.
Предыдущая хронология с промежуточными «ещё не реализовано» сохранена в
[архиве архитектуры](history/updater/architecture-checkpoints-through-2026-11-29.md).

## Назначение и среда

Windows host и Debian VM в VMware работают локально. Агент вызывает Debian
controller через CLI/MCP; Windows worker исполняет команды в зарегистрированных
проектах, а Desktop показывает состояние, вывод и действия пользователя.
Netwatch — отдельный прикладной проект, без runtime dependency на его repository.
Shared folder доставляет готовые пакеты, а сборка и SQLite работают на локальном
Windows диске. [Принятые решения](decisions/README.md), [mapping](reference/shared-folders.md).

## Компоненты и владение

```mermaid
flowchart LR
    A["Агенты / CLI / MCP"] --> C["Debian controllers, 1–4"]
    C <-->|"ws:// commands, events, ACK"| W["Один Windows worker"]
    C --> H["Shared: verified package / ready marker"]
    H --> W
    W --> J["Локальные task journal и output"]
    W --> P["Project workspaces / process Jobs"]
    U["Tauri Desktop / tray"] <-->|"User-scoped IPC"| W
    W --> S["Updater supervisor / keeper"]
    S --> Q["Отдельный updater journal / runtime cohort"]
```

| Компонент | Ответственность |
| --- | --- |
| protocol | Wire DTO, contract/version IDs, JSON Schema и TypeScript export |
| core | Policy, project/recipe definitions, contracts и модели; без Tauri |
| transport | Framing, WebSocket/local IPC, OS peer checks, deadlines и отдельные control families |
| platform | Process tree/Job Object, suspend/resume, process/file identity, paths и local-disk операции |
| controller | Agent entry, capture/publication, dispatch, connection observations |
| worker | Принятие/дедупликация, очередь, task journal, исполнение и владение процессами |
| update | Source/build/backup/replacement/activation, отдельный journal и original supervisor/keeper |
| Desktop/UI | Формы, task/history/output views, tray/notifications, user actions через IPC |
| runtime crates / executable facades | Переиспользуемая реализация отдельно от metadata конкретного EXE |

Runner, workspace-sync и log-reader — статически подключённые Cargo modules.
Attention state находится в core/worker; presentation — в Desktop.
Подробная [структура packages и зависимостей](structure.md).

## Локальное соединение без шифрования

Worker устанавливает исходящие двусторонние ws:// соединения с Debian.
Используются instance/node IDs, negotiated capabilities, generation и session,
но эти поля не являются криптографической аутентификацией. В этой локальной среде
TLS, сертификаты, VPN, SSH и внешний relay не требуются. Source IP записывается
в activity log; listener выбирается локальной конфигурацией.

Worker config поддерживает legacy controllerUrl либо controllerTopology с1–4
endpoint IDs и явным primary. У каждого соединения отдельные reconnect/attempt
и readiness observations; один worker, SQLite, scheduler и execution authority
обслуживают все обращения. Глобальный RPC budget32, per endpoint16; timeout не
освобождает ещё работающий blocking handler. Число controller не умножает budget.
Multi-controller слит в main и проверен на Linux/Windows; исходная установленная
пара0.2.0 описана в [релизе](releases/worker-0.2.0.md).

Readonly controller-connections показывает все связи, primary, ошибки и counters.
Operation attribution хранит автора acceptance, а cancellation intent — первого
эффективного инициатора отмены. Это история запроса, не ACL; legacy unknown
остаётся unknown. Workflow children наследуют соответствующие связи.
[Запросы и ограничения](guides/mcp.md#readonly-диагностика-нескольких-controller).

Для обычного local IPC действуют пределы 1 MiB и 10 с. Для WebSocket
отведено 5 с на handshake, 2 с на запись и 8 с на обычный RPC.
С b9362d50 контроллер ждёт до 30 с только для фонового `Info` при
публикации готовности. Это даёт воркеру время ответить во время активации.
У каждого ожидаемого ответа свой срок. Остальные запросы и heartbeat
сохраняют свои пределы, разрыв соединения не повторяет команду.
У updater отдельные request/reply schemas и бюджеты: supervisor короткий обмен3s,
control45s; agent management network45s и Debian management IPC60s. Эти ожидания
не продлевают исходный startup/GUI/lifetime deadline.
[Источник транспортных ограничений](../crates/transport/README.md).

## Команды и проекты

Recipe и direct command используют общий resolver и execution authority.
Direct разрешается policy проекта; project/cwd не является OS sandbox.
Проверяются traversal, Windows reserved paths, junction/symlink/hardlink и
принадлежность workspace. Project mutation limit1 отделён от общего work limit,
queue admission и atomic sets именованных ресурсов. Настройки resource scheduling
могут ограничивать updater; поддержка конкретного режима проверяется при admission.
[Recipes](guides/project-profiles.md), [work limit](guides/work-scheduling.md),
[queue control](guides/queue-control.md), [resources](guides/resource-scheduling.md).

## Задачи, persistence и восстановление

Accepted task сохраняется до ACK. Повтор исходного idempotency key с тем же
payload возвращает ту же операцию; изменённый payload отклоняется. Потеря stdio,
UI или WebSocket не отменяет принятую работу. Неизвестный исход требует
наблюдения исходного ID/key/context; новый запуск не возникает автоматически.

Worker владеет tree/Job, фиксирует process identity и execution leases,
читает stdout/stderr параллельно. Cancel requested не равен physical exit:
terminal/освобождение ресурсов требуют соответствующих квитанций. Output хранит
sequence и явные gaps, читается страницами; медленный UI не блокирует процесс.

Fenced request contract2 закрепляет instanceId и journalIncarnation; старый
pending request не перепривязывается к новому журналу после recovery.
[Контракт](guides/fenced-requests.md), [inspection](guides/journal-recovery.md),
[явная recovery pair](guides/recovery-pair.md). Историческая запись или пустая
БД не являются доказательством, что процесс завершён. Автоматическое обнаружение
произвольного внешнего отката SQLite не заявляется.

Текущие исходники: worker journal schema19, updater journal schema27.
App version0.2.0, wire protocol1, request contract2 и config schemas независимы;
одна app version не доказывает совместимость или разрешение миграции.
[Версии и источники констант](structure.md#контракты-и-версии).

## Доставка снимков

Публикация заканчивается verified manifest/ready marker. Worker проверяет hashes,
точный состав и стабильное локальное поколение до build. Snapshot импортируется
в project workspace; сборка из меняющегося shared каталога не выполняется.
Delta переиспользует проверенные bytes, resume schema3 — проверенные ZIP blocks
в новой явной попытке. Оба сохраняют прежние immutable поколения и original IDs.
Исходники не включают runtime configs, секреты, SQLite, logs и чужие artifacts.
[Snapshot](reference/snapshot-format.md), [delta](guides/snapshot-delta.md),
[resume](guides/snapshot-resume.md).

### Manifest-pinned payload blocks (этап 6)

Блоки закреплены конкретной поставкой и проверяются по hashes. Сохранённые bytes
после обрыва не разрешают смешивать targets или продолжать неизвестную мутацию
под новым key. Пакеты для установленного updater требуют clean source export;
наличие поддержки dirty export для разработки не делает его installable.

## Workflow и процессы приложений

Workflow фиксирует принятый профиль и шаги; дальнейшее редактирование профиля
не меняет исполняемый запрос. Build, readiness и application lifetime имеют
разные результаты. Готовое приложение может освободить work slot, продолжая
удерживать physical application/resource lease. Для остановки используется
явный stop той же операции. Logs приложения и stdout/stderr команды — разные
источники. [Workflow и приложение](guides/workflows.md).

## Updater и передача управления

Standard updater реализован в main. Рабочие переходы подтверждались на прежних
cohorts. Последний headless TEST переход 5a→26 подтверждён на .204.
На .203 нативный IPC-only сценарий подтвердил восстановление после потери
Reserve ACK, Save/Exit и возврат форм в изолированной GUI-фикстуре. Сетевой
Standard Save/Exit из26 подтвердил замену, keeper, формы и историю на .203.
Рабочий runtime на source62.
[Актуальные результаты и оставшаяся проверка](handoff.md).

Публичный agent entry — отдельный winbridge.installed-update-management v1,
Inspect/Start/Observe через controller/MCP. CLI и Desktop обращаются к тому же
установленному manager; локальный update-abort имеет собственный контракт.
Request закрепляет installation/source/config/build/context, неизвестный исход
наблюдается по исходному key. Неподдерживаемый worker отклоняется без shell fallback.

Обычный путь: проверка baseline и пакета → fresh helper/supervisor → source/build/
health → Save/Exit или подтверждённое отсутствие Desktop → drain/stop → согласованный
backup актуального состояния → replacement → local activation/SQL writer →
реальная controller connection → resident lifetime/finalization и освобождение
maintenance. Supervisor/keeper сохраняют physical custody Job/readers/child.
После SQL commit требуется отдельное окончательное подтверждение рабочего режима;
одна строка committed не означает завершения всего перехода.

Worker и updater имеют отдельные SQLite journals. Подготовленные config/image
handles и ownership не восстанавливаются из одних сохранённых rows. Rollback
сохраняет **актуальную task DB и весь вывод**; старые снимки журналов служат
историей/диагностикой. Offline retire-unstarted доступен только Requested/rev0,
остановленному worker и отсутствию supervisor/delegation; это metadata retirement,
а не replay, reset истории или универсальное восстановление.
[Оператор](guides/installed-update-operator.md), [команды](guides/installed-updates.md).

Внешний test launcher работает вне Job в собственной консоли Windows. Слоты
203, 204 и 205 выбирают отдельные runtime, named pipes и квитанции. Независимый
файловый канал launcher control закреплён за выбранным слотом и позволяет отправлять
подготовленные операции из Debian при отключённом worker. Для этого нужны
доступная с обеих сторон папка VMware, отдельный Windows-клиент этого слота и
актуальная `ready.json`. Запущенный native launcher подтверждает локальный
канал. Файловый канал проверяется отдельным запросом и ответом. При работающем worker
локальный CLI может обратиться к launcher через зарегистрированный проект.
Тестовые runtime имеют стабильные EXE paths и lease/ownership guards. Для
повторного использования слота требуется подтвердить завершение owned process
и Job. При перезапуске launcher незакрытый run становится `indeterminate`.
[Команды и выбор слота](guides/updater-development.md#launcher-тестового-worker-на-1144).

## UI и расширение

Tauri UI вызывает настоящий worker через worker_rpc/worker_rpc_fenced; browser
demo не является Windows transport. UI показывает last known state отдельно от
freshness, различает acceptance, execution, cancel requested и unknown outcome.
Desktop не создаёт независимую task очередь. Сохранение форм сериализовано;
updater Save/Exit использует original session и scoped receipt перед заменой.

Tray, popup и quiet hours реализованы. Звук по умолчанию выключен; сохранённые
настройки пользователя не переписываются. --background скрывает main window;
автоматические GUI проверки выполняются без захвата focus, где возможно.
Крестик скрывает окно после сохранения, явный quit завершает интерфейс.
[UX](ux.md), [companion](guides/companion.md).

Runtime code contracts и readonly readiness evidence не являются новым разрешением
исполнения. Общий переход A0–A9 и будущие execution families остаются отдельным
[архитектурным планом](plans/architecture-transition/README.md), со своим scope
приёмки. Наличие DTO/metadata не объявляет весь следующий executor реализованным.

## Build provenance and compiler caches (2026-11-03)

Protocol содержит DTO и доступ к установленной identity без source-aware build
script. Entry points устанавливают metadata из winbridge-build-identity;
переиспользуемые worker/update/controller runtime crates её не содержат.
Unit harnesses остаются у app packages; runtime unit/doctests отключены, чтобы
не выполнять те же suites дважды. Исходники реализаций остаются в apps/*/src.

Docs/.md/.rst исключены из executable inputs, dirty detection и code revision.
sourceCommit относится к последнему изменению кода; manifest createdAt — его
время, ready createdAt — время публикации. Повтор docs-only export сохраняет
source manifest hash. Полная проверка captured bytes сохраняется.

Windows cache по умолчанию — K:\_proj-26\winbridge\cache\validation-v1,
с targets/tests,runtime,desktop и role leases. Compiler-owned mirrors сохраняют
identity/mtime неизменённых файлов; changed inputs получают текущий host UTC mtime,
чтобы Cargo не использовал устаревшие outputs. Исторические cache owners не
переносятся автоматически. Очистка проверяет ownership, leases и активные compiler
процессы; не затрагивает runtime/config/journal/reports. [Режимы](guides/updater-development.md),
[хранение](guides/build-storage.md), [архивы восстановления](guides/updater-archive-retention.md).
