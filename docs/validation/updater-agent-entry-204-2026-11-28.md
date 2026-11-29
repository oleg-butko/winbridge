# Агентский вход updater — промежуточная проверка .204

Ветка `feat/updater-agent-management-204`, 28 ноября 2026. Не заявляет выпуск,
сквозной Windows MCP Start или завершённую fault matrix.

## Реализация

- Типизированная отдельная session family `agent_update_request/response`.
  Frozen task RPC и readonly extensions не расширены командами обновления.
- Один установленный manager для IPC и сети, с общим admission/history lock.
  Новые внешние данные: журнал/context, исходное поколение и inspect/start/observe.
  Локальные Windows binding/path/policy выбираются worker.
- При смене generation новый Start отклоняется; точный ранее принятый key/payload
  возвращает наблюдение. Observe сохраняет исходный journal и ключ после cutover.
- MCP `winbridge_installed_update` через controller API; negotiation Info/catalog/
  schema на том же RpcSender, без shell fallback и подмены ожидаемого поколения.
- Timeout/disconnect не отменяет менеджер и не повторяет Start. Unknown возвращён
  отдельно от RejectedBeforeDispatch. Ошибки manager/operation отображаются MCP
  через isError и остаются в structuredContent.
- Сеть использует существующие16 requests/session и общий RpcGuard; долгий
  callback удерживает permit до фактического завершения даже после timeout.
- Для management caller45s; Debian IPC60s = Info8s + management45s +7s margin.
  Прочие RPC8s/IPC10s и startup/confirmation grants updater прежние.

## Ревью и проверки

Выявлен и исправлен конфликт discovery: fingerprint нового контракта нельзя
публиковать в общей схеме при отсутствии возможности в catalog. Worker объявляет
оба одновременно по одному observation установленного manager; другие экземпляры
сохраняют прежние metadata. Строгий reader не ослаблен.

Пройдены23 controller lib,13 protocol (JsonSchema+TypeScript),18 transport tests.
Включены реальные memory-WebSocket framing/handshake, потеря Start ACK без replay,
negotiation refusal до dispatch, сохранение исходного generation, чтение ответа
successor и прежние3/4-controller сценарии. Семь MCP integration tests passed,
включая typed Unix IPC и честный isError для unknown/rejected/operation.error.

Пять worker network tests прошли, включая настоящий TCP/WebSocket отказ Linux
worker без потери legacy Info и без рекламы неподдерживаемой возможности.
Windows MSVC Clippy worker/controller --all-targets (включая новые State-тесты)
прошёл с -D warnings; это компиляция, не их исполнение. TypeScript сгенерирован,
UI typecheck passed.

Полный локальный gate по source1166277e прошёл:1467 workspace tests,19 ignored,
проверка Rust/TS contracts, desktop preparation tests, typecheck и UI build.
Build56608ms, workspace tests368020ms, остальные этапы10079ms; свободно
11066408960bytes до и10958405632bytes после. Отчёт сохранён в
`.winbridge/review-204-2026-11-23/agent-management-full-local-20261129/report.json`.
Это Linux/full, не native Windows Main33.

В daily/full Windows profiles добавлены agent contract и memory-wire группы,
чтобы финальный native gate действительно исполнил новые тесты, а не только
скомпилировал их. Runtime-код после1166277e этим изменением не менялся.

## Осталось до приёмки

Выполнение новых Windows State-тестов; full gate по правилам
shared protocol/WebSocket/controller изменений; настоящий MCP цикл через
runtime-test-204. Старый native receipt baf76874 относится только к общему
обработчику, не к этим последующим изменениям. Рабочий runtime не заменялся.

## Последующее ревью queued-close

После frozenf77 обнаружена гонка: initial installed-manager lookup предшествует
ожиданию общей блокировки. После закрытия serving такой ожидавший callback не
должен выполнять новый Start. Добавлена повторная проверка ready под command lock
для local/agent dispatch и regression с удержанным исходным callback lease.
Активный Windows fullf77 эту правку не содержит: для неё нужен отдельный native
management run до настоящего MCP цикла. Это не новый механизм shutdown/rollback.

Поздняя ready-проверка и regression скомпилированы Windows MSVC Clippy --lib --tests
с -D warnings. Исполнение этого нового теста пока не подтверждено.
