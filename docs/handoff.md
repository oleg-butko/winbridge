# WinBridge: текущая точка продолжения

2026-11-17/.204 RUNNING: первый новый normal cycle706575a→7814125, key
normal-204-706575a-to-7814125-20261117, rootbbf784f6-6672-4278-a8b9-2783addfad22.
Start принят once, latest phase building/preparing_candidate без error.
Readonly observer идёт отдельной task на рабочем worker48; не повторять Start
по observer timeout. Root review-204-2026-11-17/cycle-1-{request,start,observe}.
Original test worker3304 пока нужен; его остановка во время cutover ожидаема.
Baseline task22af1793 succeeded0,3chunks/81bytes сохранены для проверки после cycles.

Следующий source добавляет helper preparation checkpoints и полный elapsed
отдельно от compiler/cleanup elapsed. Они только диагностические; startup grant,
SQL/ownership guards и deadlines не меняются. Linux/MSVC worker all-target Clippy
passed; actual timing checkpoints пока не исполнялись на Windows. Source будет
вторым genuine target после7814125, если первый root действительно committed.

2026-11-17/.204 CURRENT: пользователь запустил Standard706575a. Actual connection
1144/source/generation9e7cbb4d-6633-487a-8fb8-1dc81bdba399 confirmed, PID3304,
journal incarnationdfcb0822-438d-4148-8ffd-2af1b964dbb0. Worker/conhost2244/Explorer5492
вне Job; errors null/idle0. Рабочий worker17980/source48 остаётся прежним.
Cold proof: root review-204-2026-11-17/cold-start-proof.log, shared
installed-management-204/20261117-706575a-cold-ready. Windows15.2GB free, Debian18GiB.
Тестовый worker больше не перезапускать; продолжить normal update/keeper cycle.

Небольшой reliability follow-up в fix/updater-helper-diagnostics-204: отказ ОС
создать output reader thread теперь возвращается как Result, чтобы исходный
compiler Job остался в обычном termination/exit/readers observation path;
std::thread::spawn раньше мог unwind и потерять этот путь. Cleanup/abort guards
не ослаблены. Native positive через normal keeper update ещё обязателен.
Эта ветка включает прежнюю feature; main по-прежнему не сливать до normal gate.
Следующий target добавит общий preparation elapsed отдельно от compiler elapsed.

2026-11-16/.204 LATEST: fix706575a native passed: Linux687/8ignored,
Windows708/42ignored (29 files twice), Linux/MSVC Clippy. New coherent Standard
four-EXE set built/queried/verified (19 files twice), committed-journal readonly
CLI regression passed. Full second normal update пока НЕ подтверждён; main06dc802
не менялся. [Полный scope, timings и recovery](analysis/updater-normal-recovery-204-2026-11-16.md).

Старые test worker3736/keeper18052 ФИЗИЧЕСКИ завершены по exact native handles.
Helper Job empty и no-runtime-processes подтверждены. По разрешению пользователя
manual archive-only task599e2ee3 сохранил11 entries/2466files/363752360bytes в
retained-installed-management-204-20261116-706575a/archived-first-normal-and-failed-helper;
paths/IDs/hashes сохранены, cold authority не восстанавливалась. Первый retirement
task3d57f5a2 завершил процессы, но отказал до transfer из-за missing helper;
не повторять его kill, distinct archive-only success подтверждён. Старый worker-state97 сохранён.

Taskc2f2d613 подготовил СВЕЖИЙ runtime-test-204 source706575a (new baseline/state,
known set/journal/config); actual readonly verify-runtime/bootstrap passed,
7 reports twice. Serve ещё НЕ запускался. User получил Win+R command через async:
`conhost.exe K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.local.json serve`.
Подтвердить actual новый worker/source/generation/Job=no и соединение1144.
Test controller158981 остаётся исходным; после намеренной остановки прежнего
worker его status disconnected/reset-peer ожидаем, не перезапускать controller.
Working worker17980/source48/controller4117 не менялись; оставить работать.

Next: genuine normal cycle и следующий normal keeper update с новым copier,
actual committed runtime verify-runtime и task/output/dispatch. Не подменять их
component tests/manual reset. Feature НЕ сливать до этого. GUI/future SDK остаются
отдельно. Observed CPU sample3736=121% одного ядра при лёгкой sampling task;
это pending performance diagnosis, не установленная причина и не чистый idle proof.
Ниже — исторические checkpoint, включая уже остановленные процессы.

2026-11-16/.204 BEFORE MANUAL RESET: первый normal Standard97→7ea committed (670001ms),
но второй normal key normal-204-7ea36f7-to-83ef9b8-v1 FAILED до создания root:
helper Cargo успешно завершился0, processExited/jobEmpty/readersJoined=true,
затем strict image guard отверг hard-linked compiler export (link count2).
Attempt-result Indeterminate, update=null. Current test worker3736/source7ea
и original keeper18052/source97 остаются живыми; working worker17980/source48
не менялся. Не повторять Start, не удалять ledger и не выдавать JSON cleanup
за новую live authority. Старый manager не умеет abort helper-only failure;
после подготовки исправленного пакета потребуется явное test-runtime recovery.

Fix: RuntimeCompilerLease копирует только fixed compiler export в create-only
независимый helper. Source допускает Cargo hard links только как input под cache
lease; Windows read handle запрещает запись/удаление через aliases, ancestor pins
удерживаются до sync/revalidation. Destination и FreshUpdater сохраняют прежние
single-link/image/source проверки. Generic executable guard не ослаблен.
Linux copy regression3/0 и updater-dev687/8ignored passed; Windows native copy
checks ещё обязательны. Cross MSVC Clippy passed; native bytes не подменять.

Stack fix83ef9b8 уже собран как genuine Standard: три actual readonly CLI queries
на SAME populated committed SDK27 journal прошли, DB SHA до/после совпадает.
19 report files сверены дважды; proof root review normal-cli-stack-native-regression-proof.json.
Worker verify-runtime после доставки stack fix ещё не проверен: второй update
не дошёл до replacement. Feature остаётся отдельно от main06dc802.
Последний native failure: shared installed-management-204/normal-cycle-2-83ef9b8/
helper-diagnostic-1; helper process1244, Job WinBridge-managed-helper-8b423ce8-109d-454e-bb9b-0aa1dcb9cff9.

2026-11-16/.204: ПЕРВЫЙ NORMAL STANDARD UPDATE ПОДТВЕРЖДЁН:97d41ab→7ea36f7,
request key normal-204-97d41ab-to-7ea36f7-v1, update8a1e8593-5fe0-49ef-ad87-692deaf2c936,
accepted→committed670001ms. User launch through Windows Run/conhost was actually
outside Job (worker6004/conhost1456/Explorer5492 Job=no). Far9352/20336 remained
in Job before that; no update was accepted there. Original supervisor18052
completed every stage and retired to keeper (writerClosed/authorityReleased true).
New worker3736, generation46e23b83-61e5-4b96-b747-c3769f3e90a0, source7ea36f7,
connected1144/errors null. Original task4a5e47d1 retained exact three output chunks;
new taskbb0d30e0 succeeded after update, proving dispatch is released. Main working
worker48 untouched. No user window needs a restart; test worker now runs headless.

IMPORTANT BUG found by standalone verification: old worker verify-runtime and
updater journal status/supervisor-status/build-status overflow their initial
Windows stack after the full committed graph exists. Both original PE files
reserve1MiB (actual header measured), while native owners already use8MiB.
Management RPC/actual activation worked on their dedicated owner stack. Current
fix gives worker command owner + Tokio pool and updater command owner a bounded
8MiB stack; no linker/global/environment setting or startup-deadline changes.
Linux updater-dev684/8ignored, Linux/MSVC workspace/all-target Clippy and fmt passed.
Native regression still pending; do not merge or claim cold restart ready yet.

Next: build a genuine Standard clean package with stack fix, query its updater
CLI against SAME existing populated SDK27 journal (read-only), then normal SECOND
update from running7ea36f7 through its original keeper. After delivery, actual
runtime worker verify-runtime must pass, then verify both task histories/dispatch.
No second manual cold start needed for this normal keeper route. Preserve current
processes and update-state; do not reset completed first cycle. Raw proof/timings:
root `.winbridge/review-204-2026-11-14/normal-cycle-1-proof.json`,
normal-cycle-1-stage-timings.json. Shared `installed-management-204/normal-cycle-1-7ea36f7/`.
Runtime old query failures are preserved in native-complete-1; management-info there
succeeded. Native stdout/stderr full logs show keeper/coordinator completion.
First passive observer was cancelled ONLY after its own tree termination was
confirmed; updater process never cancelled/restarted. Use IPC client outside
mutable runtime for observation; do not load runtime EXE during replacement.

2026-11-15/.204 resumed: пользователь запустил Standard97d41ab, actual connection
.204:1144 confirmed, generation8c3fe6ff-c74c-4cd6-ab75-7844710a4e09, PID15088.
Management update-info passed; short fixture4a5e47d1-eec1-437a-8f53-09ce31e1225e
succeeded0/3chunks/83bytes. First normal Start key
normal-204-97d41ab-to-7ea36f7-v1 was KNOWN REJECTED before acceptance, operation=null:
external Job. Readonly diagnostic: worker15088→pwsh8512→WindowsTerminal18476 all
Job=yes; proposal directory absent; update-status=null/no error. No supervisor,
compiler/source/runtime effect. Root working worker48 still untouched.

User was asked to Ctrl+C ONLY test worker, then Windows Run (Win+R, not a Terminal
tab): `conhost.exe K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.local.json serve`.
Wait for actual new PID/generation/Job=no/connection before retrying. Do not assume
another PowerShell tab is outside Job; do not relax guards or add breakaway.
Same semantic request/key may only be sent after confirming prior known refusal
and no proposal/root; never replay an unknown outcome. Existing request and receipts:
shared `WinBridge/installed-management-204/normal-cycle-1-7ea36f7/`. Native scripts,
accepted task contexts/outputs and refusal audit: root review directory.

IPC-only observer client copied from pinned Standard97 payload to
`retained-installed-management-204-20261116-97d41ab/ipc-cli-cycle-1/winbridge-worker.exe`.
Hash/pointer in shared observer-client.json; update-status worked from this copy.
Use it for subsequent info/status/Start observations, so a CLI process cannot hold
SEC_IMAGE on the mutable runtime worker path during replacement. It opens no TCP;
actual worker network path remains fixed runtime-test-204/winbridge-worker.exe.

New source prints a cold external-Job warning at normal startup, before any
update attempt. Activated worker is excluded from this diagnostic; actual Start
guard unchanged. Windows worker/all-target Clippy and fmt/diff-check passed; native
warning not yet run. This small change can be the genuine next target after7ea36f7
for a second normal cycle, once the first actual update succeeds. Feature only;
normal Standard A→B and next cycle remain unproved.

2026-11-15/.204: coherent Standard test runtime97d41ab ПОДГОТОВЛЕН и readonly
verified в `K:\_proj-26\winbridge\runtime-test-204`; ещё НЕ запущен, normal update
ещё НЕ проверен. Actual Standard build taskaeeb533e-506f-4ecf-9efe-543133b5f69f
succeeded0: Rust51.434s/Desktop79.632s,4 queried artifacts, final exact-file proof,
12 reports twice. Initial config correctly refused hard-linked rustup shim14;
only our never-started generated config was preserved/moved and corrected to
actual `rustup which cargo` (no hard-link guard relaxation). Final task
4679a05c-4f8f-4f66-ab35-926ce5a8505b succeeded0: journal init + known manifest +
actual verify-runtime (no worker journal/scheduler/authority),6 reports twice.
Working worker48/controller4117 unchanged/leave running; no Windows test windows.

Test controller158981 is live `.204:1144`, instance/node installed-management-test-204;
actual status waiting/no peer/no error. Immutable binary source22365d2; owner/config/
log at root checkout `.winbridge/review-204-2026-11-14/installed-management-controller/`:
`owner-v2.json`, `controller-test.json`, `controller-v2.log`. First startup failed
because new empty temp dir had0755; terminal1 recorded, dir tightened0700 before
this distinct successful process. Do not restart/adopt original controller from
its old owner.json. Ordinary controller4117/.204:1143 remains independent.

NEXT: user must manually start prepared cold Standard worker outside the runner's
unverified external Job. Do not add breakaway/Validation seed or weaken guard.
Simple command (new PowerShell; leave working worker running):
`& 'K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe' --config 'K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.local.json' serve`
Then verify actual connection/Outpost permission before any updater startup grant;
observe same process/run if connection is pending. Run short management CLI via
ordinary installed runner, never a long task on the worker being drained. Capture
live update-info pin, submit once, observe same key. First target7ea36f7 includes
the cache-report fix + actual bind diagnostic (MSVC worker/all-target Clippy passed),
clean archive `sources/installed-management-204-2026-11-15/winbridge-20261116T031407Z-7ea36f7-bfd1e7a0.zip`.
Baseline97 archive `winbridge-20261116T030720Z-97d41ab-0fe19a9f.zip` in same dir.
Original22365d2/aa5b096 archives contain the parser defect: do not use as targets.
Detailed immutable audits/local scripts live in root `.winbridge/review-204-2026-11-14/`;
shared Standard/runtime-final reports: `WinBridge/installed-management-204/20261116-97d41ab{,-runtime-final}`.
Main stays06dc802; feature7ea36f7 NOT merged pending ordinary Standard proof.
Future-schema bridge/GUI full operation/recovery and actual next update are open.

2026-11-15/.204 native Standard preparation выявила важный defect: writer выдавал
compilerCacheDirectory, strict BuildReport parser его отвергал. Все4 EXE собраны
и queried (Rust89.315s/Desktop149.446s), затем final check отказал; runtime-test-204
НЕ изменён, working48 прежний. Parser исправлен, candidate_artifacts7/0 passed;
нужен rebuild нового clean snapshot, не изменение старого report. Management4/0
также прошли повторно. Existing full native proof относится только к22365d2.
Следом Windows compile/rebuild, readonly test runtime assembly, затем ordinary
cold Standard A→B. Для cold positive нужен manual outside-Job start после того,
как готовый пакет действительно проверен. Старый отказ не обходить.

2026-11-15/.204 WIP: ordinary installed management реализован в feature branch
feat/updater-production-coordinator-204: config4 opt-in, отдельный same-user IPC,
CLI update-info/update/update-status/update-abort, create-only request/origin/result
ledger, retained original handle/keeper bootstrap и genuine Standard helper build.
Source capabilities для activation/controller/desktop в этой ветке теперь1;
main06dc802 остаётся прежним. Full Linux1406/19ignored + Rust/UI checks passed;
После review: worker-control45/3 ignored, coordinator8/0 ignored, final Linux
и MSVC all-target Clippy, fmt/diff-check passed.
Windows component gate22365d2:786 passed/43 ignored,71 files twice; отдельная
management group4/0 passed (первый outer helper неверно ожидал5, preserved).
Normal Standard update пока НЕ выполнялся; release НЕ готов. Следом coherent
Standard test package для runtime-test-204. Рабочий worker48/controller4117 оставить. Для cold Standard
positive может понадобиться manual outside-Job start: этот guard не обходить.
[Scope/остатки](analysis/updater-installed-management-204-2026-11-15.md),
[команды](guides/installed-updates.md).

2026-11-15/.204 WIP, НЕ main: feat/updater-production-coordinator-204 теперь
содержит prepare_update_candidate: original supervisor выполняет baseline/source/
build/artifacts/health/support одной операцией и возвращает Prepared перед GUI/
headless disposition/Continue. Exact duplicates и unknown ACK не повторяют эффект;
compiler observation использует frozen v2 projection. Seven control tests и Standard
MSVC/Linux и Validation MSVC all-target Clippy, full local1401 tests/19 ignored
и Rust/UI checks passed. Native control пока pending.
Public install/aggregate capabilities НЕ включены. Ближайший шаг — явный normal
installation/management entry и genuine Standard positive, затем следующий normal
update; не повторять isolated headless gate вместо этой проверки.
[Детали](analysis/updater-production-coordinator-204-2026-11-15.md).

2026-11-15/.204: headless native cutover source d93c055 ПРОВЕРЕН.
Task9bc1ff5f-f08b-4840-91e2-5c6d0b994488 SUCCEEDED/0, raw report passed=true,
SHAa77b1df3,151 files twice,384 native test executions/71 commands. Оба update
цикла, actual connections, queue single effect, original4 Jobs retirement,
2 blocked GUI Jobs и автоматический archive12 прошли. Runtime-test-204 свободен;
рабочий worker48/gen3d78c949 и controller4117 оставить, тестовых окон нет.
Первый outer Python audit завершился ошибкой устаревшего resident-os-peer count;
исходные stderr/report сохранены. SDK27 reader теперь требует2 named peer tests
и1 exact ignored child helper; frozen older defaults неизменны. Readonly повтор
по НЕИЗМЕНЁННОМУ raw dataset прошёл:102+15+10+7 negative audits, fullMain33=true.
Final receipt: main .winbridge/review-204-2026-11-14/headless-second-reviewed-audit-final.json.

Следующий этап — normal parent/management entry и genuine Standard production
positive. Его automatic continuation сохранён отдельно в
feat/updater-production-coordinator-204 (worktree /home/user1/winbridge-production-coordinator-204):
676 updater-dev и1398 full Linux tests, Rust/UI и Standard Linux/MSVC Clippy passed,
но новый control на Windows НЕ исполнялся; public install и advertised execution
contracts остаются off/None. Не выдавать isolated-v13 gate выше за production v19.
[Точный результат и timings](analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204: второй clean full headless Main33 d93c055 RUNNING.
Task9bc1ff5f-f08b-4840-91e2-5c6d0b994488, run20261115-200554-2c264f4c,
aux controller84536/.204:1144; run-info в .winbridge/update-preparation/
main33-204-20261115-200554-2c264f4c/ headless worktree. Наблюдать эту же попытку,
не запускать повторно. Архив source c11b0859/manifest2dc51a13, genuine B/C прежние.
Result pending. Обычный worker48 и controller4117 остаются работать.

2026-11-15/.204: первый full headless Main33 task8d207c36 завершён FAILED/1,
не возобновлять. Raw report12f137f5,88 файлов проверены дважды; установка/замена
не началась. Причина — fixture принимала доставленный reply с error за разрешение
GUI Save. Исправлены чтение application error и сохранение первичной причины;
reader теперь требует полный отказ и неизменность исходного headless reply.
Clippy Linux/MSVC all-target и3 headless/16 graph/3 wiring Python tests passed.
Архив исходного слота taskb438df79 SUCCEEDED/0:12 записей/282486897 bytes,
все FileIDs/bytes сохранены,0 удалений; slot готов для новой обычной reservation.
Следом новый clean full Main33; прежний task не повторять.
WIP автоматического continuation отдельно в /home/user1/winbridge-production-coordinator-204,
feat/updater-production-coordinator-204: НЕ проверен, в main не переносить.

2026-11-15/.204: full headless Main33 source ba8fa53 ЗАПУЩЕН, результат pending.
Original task8d207c36-30b5-4b17-b54c-eaa38f3365bd, run20261115-161111-557e7aee;
не отправлять повторно. Run-info в .winbridge/update-preparation/main33-204-
20261115-161111-557e7aee/ текущего headless worktree; aux controller76777/.204:1144.
Первые native actor6+SQL1 прошли; original physical cutover ещё не подтверждён.
Тот же A archive84d97841, genuine B30f3657/C8ce9dc4, fixed runtime-test-204;
обычный controller4117/.1143 и worker48/gen3d78c949 остаются прежними.

2026-11-15/.204 latest WIP: подготовлен worker19-updater27-headless Main33:
real original-parent PrepareHeadless→blocked actual GUI launches→native replacement,
separate headless archive/reader. MSVC/Linux Clippy,3 new reader/16 graph/3 wiring
и23 actual Windows archive checks passed. Full headless пока НЕ запускался;
public install/Standard positive pending. Source worktree
/home/user1/winbridge-headless-disposition-204, branch feat/updater-headless-disposition-204.
[Scope/proof](analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 latest WIP: headless actor c120dc7 прошёл672 Linux tests,
strict Linux/MSVC Clippy и5 actual Windows actor/SQL checks (report02b7501d).
Follow-up добавляет private PrepareHeadless с exact-request dedup, без GUI Save/Exit,
передачу original guard в v13/v19; Clippy Linux/MSVC и contracts passed. Новый7-test
subset и actual headless cutover пока pending; full/standard production не доказаны.
Main6207252 остаётся проверенным GUI isolated execution, public install off.
[Evidence и следующий native шаг](analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 WIP в feat/updater-headless-disposition-204: headless original
custody подключена к production admission→drain→replacement, пустая/переданная
custody не даёт legacy fallback или GUI Start. Linux/MSVC all-target Clippy passed;
native5 actor/SQL и настоящий headless/standard-production gate ещё pending.
Public install и advertised driver capabilities сохранены. Main6207252 ниже
подтверждает GUI isolated execution, не готовность этого нового headless пути.
[Текущая граница](analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204: original Desktop read cohort→replacement→activation→keeper
проверен реальным Windows-сценарием source969ca77. Оба последовательных workflow,
Save/Exit скрытого GUI в первом цикле,5/5 native moves в каждом, новые реальные
controller sessions, finalization, keeper/bootstrap и сохранность очереди прошли.
377 native tests/69 commands дали exit0. Независимый execution reader подтвердил
102 corruption refusals,15 original-session и10 marker audits; worker17→19
проверен отдельно как cold migration. Linux updater-dev671 tests/8ignored passed.

ВАЖНО: внешний full Main33 report НЕ passed: после исполнения архиватор ошибочно
сравнил K:\... и Rust \\?\K:\... как разные пути. Raw report881e7a47 сохранён
неизменным,141 файлов проверены дважды; original task6ae861d0/run20261115-104327-eb51a503
завершён failed/1. Отдельно исправлены нормализация/20 Windows archive checks и
явный schema27 support reader. Original execution proof восстановлен readonly,
не запуском workflow. Execution audit прошёл; он не меняет failed full report.
Разрешённый архив task8f13cd8f сохранил13 записей/643890222 bytes, все FileID/hash;
исходные4 Jobs и GUI Job пусты, fixed runtime-test-204 содержит только два ownership
файла и свободен для НОВОЙ reservation. Журналы/пути внутри архива не переписаны.

Обычный worker48/gen3d78c949 здоров, idle0, controller4117/.204:1143 работает.
Aux controller60387 завершён, тестовых окон/процессов не осталось. Рабочий worker
оставить запущенным. User permission на все3 test runtime folders сохраняется.

Следующий обязательный шаг — production compatible-drain и явный headless
admission. WIP отдельно в feat/updater-headless-disposition-204 (feecfae/bd7ed68):
original headless gate/config/process/image custody и replacement factory есть,
MSVC Clippy/SQL regression passed; headless actor routing/native proof ещё pending.
GUI automatic reopen отложен: после успешного commit Desktop пока открывают вручную.
Public install остаётся off; isolated v13 proof не означает production v19 readiness.
[Точные evidence, ошибки и время](analysis/updater-desktop-cohort-204-2026-11-14.md).
Следующие датированные записи исторические; не повторять их завершённые tasks.

2026-11-15/.204: GUI Main33 source3b3625e FAILED в test observer после
реальной замены5/5 файлов, до activation. Taska54386d1-d4e3-4bf0-a747-a82d73270361,
run20261115-094035-ef4235d4 terminal;86 verified files, reportSHAab6aef1bd3e11896d37d3b08ef559772e140ebc86cd58aa167655f555373cfab.
GUI Save/Exit, drain, old-worker exit, backup и FilesMoved22 прошли. Observer
ошибочно открывал Desktop DATA под намеренным write/image exclusion и получил32.
Исправление WIP: metadata-only до retirement, actual hashes только после original
finalization verificationPinsRetired; проверены scope/time/command correlation.
Production owner sharing не менять. MSVC Clippy и16 reader tests passed;
следующий короткий native gate --ObserverOnly (2 tests, no GUI/network), затем
полный GUI Main33 заново. Не считать runtime-test-204 свободным: сначала original
Jobs/processes и разрешённый поэлементный архив текущей неудачной попытки.
[Подробности](analysis/updater-desktop-cohort-204-2026-11-14.md).

Исправлен неправильный уровень Desktop gate: реальный lease лежит в update-state,
а EXE и saved state — в runtime. Native6 primitive tests +18 archive checks passed,
report0aef67e1. Public install off; core WIP в feat/updater-desktop-cohort-204.
User2026-11-15 разрешил без повторного согласования перенос/очистку runtime-test,
runtime-test-204 и runtime-test-205; записано в AGENTS.md/main dfde372.
Проверки leases/ownership/actual Job exit остаются обязательными.

Failed runtime предыдущего taskc13bdfb1 перенесён поэлементно, task
bbd0b686-a4fa-410c-8125-2b3d9351b3e2 succeeded0:13 entries/281724776 total bytes,
исходные FileIDs/bytes/hash сохранены. Архив в retained-main33-204-
20261115-041008-c2c74886/runtime-failed-0d973cf9-410f-4e07-a18d-2dee05f6063f;
два постоянных ownership файла оставлены для новой обычной reservation.
Raw archiveSHAeb5c98778d7ce30c98336b0d9e5a2840e36d0610ce26ae6202509826fbb1a7bb.
Working worker48/gen3d78c949 и controller4117 не менялись.
[Подробности, proof и ограничения](analysis/updater-desktop-cohort-204-2026-11-14.md).

2026-11-14/.204: SDK27 Desktop-изменения .205 интегрированы с актуальным main.
Объединённый код:1391 Rust tests/19ignored/143groups, contracts/TS/UI,
Linux+MSVC all-target Clippy и fmt прошли. Исправлен риск несохранённых правок:
ошибка initial Desktop status IPC больше не открывает редактирование после reload;
ошибка видна, подтверждённый Released снимает блокировку, команды не повторяются.
Regression падает на прежнем hook и проходит на новом; включён в full local.
Сохранены main fixes для directory sharing, build identity и save queue.
Native Windows30f3657 full тоже passed: task30d51b23/run20261114-233900-3b721644,
71 verified files; updater604, worker-control36, runtime_files14. Worker48 после
прогона здоров/idle0, generation3d78c949. Public installation не включена.
Следующий шаг — полный Desktop read-cohort→replacement→activation/launch handoff,
WIP отдельно в feat/updater-desktop-cohort-204. Дополнительные fault permutations,
широкий рефакторинг и косметика отложены. Рабочий worker48 не менялся;
контроллер .204 PID4117 запущен. Использовать runtime-test-204, не205.
[Ревью, приоритеты и точные проверки](analysis/updater-review-204-2026-11-14.md).

2026-11-14/.204: review выявил нехватку места между стадиями локального
full runner. Начальных13,622,063,104 bytes хватило для build, но после compile/tests
осталось2,085,097,472;14 preimage/preparation tests корректно отказали ниже6GiB.
Runner теперь проверяет резерв перед КАЖДОЙ следующей стадией, сохраняет
before/after bytes и blockedBefore вместо запуска нового тяжёлого этапа.
Regression suite16/16 passed. Удалены165 старых воспроизводимых Debian test
executables, контроллер/runtime/журналы/отчёты сохранены; свободно22GiB.
SDK27 review и Desktop read-cohort разрабатываются в отдельных ветках;
полная установка updater по-прежнему не заявлена.

2026-11-13/.205: mapping fix882def1 **Windows full passed** (71 files twice,
14 runtime_files tests); исходные mapped-view bytes подтверждают corrected
owner error32 и original cleanup. Два Linux full reports failed на fixtures,
не объявлены passed. Follow-up8ce9dc4 (test/desktop-drain-lost-ack-205) исправляет
только fixture inputs и добавляет потерю ACK-body; сейчас выполняются новые
full gates, native original task04023915. GUI fault пока не исполнен.
[Текущие метаданные и дальнейшие шаги](plans/worker-self-update/desktop-continuation-205-2026-11-13.md).

2026-11-13/.205: после main hotfix продолжается SDK27 в отдельных ветках.
**Actual GUI Save/Exit→drain→abort→reopen прошёл** для963990d:42 files twice,
full component71 files twice; original custody пережила Quiesced, новые GUI
отказали, duplicate drain no-op. Затем isolated SEC_IMAGE experiment выявил,
что старый READ+DELETE owner не исключал уже существующий image mapping.
Исправление882def1 проходит новые full gates; native original task03512fa6
ещё pending, не повторять. Main code остаётся SDK26, GUI replacement/keeper
не объявлены готовыми. Обычные worker48 и controller3896 оставлены работать.
[Точные ветки, proof и текущая попытка](plans/worker-self-update/desktop-continuation-205-2026-11-13.md).

2026-11-13/.205: **исправление Windows directory sharing завершено и проверено**.
Metadata-only handles не блокировали rename/delete. Общий Rust directory pin и
оба C# helper теперь используют FILE_LIST_DIRECTORY|FILE_READ_ATTRIBUTES с
запретом DELETE sharing. Исправлены ancestor/runtime/state/backup pins, архиватор
тестового runtime и compiler source mirror. Результат подтверждён реальными
Windows rename/DELETE проверками; child writes/listing остаются доступны.

SDK26 source5a5c6e4: full Linux1333/18ignored/140groups + contracts/TS/UI,
MSVC all-target Clippy; full Windows31 files twice, report8bb0114b.
Archive935c963: native15 checks passed; compiler87468cd: native3 checks passed.
Combined87468cd: fresh Windows full31 files twice, report228ff995; same709 Rust
inputs as the Linux-validated source. Public install remains disabled.

**Main33 SDK26 passed**: task7d33f6c4-7f05-43ff-bc2b-469fb31b6dcf,
run20261113-202021-691f3af0, fixed runtime-test-205, A87468cd/B935c963/C5a5c6e4.
Both real5/5 replacements, Ready/StateOwned, actual controller connections,
lifetime/finalization/keeper, second-generation bootstrap and queue conservation
passed.144 report files verified twice;102 graph,15 original-session,10 marker
and7 desktop-publication negative audits passed. ReportSHA
0d52c82f47c4a1de7ff6f1d7599983dca5148ba2894adcb13fa4010c2547c113.
Four original Jobs retired;10-entry runtime archive retained, planSHA6b3a7094.
Windows24572514304→17353924608 bytes; Debian7414202368→7408316416.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged. Aux281877
stopped cleanly; ordinary controller3896/.205:1143 stays running. No test windows.
Old204 contexts untouched; no Windows validation directory cleanup or system /
firewall change. Genuine SDK25/26 guards unchanged, no source metadata override.

This closes the directory-sharing review fix, not the entire updater. Production
admission remains false. SDK27 GUI/desktop image exclusion/keeper/launcher work
stays on its separate branches; mandatory headless disposition and original typed
custody handoff still need implementation and genuine compatibility coverage.
[Полный отчёт](plans/worker-self-update/directory-sharing-review-proof-205-2026-11-13.md).

2026-11-13/.205: review fix WIP отдельно от GUI/SDK27:
fix/windows-directory-pin-main-205. Metadata-only Windows directory handles
не обеспечивали заявленный no-delete/rename sharing. Общий directory pin теперь
использует FILE_LIST_DIRECTORY; добавлены реальные Windows регрессии и full
selectors для source_files/runtime_files. Собственный полный прогон этого main-
снимка ещё нужен; ранние результаты SDK27 не подменяют его. Public install off.
[План](plans/worker-self-update/directory-pin-main-205-2026-11-13.md).

2026-11-13/.205: independent renderer save race fix: close синхронно запрещает
новые queue admissions до await всех scopes. Late callback больше не создаёт
запись после snapshot pending saves. Failed scope сохраняется до явной новой
записи той же scope; timeout не отменяет/не повторяет исходную запись.
Это только UI queue fix: IPC companion_close/backend и SDK26 сохранены.
npm run test:desktop-save-queue, TypeScript и build:ui прошли; проверены late
admission, failed scopes, stale release и unknown write без повторного dispatch. GUI receiver/SQL27 эксперименты остаются вне main.

2026-11-13/.205: WIP **Desktop drain ACK-body loss** в отдельной ветке
test/desktop-drain-lost-ack-205. Private actual GUI fixture посылает один original
frame, читает только bounded response header и закрывает body, затем наблюдает
ту же попытку до Quiesced без повторной отправки. Reader связывает byte counts
и exact original parent/server с root/outbox/3 receipts.2 data-only tests и38
negative cases passed; new MSVC/full/native fault validation pending.
Base882def1 mapping fix gates отдельно pending; ничего не объявлено production-ready.
[Scope и исходная попытка](plans/worker-self-update/desktop-drain-lost-ack-205-2026-11-13.md).

2026-11-13/.205: **review found preexisting image-mapping gap**, isolated
native experiment0f0c9ca/taskb152dc6f succeeded0,10 files twice. Existing actual
OwnedDesktopImage READ+DELETE opened while SEC_IMAGE view remained mapped with
file handles closed. WRITE_DATA refused native32; after original Unmap owner
acquired and denied loader. Fix WIP in fix/desktop-mapped-image-custody-205 adds
WRITE_DATA only to typed Desktop exclusion; no byte writes, generic move unchanged.
New regression compares legacy control and actual corrected type. New full gates
pending; no replacement/keeper/install permission enabled.
[Experiment and evidence](plans/worker-self-update/desktop-write-owner-experiment-205-2026-11-13.md).

2026-11-13/.205: **Desktop Exit → drain → abort → reopen native proof passed**
для963990d, отдельная feat/updater-desktop-quiescence-205. Native full task
2162c96a/run20261113-214352-a35cd1a3 succeeded0,71 files twice,
report40ed3cd5e33ad3caf89997a168925120b43acee9d461b82b5e6735fddf27cb67.
Actual GUI task7ad7e605/run20261114-001829-ba69acf8 succeeded0,42 files twice,
report21c78fa0a60ba32208f9b9aa0e7bdbb4d49501925466413c7ee6b9fba7fd30c2.
Оба early drain отказали до SQL/worker mutation; original GUI kernel Exited,
resident process/state/launch/image custody пережила root10→12/Quiesced,
3 original receipts и duplicate no-op проверены. Gate отказал foreground/background;
original abort из Quiesced подтвердил Released/Stopped; reopen восстановил формы.
Local1391/19ignored/143groups+contracts/TS/UI, strict MSVC Clippy passed.
Все owned GUI/worker Jobs retired, обычный worker48/gen24c3972c active0 здоров,
controller3896 продолжает работать. Windows GUI16979894272→16261308416 bytes.
ReplaceRuntime/keeper для Desktop всё ещё закрыты, headless/launcher/SDK
compatibility/public install не завершены. Эксперимент существующего SEC_IMAGE
mapping сохранён отдельно в experiment/desktop-write-owner-205, native ещё pending.
[Proof и ограничения](plans/worker-self-update/desktop-quiescence-205-2026-11-13.md).

2026-11-13/.205: **Desktop Exit → drain custody WIP**, отдельная ветка
feat/updater-desktop-quiescence-205. Ранний drain блокируется до SQL/worker
mutation; исходный driver после физического Exit потребляется в resident
quiescence, сохраняющий process/state/launch/image handles при смене root.
Compatible drain с Desktop пока закрыт. ReplaceRuntime/keeper по-прежнему закрыты.
MSVC strict all-target Clippy и reader regressions passed; full/native GUI pending.
Main ad093c3 имеет завершённый SDK26 directory-sharing hotfix и Main33 proof.
[План и ограничения](plans/worker-self-update/desktop-quiescence-205-2026-11-13.md).

2026-11-13/.205: **b86d6a6 directory pin full gate passed**.
Native task89c55689-b3e4-457c-bc93-692f00be87b1/run20261113-193302-d6d40f8d
succeeded0;71 files verified twice, reportSHA16169a3864cd59f69ba99e790f9b1573e2d79ed10c6aac056e834c0c0f8ae663.
Windows directory5 and runtime move13 tests passed, updater604, publication20,
worker-control36 and every selected component/GUI-link/build check passed.
Metadata-only control allowed rename, corrected pins denied actual DELETE and
rename at each tested ancestor. No GUI/network/install. Ordinary worker48/
gen24c3972c active0 healthy connected unchanged. Windows26066313216→25541279744.
Local1391/19ignored/143groups+contracts/TS/UI passed;
Debian7462670336→7263432704. MSVC all-target platform/updater/worker Clippy passed.
Independent main-baseline core fix5a5c6e4 now has own full task4b8dc8e9/
run20261113-194905-45f6d02f pending. Related C# archive PinDirectory metadata-only
bug fixed separately935c963, native policy/Main33 proof still pending. Main remains
23eb932; no desktop/keeper/launcher handoff or public installation claim.

2026-11-13/.205: review found metadata-only directory handles did not enforce
claimed no-delete/rename sharing. fix/windows-directory-pin-sharing-205 requests
FILE_LIST_DIRECTORY for actual sharing participation in common ancestor/runtime,
shutdown and backup-parent pins. Native regressions and full selector added;
new validation pending, no old proof credited to this fix. Rejected metadata-only
read-transfer prototype remains only on experiment/desktop-metadata-transfer-205.
[Plan](plans/worker-self-update/directory-pin-sharing-205-2026-11-13.md).

2026-11-13/.205: new file-custody primitive WIP in
feat/updater-desktop-move-exclusion-205: OwnedDesktopImage excludes new data/loader
opens and performs the one original-handle rename, with same-handle hashing and
attributes-only name/ID revalidation. Generic read handoff refuses to drop that
exclusion. New real loader/move/rebind tests added to full profile; final checks
pending. Replacement/keeper still blocked; no new runtime/GUI/install claim.
[Plan](plans/worker-self-update/desktop-move-exclusion-205-2026-11-13.md).


2026-11-13/.205: **actual GUI Save/Exit/reopen gate passed for ffdae15**.
Task391a7787-f0f1-47ef-9aa1-cfe1a9b5a92f/run20261113-184502-47aec425
succeeded0.39 public report files verified twice, independent original-chain
verifier passed; reportSHA62710f1811588d8177139284eef765556e60df619e267ae3044526cadda34f06.
Correct-nonce wrong OS parent refused before SQL; actual Unicode command,
delivery, named/raw workflow and preferences queued behind held first save ACK;
visible WaitingFrontend/closed admission and visible actual Saved confirmed.
Separate original-parent Exit reached original kernel Exited +held exclusive
launch gate. Foreground/background launches refused while gate held. Original
abort confirmed Released worker lease and supervisor exit; reopened actual DOM
and scoped state restored; normal quit left worker generation/task count intact.
Original GUI/worker Jobs empty confirmed. Windows27453235200→26747748352 bytes.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged; no test windows
remain. No network/installation/genuine SDK25/26 compatibility claim. Public
install and prepareExitContract remain disabled/null. GUI reload/lost-ACK faults,
mandatory headless disposition, continuous old/new image exclusions through
cutover and typed keeper/launcher custody handoff remain unfinished.


2026-11-13/.205: **ffdae15 full component gate passed**. Native task
494445c0/run20261113-182935-9b22e3b7 succeeded0;67 files verified twice,
reportSHAe61b73c5d023061d47ae454380dbac8573ed4e68e410f161477b7b117516e169.
Frozen archive/profile, role provenance and query effects passed; all selected
tests/builds passed, no GUI/network/install. Local1391/19ignored/143groups plus
contracts/TS/UI passed. Debian7843053568→7842201600; Windows27683356672→27546112000.
Ordinary gen24c3972c active0 healthy unchanged after full. Browser regression
executes the exact included native selection JS and passed separately.
Fresh GUI task391a7787/run20261113-184502-47aec425 is RUNNING; only its future
terminal/native report may establish actual Save/Exit/reopen. Product source
stays exact ffdae15; independently hashed PS harness77ea2a55 is retained in
original request metadata. No component result substitutes for this GUI gate.


2026-11-13/.205: actual GUI f41e58d attempt9768ae93/run20261113-180409-8743ffaa
reached real queues/admission closure/visible backend Saved, then refused exact
form validation: deliveryDrafts was empty. GUI exited1; original abort/Released
worker lease/supervisor Stopped and whole owned root Job cleanup confirmed.
25 failed-report files verified twice, reportSHA058329e55554b720ed1edb879e4e394af5ca69b96f4f03919c15ef3b1dcb4367.
No updater Exit/install/network claim; ordinary worker/controller unchanged.
Read-only byte/Base64 diagnostics confirmed Unicode intact; native state log
showed command/workflow/preferences writes but no delivery handler invocation.
Browser reproduction with full UI and a held save ACK selected a hidden foreign
Mantine option. Scrolling +visible aria-controls-owned list fixed it and produced
the real delivery write. Native test helper now uses the same checked expression
and verifies actual controlled input value before admitting updater Save.
Corrected source in fix/updater-desktop-select-probe-205 still needs full/native
and a fresh GUI scenario. No persistence/root/lease/ownership guard is weakened.


2026-11-13/.205: **f41e58d full component gate passed**: native task
4e695da6/run20261113-174305-1619b70f succeeded0;67 files twice, report
1ad998714db22d780b4ca86ea634ee92ea8445787c82746befcb2c5fc2aa769c.
Local1391/19ignored/143groups+contracts/TS/UI passed. Debian8062955520→8058363904;
Windows30923132928→30452080640. Ordinary gen24c3972c active0 healthy unchanged.
Actual GUI attemptb1b05f15/run20261113-175910-d4a7ec04 failed BEFORE copied
worker/GUI start: mutable Cargo cache image changed after full-gate queries.
Its one failed report verified twice, SHAf87c6c75; no owned GUI/worker launched.
Follow-up fix/updater-desktop-harness-copy-205 copies the stable original full-
gate query images instead. Product baseline/candidate remain exact f41e58d;
independent harness/library delivery is separated from unchanged source inputs,
with executed PS bytes SHA256 recorded in original task metadata and report.
No root/lease/ownership/profile guard is relaxed. New actual GUI proof pending.


2026-11-13/.205: **0cb5082 full component gate passed**, actual GUI not run.
Native9db5ae4e/run20261113-172453-0a2b8d4c succeeded0;67 report files verified
twice, reportSHAf97f723d7d474ab036ec28a8c33e307b501132b45b0830143a5349d60a533b30.
All frozen-profile selections/provenance/query effects passed, including native
GUI fixture link and Tauri builds; no GUI/network/install. Local1391/19ignored/
143groups plus contracts/TS/UI passed. Debian8242884608→8059654144 bytes;
Windows31634829312→31021916160. Ordinary gen24c3972c active0 healthy unchanged.
Pre-GUI review found missing Executable selector and invalid fixture Stop with
outstanding source lease. Follow-up in fix/updater-desktop-native-proof-205 adds
actual selector/readiness, original abort+Released lease teardown, and stricter
independent report lineage checks. This corrected source still needs full/native
and actual GUI execution. Main23eb932 remains unchanged.


2026-11-13/.205: actual GUI save/exit fixture source WIP in separate
feat/updater-desktop-native-205. Real DOM queues/held ACK/wrong parent,
Save→visible Saved→separate Exit→held gate→reopen. Uses real clean candidate
build/helpers without installation/network. New full and actual GUI execution
still pending; previous47c6934 component proof does not cover this source.
[Plan](plans/worker-self-update/desktop-native-205-2026-11-13.md).


2026-11-13/.205: **47c6934 full component gate passed**. Native task
1f5325db-eede-4296-b862-75534d85f2d8/run20261113-113106-74795770 succeeded0;
65 файлов проверены дважды, report SHA256
0b2d9821b3e5e0557841e767fbae2362cf986f1f0c16d6c6c1f90188b24e9868.
Frozen archive/profile, all role provenance and query effects independently checked.
Updater602, worker-control36, desktop core12/file7/coupled3, parent protocol1,
Tauri session2 and all selected tests/builds passed. GUI/network/install false;
prepareExitContract=null. Ordinary worker gen24c3972c active0 unchanged.
Actual GUI scenario is separate WIP in feat/updater-desktop-native-205; this
component proof does not cover its new hooks or real Save/Exit/reopen behavior.


2026-11-13/.205: feat/updater-desktop-driver-205 добавляет original supervisor
Save/Exit driver +physical Exited writer через borrowed kernel/file/gate guard,
отдельный authenticated parent mailbox. No replay/renewal/cold grant; opted-in
ReplaceRuntime/keeper retirement пока блокируются до typed custody transfer.
Protocol1, Linux/MSVC all-target Clippy, TS/UI passed; новый native full и actual
GUI workflow ещё нужны. GUI receiver basea0d40e9 full63 закрыт отдельно; main23eb932
не содержит driver/schema27. [План](plans/worker-self-update/desktop-driver-205-2026-11-13.md).


2026-11-13/.205: **a0d40e9 full Windows component gate passed**:
5946ecc4/run20261113-104327-5ac94e40 succeeded0,63 файлов дважды,
report0e1f6770; updater602/control36/origin8, GUI build и все selectors passed.
Local747eb70 full1390/19ignored/142groups+contracts/TS/UI passed; две последующие
правки Windows-only проверены native. Query prepareExitContract=null,
GUI/network/install false. Ordinary worker48c834c/gen24c3972c active0 healthy.
Далее feat/updater-desktop-driver-205: original kernel/file/gate driver и parent
mailbox source WIP, ещё без native/actual GUI proof. Эти изменения НЕ входят в
validated a0d40e9; main23eb932 содержит только независимый renderer queue fix.


2026-11-13/.205: native9b60caf/21184576 (run20261113-103416-1d30e3fd) прошёл
workspace/Tauri compile +session/protocol/control tests, затем updater lib-test
compile failed: Windows-only native_revalidation потерял parent Serialize import
после DTO move. В тесте добавлен явный импорт, selectors/guards сохранены.
Новый full ещё нужен; предыдущие failures сохранены. Source fix остаётся вне main.


2026-11-13/.205: fix в отдельной `fix/updater-desktop-worker-binding-205`, checkout
`/home/user1/winbridge-desktop-binding-205`, основа747eb70. Его native full
2b9fd94c/run20261113-102752-f237710f failed при initial workspace compile:
E0063, независимый ConfiguredWorkerObservation не заполнил update-control endpoint.
3 failed-report файла дважды проверены, report b5d2b1b1; GUI/install не запускались.
Endpoint теперь выводится из pinned physical worker config/stateDirectory и actual
normal server generation; caller endpoint не принимается. Normal endpoint/instance
сверяются с тем же config. Новый native full ещё не запускался; исправление не
объявлять проверенным по старому51e6c0a. Linux full747eb70 продолжает original run.


2026-11-13/.205: продолжение в `feat/updater-desktop-prepare-auth-205`, checkout
`/home/user1/winbridge-desktop-prepare-auth-205`, основа51e6c0a. Предыдущий full
97ecc0bc закрыт:61 файлов дважды/report c7152356, local1387. Новая ветка добавляет
broker v2 committed-intent inspection, GUI receiver + frontend drainage/status,
независимый startup configured-worker handle и manifest/image pins. Это WIP:
parent route/physical exit writer/cutover/launcher не подключены; support=null.
Protocol1/wire3/origin8 tests после shared DTO переноса прошли; Linux
all-target updater/worker Clippy после переноса passed. Локальные focused проверки завершены;
Windows компиляция нового receiver/GUI и actual GUI workflow ещё не подтверждены.
[План](plans/worker-self-update/desktop-prepare-auth-205-2026-11-13.md).


2026-11-13/.205: новый эксперимент `feat/updater-desktop-prepare-205`, checkout
`/home/user1/winbridge-desktop-prepare-205`, продолжает clean SDK27 `1e9b7c4`.
Предыдущий SDK27 full Windows gate **закрыт**: task616d5d30/run20261113-090838-e19e5043,
57 файлов дважды, updater600/control36; query prepareExitContract=null,
без GUI/network/install. Это не доказательство новых изменений этой ветки.
Новые изменения: recovery/abort до ExitIssued под тем же SQLite writer lock,
оригинальный read handle формы, materialize/flush/deny-write/delete file pin,
общий владелец file pin + store freeze и синхронная renderer save queue.
Обычный quit использует новый объект; updater receiver/auth ещё не подключён.
Linux platform7/core12/renderer queue, TypeScript/build UI и platform/core MSVC
Clippy и coupled custody3 прошли. Desktop MSVC остановлен отсутствующим
Debian llvm-rc до компиляции приложения; дальше нужен actual Windows full.
[Актуальный план и границы](plans/worker-self-update/desktop-prepare-205-2026-11-13.md).


Дата: 2026-11-13, .205. Полная цель — автоматическое обновление worker/desktop
на постоянных путях с понятными уведомлениями, проверками, восстановлением и
ручными действиями только после ошибки. Она **не завершена**, public install off.
[Полный план U0–U4](plans/worker-self-update/README.md),
[архитектурные требования](architecture.md), [UX](ux.md).

## Возобновление .205, 2026-11-12

2026-11-13 latest: SDK27 prototype1e9b7c4 full Windows task616d5d30/
run20261113-090838-e19e5043 PASSED0,57 files twice/frozen profile/effects/provenance.
600 updater/36control/7origin/3book/2Tauri server/allCLI/desktop builds passed.
ReportSHA8d72af92fc185decf2ed95b1a685abd8d65a3e7b796ef9a6b3385d058b75dd6e.
No GUI/network/install; prepareExitContract=null. Ordinary worker48/gen24c… idle0,
errors=null; worker/controller3896 оставить. Frozen context/audit в exit checkout
.winbridge/updater-dev/20261113-090838-e19e5043/accepted-run-info.json и
.winbridge/desktop-exit-205-20261112/schema27-full-native-audit.json.
Local full7d1374/19ignored/141 groups+contracts/TS/UI и Linux/MSVC Clippy passed.
Earlier2cb6c637 failed20min task timeout: cleanup/source48 ProcessTreeEmpty и
readonly9c414250 cache leases/processes=[] подтверждены;46 partial logs verified
separately. Full budget fix main6479cab даёт30min, daily20/startup deadlines прежние.
SDK27/outbox в main не переносился; следующая feat/updater-desktop-prepare-205
от1e9b7c4 содержит UNVALIDATED recovery/freeze-handle WIP дляactual GUI save,
не подтверждённый этим gate. Parent route/save/physical exit/gates/launcher и
настоящая SDK compatibility впереди. Старые ACTIVE ниже — история, не replay.


Common cache fix также в main db26a09: protocol теперь watches workspace env/src.
Это устраняет выбор старого DTO artifact после переключения веток с общим target.
Actual SAME-target main db26a09/schema26/dirty=false →experimental7d3368f/schema27/
dirty=false/compile0 подтверждены; source schema27/outbox в main НЕ переносился.
Prototype current official local full-7d3368f running. FULL Windows task
2cb6c637-2abe-4c91-8f39-671b75bafe42/run20261112-231911-49ad582e RUNNING,
original context в /home/user1/winbridge-desktop-exit-205/.winbridge/updater-dev/
20261112-231911-49ad582e/accepted-run-info.json, observer64035. Не повторять.
Clean source7d3368f, archive WinBridge/sources/desktop-exit-ledger-205-2026-11-12/
winbridge-20261112T231828Z-7d3368f-2177854d.zip,
SHA06fa7fb8befb70ea6e8fd4c802faf09bf7586ad83a0482926f7dc3c74a75f9fb,
manifest4631e7f428d5e001c1dc0c1c53d74c918c49f29840743bf58f822d69a69a8742.
Debian before submit7,554,359,296bytes, fresh Windows6GiB guard/measurement у runner.
No GUI/network/install; worker/controller нужны, desktop не требуется. Обычные
окна можно использовать. Actual GUI/physical exit/launcher/compatibility впереди.


Main8bb16cb: исправлен cached BuildIdentity после Git commit без изменения
рабочих bytes. Script теперь следит за own HEAD/index и shared refs/packed-refs
worktree, не наследует Git parent импортированного generation. Actual Cargo
regression воспроизвёл stale old commit/dirty=true на baseline00c73e1 и подтвердил
new commit/dirty=false на fix; docs-only и pack-refs сохраняют code identity.
Unit/build-script tests, Clippy-Dwarnings и fmt passed. Собранный main query
подтвердил schema26/source8bb16cbd1aeaeef017db605252351b55abbe551d/dirty=false,
standard flavor/public support null. [Ревью и тест](analysis/build-identity-git-watch-205-2026-11-12.md).
Actual controller3896 остаётся на immutable rescue image; installed worker48
не менялся. Дополнительная разрешённая очистка6 unused старых ELF test caches
при отсутствии Cargo освободила1,113,021,192 bytes; free7,832,580,096.
Manifest/completion .winbridge/git-identity-205-20261112/unused-debian-cache-6*.json;
runtime/config/journal/reports/Windows directories не очищались.
SDK27 outbox00c73e1+c3a56e9+d3ce932 остаётся в feat/updater-desktop-exit-205.
Local lib586/5ignored и source transaction47/3ignored passed; первый full остановлен
на6 старых migration fixtures (исправлены), второй full local запущен. Новый
native27/compatibility/GUI exit/launcher ещё не подтверждены; Main33 guards26
не расширялись. Эти experiment commits не слиты в main.



2026-11-13 latest: local full-7d3368f-reserve PASSED1374/19ignored/141 groups,
compiled27/source7d/dirty=false, contracts/typecheck/UI0. Linux all-target
updater+worker Clippy-Dwarnings passed. Native2cb6c637 FAILED20min timeout:
600 updater/control36 passed, full final CLI/desktop incomplete.46 partial files
verified twice. Original task cleanup +readonly9c414250 confirmed cache leases,
no owned processes; можно новый RUN после script fix. Full task budget теперь30min,
daily20min/startup deadlines unchanged. Новый native full ещё не принят.
[Контекст и next](plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).

Local full-7d3368f дошёл до schema27/source7d/dirty=false, но test linker исчерпал
Debian disk (Available0/Bus error). Safe cleanup67 unused old ELF tests freed
9.75GB; no runtime/config/journal/reports/Windows cleanup. Retry SAME code:
local-full-7d3368f-after-cache RUNNING, observer76334, jobs2/testThreads2.
Windows original task2cb6c637 RUNNING, initial/warm build0; не replay.


Latest frozen code7d3368f: SAME-target main26→prototype27 compile/query verified,
оба sourceCommit/dirty=false корректны. Local full-7d3368f running tests/npm.
Official FULL Windows task2cb6c637/run20261112-231911-49ad582e RUNNING,
original accepted context .winbridge/updater-dev/20261112-231911-49ad582e/
accepted-run-info.json в этом checkout, observer64035. Наблюдать SAME task;
не replay и не запускать ещё один Windows Cargo. No GUI/network/install;
worker/controller оставить, desktop не нужен. [Все pins/результаты](plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).


Текущий checkout — feat/updater-desktop-exit-205, отдельный schema27 WIP вне main.
Есть durable GUI outbox/data permits/strict replay и additive SQL migration;
original-opening exact-history projection25→26→27/26→27/27→27 сохранена.
9 новых outbox/data cases +1 history case passed; actual compiled schema27.
Полный updater lib на Debian:586 passed/5 ignored. Full workspace/native/compatibility пока не подтверждены. Дальнейшие старые
schema26 pins ниже относятся к предыдущим component gates, не к этому WIP.
Parent route/actual GUI save+freeze+receipt/physical exit/gates/cutover/launcher
не подключены; prepareExitContract=null. Ledger absence всё ещё legacy flow,
обязательный headless/live-GUI disposition перед BeginDrain впереди.
[Текущий код, проверки, ограничения и следующий шаг](plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).
Broker fix17c4e79 full task56e04042 succeeded0/57 files twice отдельно; reportSHA
790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Ни он, ни прежний Main33 не подтверждают SDK27 или сквозное GUI-обновление.


Experimental `feat/updater-desktop-control-205`: session23a597e full Windows
dffe8fe1/run20261112-212611-d4e9c729 succeeded0,51 files twice; actual Tauri test
server2/contract1/wire1 и baseline groups прошли. Original admission84823af daily
9c47995a тоже passed21 files/6 origin cases. Эти проверки не доказывают positive
installed admission/save/exit. Review нашёл source-only bug: source manifest hash
ошибочно сравнивался с runtime manifest hash. Current исправление использует
validated RuntimeBaseline +original loaded runtime pins; новый тест допускает
разные source/runtime hashes и отклоняет8 mutations.
Новый broker actor подключён только при attached runtime guard, держит original
reservation/handles до explicit Retire, lost ACK Observe не создаёт попытку,
configured normal worker/actual broker peer проверяются. Counter включает callbacks
и live scopes до освобождения Worker/file handles. Parent forwarding/GUI exit и
новый durable intent/receipt ещё не подключены; prepareExitContract=null.
10 Linux origin/book tests, Linux+MSVC all-target worker Clippy, protocol/wire
checks и24 Python checks passed. Native daily b6bcdf47 failed1: обе новые cases
дошли до cleanup и вызвали Fixture::stop с supervisor=None. Локальный cleanup
исправлен без удаления assertions; нужен новый full. Failed11 files twice,
report1b2696d2. Отдельный data-model WIP4385608 в feat/updater-desktop-exit-205
ещё unvalidated/schema26; migration27 и wiring не реализованы. [Точные pins/план](plans/worker-self-update/desktop-control-205-2026-11-12.md).

Main обновлён через `git pull --ff-only` до a304b7b. Старый WIP5141622 сохранён
в `feat/keeper-discovery-205`; дальнейшие fencing/closing уже вошли в main.
Controller.205 запущен PID3896 на192.168.44.205:1143 из сохранённого immutable
`.winbridge/controller-rescue-205-20261106-8403/winbridge-controller`, SHA256
2e45d77175b12d04ed192bb6ba73cd876a476aa0c5903094fa62a5c1325543b4,
с прежним `.winbridge/controller-snapshot.local.json`. Конфигурация не менялась.
Worker PID3600/source48c834c/generation24c3972c-a544-488d-96a0-f5c52e94f1d0
connected to.205/idle0/errors=null. Пользователь перезапустил worker.

Последний task96b97604-f3d6-4a97-8bd4-8d491681341b теперь **interrupted**:
Worker stopping; managed process tree terminated. Exit code неизвестен, итогового
report.ready/полного proof нет. Output завершился в replacement второго поколения,
на MovingFiles4/5. Это НЕ успешная проверка automatic publication. Не повторять
старый task и не реконструировать live custody из его SQLite.
Readonly Windows inspection29436c80 succeeded0: только обычный worker, Cargo/
updater/desktop/fixture процессов нет,46GB свободно. В runtime-test-204 остались
partial runtime, update/update-state/config/activation marker; lease доступна.
Каталог НЕ очищен/не архивирован и НЕ считается готовым к reuse. Ни отсутствие
процессов, ни закрытие outer Job не заменяет прежний normal closing proof.

U3 прошёл ревью в review/updater-desktop-205-20261112/worktree
`/home/user1/winbridge-u3-review-205`: current main объединён с origin/
feat/updater-desktop-background-203. Ревью подтвердило
регрессию: пустой восстановленный journal возвращал None, оставляя в desktop
старый WorkerConfirmed. Фикс очищает только generated presentation под publisher
lock, с отказом links/directories. Runtime fix `7ffa1bf`: full local1332,
Linux/MSVC all-target Clippy и full Windows task9e48b15c/run20261112-103653-0b382405
passed (20 journal cases,27 files twice). Native UI taskf4bc4874/
run20261112-060016-fad41693 passed;24 files twice, cleanupErrors=[], worker survives.
Дополнительный тест подтвердил существующий future/foreign-schema refusal:
проверка выполняется внутри installation_info, исправление схемы не требовалось.
Новый independent Main33 task0f63baba-6260-4977-b910-59eb3c40b641,
run20261112-111915-a970e29c, observer99493, auxiliary controller24596/.205:1144
**закрыт успешно**. A11fb2cd/Bd01b6d6/C7ffa1bf, explicit full schema26,
отдельный `--network-slot debian-205`, fixed runtime-test-205. Old204 сохранён.
Original run-info в review `.winbridge/update-preparation/`
`main33-204-20261112-111915-a970e29c/run-info.json`: legacy namespace204 не меняет
declared/actual path205. Не повторять argv. Windows task succeeded0; первый host
observer вышел1 только на legacy .204 constant в finalization reader. Исправление
d07f661 передаёт explicit declaration через оба графа; default .204 не изменён,
другие mode/schema/host/path отклоняются. Readonly audit-v2 прошёл без Windows
replay:144 files twice,102 Main33 mutations,15 original-session,10 marker и7
desktop publication mutations. C root7cfd72e2/finalization2 совпал с actual
archived desktop-status, SHAaa5a8727….4 Jobs retired, архив10 entries; ordinary
worker source48/gen24c… не изменён. Report SHA
f0738e88799044661337fc9921eaedd31a4f3ddda7999ac812713769f9cf7605.
Windows available39,808,675,840→31,880,974,336 bytes. Auxiliary24596 остановлен,
observer99493 закрыт. Controller3896/worker обычного runtime оставить работать.
Исторический interrupted .203 run и его old204 partial runtime НЕ изменялись.
Проверенная часть: background UI, bounded projection и original-owner publication.
Actual save/exit/launch integration, notification delivery и public install ещё впереди.

`scripts/observe-updater-run-native.py` позволяет читать ту же accepted task после
обрыва сессии: request SHA/context + exact submission binding, только info/task/
output. Generation mismatch отображается явно, authority не приобретается,
validationPassed=null. Не завершает auxiliary controller и не заменяет verifier.
[Ревью, все source pins и контексты](analysis/updater-u3-review-205-2026-11-12.md).

Следующая разработка изолирована в `feat/updater-desktop-gate-205`, checkout
`/home/user1/winbridge-desktop-gate-205`. Presence/exclusive lease sourcece295a6
прошёл full Windows6bbc51b9/run20261112-121902-b8dfb1ce,5 native cases/29 files twice.
Выявлена отдельная граница: cooperative lease не мешает загрузке EXE до main.
Native owned suspended-process probe0108ec1e доказал READ exclusion с разрешённым
rename: CreateProcess true/false/false/true, errors0/32/32/0; оба original Jobs retired.
Rust Windows adapter source204c607 затем прошёл full taskf79a1b65/
run20261112-164623-d3da334a:586 updater,20 journal,5 leases,3 image exclusion,
34 control и остальные selected groups.31 files twice, reportSHA
13b118ac90cdf8a98d51b73147a7b802e2ac335d5c08d08800dc3cbdbc0c86a0.
Windows available31,326,683,136→30,967,726,080 bytes, no UI/network/install.
[Доказательства и ограничения](analysis/desktop-image-exclusion-205-2026-11-12.md).

Prototype89e5965 подключает early desktop registration до config/state/WebView и
in-process freeze после frontend save, удерживаемый до actual process exit.
Deadline native handler проверяется после blocking save/flush, explicit close
without saving остаётся отдельным user recovery.11 core tests/4 desktop tests,
Linux desktop/core и MSVC core Clippy, UI/typecheck/scaffold431 прошли.
MSVC desktop cross-check ограничен отсутствием llvm-rc; actual Windows build/UI
подтверждены затем на c3b0336 ниже.
Frozen89 full02889d73/run20261112-170211-74739bff **failed1** на image guard
acquisition code32 после baseline PID6132/Job retirement.13 files twice, SHA
63ac921b183a977361af0c21317e2a13f47769e18546fe9d98be129edd5cddfe;
новые desktop state/startup группы ещё не выполнялись, native UI не отправлялся.
Readonly inspection4b5df213 подтвердил saved original exit/empty Job и исчезновение
sharing conflict того же image/hash; только ordinary worker3600. Причина чужого
read handle/section teardown не установлена. Original context/retained files
сохранены, baseline не перезапускался.

Test fixc3b0336 до10s наблюдает same image identity/hash на code32 и сохраняет
trace каждого результата; production acquire не меняется и занятому файлу
отказывает. Новый четвёртый Windows test удерживает read handle до sharing failure.
Full3a5e31b7/run20261112-171816-3dbd7f14, sourcec3b0336, **закрыт succeeded0**.
35 files twice/exact frozen profile;4 image/5 lease/11 state/3 desktop startup,
586 updater/20 journal/34 control и остальные selected groups passed.
ReportSHAf562ff1b0fe820e7094ce4e958636cdf722fe05a2f9ee08c380289953c5dd443;
Windows available30,617,653,248→27,334,123,520 bytes. Observer55729 closed0.
Native UI SAME c3b archivefb6b07c4… task2fab1a7b-751f-4384-a855-e44c6951bf2c,
run20261112-123756-e4c21968, **succeeded0**, observer67018 closed0.24 files twice,
reader verify; reportSHA352c6f9ddb79b541500ac1172024e64444cd97cc8159d793bf1a175d20782659.
Initial/restart, timeout/late-save recovery, titlebar hide, normal save/quit,
duplicate/background actual native windows и offline corruption/recovery прошли.
Все5 captured processes retired; cleanupErrors=[], independent worker survives.
Ordinary source48/gen24c… healthy connected/idle0 после завершения; controller3896
остаётся. Test windows закрыты; old204 и old failed89 contexts сохранены.
Это подтверждает hook ранней регистрации и обычный frontend save/quit с freeze,
ещё не external updater control или replacement. Коды остаются в prototype.

Readonly DesktopLifecycleSupport query теперь source551b648 в отдельной
feat/updater-desktop-support-205, `/home/user1/winbridge-desktop-support-205`.
3 lib +2 CLI Linux tests, actual copied/debug-stripped desktop stateless query
с invalid config/state traps и exact image/original probe process прошли.
Linux/MSVC updater lib Clippy, generated Rust→TS/typecheck/UI и20 Python tests
passed. Windows parser/snapshot6a7d5df4 прошёл на7 inert files и отверг созданный
update-state/lease. Это ещё не actual Windows query. prepareExitContract=null;
старому desktop без marker новый flag не посылается. ArtifactQuery1 не менялся.
Query551b648 full e04471ca/run20261112-175258-b5912126 **закрыт succeeded0**,
observer69408 closed0.39 files twice,589 updater +2 new CLI и прежние full groups;
actual Windows support/descriptor/original probe PID10516 и7 unchanged query
files/3 invalid config traps проверены. ReportSHA
4b3aedd5c69a2d75713741c253f3c15f1b97221268e3f0136fe83ed9f170c04f.
Windows26,813,018,112→26,293,956,608 bytes. Legacy actual c3b PE probebf7af7e3
тоже passed: marker absent/null/empty process trace, old directory unchanged,
helper frozen551 и legacy frozen c3b copies SHA сверены; Cargo cache не источник.
Windows latest26,297,638,912. Никаких новых GUI/network/install effects.

Разработка изолирована в feat/updater-desktop-control-205,
`/home/user1/winbridge-desktop-control-205`. Sourcecf877d8 full Windows
b5df7c0b/run20261112-183613-15b46a93 **succeeded0**:43 files verified twice;
2 distinct-process pipe tests +1 original process-handle name test passed.
Full589 updater/20 journal/5 lease/4 image/11 state/3 startup/34 control/
8 abort/3 opening/4 runtime startup/6 bootstrap/3 fixture/2 query CLI passed;
35+7 deliberate ignored. ReportSHA
ce37b43fbe4d76df4fbe14033137462caabf984593d0531b6530be845585fbff.
Query PID3988/birth134389831493875369, launchLease1/prepareExit=null;
7 image/config trap entries unchanged. Windows26,204,057,600→25,846,960,128 bytes.
Full original accepted context и independent audit сохранены в control checkout;
observer73987 завершён. No GUI/network/install, ordinary worker/controller работают.

Следующий code84823af: original updater admission, trusted Rust only. Actual
local stream → original supervisor handle/current registration/loaded runtime/
config pins/exact active root+revision, max30s wall+monotonic deadline; первая
ошибка необратимо отзывает объект, concurrent checks serialized. Это ещё НЕ
broker endpoint/desktop grant/UUID dedup registry/intent/receipt.6 Linux tests,
MSVC all-target worker Clippy-Dwarnings,22 Python profile/reader checks passed.
Original admission84823af daily Windows task9c47995a/run20261112-210809-
4b494230 **succeeded0**.21 files twice/frozen profile, reportSHA
577d82440276ef032477bef294991b57350e690420d7ef23aaea8614da07dd28;
589 updater/34 control/6 origin/8 abort/3 opening/4 startup/6 bootstrap/3 fixture/
2 query CLI passed,35+7 ignored. Windows26,048,466,944→25,666,473,984 bytes.
No GUI/network/install, ordinary worker/controller оставлены работать.

Новый code23a597e в той же experimental ветке: dedicated readonly primary Tauri
session endpoint по actual runtime identity, compiled descriptor/current process
и random challenge. Stateless query не открывает endpoint. Original updater
admission связывается с actual OS pipe server/PinnedProcess и known desktop file
pins. Missing endpoint не считается exit. Broker/dedup/exit ledger ещё нет.
Linux protocol1/wire2/binding1, MSVC all-target worker/updater/transport Clippy,
23 Python tests, Rust→TS/typecheck/build UI/scaffold433 passed. Desktop MSVC
cross-check здесь остановился до Rust на отсутствующем llvm-rc; resources не
обходились. Native full должен проверить Tauri модуль настоящим Windows compiler.

Session23a597e **full Windows** taskdffe8fe1/run20261112-212611-d4e9c729
закрыт succeeded0.51 files twice/frozen profile, reportSHA
5d0b8272f582dfeaba450ec0d5a986315df82ee78208e7370cffdfd7bb31bef1;
actual Tauri test server2/contract1/wire1, updater590, origin6 и baseline groups
passed. Windows25,573,400,576→24,371,412,992 bytes; queryPID20292,7 entries
unchanged, prepareExitContract=null. No GUI/network/install. Tauri module реально
собран/исполнен на Windows; локальный llvm-rc больше не оставляет compile gap для
этого frozen source. Audit в control `.winbridge/desktop-control-205-20261112/`
`live-session-native-audit.json`. Ordinary worker/controller оставлены работать.

Review новой admission обнаружил важный source-only bug: loaded runtime manifest
SHA сравнивался с request.expected.baselineManifestSha256, который относится к
SOURCE snapshot. Верный installed runtime мог отказать. Current290f9bc использует
validated RuntimeBaseline receipt, exact owner/launch/request/config и original
physical runtime/worker pins; source и runtime hashes разделены. Новый metadata
regression допускает различающиеся hashes и отвергает8 mutations. Старые шесть
origin cases не доказывали positive installed admission. Main runtime bug не
вносился: весь этот prototype остаётся в feat/updater-desktop-control-205.

Code290f9bc: отдельный reservation broker ONLY for attached runtime guard,
immutable request/deadline, original requester/desktop handles, busy/lost ACK
Observe (не создаёт), configured normal worker Info/OS peer +broker same original
process; counter учитывает callback и live scope до фактического release ссылок.
Explicit Retire не отправляет GUI-команды и не воскрешает старый ID. Parent
forwarding/PrepareExit handler/durable ledger ещё отсутствуют; metadata не право
выхода.10 Linux origin+book, Linux/MSVC all-target Clippy/protocol/wire/24 Python/
TS/UI/scaffold433 passed.2 new Windows refusal/close cases пока compiled.

Daily b6bcdf47/run20261112-220123-545130ae failed1: обе новые native cases
дошли до cleanup fixtures без supervisor и вызвали None.unwrap. Failed11 files
проверены дважды; assertions не удалены, общий launched-fixture cleanup сохранён.
Fix17c4e79 прошёл новый **full Windows** task56e04042-3545-4cfb-91e5-51ece580a48d,
run20261112-222600-2aeefe86 succeeded0. Independent57 files twice/exact frozen
profile/provenance/query effects passed; reportSHA
790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Updater590/35ignored,control36/7ignored,origin7,broker-book3,оба contract/wire по1,
actual Tauri session2 и прежние groups passed. Clean source17c4e797bf302945f2566df1b38920e0933c63e1,
archive WinBridge/sources/desktop-broker-cleanup-205-2026-11-12/
winbridge-20261112T222510Z-17c4e79-2be09327.zip,
SHA38a62319084e80b5f4f3a715bf8d300d637c7496e699a1b3353d0032f2162697,
manifest50fe5e156187e5d58440554e813a15aca9cd31484493c55f7c0589931e18c349.
Original context/audit в control checkout: .winbridge/updater-dev/
20261112-222600-2aeefe86/accepted-run-info.json и
.winbridge/desktop-control-205-20261112/broker-fixed-native-audit.json.
Windows23,522,115,584→23,248,748,544 bytes; Debian before7,431,528,448.
No GUI/network/install; queryPID18272/birth134389969706021270,imageSHA
73b8c4985770b2c29e87e91d7c10525476d93125f8592640c6f8b3ad74f6c38b,
prepareExitContract=null,7 traps unchanged. Ordinary worker48/gen24c… active0,
connected to.205/errors=null; worker/controller оставить работать. Test окон нет.
Новая feat/updater-desktop-exit-205/checkout winbridge-desktop-exit-205 содержит
UNVALIDATED schema27/model/SQL WIP; этот native gate её не подтверждает. Main
runtime/schema не менялись; prototype code не слит.
Следующее: actual supervisor route +durable intent/receipt с отдельной schema/
migration, затем UI save/exit/physical gate/launcher. SDK25 no-SQL foundation не
менять на SQL fallback. Полный план в control branch
`docs/plans/worker-self-update/desktop-control-205-2026-11-12.md`.

Это ещё не authenticated updater→desktop request, saved receipt/actual original
process-exit proof и old/new image exclusions в replacement. Public install off;
prototype не сливать как готовый U3. План только в экспериментальной ветке:
`docs/plans/worker-self-update/desktop-quiescence-plan-205-2026-11-12.md`.
Debian после desktop test опустился ниже6GiB; после остановки Rust builds очищены
33 старых unused test executables, сохранены latest/today/hardlinks/active inodes.
Свободно8,627,400,704 bytes; exact cleanup manifest/completion в prototype
`.winbridge/desktop-image-gate-205-20261112/`. Runtime/reports/Windows не удалялись.

## Рабочие деревья и граница SQL

После native Main33 выявлен тихий участок second workflow: от lifetime до keeper
не было отдельных progress markers. Семь стадий теперь показывают start/complete,
public update ID и monotonic elapsedMs; panic не печатает complete. Изменение
только test harness, source frozen успешного Main33 не подменяется. Explicit
MSVC Clippy `--test update_shutdown`/validation и fmt passed; новое логирование
ещё не исполнялось на Windows. Исходная ветка `fix/main33-stage-visibility-205`.


| Назначение | Ветка / каталог | Состояние |
| --- | --- | --- |
| Main27 | main, /home/user1/winbridge | источник runtime SQL27; Desktop Save/Exit/drain интегрированы, replacement/launcher ещё закрыты |
| Pre-SQL producer/client | feat/update-pre-sql-cleanup-203, /home/user1/winbridge-pre-sql-203 | f137467 query3 закреплён в Windows run. 7d5df66 удерживает попытку Attest |
| SDK25 no-SQL/admitted proof | feat/original-session-admitted-203, /home/user1/winbridge-admitted-203 | docs8e02810, code dfc214f, обе старые native проверки пройдены |
| SDK25 pre-SQL gate | feat/original-session-pre-sql-203, /home/user1/winbridge-presql-sdk25-203 | owner5 пройден на 8b07ddc. owner7 пройден на ef64661 и атомарных маркерах из d4342c6 |

**Не сливать SQL25 foundation в main26.** SDK25 проверяет future DB только raw
read-only проекцией после actual owned exit; не создаёт SDK26 journal/owner.
Нельзя восстанавливать live custody из архивного prefix/SQLite, менять5→7 на2→4,
подменять build/source pins или считать успешную компиляцию native исполнением.

## Что действительно проверено

| Сценарий | Авторитетное подтверждение |
| --- | --- |
| genuine A→B→C/keeper5, V1 no-SQL → SAME V2 schema25→26/claim5→7 | taskb2d3b220/run20261110-151654-f05d5db7:193 files twice,13+25 mutations |
| V1 реальный root/owner7/abort before Source → SAME V2 claim7→8/no admission | taskc803794e/run20261110-182414-6cb2d99f:194 files twice,28+25 mutations,346 prerequisites+native |
| Четыре actual Jobs/архив/старые roots/tasks/output | оба случая passed; no new activation permit/cold grant; installed unchanged |
| Новый helper f137467, genuine owner5: V1 no-SQL → V2 abort до SQL в той же session | task d1f2c778 / run 20261110-234845-05e91198: exit 0, schema25/owner5, 196 files twice, 20+25 mutations, 4 Jobs retired |
| Opening regression f137467: V1 no-SQL → SAME V2 opening/claim | task d225d884 / run 20261111-043951-446115f4: exit0, schema26/owner7, 193 files twice, 13+25 mutations, 4 Jobs retired |
| Новый helper f137467, admitted owner7: V1 admitted → V2 abort до SQL | task 554c600d / run 20261111-004257-b61505b2: exit 0, schema26/owner7, 197 files twice, 35+25 mutations, 4 Jobs retired |

[Доказательство5→7](plans/worker-self-update/original-parent5-verified-203-2026-11-10.md),
[доказательство7→8 и точные pins](plans/worker-self-update/original-admitted-verified-203-2026-11-10.md).
Первые два сценария использовали immutable release helper26 f81/SHAacd45952… .
Новые сценарии использовали helper f137467. Owner5 сохранил SQL25, owner7 сохранил SQL26.
Завершённые task не повторять при ошибке локального reader.

## Ревью изменений .204 и .205

`git pull --ff-only` подтвердил актуальность main. Консоль .204 от 2026-11-09
заканчивается подготовкой resident hook. В main helper `d835115` по-прежнему
требует validation flavor и SDK26. Захват authorization frame `887f25f`
удерживает исходный stream без grant и блокирует обычную авторизацию этого
запуска. `f81b045` ограничивает чтение V1 оставшимся временем startup и
проверяет actual peer до чтения. SDK25 backport `9925667` из .204 оставлен
проверочной ветке.

Проверены изменения .205 в связке `799b877`, `27b5495` и `8d566c2`.
Worker confirmation остаётся отдельным фактом. SQL cleanup сверяет
исходную запись и допустимый терминальный переход, а keeper closing
подтверждает физическое завершение. Ветка .205 с промежуточным `5141622`
не нужна для продолжения main: дальнейшие fencing и closing уже вошли
в main. В тестовом `handoff_sql_fixture_for_epoch` найдено использование новой
SQLite connection после VACUUM без включения foreign keys. Debian системная
SQLite по умолчанию отключает их, поэтому тест внедрённого сбоя COMMIT
ошибочно проходил запись. Fixture теперь явно задаёт foreign_keys и
synchronous как production writer и проверяет включение FK. Это не изменение
схемы или рабочего подключения. После исправления прошли все 34 Handoff/abort
модели, включая отказ COMMIT и сохранение той же попытки после сбоя.
Подтверждение готовности ограничено описанными здесь Windows сценариями.

## Новый pre-SQL источник: готовность и ограничения

[Подробный source review и поэтапные проверки](plans/worker-self-update/pre-sql-cleanup-203-2026-11-10.md).
Реализованы отдельные строгие DTO, producer/client FSM с первым nonce/result,
early actual receiver, zero-SQL guard, opaque actual-worker grant, readonly own
journal confirmation без active lease и keeper observer после child exit/lost ACK.
Общие physical/Active checks выделены независимо от cleanup families. Исправлена
потеря attested creator при поздней entry-pin ошибке.15 worker bridge +10 updater
models и Windows-target Clippy passed. Native owner5 подтверждён на f137467.

Новый stateless --pre-sql-cleanup-support/query3 имеет отдельные DTO/marker/inspect,
связан с pinned image/descriptor/actual probe process. Старые query1/query2 и
fixture-scope неизменны. Normal updater всегда возвращает unsupported(None),
explicit validation fixture —Some(2). Положительный ответ требует validation и
schema>=26; SDK20/25 может честно вернуть None. Наличие query/marker не authority.
Проверены12 models,11 actual Linux CLI/fixture checks, затем final2 compatibility
checks, MSVC updater/worker Clippy, generated TS/schema. Windows discovery нового
image прошёл. Сквозные owner5 и owner7 прошли.

## Текущий Windows прогон и продолжение

[Точные inputs, SHA и пути проверки](plans/worker-self-update/pre-sql-native-preparation-203-2026-11-10.md).
SDK25 consumer/driver/parent и PS/Python runner/reader проверены на Debian и
MSVC Clippy. 81 защищённый файл SDK25 сохранился. Прежние native отчёты прошли
повторный аудит. Windows собрала helper f137467 и подтвердила query3/contract2.
Owner5 task `d1f2c778-b7d0-4dc5-87d7-5aa23c2d5d19`, run
`20261110-234845-05e91198` завершён с кодом 0. Независимый аудит
подтвердил SQL25/owner5, два прежних root, 4 Jobs, архив и сохранность
истории. V2 закрылась без авторизации и открытия SQL. Не повторять.

`d4342c6` устраняет гонку между созданием маркера и записью его содержимого.
`7d5df66` удерживает исходный запрос Attest, физические дескрипторы и первый
ответ keeper. Истёкший startup допускает наблюдение и отмену по прежнему scope.
Прошли 48 Linux reentry checks и MSVC Clippy. Native проверка `7d5df66`
потребует другого helper. Текущий owner7 проверяет атомарные маркеры.

Owner7 task `554c600d-e5e4-4287-bc1b-8dba8057fc33`, run
`20261111-004257-b61505b2` завершился 0. Независимый аудит подтвердил
SQL26/owner7, прежние roots/tasks/output и один V1 failed root. Четыре Jobs
освобождены, архив содержит 11 записей. Runner72703/aux72705 завершены.
Рабочий worker healthy/idle0, build/generation прежние.

1. Opening regression f137467 завершён: task
   `d225d884-4377-44a5-867f-09d70a47f2b2`, run
   `20261111-043951-446115f4`. SQL26/owner7, два прежних root и четыре
   задачи/output сохранены. 193 файла сверены дважды, 13+25 mutations,
   четыре Jobs освобождены, archive11. Runner74560/aux74562 завершены.
   Не повторять этот завершённый сценарий.
2. Для lost Attest/expiry собрать helper из `7d5df66`.
3. Проверить lost ACK, expiry, partial endpoints, late entry-pin и sibling/config
   faults. Далее initial pre-attestation retention, SQL-attempted no-owner-write,
   committed V2 abort/Handoff, succession, providers и полный U2–U4 с уведомлениями.

## U3: desktop и автоматическая публикация результата

Ветка `feat/updater-desktop-background-203`, каталог
`/home/user1/winbridge-desktop-background-203`, source `ccf1141`, native package `11fb2cd`.
Эксперимент пока не слит в main. Коммиты72ad147/6d642d6/a1041d2 добавляют
`--background`, readonly journal query и фиксированный bounded
`runtime/update-state/desktop-status.json`. Desktop читает исторический
результат без подключения worker, показывает панель и tray tooltip.
`10d1980` публикует терминальный результат **из той же connection исходного
journal owner**, перед его закрытием. При ошибке сохраняется тот же retirement
object, counters/authority не меняются. 17 abort/reentry моделей,17 journal/CLI
тестов и MSVC Clippy прошли. Actual automatic callback пока не проверен.

Native UI harness `d01b6d6` сохраняет старые modes и проверяет offline
React DOM, ошибку/очистку/восстановление файла. Первый run `9b3116e0`,
`20261111-002419-e394eb6f`, остановился до окон: fixture не был собран
перед platform tests. `b873959` исправил порядок пяти групп и добавил
проверенное reuse compiler cache с новым source/state/report.

Повтор `ec8916ed`, run `20261111-003818-9ebbc48e`, прошёл все пять Cargo
групп и обе initial/restart UI phases, но остановился на ложном условии
`MainWindowHandle == 0`: Windows возвращает служебное single-instance окно.
Native диагностика142bf4a7 и ceb24bcd подтвердила скрытое Tauri окно и две
framework helper области0×0. Все owned процессы завершены; рабочий worker
не изменён. `11fb2cd` сохраняет actual Win32 windows двух наблюдений того же
PID и проверяет скрытое Tauri, пустые helper области, build/source и отсутствие
focus/popup. Independent Python proof4 tests с подменами и cache12 passed.
Exact PowerShell helper выполнен на Windows без новой сборки.

**UI gate завершён успешно**, task `b0c8915b-de2e-490c-885e-8e1c24cb61d6`,
run `20261111-005205-9c4a4e64`, exit0. Пять Cargo групп и initial/restart,
cold background, offline React DOM/error/recovery/quit прошли. Все пять owned
процессов завершены. Reader `ccf1141` исправил только сравнение завершающих
нулей в дробях UTC process timestamps после PowerShell JSON roundtrip.
Независимо24 файла сверены дважды, совпали PID/build/window samples/cache
receipt; installed worker тот же healthy/idle. Нового Windows запуска для
этого reader fix не было. Report SHA
`718c538f5cfea7f5c25926b7927bbea0599a65a2fe5fe2a6c776698c9f7f2ef4`.
Main audit `.winbridge/review-2026-11-09/desktop-window-retry-independent-audit-203.json`.
UI task не повторять. Тестовые окна можно закрыть, рабочий worker оставить.
Это presentation fixture, не завершённый updater и не actual auto publication.

Clean ZIP `WinBridge/sources/desktop-background-203/winbridge-20261111T055118Z-11fb2cd-871f3abc.zip`:
SHA `cb8fa16dca05f28bc3a3c60148c1e1494699b5216f3b0bfe926c227f3f6f5849`,
manifest `ed0affe3d5191f3a23d49c7605edd127e69eb455f8aa66fdecf439a2b210a3bb`.
1128 файлов сверены с raw ZIP. Reuse chain проверена до compiler owner
`20261111-002419-e394eb6f`; Windows проверяет exclusive lease. Test pass
из прежнего run не наследуется. Подробности в U3 документе
`docs/plans/worker-self-update/desktop-native-window-review-203-2026-11-11.md`.

## Следующий этап: real original-owner publication

`de9ae4f` в U3 вводит **явный** Main33 `worker19-updater26`. Legacy25
остался прежним,81 protected SDK25 files не меняются. Profile/schema каждого
из трёх ZIP сверяются до build; model counts не подменяются skipped tests.
Проверены39 Python tests, полный synthetic25/26 graph и MSVC Clippy.
Native execution source stage этим не подтверждён.

UI terminal/retirement подтверждены. Fresh preflight `ccdeb3b9` проверил
8741113856 bytes Windows free, только installed15084, свободный stable слот,
три pinned source ZIP и retained worker17. Debian43GiB free.
Запущен real A→B→C:
A текущий11fb2cd harness, B d01b6d6 baseline, C10d1980 automatic publication.
Git chronology не задаёт порядок исполнения. Все ZIP должны реально различаться,
иметь worker19/updater26 и clean manifest с UI. B/C уже экспортированы:

| Источник | Shared WinBridge/sources/desktop-background-203 | ZIP SHA256 | Manifest SHA256 |
| --- | --- | --- | --- |
| B d01b6d6 | winbridge-20261111T044938Z-d01b6d6-8f1e083c.zip | b57c5f3fa05e5e519f7a723e8398ec55e18e6a1567763ce9fa8e8fecb41da13b | 824213312802b493337f3174842b7c925ea995ae220a102ec1fe5b7e77f2bacb |
| C10d1980 | winbridge-20261111T054031Z-10d1980-fea685c4.zip | 8670d4cbc89185f7d695dcea511a8f296e4a5afc307bdf4d630fb6233ab0fbf2 | a006f39b9bd846eccfdde862151187e99e49fa3f3a3ed316c5c3911d42c1e151 |

Использовать U3 `scripts/run-update-two-generations-main-native.py --mode full`
с тремя archive args, `--profile worker19-updater26`, stable runtime-test-204,
основным controller config, immutable controller binary и
`--cache-root K:/_proj-26/winbridge/cache/validation-v1`.
Readonly retained worker17 reference указан в предыдущих exact Main33 argv:
release20261026-182213-6cd81f3e, SHA536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.
Не запускать одновременно с UI Cargo. Новый auxiliary controller использует1144.
Reader проверит copied `main33-desktop-status.json` против final second-generation
root/finalization и SHA/size archive snapshot, включая7 semantic mutations.

**Исторический, теперь interrupted Main33 task `96b97604-f3d6-4a97-8bd4-8d491681341b`, run
`20261111-055951-6705aab3`.** Runner79668, aux controller79672:1144.
Точный argv main `.winbridge/review-2026-11-09/desktop-publication-main33-command-203.json`,
log `desktop-publication-main33-native-203.log`. U3 run-info
`.winbridge/update-preparation/main33-204-20261111-055951-6705aab3/run-info.json`.
Наблюдать тот же task и custody до terminal/readers/archive/retirement.
Не повторять Start по таймауту наблюдения. Public install off, installed
runtime не меняется. Desktop не нужен, тестовых окон нет. Остальные сборки
Windows сейчас не запускать. При ошибке reader сначала читать сохранённый
run, а не повторять side effects. После этого native stage сделать review,
зафиксировать результат/границы и следующий этап в коммите.

Следом остаются запуск нового desktop в фоне, предупреждение открытого desktop,
подтверждённое сохранение/выход перед заменой EXE, ошибки и восстановление.
Публичное обновление U2–U4 пока выключено и не завершено.

Main commit `088869e` исправляет старый no-RPC тест retained-worker guard:
после добавления explicit full mode тест останавливался раньше нужной проверки.
Он теперь передаёт `--mode full`, все6 проверок прошли. Это только тест,
current native ZIP им не подменяется. Перед merge U3 учесть main fix.

## Внешнее состояние и правила продолжения

- Controller .203 PID13783:192.168.44.203:1143, immutable binary
  .winbridge/controller-runtime-updates/20261028T071841Z-203/winbridge-controller-0.2.0,
  config .winbridge/controller-snapshot.local.json. Socket
  .winbridge/controller-session/controller-local-development.sock.
- Installed worker PID15084/source48c834c/version0.2.0/generation47d2d8e3 unchanged,
  последний info healthy/idle0/errors null. Работать с actual info, не памятью о PID.
- Opening aux1144/runner завершены. Слот runtime-test-204 освобождён,
  fresh preflight388f05f1 подтвердил base markers и только installed PID15084.
  Сейчас Main33 task выше использует stable slot и свой instance/state; worker оставить.
  Перед новым запуском подтвердить освобождение;
  config/state/instance/report всегда новые.
- Fresh preflight перед opening подтвердил 8741113856 bytes Windows free, Debian 43 GiB. Перед новой тяжёлой сборкой
  измерить оба диска снова; меньше6GiB — остановить новые builds. Не удалять
  Windows validation dirs; CARGO_INCREMENTAL=0/один Cargo/shared target на Debian.
- Actual goal/worker неожиданно нездоров — остановить зависящие Windows действия.
  Обычные test-script fixes/recommended reruns разрешены без нового подтверждения.
  Unknown task/Job не повторять: наблюдать SAME handle до известного retirement.
- Main .winbridge/review-2026-11-09 содержит логи, exact argv и проверки; runtime/
  secrets/базы/вывод не коммитить. Есть final admitted report в shared
  WinBridge/workflow-validation/20261110-182414-6cb2d99f.

## История

[Архив прежнего main handoff](history/updater/handoff-main203-through-2026-11-10.md)
сохраняет прежние этапы и ошибки. Его ACTIVE/PID записи исторические; не читать их
как текущие разрешения или как повод повторять Windows действия. Таблица выше и
actual процессы/IPC имеют приоритет.
