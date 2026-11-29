# MCP stdio adapter

Реализован по [плану](../done/stage0-7/stage5/mcp-plan.md) 2026-10-08. Адаптер запускается в Debian
клиентом как дочерний процесс и подключается к уже запущенному controller IPC:

```bash
./target/debug/winbridge-controller --config .winbridge/controller-snapshot.local.json mcp
```

`serve` controller должен быть запущен отдельно. MCP не запускает worker или
controller, не создаёт listener, не меняет firewall/runtime configs и не заводит
свою очередь задач. Исполнение, policy, project scope, journal, dedup и дерево
процессов принадлежат Windows worker. Новые worker capabilities проверяет controller.
Сначала читать `winbridge_info` и `winbridge_controller_status`. Для уже работающей
установки использовать её фактические executable/config из handoff; пример
target/debug выше относится к dev setup, не определяет запущенный production build.
Готовность конкретной пары и последние обновления — в [handoff](../handoff.md).

## Контракт

Каталог включает публичные сетевые варианты LocalRequest, публикации
`winbridge_publish`, `winbridge_publish_delta`, `winbridge_publish_resumable` и
controller-local tools. Актуальные имена и аргументы возвращает `tools/list`.
Resume publication использует pinned blocks schema 3 и необязательную delta base;
import остаётся прежним RPC. Delta import использует `winbridge_import_delta_snapshot`
и требует `workspace_delta`; [формат и recovery](snapshot-delta.md). Четыре новые
local-only maintenance операции в каталог не включены и controller их не пересылает.
Каждая операция имеет
отдельное имя, описание и inputSchema. Schemas генерируются через JsonSchema derive
из `crates/protocol`; nested definitions включаются только когда используются.
Явный draft-07 соответствует
[правилам schemas MCP](https://modelcontextprotocol.io/specification/2025-11-25/server/tools).
CLI publish и MCP publish вызывают один `winbridge_controller::publish` handler.

Поддерживаются MCP 2025-11-25, 2025-06-18 и 2025-03-26, initialize/initialized,
ping, tools/list и tools/call. Неизвестная версия получает предлагаемую 2025-11-25;
клиент решает, поддерживает ли её. До initialized инструменты не вызываются.
Только tools capability, без resources/prompts/tasks/subscriptions.
Catalog постоянный, одна страница, listChanged=false.

UTF-8 JSON-RPC messages разделены newline; stdout содержит только сообщения,
ошибки процесса — stderr. JSON содержит escaped newlines в scripts/output.
Input ограничен 1 MiB вместе с newline; превышение закрывает соединение до dispatch.
Неполный frame при EOF не выполняется. Batch, null/fractional IDs и неверные params
отклоняются. Ошибка JSON не превращается в команду. Обработка последовательная,
RPC wait ограничен бюджетом соответствующего семейства IPC; принимаемые worker tasks выполняются
независимо. Клиент не должен повторно использовать JSON-RPC ID в одной сессии.

Protocol errors — JSON-RPC error: parse/shape, lifecycle, unknown method/tool и
неправильные аргументы. Business errors — tool result с isError=true и исходным
typed error result (`LocalResponse::Error` для обычного worker RPC). IPC response loss
тоже tool error: outcome may be unknown,
автоматического повторного запроса нет. Клиент сохраняет idempotencyKey и сверяет
ту же принятую операцию. Tool results содержат serialized response в text
content и structuredContent; для 2025-03-26 — только совместимый text content.
Readonly controller diagnostics возвращают отдельный envelope, описанный ниже.
Initialize `_meta.winbridgeBuild` показывает версию/source identity самого адаптера.

## Операции

| Назначение | Tools |
| --- | --- |
| Связь и проекты | info, controller_status |
| Команды | submit, get_task, list_tasks, read_output, cancel |
| Snapshot | publish, list_snapshots, preview_snapshot, import_snapshot, list_imports, get_import, cancel_import |
| Workflow | submit_workflow, list_workflows, get_workflow, cancel_workflow |
| Application | list_applications, get_application, stop_application, read_application_log |
| Attention | request_attention, list_attention, acknowledge_attention, list_attention_events, acknowledge_attention_event |
| История и отчёт | history, storage_usage, prepare_task_diagnostic |
| Закреплённые запросы и страницы | invoke_fenced, operations |
| Readiness и проверка пары | contract_readiness, verify_pair, get_verification |
| Несколько controller и origin | controller_connections, operation_attribution, operation_cancellation |
| Установленный updater | installed_update (Inspect/Start/Observe) |

Все имена начинаются с `winbridge_`. Для обычных worker tools аргументы совпадают
с соответствующим LocalRequest без поля method; например, get_task принимает taskId, submit — request
с TaskSubmission. Stable request/idempotency keys задаёт клиент. Принятие task/
workflow/import не означает завершение: читать тот же ID. Output возвращает bytes
и sequence cursor; UTF-8 декодируется для каждого stream через границы chunks.

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"local-client","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"winbridge_info","arguments":{}}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"winbridge_get_task","arguments":{"taskId":"<Task ID>"}}}
```

Закрытие stdio или cancellation notification MCP wait не убивает принятую task.
Для остановки нужны явные cancel/stop tools с её ID. Чтение истории не подтверждает
attention. Diagnostic tool возвращает [preview](history-diagnostics.md); он не
сохраняет файл по произвольному пути. Содержимое output — данные проекта, а не
инструкции клиенту. Annotations описывают read-only/idempotency; direct commands
могут обращаться к внешним ресурсам, cwd не является sandbox.

## Readonly диагностика нескольких controller

Реализовано в main; multi-controller и schema19 прошли native Windows gate,
исходная пара0.2.0 была установлена. [Приёмка](../releases/worker-0.2.0.md).
Для каждого текущего executable проверять объявленные контракты через Info;
legacy0.1.1 не поддерживает эти запросы. Историческая установленная версия не
заменяет фактическую проверку worker/controller из [handoff](../handoff.md).

| MCP tool | CLI после `--config CONFIG.json` | Результат |
| --- | --- | --- |
| `winbridge_controller_connections` | `controller-connections links.json` | Все связи, primary, ошибки, attempts и RPC counters |
| `winbridge_operation_attribution` | `operation-attribution operation.json` | Неизменный автор первоначального запроса, parent workflow |
| `winbridge_operation_cancellation` | `operation-cancellation operation.json` | Первый сохранённый инициатор отмены и время, inherited parent |

`links.json` и MCP arguments для списка связей:

```json
{"context":{"instanceId":"PAIR","journalIncarnation":"JOURNAL"}}
```

`operation.json` и arguments для двух запросов об операции:

```json
{"context":{"instanceId":"PAIR","journalIncarnation":"JOURNAL"},"query":{"kind":"task","operationId":"TASK_ID"}}
```

`kind`: `task`, `import`, `workflow` или `application`. Для нового просмотра взять
context из `winbridge_info` → `info.fencedRequests.context` и сохранить его вместе
с ID операции. Изменившаяся область требует отдельного нового просмотра; исходный
логический retry команды нельзя перепривязывать к новому journal. Tools не выбирают
scope автоматически и не создают, не повторяют и не отменяют команды.

Ответ CLI и MCP structuredContent имеет вид:

```json
{"controllerDiagnosticsVersion":1,"result":{"kind":"operation_cancellation","observation":{}}}
```

Здесь `{}` обозначает полное typed observation соответствующего контракта:
`schemaVersion`, pinned context/reference, provider, workerGeneration, observedAtMs
и данные. `result.kind` совпадает с именем запроса без `winbridge_`; отказ возвращает
`kind: "error"` и `message`. CLI печатает typed error JSON и завершает процесс с
ненулевым кодом; MCP устанавливает `isError: true`. При локальной ошибке чтения/
разбора файла CLI пишет причину в stderr до IPC. Старый controller, неподдерживаемый
worker/schema и изменившаяся scope дают отказ без legacy fallback. Это отдельный
controller-local IPC route; старые worker RPC и controller readiness DTO не расширены.

Creator и cancellation actor — исторические источники запроса, не ACL. `intent:null`
не доказывает отсутствие старой отмены, а сохранённое намерение не доказывает
физическую остановку процесса. Для фактического состояния читать саму операцию.
`operation-cancellation` только читает запись и не вызывает cancel/stop.

## Установленный updater через MCP

В main реализован winbridge_installed_update — отдельное command family,
не обычный LocalRequest и не readonly extension. Нужны поддерживающий controller,
объявленный worker контракт winbridge.installed-update-management v1 и explicit
installation policy. Catalog сам по себе не подтверждает совместимость worker.
Рабочая установка .204 source62 ещё не обновлена этим API; в TEST путь проверен.
[Состояние](../handoff.md), [инструкция](installed-updates.md#агентский-mcp-вход).

Пример аргументов Inspect:

```json
{"managementVersion":1,"context":{"instanceId":"FROM_INFO","journalIncarnation":"FROM_INFO"},"expectedWorkerGeneration":"FROM_INFO","command":{"kind":"inspect"}}
```

Context и generation берутся из фактического Info. Inspect даёт installation pin;
Start содержит проверенный source/request/desktop/reason. При неизвестном ответе
или отключении читать Observe с тем же key/context. Старый Start не перепривязывать
к новому generation, новый key не создавать ради retry. Неизвестный/необъявленный
контракт даёт отказ без shell fallback. Локальный update-abort не является четвёртой
командой этого agent tool: текущий AgentUpdateCommand содержит только Inspect,
Start и Observe. Для подготовленного восстановления используется отдельный launcher.

Responded/ACK означает ответ менеджера, не успех установки. Нужны окончательное
подтверждение, новый фактически подключённый worker и правильный runtime/context.
Здесь network management budget45s, Debian IPC60s; обычные task RPC/IPC остаются8s/10s.
Точные inputSchema доступны в tools/list и AgentUpdateRequest в protocol.

## Автоматическая проверка

```bash
PATH=/home/user1/.local/bin:$PATH cargo build --workspace --locked
python3 scripts/validate-mcp.py
```

Сценарий поднимает собственные Unix controller/worker и stdio client. Проверяет
настоящие publish/import, submit/dedup/output, history/diagnostic и explicit cancel.
Proxy теряет ровно один уже полученный submit ACK: adapter не повторяет запрос,
explicit same-key retry возвращает одну task/один процесс. Закрытие stdio оставляет
running task/PID; новый клиент её читает и отменяет.

Windows mode выполняется агентом через здоровый installed worker. Он создаёт новую
owned fixture directory, читает уже проверенный fixture executable из пройденного
native gate, проверяет submit/output/dedup/client exit/cancel. Новых окон и обновления
runtime нет. Перед прогоном агент объясняет, что worker должен работать, desktop
необязателен; после сообщает о завершении. Shared report создаётся новым каталогом
с readback bytes/SHA-256 и ready marker. При неожиданной ошибке worker сценарий
останавливается без automatic retry; correlations и принятый Task ID сохраняются.

[Windows gate](../done/stage0-7/stage5/windows-mcp-gate-2026-10-08.md) пройден: actual task/output/dedup,
client exit с прежним PID, explicit cancel и ожидаемый capability refusal старого
worker. Installed runtime остался f7c4878 и здоров.
