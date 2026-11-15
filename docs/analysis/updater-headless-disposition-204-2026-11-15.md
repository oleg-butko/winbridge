# Обновление при закрытом Desktop

WIP в `feat/updater-headless-disposition-204`, отдельно от проверяемого GUI cutover.
Цель — один рабочий updater с двумя явными исходами: подтверждённый Save/Exit GUI
или удерживаемое доказательство headless. Отсутствие PID/pipe не даёт разрешения.

`HeadlessDesktop::admit` проверяет исходный Active supervisor, owner/epoch,
CandidateVerified, тот же worker/process/build, закреплённые config и installed set
против verified baseline. Readonly marker-gated query требует launchLeaseContract1;
неизвестный/старый desktop получает отказ. Exclusive gate берётся в настоящем
runtime/update-state и удерживается: живой зарегистрированный GUI либо выигрывает
race и блокирует headless admission, либо проигрывает и не читает GUI state.

One-snapshot SQL reader проверяет тот же supervisor и отсутствие ЛЮБОЙ предыдущей
Desktop outbox: даже отменённая попытка не превращается в headless fallback.
Это необходимое условие, отдельно от физического gate; reader не выдаёт permit.

`RuntimeReplacementGuard::acquire_headless` потребляет оригинальный guard вместе
с исходным ShutdownExitGuard и fresh replacement permit. Полный read cohort
закрывается одновременно; Desktop использует тот же WRITE_DATA/image exclusion
и проверяемый read-handoff под исходным gate, что GUI-путь. При ошибке оставшиеся
ресурсы сохраняет существующий RuntimeReplacementFailure. Headless не создаёт
Saved/Exited GUI receipts и не разрешает Save/Exit/reopen.

Проверено: MSVC all-target Clippy updater с update-validation, strict warnings;
Linux SQLite regression1/1: original snapshot, stale supervisor, чужой owner,
Prepared и Cancelled Desktop history, отсутствие изменения root/outbox при отказе.
Логи main worktree .winbridge/review-204-2026-11-14/headless-msvc-clippy-check.log
и headless-snapshot-linux.log. Это НЕ native headless/cutover proof.

Production actor wiring теперь реализована в этой WIP ветке: перед совместимым
admission приобретается оригинальный headless guard; unsupported candidate остаётся
обычным Blocked без создания headless gate. Тот же экземпляр переносится через
ACK/drain/replacement; failure сохраняет его в actor или replacement failure.
Общая DesktopDisposition различает Exited GUI и Headless, без Saved/Exited
утверждений для второго. Каждый drain RPC проверяет retained physical custody.

Production dispatch требует непустой original disposition. После передачи headless
постоянный флаг запрещает None→legacy fallback и новое GUI Start. Добавлены4 actor
regressions для missing/transferred/active/history-without-custody ситуаций.
Strict updater all-target Clippy Linux и MSVC прошли после wiring; логи
headless-actor-linux-clippy.log и headless-actor-msvc-clippy.log. Нужны native5
actor/SQL checks (`test-desktop-read-handoff-native.ps1 -HeadlessOnly`), затем
реальный headless cutover. Отдельный стандартный production executor/candidate
gate ещё нужен: ValidationBuild/ValidationExecutor refusal не обходить и не
подменять metadata ради допуска. Activation/controller/desktop capabilities пока
не рекламируются, public install off, установленный runtime не менялся.

Автоматический GUI reopen, дополнительные fault permutations и общий рефакторинг
отложены до завершения рабочего production пути.


Follow-up: исходная GUI compatible-drain проводка3ace9d2 перенесена в эту ветку
какbd7ed68. Strict MSVC all-target Clippy и2 reader regressions прошли повторно
(headless-compatible-msvc-clippy.log). Это сохраняет original GUI custody через
production decision/ACK; headless actor routing всё ещё pending. Current native
GUI Main33 выполняется из969ca77 и НЕ подтверждает новый production v19 путь.


## Подтверждённый actor checkpoint и явная preparation

Sourcec120dc7: Linux updater-dev672 passed/8ignored (updater600), strict Linux
и MSVC Clippy passed. Native taskeef64e62-d298-47ce-a80b-4e62ecb99c02/run
20261115-150539-5ab9a552 passed5 tests (actor4 +SQL1),5 files verified twice.
ReportSHA02b7501ddab161c589b39d81418724bcf81156e75f304c1b0a54c55e84256e07.
Archive sources/headless-actor-204-2026-11-15/
winbridge-20261115T150508Z-c120dc7-54d1842d.zip, SHA
0e97fc003d550cd269604282d0da053e6a3fa6740ed226644e761c5ed2bfd65d,
manifest25656d3447816fa4c7f8b1e86efddfd7fb0d6c74bbb772096ef010cdd014a348.
Windows14257594368→14293676032 bytes. First group257.6s includes253s compilation;
actual4 actor tests0.00s, next SQL group1.72s including startup. Это НЕ доказательство
физического headless cutover: networkStarted/windowsOpened/runtimeApplied=false.
Local report main .winbridge/review-204-2026-11-14/headless-actor-updater-dev/report.json,
bytes20003647488→20007170048. Обычный worker оставлен, окон/тестовых runtimes нет.

Follow-up source добавляет private original-parent PrepareHeadless(requestId,reason)
в DesktopSupervisorCommand и состояния PreparingHeadless/Headless. GUI Save/Exit
не выдаются и outbox не создаётся. Binding/authentication остаются такими же,
как в отдельном Desktop mailbox; неизвестный старому SDK command получает отказ,
capability advertising не расширялось. Exact duplicate наблюдает original attempt
даже после failure, другой ID/reason и GUI switching запрещены. Новые2 actor
regressions добавлены (всего6; native subset теперь7 с SQL).

Явно подготовленный guard переносится через v19 compatible admission либо
существующий isolated v13 drain, потом через ту же replacement custody. Без
PrepareHeadless прежний isolated v13 путь сохранён: disjoint production-refusal
и legacy-fallback guards не изменялись. Ни один validation executor/candidate
не переименован в Standard. Strict MSVC/Linux updater+worker all-target Clippy,
fmt и Rust/UI contracts passed; логи headless-explicit-*.log. Новые7 native tests
и сам PrepareHeadless RPC пока не исполнены на Windows. Стандартный production
positive gate и public install по-прежнему pending.

Следующий реальный scenario: добавить optional headless_preparation Input flag
с omission false для frozen B/C, отдельный worker19-updater27-headless профиль.
Original worker вызывает новый private PrepareHeadless до v13 drain; actual
foreground/background GUI registrations должны получить отказ с confirmed whole
Job exit. Headless proof не изображает GUI Saved/Exited receipt. Existing observer
использует Desktop image exclusion и deferred actual hashes также в этом профиле.
Archive получает отдельный headless evidence path (без подделки GUI evidence),
сохраняет state/config/logs и identity/hash; legacy whitelist остаётся строгим.
Потом explicit --mode full с genuine A/B30f3657/C8ce9dc4, теми же worker17 reference
и stable runtime-test-204, без ослабления production refusal. Обычный worker
остаётся runner; сначала этот реальный сценарий, затем genuine standard admission.


## Headless Main33 подготовлен

Добавлен отдельный явный worker19-updater27-headless профиль. Inner Input
headless_preparation исключается из JSON при false, чтобы genuine frozen B/C
не получали неизвестных полей. GUI/headless flags mutually exclusive.
Первый original worker вызывает PrepareHeadless; duplicate обязан совпасть,
новый GUI Start отвергается до outbox. Состояние форм материализуется fixture
ДО подготовки; это не updater Save. Scope/root сравниваются до/после preflight.

Actual foreground/background desktop executable должен завершиться exit3 с
registration diagnostic до state/UI; whole owned Job проверяется исходным child
handle. Отдельная настоящая registration attempt обязана дать native lock error.
Process/image/Job/argv/raw stderr exports проверяются независимым headless reader
против original worker/supervisor/shutdown и replacement.old Desktop ImageEvidence.
Оба цикла по-прежнему isolated v13; production v19 refusal, validation flavor и
cold worker17 reference guards не обходятся. После commit используется прежняя
настоящая deferred DATA/hash observation для Desktop exclusion.

Archive имеет отдельный HeadlessEvidence, не принимает поддельный GUI Saved
receipt; сохраняет state FileID/hash и исходный lease. В headless logs допустимы,
но не обязательны: real GUI launch блокируется ДО diagnostics initialization.
Legacy unknown-file отказ и original live reservation/Job guards сохранены.
Native archive-policy task19368dcd-2f72-458b-a07c-4ed136e318e3 PASSED23 checks
(20 прежних +3 headless), raw outputSHA
6c9af9b783a107771847369fc7f98d5ae37c572b68cba17817cf816a82f187bb.
Результат касается исполненных PS/C# bytes из отдельно hashed dirty harness,
не является compiler/source or headless workflow proof. Новый3-test data reader
(10 corruption cases+missing traces), прежние16 graph tests и3 wiring tests passed.
Strict worker all-target MSVC и Linux Clippy passed после новых Input/helper;
логи headless-fixture-msvc-clippy-final.log и headless-fixture-linux-clippy.log.
UI assets собраны для full candidate ZIP, это не запуск Desktop. Source implementation
не меняет advertised contracts или installed worker. Full headless ещё НЕ запускался.

Headless preflight имеет90s observation budget для readonly probes+file/SQL
revalidation (GUI observation остаётся45s). Это не обновляет startup deadline и
не создаёт новую permission. Actual preparationElapsedMs сохраняется в proof.
Полный профиль также выполняет exact actor6+SQL1 selectors; public installation
и genuine Standard positive admission остаются отдельными следующими шагами.


## Полный native прогон принят (результат pending)

Original task `8d207c36-30b5-4b17-b54c-eaa38f3365bd`, run
`20261115-161111-557e7aee`; auxiliary controller PID76777/.204:1144.
Run-info, исходный fenced request и наблюдения находятся в
`.winbridge/update-preparation/main33-204-20261115-161111-557e7aee/`
headless worktree. Наблюдать только эту попытку; observation timeout не разрешает
повторную отправку или переиспользование слота.

A: clean ba8fa53b77cdde3fbd569ffd14d7285de1916a05, ZIP
`winbridge-20261115T160718Z-ba8fa53-46ddfd2d.zip`, SHA
84d97841a6dfbc9f86322bb014140818666c24935e9dbff78d4420b83b7f7273,
manifest b893027f3fc3489ec9b000640ff2a3584287daad5c31e0c3dcc89ce81de69178.
B30f3657/C8ce9dc4 и cold worker17 reference прежние genuine archives.
Native actor6+SQL1 прошли: первая группа139651ms, Cargo136000ms, bodies0ms;
SQL1701ms/Cargo840ms/body630ms. Основной physical headless сценарий pending,
успех этих7 проверок не объявляет весь Main33 passed. Public install off.
Debian перед запуском19978784768 bytes; Windows storage сохраняется в raw report.


## Первый full headless: FAILED до replacement, исправлен fixture decoder

Original task8d207c36-30b5-4b17-b54c-eaa38f3365bd terminal FAILED/1.
Report SHA12f137f56cddace10f0a79f2999a4e544cb5c03bc5255a1e61314139f5efb4d4;
88 raw files verified twice. `None-validation-error.json`:
`GUI Save accepted after headless selection`. На самом деле original actor
отказал в StartSave: `desktop_control` возвращает успешно доставленный typed
reply с `error`, а fixture ошибочно ожидала transport Err. Отдельно status-query
для чужого requestId скрывал исходную причину отказа своим scope error.

Исправлено без изменения разрешений: fixture читает reply.error; supervisor
сохраняет command error при невозможности выдать scoped status, не выдавая чужой
outbox. Proof/reader требуют полный отвергнутый reply и повторное наблюдение
исходного headless режима без изменения. Добавлены4 corruption cases для
ошибочно принятого ответа/чужого ID/outbox/смены режима. Clippy Linux/MSVC
all-target passed;3 headless,16 graph и3 wiring Python tests passed.

Полный window1799554ms (29m59.6s), сумма stages1794405ms; Cargo reported783680ms,
test bodies940910ms, категории НЕ складывать из-за вложенной работы. Main body
завершился через223240ms до GUI launch/worker shutdown/replacement. RuntimeApplied
в raw report остаётся null, конкретный validation error runtimeApplied=false;
успех/новую активацию не заявлять. Windows14329847808→12522127360 bytes.

Readonly inventory task1c1a2e0d подтвердил оба original Job пустыми,0 runtime
процессов, исходный directory FileID2765797879:1835008:72775,1420 entries/
282486897 bytes. План SHAaff5fd283ee34864c2e35d91b1f4102fe70e9a0435346970d1c4c48b35f45e38.
Разрешённый manual archive taskb438df79-2f40-4173-9ddf-28e2013f9d05 переносит12
верхних записей в original retained run/runtime-failed-2e7cbc88-a0fe-4ab0-b12f-e404cb062ae5;
не удаляет журналы/config и не переписывает serialized paths. До terminal и
проверки результата не переиспользовать fixed slot. После этого новый clean
full run, не replay прежнего task.


Archive taskb438df79 завершён SUCCEEDED/0:12 записей/282486897 source bytes,
all original FileIDs/hash preserved,0 deleted files; original slot FileID прежний,
остались только2 ownership files. Raw outputSHA
7136b6e6ceaf10151670cc00f825aa3d9533eb16eb350a94001e6aeb442a81f9;
проверены terminal/outputBytes/no truncation/точное соответствие original plan.
Оба original Jobs пусты; fixed runtime-test-204 готов для новой reservation.
Рабочий worker48/gen3d78c949 и controller4117 не изменялись; окон не осталось.
Предварительные readonly maintenance scripts имели ошибки сбора snapshot/
PowerShell Measure-Object, ничего в исходном runtime не меняли; окончательная
inventory task1c1a2e0d и архив выше succeeded. Все failed observations сохранены.


## Второй native: оба цикла и архив succeeded, SDK27 reader проверен readonly

Source d93c0551d165af6f061028b6690da39bd28a5fe8; original task
9bc1ff5f-f08b-4840-91e2-5c6d0b994488/run20261115-200554-2c264f4c SUCCEEDED/0.
Raw report passed=true/error=null, SHA
 a77b1df33c3cbe8705435b4802408313529827258095afd1b2d9d00b35fa8dc0;
151 ready-listed files проверены дважды.384 Rust test executions/9 ignored
checks,71 commands, all exit0. Ignored включает standalone helpers и отдельные
genuine-SDK scenarios; эти SDK25/future-schema сценарии этим прогоном не доказаны. Оба actual updates,5/5 moves в каждом, два blocked
GUI launches перед первым drain, исходный state FileID/hash, actual fresh controller
sessions, original-session/keeper и очередь с одним эффектом прошли. Отдельный cold
worker17→19 migration proof проверен; это НЕ active/future-updater migration.

Автоархив перенёс12 entries в original run/shutdown-main-cases/
runtime-archive-e26326a3-a489-4cc6-82de-9db80efbc255, planSHA
0ab19b478653a6f017b83cb1811bababa3e8389f731108e42075d4273f296adc.
Сохранены serialized paths, FileIDs/bytes/hash и state; исходные4 runtime Jobs и2
blocked GUI Jobs пусты, fixed slot снова содержит только ownership declaration/
lease. Aux controller84536 завершился0. Установленный worker48/gen3d78c949
и context прежние; controller4117/.1143 оставить, тестовых окон/процессов нет.

Первый outer Python runner завершился1 ПОСЛЕ успешной native task/архива:
legacy resident-os-peer boundary требовала1 passed/0 ignored, SDK27 добавил
actual both-pipe-directions test и специально ignored child helper (parent
реально запускает его внутри своего owned Job). Raw log:2 passed/1 ignored.
Старые independent-audit.stderr/stdout и report не переписаны. Исправление
reader привязано только к explicit schema27 profiles: точные2 fully-qualified
passed names, exact ignored helper, один header/summary, без missing/extra/
renamed/duplicated cases; default старых schemas остаётся1/0.44 Python tests
по затронутой цепочке readers passed, включая9 новых peer-log corruption cases.
Нового Windows execution из-за reader-only правки не было.

Readonly повтор всего independent audit на неизменённом raw dataset прошёл:
fullMain33=true, productionAdmissionPassed=false, installedWorkerUnchanged=true;
102 graph corruptions +15 original-session +10 marker +7 desktop-publication
negative audits. WIP observer receipt сохранён отдельно, финальный clean reader
receipt — main .winbridge/review-204-2026-11-14/headless-second-reviewed-audit-final.json;
его observerCommit/observerFiles фиксируют именно проверяющий код. Native source
остаётся d93c055, не metadata override и не новый compilation proof.

Timing window3222460ms (53m42.5s), sum recorded commands3217168ms; Cargo reported
700380ms включает52970ms nested build, reported test bodies2497690ms включают
вложенную работу: категории НЕ складывать. Main body1779.60s (29m39.6s).
Первый цикл: replacement136929ms (hash1023ms), activation140763ms,
controller29249ms, lifetime115993ms (тест намеренно ждёт expiry БЕЗ renewal),
resident29189ms, finalization28092ms, keeper11240ms. Во втором цикле activation
170992ms, controller39333ms, finalization32174ms, keeper14507ms. Windows free
12416479232→10033131520 bytes, выше6GiB. Это проверка, не benchmark normal update.

Следом normal caller/explicit installation policy и настоящий Standard positive;
для activated worker использовать original keeper/bootstrap API, а не fixture
external-Job bypass. Headless gate выше isolated v13, production v19 refusal
остался обязательным; новый automatic continuation находится в отдельной ветке.
Public install off; auto GUI reopen и широкая fault matrix отложены.
