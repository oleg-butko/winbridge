# Автоматическое продолжение в original supervisor

2026-11-15/.204. WIP в feat/updater-production-coordinator-204; public install
НЕ включён. Ветка включает main06dc802 с проверенным headless gate task9bc1ff5f:
151 raw files twice,384 native test executions, readonly fullMain33=true.
Этот gate не исполнял новый coordinator control. Никакого нового normal Windows runtime
эта ветка не запускала и installed worker не меняла.

## Что связано в коде

Новый отдельный private CoordinatorRequest/Response (version1) не расширяет
frozen SupervisorRequest и не принимает пути или команды. Continue приходит
только от kernel-pinned original Active parent с исходным nonce/update/launch/
revision. Исходный durable update уже принят; callback продолжает его один раз
в текущем процессе, не восстанавливает разрешение из metadata после рестарта.
Exact request/reason duplicate наблюдает ту же попытку, смена payload отвергается.

Admission требует CandidateVerified, terminal compatible Standard support,
того же executing image/driver snapshot и оригинальной GUI/headless custody.
После этого отдельная задача в original supervisor вызывает существующие
versioned drivers: production v19 drain → shutdown/final backup → runtime
preparation/replacement → activation/file binding/process/state/writer/service
→ controller/lifetime/current resident observation → finalization → keeper.
Именно она остаётся после выхода старого worker; внешний test parent не нужен.
Новых SQLite writer/UpdateAuthority или вторых native guards она не создаёт.

Каждая mutation отправляется один раз. Неизвестный transport outcome ведёт
только к Observe того же actor/attempt; неверная версия, отказ или terminal
ошибка останавливают дальнейшие этапы. Confirmed-looking view с driver_error
не разрешает продолжение. Исходные startup/lease deadlines не обновляются;
отдельного общего 120-second timeout не добавлено. Этапы/исход/elapsedMs и
update/launch IDs печатаются в original supervisor diagnostic log, nonce маскируется.

Во время continuation внешние mutations и GUI/keeper effects не вмешиваются
в эту попытку. Readonly status доступен по прежним guards; явный pre-cutover
abort разрешён после завершившейся неудачей continuation task и всё равно
проходит существующий abort driver. Никакого автоматического replay/rollback.
Keeper принимает тот же continuation handle; его ошибка не роняет оригинальный
live Job или writer. Завершение заявляется после Committed/finalization,
retired verification pins и фактических keeper writer-close/authority-release/
original custody/live worker observations.

## Проверки и оставшиеся границы

Четыре Linux control tests прошли: lost dispatch ACK+lost readonly observations
не повторяют mutation; wrong schema/known refusal/driver failure не продвигают
этап; active driver наблюдается без нового Start; v19 не подменяется isolated v13.
Один protocol test проверяет strict fields/duplicate keys/bool counters и отказ
legacy decoder. Windows validation-feature и Standard all-target Clippy и Linux
Standard all-target Clippy passed; native execution этого control ещё pending.
Логи main .winbridge/review-204-2026-11-14/production-coordinator-*.log.

Это trusted library/control entry от уже проверенного кандидата, ещё НЕ public
management CLI/MCP и НЕ positive Standard native gate. Сохранены activation/
controller/desktop advertised contracts=None и validation build refusal.
Дальше: normal parent entry с явной installation policy, genuine Standard
positive на runtime-test-204, затем единый manual bootstrap package. Source/build
preparation и GUI Save/Exit перед Continue используют существующие оригинальные
parent APIs; их нельзя подменить test-only private token export. Готовность U2–U4
не заявлена.


Повторный default updater-dev после интеграции decoder fix прошёл676 tests/
8 ignored (updater lib604/5 ignored); report main .winbridge/review-204-2026-11-14/
production-coordinator-updater-dev/report.json, availableBytes19901362176→19895857152.
Rust/UI contracts совпали. Дополнительный review отделяет известные peer/decoder
refusals от неизвестного transport outcome и запрещает Completed при keeper
error. Standard MSVC all-target Clippy повторён после этих изменений; прошёл.
Это по-прежнему не native Standard execution и не public install readiness.

## Подготовка одной исходной операцией

Добавлен `SupervisorHandle::prepare_update_candidate(request_id, reason)`.
Исходный supervisor сам последовательно выполняет baseline → preimages → source
→ managed build → artifact verification → health → production support. Он
использует те же durable drivers и отправляет каждую mutation один раз. Неизвестный
ответ означает только readonly observation; source/build не запускаются заново.
Frozen compiler v3 не принимает ObservePreparation: общий schema1 view читается
через исходный v2, без изменения старого сервера/контракта.

`Prepared` означает CandidateVerified и завершённый совместимый support с cleanup.
Этот этап НЕ останавливает worker/Desktop и НЕ разрешает замену. После него
исходный parent выбирает реальный GUI Save/Exit либо headless custody и отправляет
Continue с тем же requestId/reason. Пока подготовка работает или исход неизвестен,
этот переход запрещён; exact duplicate Prepare/Continue лишь наблюдает исходную
попытку. После continuation нельзя переключиться обратно к новой подготовке.
Failures показывают actual build/source/health reason или production blockers.

Это убирает внешнюю ручную orchestration подготовки, но public management entry,
installation opt-in, genuine Standard positive и второй normal update ещё нужны.
Aggregate advertised contracts остаются None; Validation и старые candidates
по-прежнему блокируются. Seven control tests passed; Standard MSVC all-target
Clippy прошёл. Full local validation passed:1401 Rust tests/19 ignored,
143 groups, contracts/desktop preparation/TypeScript/UI все exit0. Report:
main .winbridge/review-204-2026-11-14/production-preparation-full-local/report.json;
availableBytes19345776640→19471831040. Build27.691s, workspace tests341.579s,
contracts45.050s, desktop preparation0.950s, TypeScript6.540s, UI1.867s.
Standard Linux и Validation MSVC all-target Clippy тоже passed (53.85s для
последнего). Windows execution новой команды не подтверждён: никакого изменения installed runtime не было.
