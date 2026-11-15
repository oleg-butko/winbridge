# Автоматическое продолжение в original supervisor

2026-11-15/.204. WIP в feat/updater-production-coordinator-204; public install
НЕ включён. Ветка основана на headless implementation, чей отдельный второй
native gate task9bc1ff5f пока выполняется. Никакого нового normal Windows runtime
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
