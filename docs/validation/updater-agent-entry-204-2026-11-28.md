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

## 29 ноября: Windows full и исправление очереди проверены

Frozenf77af3b1: task3623ad23-52e7-4d07-8108-07a384b9448b succeeded0,
**884 passed /45 ignored**,41 commands,85 output files проверены дважды.
Report SHA256 c3d82911e55798467c5e3bfd2fb56ba74de917999c0fee11fe4421846b547397,
`WinBridge/updater-dev/20261129-022307-8335b378/result/report.json`.

Вся task1445878ms (24:06); сумма последовательных команд1404623ms.
Workspace build88527ms, warm2011ms/zero rebuilt; Desktop69219ms,
warm2098ms/zero rebuilt. Updater unit command483847ms: libtest начался на65730ms,
исполнение/доставка результатов418117ms. Worker-control178075ms. Это измерение
разделяет ожидание компиляции и исполнение; причины отдельных SQL/process тестов
не выводятся из общей длительности. Windows free19500318720→20738686976bytes.

Поздний queued-close fix b5dcab4f проверен отдельно: task
5a495c02-d18f-4182-9638-972711f16485 succeeded0, **12 management tests passed**,
включая queued_adapter_request_cannot_dispatch_after_serving_closes.
Elapsed116125ms, начало libtest113940ms, то есть около2.2s выполнения после
компиляции. Report SHA2569a12d0b9796b4c6719d3bd43817e18596b844c6241a7e0e8d758b60e70d12db9,
`WinBridge/agent-close-delta-204-20261129/report.json`; frozen files twice verified.
Это точечное native доказательство исправления сверх fullf77, не подмена Main33.

Обычный candidate b5dcab4f собран через внешний launcher e85b1ed1 и проверен:
Rust87652ms, Desktop152752ms, четыре image identities/query/payload hashes.
Candidate report SHA11829ee27e27ce679753b26422e1a6cab4db8d61a0f6720f7133bbabbebec2e7.
Первый пакет8cd остановился до сборки из-за совпадения package/work directory;
исправленный пакет использовал вложенный work. Runtime он не изменял.

Offline repair TEST был подготовлен, но apply92755678 отказал **до изменения
runtime** из-за старого worker state guard. Проверки не ослаблены. Для разрешённого
тестового каталога выбран полный архив старого closed runtime и fresh initializer;
операция ee27ca9c-36bd-49d8-ba8c-9322660292e0 пока наблюдается, не повторять.
Производственный runtime62c27d27 остаётся подключён/idle без ошибок.

Реальный MCP update ещё не выполнен; U2 MCP admission пока не отмечать готовым.

## 29 ноября: настоящий MCP цикл завершён

Нормальный TEST worker b5dcab4f обновлён через новый MCP Start до
e1022a6cc0cc6f6e60dea6c6cec9261d12f5c03b (добавляет только bounded
connection-derived Start diagnostic). Один исходный ключ
`agent-mcp-68ab1685-1e30-4058-9ebd-e7dae84db7c8`, root
`6de6fe9d-524a-43e2-b81e-f3bb5b695f3f`; Start ACK admitting12ms.
Accept-to-commit598576ms (9:59), включая сборку полного установленного комплекта.
Окончательная finalizing-update стадия11174ms; finalization_prepare3686ms,
finalization_delivery6239ms. Эти вложенные времена не складывать повторно.
Подробный per-stage trace сохранён в supervisor stderr той же root.

Observe после reconnect: historical/committed/error=null. Final supervisor
status completed/error=null/automaticReplay=false, authorityReleased/writerClosed
true; updater activeUpdateId=null, sequence18, runtimeApplied=true. После первого
committed ещё было временное AwaitingWorkerConfirmation; оно не принято за успех.
Actual serving PID19544 (не PID15808 отдельного verify-runtime), generation
d404dd08-a6c9-47ac-aee1-89f0ac6277f8; configSHA c00c690e… прежний.
Loaded image e7a32205863f54b0fae22c53d6f67a7af6c181e24c469111ac3fa6c02ea6ddd3;
source manifest3eeb799d… и installation/journal context прежние.
Windows free20532445184bytes после; actual WS .204:1144 connected, active0,
maintenance/recovery errors=null.

Две исходные задачи27d4eaf1 и55d458b2: полное равенство TaskRecord (включая
события) и всех output chunks до/после. Новая fixture
5f9492f6-72c8-4310-8d35-cd63d8a84d9c succeeded0. Exact повтор старого Start
с исходным поколением вернул тот же historical root/error=null; changed reason
с тем же key отклонён before_dispatch («Persisted key has another payload»).
Нового update/helper не создавалось. Native track-successor run23/root6de прошёл
через launcher package d05712e7; весь переход без ручных команд Windows, без GUI.

Доказательства в `.winbridge/review-204-2026-11-23/`:
`agent-mcp-history-before.json`, `agent-mcp-history-after.json`,
`agent-mcp-after-fixture-proof.json`, `agent-mcp-final-native-proof.json`,
`agent-mcp-calls/cycle-observe-current-20261129/reply.json`,
`agent-mcp-calls/cycle-duplicate-exact-20261129/reply.json`,
`agent-mcp-calls/cycle-duplicate-changed-20261129/reply.json`.
Исходные intent/receipts сохранены, unknown Start не повторялся автоматически.

Ревью после этапа: сохранены общий admission lock, late-ready check и worker
callback lease после disconnect; context/generation не перепривязываются.
Новых важных ошибок не найдено. Native run.pid20872/indeterminate относится
к исходному child; текущий successor19544 подтверждён отдельно. Старый TEST
runtime полностью архивирован до reset, production не менялся. При merge main
сохранены его отчёт общего management dispatch и все уже проверенные source
файлы (конфликты были из-за повторно зафиксированных одинаковых ранних правок).

Этот результат закрывает узкий агентский entry gate. Не является принудительным
production ACK-loss, новой Main33/fault matrix или GUI приёмкой этого API.
Следующее — поставка проверенной функции в production и Debian controller.
