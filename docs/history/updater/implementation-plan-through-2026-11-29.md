# Исходный план U0–U4 и промежуточные checkpoints

Исторический снимок до сверки29 ноября2026. Утверждения о текущих версиях,
неподключённых функциях, PID и pending относятся к старым этапам.
Актуальные состояние и действия: [handoff](../../handoff.md),
[roadmap](../../roadmap.md).

# Самообновление: план реализации U0–U4

20 ноября рабочий экземпляр .203 переведён с legacy на Standard `78474180`.
21 ноября на нём прошёл штатный автоматический переход `14a8f679 → 67d33425`.
В прежнем `runtime` подтверждены новое поколение, прежний журнал, новая задача
и скрытый Desktop в трее. При изолированном обрыве на 1144 подтверждён
сигнал ошибки в трее при заблокированном Desktop. [Текущая точка](../../handoff.md).

Историческая точка .204: [SQL-завершение original bridge abort](../../plans/worker-self-update/bridge-abort-sql-finalization-2026-11-07.md).

[Два последовательных обновления](../../plans/worker-self-update/two-generations-native-plan-2026-11-01.md)
прошли actual Windows Main33. **2026-11-05/.205: Main33 closed** независимым
аудитом saved run20261104-144804-2a1f32ce/task59cc0fca:102 negatives+10 marker
negatives,143 files twice, original exit/archive10 подтверждены. Reader fixes
проверены47 Python tests; нового Windows запуска не было.
[Результат и продолжение](../../analysis/updater-main33-completed-205-2026-11-05.md).
Новый Main33 c live discovery также прошёл: taska5561570/run20261106-004736-11a0583b,
102+10 negatives/143 files twice, обе actual генерации и original exit/archive10.
[Proof](../../analysis/updater-main33-discovery-205-2026-11-05.md).
Original-session Main33 также passed: [результат2026-11-06](../../analysis/updater-main33-original-session-205-2026-11-06.md).
[Fresh-owned migration/admission source26](../../plans/worker-self-update/fresh-admission-2026-11-06.md) local proved,
Windows verification next; actual bridge ещё не подключён.
Следующий пакет — future-SDK bridge и remaining U2 production admission/management/fault review;
U3/U4/public install открыты. [Handoff](../../handoff.md) — текущая точка входа.

Ниже — исторические checkpoint2026-11-01 и более ранние; их pending/running
статусы не заменяют результат Main33 выше.

Текущее состояние2026-11-01: source worker19/updater25; **Main32 closed**.
Run20261101-212201-5d14c644/task52dc70f8, frozenb0256c3→5c2d618, succeeded0:
294 preliminary/58groups +first workflow/independent Active/keeper/actual B
Created/Ready/Handoff/explicit Stop/exit passed.83files twice, independent audit
32 bootstrap/10 marker negatives, identical reread и actual cleanup подтверждены.
[Immutable pins и evidence](../../plans/worker-self-update/source-verification-startup-2026-11-01.md#explicit-stop-corrected-main32-passed).
B Ready сохранил original10s с253ms запасом; original3s/10s/240s не продлевались.
Source hashing/transaction-local prefix/coherent snapshot guards прежние.

Далее [Main33](../../plans/worker-self-update/two-generations-native-plan-2026-11-01.md): actual второй workflow,
третья source pin C, W1 exit→K0 Job/readers/retirement→W2 Active/K1/max2.
Подготовлены test-only generation history и scoped private Client с portable/
MSVC checks; actual Windows execution этих новых helpers ещё не было. Полный
Main33, remaining U2 faults/management/U3/U4/public install пока off.
Primary4326/1143 и installed source48/genfa49 прежние/idle0. Рабочий worker
оставить, desktop можно держать закрытым/окон нет. [Handoff](../../handoff.md)
остаётся текущей точкой входа; старые checkpoints ниже исторические.

Previous Main32 run20261101-172424-fd6687c5 failed на preliminary fixture до slot
reservation/pipeline;6 files twice, no activation. Более ранний full160308 прошёл
first workflow/Confirmed/keeper/Created B, но original10s истёк до listener/owner;
79 files twice и отдельный actual cleanup подтверждены. Не считать эти попытки
успешными или повторять их Start. Даже successful Main32 докажет B bootstrap при
Requested, а actual second workflow/два поколения, remaining U2 faults/management,
U3/U4 и public install остаются следующими этапами. [Handoff](../../handoff.md) —
текущая точка входа, нижние entries исторические.
Ниже — история отдельных checkpoint; последующие отчёты уточняют их готовность.

**2026-10-29/.204/main:** [Active fact writer](../../plans/worker-self-update/finalization-completion-2026-10-29.md)
записывает independent confirmation по fresh opaque permit, без нового release/
keeper grant. Update package426/7 ignored и Linux/MSVC Clippy passed. Factory,
parent pins retirement, physical V8 proof и permanent keeper ещё впереди.

**2026-10-29/.204/main:** [V8 owner mailbox](../../plans/worker-self-update/finalization-mailbox-2026-10-29.md)
связывает strict normal IPC с тем же Pending/readiness/SQL/Active owner. Queued1,
accepted survives caller loss, unknown SQL не повторяется. Physical factory,
parent pin retirement, actual V8 proof/confirmation/permanent keeper ещё впереди.

**2026-10-29/.204/main:** [readonly Active observation](../../plans/worker-self-update/finalization-observation-2026-10-29.md)
после потери ответа использует отдельный authenticated normal IPC, typed owner и
current Store authority. Нет повторного release/SQL writes/cold adoption. Далее
bounded mutable V8 mailbox/consuming physical factory/native proof/permanent keeper.

**2026-10-29/.204/main:** [Active core и ревью](../../plans/worker-self-update/finalization-active-2026-10-29.md).
SQL release gate .203 verified16; source known-commit Active seal/dynamic gates/
worker config retirement/staged control реализованы. Native20 unit gate passed,
actual cmd/config atomic replace подтверждены; actual V8/factory/observation/
keeper/two generations ещё впереди, physicalV8Proved=false.

**Native retained22→23 passed,2026-10-29:** run20261029-202033-a2132bf8,
task18e1625b-d2bc-44d8-9b0b-949446ab685c succeeded0, producerfcc49dd.
Actual Windows copy/backup/old22 init+status refusal/cold20 passed;4 result files
verified twice,34 negative audits +142 reference audits. Native task выполнен
один раз. Первоначальный reader перепутал view.build (historical compiler record)
с producer BuildIdentity; исправлен со сверкой всей projection с pinned Main29,
7/24 portable tests passed. Перезапуск Windows не нужен. Исходный Python runner
завершён1 на ошибке reader; standalone fixed audit passed, это не worker failure.
[Результат и продолжение](../../plans/worker-self-update/finalization-migration-2026-10-29.md).Source19/23, root остаётся
AwaitingController/local7/lifetime Confirmed; новых finalization rows0, live grants0.
Installed0.2.0/source48/gen946 прежний/active0/errors=null; worker оставить,
desktop можно закрыть, окон не было. Далее physical factory/V8/worker Active/
keeper/two generations/U2–U4; public install off.

**Retained22→23 gate подготовлен,2026-10-29:** actual Main29 reference7ca206f→944a39c,
fixed Finalization22To23, consistent copy/old22 init+status refusal/cold20/no-grants.
[Сценарий и команда](../../plans/worker-self-update/finalization-migration-2026-10-29.md).23 portable reader tests/MSVC Clippy passed;
Windows parser/storage preflightdce79220 passed, old22 image прежний,17.8GB free.
Native migration пока не запускали; далее clean source export/один fenced task/
independent reread, затем physical factory/V8/Active/keeper/U2–U4. Installed worker
прежний, desktop не нужен, public install off.

**Finalization foundation source,2026-10-29:** updater23/worker19. Root Committed
и ReleasePending intent связаны одной SQLite transaction; pending блокирует
следующий admission, Known-runtime serve отказывает до worker Store. Proposed V8
не advertised; physical factory/receiver/delivery/Active/keeper conversion ещё нет.
[Контракт, review, проверки и продолжение](../../plans/worker-self-update/finalization-ledger-2026-10-29.md).
Full workspace999/17 ignored +после review13 targeted/4 CLI startup =1000 distinct;
Linux/MSVC all-target Clippy/fmt/scaffold passed. Actual Linux CLI22→23/backup/
old22 refusal passed; Windows23 gate ещё не выполнялся. Main29 ниже — frozen19/22.
Далее actual retained Main29 copy22→23, затем original factory/V8/release/Active/
keeper/two generations/U2–U4. Installed0.2.0/source48/gen946 прежний/active0/errors=null;
worker оставить, desktop не нужен, public install off.

**Main29 Windows passed,2026-10-29:** run20261029-155738-d847446d,
task2cd973db-9769-4695-b601-9d75344ab0ad, producer7ca206f→target944a39c.
235 native test executions/54 commands/67 files twice; independent audit и
readonly reread совпали. [Результат и pins](../../plans/worker-self-update/main29-native-2026-10-29.md).
Два authenticated V7 чтения после original expiry подтвердили current session
того же child/Job/Store; foreign peer/spoof/version отказали, bytes/history прежние.
Первая попытка772361c4 остаётся failed: test adapter28→20 исправлен и проверен.
Runtime204 archived; runner/test controller завершены0. Installed0.2.0/source48
прежний/active0/errors=null; рабочий worker оставить, desktop можно закрыть.
Далее durable finalization/root/release/Active/permanent keeper/two generations/U2–U4.
Public install off. Ниже — исторические checkpoint, их running статусы superseded.

**2026-10-29: [Main29 source gate](../../plans/worker-self-update/resident-native-gate-2026-10-29.md)**
подготовлен, native ещё не запускали. Target944a39c pinned, следующий clean producer
и один actual run/reread; installed worker прежний, public install off.

**2026-10-29: [resident actor28/view20](../../plans/worker-self-update/resident-actor-2026-10-29.md)**
подключён в source поверх V7, без root/release/Active. Следом actual Main29 на
новом target; старые gates terminal. Installed worker прежний, public install off.

**2026-10-29: [readonly resident V7 source](../../plans/worker-self-update/resident-observation-2026-10-29.md)**
добавлен с actual peer/current connection и compact response. Actor27/view19
прежние; actual native V7 ещё впереди, public install off. Следом actor/view/gate,
затем durable finalization/root/release/Active и permanent keeper.

**2026-10-29: [physical custody source](../../plans/worker-self-update/process-custody-owner-2026-10-29.md)**
отделена после passed Main28. Новая permanent conversion ещё не подключена;
дальше typed resident control/finalization, root/release/Active и native proof.
Public install off; installed worker не меняется.

**2026-10-29: [Main28 native passed](../../plans/worker-self-update/main28-native-2026-10-29.md).**
Далее [physical keeper/finalization review](../../plans/worker-self-update/keeper-finalization-review-2026-10-29.md),
root/scoped release/Active и два поколения; public install off. Старые gates
terminal, не replay вместо нового эффекта. Working worker оставить, desktop не нужен.

**2026-10-29: [Main28 source partial-Ready gate](../../plans/worker-self-update/lifetime-ready-loss-2026-10-29.md)**
подготовлен после passed Main27. Native новый fault пока не выполнен; далее
clean export/run/reread и permanent keeper/commit/release/U2–U4. Public install off.

**Обновление2026-10-29:** [Main27 Windows gate](../../plans/worker-self-update/main27-native-2026-10-29.md)
пройден на reviewed merge5cbc7b0:208 native tests/60 files twice, independent
reread identical. Фикс WIP observation подтверждён; private Ready loss/permanent
keeper/commit/release ещё впереди. Ниже — исходный source checkpoint.

**2026-10-28/.204:** [supervisor27/view19 и Main27](../../plans/worker-self-update/lifetime-actor-2026-10-28.md)
подключают source entry/readonly reconciliation на исходном owner. Новый native
gate подготовлен; его результат пока не подтверждён. Keeper role/commit/release
и whole updater остаются впереди; installed worker не меняется.

**2026-10-28/.204:** [V6 runtime](../../plans/worker-self-update/lifetime-runtime-2026-10-28.md) реализован в source
поверх original lifetime admission. Same-child quarantine/normal IPC/single sender
не открывают roots или public activation. Далее actor27/view19 и новый native gate,
потом keeper role/final commit/scoped release; прежние версии/checkpoints ниже
не выдаются за proof нового runtime. Installed worker оставить запущенным.

**2026-10-28: Main26 и lifetime OS spike пройдены.** Worker0.2.0 установлен,
оба Debian controller подключены. Начать с [handoff](../../handoff.md),
[Main26 результата](../../plans/worker-self-update/main26-native-2026-10-28.md),
[lifetime OS proof](../../plans/worker-self-update/windows-lifetime-spike-2026-10-28.md) и
[lifetime контракта](../../plans/worker-self-update/lifetime-contract-2026-10-28.md) и
[original admission/preparation](../../plans/worker-self-update/lifetime-admission-2026-10-28.md).
Source19/22/private5/supervisor26/view18; DTO/FSM,
[journal22](../../plans/worker-self-update/lifetime-ledger-2026-10-28.md), original consuming admission и
readonly receiver data реализованы. Proposed private6 пока без worker decoder;
новых advertised support/runtime permissions нет.
[Retained21 copy/refusal gate](../../plans/worker-self-update/retained21-to22-2026-10-28.md) пройден.
Следом receiver6/sender/normal IPC → same-child supervised quarantine → keeper
role → final commit/scoped
release → U2 faults/U3 UI/U4 actual update. Public install off; installed worker
оставить работать, desktop не нужен. Ниже — история предыдущих checkpoints.

**2026-10-26: performance-ветка слита в main, worker0.1.1 установлен.**
Начать с [runtime archive checkpoint](../../plans/worker-self-update/runtime-archive-2026-10-27.md)
и [fixture layout checkpoint](../../plans/worker-self-update/fixture-layout-2026-10-27.md)
и [runtime reservation checkpoint](../../plans/worker-self-update/activation-runtime-reservation-2026-10-26.md)
и [Actor25](../../plans/worker-self-update/local-service-actor-2026-10-26.md): source schema20
format/readback/admission и consuming transfer реализованы; общий Worker и library
readonly local IPC, V4 sender/receiver и independent parent probe добавлены.
Actor25/view17 и atomic local-proof/root добавлены. Reservation helper прошёл6+11
native checks; FixtureLayout теперь имеет native5+2 proof/12 negative audits.
Archive policy6+11+12 native checks пройдены; full gate/network/Main25 ещё впереди. Старые checkpoints ниже
сохраняют историю; прежнее ограничение perf-ветки больше не действует.

2026-10-17. Пользователь одобрил [анализ](../../analysis/worker-self-update/README.md)
и поручил детализацию и реализацию. Архитектурный переход A4 временно отложен.
Самообновление не считается готовым до U4. Каждому пакету нужны автоматические
проверки; ручная работа на Windows — первоначальная установка новой capability.

## Исторический checkpoint — writer24 подтверждён 2026-10-25

Начать с [актуального checkpoint](../../plans/worker-self-update/resume-2026-10-25-writer-verified.md)
и [review/latency](../../plans/worker-self-update/review-2026-10-25-latency.md).
Main24 run20261025-232746-26bad6d7/task a49ade1f-4e35-4eff-84ac-3b8d21c0a9ea
завершён succeeded/0:193 tests,39 groups/42 commands,56 ready files twice,
44 replacement +16 writer +18 migration mutations rejected. Исправленный verifier
проверил тот же terminal report readonly; Windows gate повторно не запускался.
Source updater19/worker17/supervisor24/view16/physical2+writer3.
Новые startup admissions240s разрешены пользователем; старые120s intents неизменны.

Следом [normal local service/reconciliation](../../plans/worker-self-update/local-service-activation.md) в том же
child/Store/lock → новая controller session → durable activation Job lifetime
transfer → commit/scoped release → remaining U2 faults/management/opt-in → U3
→ U4 actual stable-runtime self-update → A4.3. Schema20/private4/actor25/view17
частично реализованы: schema20 format/readback есть, private4/actor25/view17 — проект.
Public install off. Installed worker0.1.1/source59249e6 проверен;
controller сейчас192.168.44.203. Desktop не нужен; installed worker оставить.
Все проверки terminal; старые NEXT/ACTIVE ниже не задают текущее действие.
После gate добавлены service DTO/binding/pure FSM (7 focused/791 full workspace,
Linux/MSVC Clippy/TS/contracts passed); затем добавлен journal20 format/readback.
Original-guard admission и closed connection/state transfer preparation добавлены;
service4 sender/receiver/normal Worker/IPC ещё впереди.

### История предыдущих checkpoints

Продолжение после ff5b647: [actor v18/view10](../../plans/worker-self-update/candidate-support-actor.md) добавлен,
workspace679/0/Clippy/TS/UI passed, actual Main gate подготовлен.
Это отдельная support operation; production drain binding ещё впереди.
Текущий статус в [handoff](../../handoff.md), записи ниже исторические.

Начать с [новой инструкции следующей сессии](../../plans/worker-self-update/resume-2026-10-23-candidate-support.md):
schema16 foundation и [Windows25/0 gate](../../plans/worker-self-update/windows-candidate-support-gate-2026-10-23.md)
пройдены;13 ready files twice,58 mutations, actual15→16/refusal.
Local workspace674/0, обе Clippy/TS/UI passed. Новый actor/pre-drain binding
и actual Main driver gate ещё впереди, затем activation/U2 faults/U3/U4.
Public install off, installed d052 не менялся. Проверки закрыты по просьбе
пользователя; goal active. Записи ниже — история предыдущих commits.

[Точка продолжения после завершения проверок](../../plans/worker-self-update/resume-2026-10-23-replacement.md)
содержит карту кода, проверенные task/run/source pins, границы готовности и порядок
продолжения без истории чата. Она приоритетнее исторических NEXT/ACTIVE ниже.
Read-only [updater support query](../../plans/worker-self-update/updater-runtime-support.md) добавлена отдельно:
[native query8/0](../../plans/worker-self-update/windows-updater-support-gate-2026-10-23.md) пройдена.
[Pure compatibility policy](../../plans/worker-self-update/updater-compatibility.md) и strict DTO добавлены;
core/protocol107/108 tests и обе Clippy passed. Durable approval/drain integration
ещё впереди. Updater целиком не готов, installed runtime не обновлялся.

[Driver/actor v17 и актуальный handoff](../../plans/worker-self-update/runtime-replacement-actor.md) добавлены:
one-use admission, blocking IO, resident custody и guarded FilesVerified.
Views1–8 не получают новые поля. Updater15/worker16 прежние. [Actual Main15 positive60/0 gate](../../plans/worker-self-update/windows-runtime-replacement-main-gate-2026-10-23.md)
и [четыре replacement faults60/0](../../plans/worker-self-update/windows-runtime-replacement-faults-gate-2026-10-23.md)
пройдены. Все проверки завершены, активных native/Cargo runs нет. Следом native
durable compatibility до drain, activation, оставшиеся U2 faults,
U3/U4. Public install off. Работа остановлена на контрольной точке по просьбе
пользователя; продолжать по новому handoff.
Остальные записи раздела ниже — история предыдущих commits.

[Consuming custody/owned rename library](../../plans/worker-self-update/runtime-replacement-custody.md) добавлена:
local workspace648/0, обе Clippy passed. Blocking driver/actor/trusted FilesVerified
и actual positive/fault replacement gates ещё впереди; public install off.

[Replacement ledger](../../plans/worker-self-update/runtime-replacement-ledger.md) добавлен в source schema15:
immutable history/fresh admission, local workspace647/0 и обе Clippy passed.
[Native15 metadata11/0](../../plans/worker-self-update/windows-runtime-replacement-ledger-gate-2026-10-23.md) пройден;
[Actual retained14→15/refusal](../../plans/worker-self-update/windows-replacement-migration-gate-2026-10-23.md)
тоже пройден; новые success callbacks доступны лишь trusted Rust library под
consuming native guard, actor/public RPC ещё не подключены.
Следом consuming original custody/guard и IO/actor. Native results ниже относятся к14.

После передачи контекста цель возобновлена. [Actual preparation fault gate](../../plans/worker-self-update/runtime-preparation-faults.md)
реализован в fixture/runner с feature-only barrier;
[40-test/3-case gate](../../plans/worker-self-update/windows-runtime-preparation-faults-gate-2026-10-23.md) пройден.
Data-only whole replacement record добавлен отдельно;
[native12/0 gate](../../plans/worker-self-update/windows-runtime-replacement-model-gate-2026-10-23.md) пройден.
Следом — durable replacement ledger/fresh permit, consuming original custody,
rename/activation и U3/U4.

Возобновлена реализация [U2.2 preparation library](../../plans/worker-self-update/runtime-preparation.md): updater14,
data FSM/immutable ledger и original-custody admission. [Native model/ledger10/0](../../plans/worker-self-update/windows-runtime-preparation-gate-2026-10-22.md)
пройден. [Copy driver/actor v16/view8](../../plans/worker-self-update/runtime-preparation-actor.md) добавлены;
[full actual Main40/0 gate](../../plans/worker-self-update/windows-runtime-preparation-main-gate-2026-10-22.md)
пройден. [Actual13→14/refusal gate](../../plans/worker-self-update/windows-preparation-migration-gate-2026-10-23.md)
также пройден; первые три actual preparation faults закрыты выше.
Старые U2.1 gates ниже относятся к schema13.

U0/internal U1 и [U2.1 final backup](../../plans/worker-self-update/windows-state-backup-faults-gate-2026-10-22.md)
завершены. Native SDK/model gate9/0 и pure manifest plan подготовлены для U2.2;
actual replacement/activation/public update ещё отсутствуют. После зафиксированной
передачи контекста пользователь возобновил цель; реализация active.
Binding/ledger и copy driver/actor добавлены в14; happy actual Main gate пройден.
Следующий шаг — replacement ledger/fresh original-custody admission,
consuming custody и rename driver. До public cutover нужен candidate-updater feature check
до drain; fixture cee06a7 не является готовым production auto-update target.
Проверки завершены по просьбе пользователя; [подробный handoff 2026-10-23](../../plans/worker-self-update/resume-2026-10-23.md)
содержит результаты, точные pins, карту кода и инструкцию продолжения без контекста.

## Исторический статус после проверок 2026-10-21

U0/internal U1 завершены. U2.1 backup success и updater migration12→13 прошли
[Windows gates](../../plans/worker-self-update/windows-state-backup-gate-2026-10-21.md); fault gate ещё не закончен,
поэтому чекбокс U2.1 ниже остаётся открытым. U2 replacement/activation, U3/U4 не
готовы. Цель возобновлена 2026-10-22; отдельный fault runner/verifier подготовлен, native gate впереди.
[Предыдущая инструкция](../../plans/worker-self-update/resume-2026-10-21.md) сохранена как история;
текущая точка продолжения — handoff 2026-10-22 выше.

## Постоянные пути и границы

- Source/build: `K:\_proj-26\winbridge\src`, основной `target` переиспользуется.
- Installed: `K:\_proj-26\winbridge\runtime`; worker/desktop не запускаются из staging.
- Staging: `runtime\update\<id>\payload`; прежние binaries в том же update directory.
- Update store: `runtime\update-state\updates.sqlite`, независимый от worker journal.
- ZIP: `K:\VMs\shared\WinBridge\sources`; отчёт: `WinBridge\updates\<id>`.
- Config updater рядом с exe: `winbridge-update.local.json`; реальные roots и
  worker config задаёт local policy, payload не может назначить installation paths.
- Без изменения services, startup, firewall, TLS и установки global dependencies.
- Не изменять рабочий Windows runtime до isolated U1–U3 gates и bootstrap.

Compiler actor / [coordinated abort](../../plans/worker-self-update/compiler-actor-abort.md): internal v3/v4,
config 3, journal 5. Отмена до cutover проходит Aborting → FailedBeforeCutover
только после source/compiler/worker release proof; неизвестный исход остаётся
ManualIntervention. Candidate verification и runtime replacement ещё впереди.

[Health journal / supervisor v10](../../plans/worker-self-update/candidate-health.md) добавляет одноразовый
intent, PID-before-resume, config/fresh-state проверки и atomic CandidateAccepted.
Сквозной native health gate пройден2026-10-20 (13 tests /4 actor cases /9 groups). Public update
и runtime replacement остаются отключены.

## Контракты и данные

U0 вводит отдельные DTO source manifest/plan и UpdatePhase. Legacy RPC/AttentionTarget
и их schema hashes неизменны. Сетевой update capability пока не объявляется.
Dry-run CLI имеет собственный versioned результат; `canApply` означает только
отсутствие source conflicts, а не разрешение остановить worker или заменить exe.

Source ownership: предыдущий manifest + actual file SHA. В новом плане для каждого
пути указаны Add/Replace/Remove/Keep, old/new identity. Неизвестные исходники и
локальные правки дают blockers, отсутствующий baseline — BootstrapRequired.
Кэши, локальная конфигурация и runtime data исключены. Никаких удалений в dry-run.
U1 source apply использует собственные durable intents/receipts до файловых эффектов;
реализовывать его как вызов dry-run плюс незащищённый цикл копирования нельзя.

U1 добавляет UpdateRequest (caller key, target archive/hash, expected installed
build/config/scope), UpdateRecord (ID, revision, FSM, process/file evidence) и
maintenance token (update ID, journal incarnation, epoch, phase). Duplicate lookup
предшествует новым admission checks; другой payload того же key — KeyConflict.
Update store: `updates`, `transitions`, `file_intents`, `file_receipts`,
`process_attempts`, `delivery_receipts`; одна активная операция установки.
Записи сохраняются до ACK. Updater/worker имеют разные БД: идемпотентный handshake
и reconciliation заменяют несуществующую общую транзакцию.

## FSM и разрешения

| Phase | Допустимые действия | Условие выхода |
| --- | --- | --- |
| Requested/Preparing | Pin/copy/verify package, source plan; source apply только после U1. | Полный manifest, source/config/resource guards. |
| SourceApplying | Только после source lease: durable preimage/intent → файл → receipt. | Полный manifest/readback; неизвестный partial source → ManualIntervention. |
| Building | Управляемая сборка и staging; старый worker обслуживает другие проекты. | Build exit 0, source readback, artifact hashes. |
| CandidateVerified | Isolated native smoke/contract/migration test без production effects. | Candidate proof привязан к actual source/binaries. |
| Draining | Запрет новых roots, children принятого workflow разрешены. | Нет незавершённых roots/apps; user pause не отменяется. |
| Quiesced | В одной authority transaction закрыть dispatch; затем physical scan. | Нет OS owners/in-flight effects; shutdown preflight. Final backup — после exact exit перед replacement (U2). |
| Stopping | Save ACK desktop, exact-process exit; worker shutdown ACK/exit. | Instance lock и заменяемые файлы освобождены. |
| Replacing | Per-file intent → replace → hash/receipt; запуск заблокирован. | Весь binary set соответствует manifest. |
| VerifyingLocal | New worker запускается с guard до миграции/scheduler. | Version/config/schema/incarnation/IPC/reconciliation корректны. |
| AwaitingController | Bounded проверка actual handshake/contracts, без нового update. | Подтверждение exact new/new либо manual intervention. |
| Committed | Снять только свой maintenance, сохранить user pause, финальное уведомление. | Install outcome, UI readiness и report delivery учитываются раздельно. |
| Deferred/FailedBeforeCutover | Нет новых update effects; известный старый runtime доступен. | Новый update только новым осознанным запросом. |
| ManualIntervention | Не менять state и не запускать произвольный старый exe. | Наблюдения и точные ручные recovery steps. |

Нельзя решить безопасность по `active_jobs == 0`, одному PID или отсутствию pipe.
Resume проверяет barrier после claim; scan идёт после закрытия dispatch.
После падения updater guard сохраняется, ручной запуск worker его проверяет до
Store::open. Тайм-аут не доказывает, что процесс завершён. После migration/новых
effects downgrade journal автоматически запрещён; backup служит восстановлению.

## Пакеты и критерии готовности

### U0 — readonly preflight и build staging

- [x] Отдельные strict DTO, manifest/path/size/hash/clean-source проверки и pure FSM.
- [x] `winbridge-update`: verify-source и source plan CLI, local config, JSON blockers.
- [x] Build-only script с disk measurement, locked build и create-only staging,
  stdout/stderr, manifest/readback; не вызывает runtime copy/launch/config creation.
- [x] Tests: local edits/deletions/unknown paths, case/path collisions, symlink,
  hardlink, protected data, bad manifest/hash, deterministic plan и cutover failure.
- [x] Portable PowerShell stage tests и реальный CLI dry-run на exported source.
- [x] [Automatic native Windows tests и полный build/staging четырёх exe](../../plans/worker-self-update/windows-preparation-gate-2026-10-17.md): 19 tests, native junction guard, source readback и actual artifact identity прошли.

U0 не применяет source plan, не выключает процессы, не объявляет remote capability.
Первоначальный build verifier можно собрать вручную при bootstrap; дальнейший
автоматический pipeline использует уже установленный проверенный updater.

### U1 — source transaction, supervisor и maintenance

- [x] [Независимый update journal](../../plans/worker-self-update/durable-preparation.md): atomic acceptance/transitions,
  CAS/idempotency/receipts, OS owner lock + epoch, readonly inspection и crash tests.
- [x] Bounded ZIP verification/create-only local source staging без extra/duplicate
  entries и без изменения рабочего src.
- [x] [Native journal/ZIP preparation gate](../../plans/worker-self-update/windows-durable-preparation-gate-2026-10-17.md):
  42 tests, actual ZIP verification, script guards и полный candidate build passed.
- [x] [Worker source/drain/quiesce coordination](../../plans/worker-self-update/worker-coordination.md): durable lease/CAS,
  separate user pause, pre-migration startup/recovery guard и readonly UI. Local 393
  tests и [52 native Windows tests / полный candidate build](../../plans/worker-self-update/windows-worker-coordination-gate-2026-10-17.md)
  passed. Shutdown/IPC не готовы.
- [x] [Source transaction](../../plans/worker-self-update/source-transaction.md): trusted driver, create-only preimages,
  intent/receipt, no-clobber moves, full manifest verification и readonly crash inspection.
  405 local tests и [65 native Windows tests / полный candidate build](../../plans/worker-self-update/windows-source-transaction-gate-2026-10-17.md)
  passed. Source lease/SourceApplying обязательны до записи; automatic replay/rollback отсутствуют.
- [x] [Supervisor library handoff](../../plans/worker-self-update/supervisor.md): guarded launcher, durable receipts и
  отдельный IPC; 413 local tests и [76 native tests / полный candidate build](../../plans/worker-self-update/windows-supervisor-gate-2026-10-17.md)
  прошли. Source/install/shutdown команды отсутствуют.
- [x] [Worker launcher/control](../../plans/worker-self-update/worker-control.md) реализован как trusted API;
  [80 native tests и candidate build](../../plans/worker-self-update/windows-worker-control-gate-2026-10-17.md) прошли. Реальный execution domain, fixed runtime и external Job guards,
  immutable binding и supervisor-only IPC. SourceHeld атомарно занимает work slot;
  named-resource policy пока откладывает grant. Breakaway запрещён. Публичное включение,
  source/build orchestration и production shutdown остаются следующими задачами.
- [x] [Fresh SourceControl](../../plans/worker-self-update/fresh-source-control.md): readonly process-authenticated
  Info и source scan без общего mutex реализованы; 26 targeted regressions и
  [82 native tests / candidate build](../../plans/worker-self-update/windows-fresh-source-gate-2026-10-17.md) прошли. Автоматический source/build driver пока не подключён.
- [x] [Managed compiler](../../plans/worker-self-update/compiler-driver.md) реализован как trusted library:
  intent/PID/Job/resume, output и verified cleanup; updater schema 4. 429 workspace
  tests, 10 итоговых compiler tests и
  [95 native tests / candidate build](../../plans/worker-self-update/windows-compiler-gate-2026-10-18.md) passed. Compiler
  orchestration и coordinated artifact/abort driver пока не подключены.
- [x] [Atomic executable adapter](../../plans/worker-self-update/atomic-executable.md) для compiler: Job назначается
  при CreateProcess, bounded handle inheritance и CRT argv;
  [102 native tests / candidate build](../../plans/worker-self-update/windows-atomic-launch-gate-2026-10-18.md) passed.
- [x] [Source admission перед dispatch](../../plans/worker-self-update/source-admission.md): one-use fresh commit
  permit, повтор только observe; 26 integration tests и Windows cross-check passed,
  [109 native tests / candidate build](../../plans/worker-self-update/windows-source-actor-gate-2026-10-18.md) passed.
- [x] [Source preparation actor](../../plans/worker-self-update/source-actor.md): ZIP/grant/apply driver и
  отзывчивый internal v2 mailbox; 438 workspace tests и Linux/Windows Clippy passed,
  [109 native tests / candidate build](../../plans/worker-self-update/windows-source-actor-gate-2026-10-18.md) passed.
  Compiler actor и coordinated abort добавлены следующим блоком.
- [x] [Compiler admission до dispatch](../../plans/worker-self-update/compiler-admission.md),
  [compiler actor/abort](../../plans/worker-self-update/compiler-actor-abort.md), [output](../../plans/worker-self-update/compiler-output.md) и
  [artifact queries](../../plans/worker-self-update/artifact-identity.md):
  [133 native tests / полный build](../../plans/worker-self-update/windows-artifact-identity-gate-2026-10-18.md)
  passed. Durable candidate approval/install остаются впереди.
- [x] [Compiler report binding](../../plans/worker-self-update/compiler-report-binding.md): updater schema 6,
  atomic compiler completion/report receipt и readonly exact-byte verification;
  [139 native tests / полный build](../../plans/worker-self-update/windows-report-binding-gate-2026-10-18.md)
  passed; public install ещё не включён.
- [x] [Exact artifact set / atomic receipt + FSM](../../plans/worker-self-update/candidate-artifacts.md) и
  [mailbox v5](../../plans/worker-self-update/artifact-actor.md): updater schema 7;
  [156 native tests / full build/four queries/exact-file proof](../../plans/worker-self-update/windows-artifact-actor-gate-2026-10-18.md)
  passed. Artifact receipt не заменяет worker health/approval.
- [x] Old runtime baseline/preimages, candidate health/rehearsal и approval driver.
  [Baseline v7](../../plans/worker-self-update/runtime-baseline.md), [preimages v8](../../plans/worker-self-update/runtime-preimages-actor.md),
  [compatibility v9](../../plans/worker-self-update/worker-compatibility.md), [owned probe lifecycle](../../plans/worker-self-update/probe-lifecycle.md)
  и [health v10 / native gate](../../plans/worker-self-update/candidate-health.md) проверены.
  Последний сквозной gate20261020-164339-83d2a1d6: реальная сборка C, четыре
  config/rehearsal/abort cases, atomic acceptance, 13 native tests /9 groups,
  ready11 проверен. Fixture old worker — test harness с явно синтетическими
  другими old-role descriptors; candidate и helpers настоящие. Это не activation.
  Предыдущие [startup/Main/pins gates](../../plans/worker-self-update/windows-runtime-startup-gate-2026-10-18.md)
  и [217 base native tests](../../plans/worker-self-update/health-transition-review-2026-10-20.md) сохраняют свою область.
- [x] [Durable drain/quiesce actor](../../plans/worker-self-update/drain-quiesce.md):26 native tests /12 groups,
  four complete build/health/drain/abort cases, exact lost-ACK reconciliation,
  accepted queue/user pause and atomic final receipt fault. No replacement.
- [x] Worker [exact shutdown](../../plans/worker-self-update/exact-shutdown.md)/startup guard во всех effect paths;
  local config edits/cleanup/recovery тоже согласуются с maintenance.
- [x] Отдельный IPC с user SID/DACL; old/new journals не меняют update authority.
- [x] Native fault gate: updater жив после worker exit; нет второго supervisor,
  accepted tasks не обрываются, app/unknown owner блокирует update, lost ACK и
  падение между handoff receipts не разрешают преждевременный replace.

Внутренний U1 цикл source/build/health/drain/shutdown завершён 2026-10-21.
[Четыре actual Main cases](../../plans/worker-self-update/windows-shutdown-main-gate-2026-10-21.md) и два
[supplemental cases](../../plans/worker-self-update/windows-shutdown-supplemental-gate-2026-10-21.md)
проверили ACK/cold recovery, callback/instance lock, живой supervisor и crash до
подтверждения exit. Вместе с прежними drain/source/compiler gates это закрывает
подготовку к замене. Public Main policy/CLI/MCP, replacement и activation принадлежат
U2–U4 и ещё не включены. Final consistent backup делается после exact exit, до
первого replacement: он должен включать acceptance и последние callback writes.

### U2 — same-schema apply и agent tracking

- [x] [Final consistent worker state backup](../../plans/worker-self-update/final-state-backup.md) под живым exit
  guard, отдельный durable helper attempt и проверенная receipt до replacement.
- [x] Binary manifest, same-volume replace и verified prior set, exact exit/lock:
  [positive Main](../../plans/worker-self-update/windows-runtime-replacement-main-gate-2026-10-23.md) и
  [четыре actual faults](../../plans/worker-self-update/windows-runtime-replacement-faults-gate-2026-10-23.md).
  Это замена файлов; activation и полная fault matrix остаются отдельными пунктами.
- [x] [Original-custody activation preparation/read binding](../../plans/worker-self-update/windows-activation-files-gate-2026-10-24.md):
  actual Main97/0, five read pins и old state lock, duplicate/cold, actual17→18.
  Это подготовка файлов; запуск нового worker и передача state ещё впереди.
- [x] Режим проверки нового worker и подтверждение точного controller.
  [Доказательство рабочего перехода](handoff-main203-through-2026-11-21.md#рабочий-экземпляр-успешно-обновился-14a8f679--67d33425).
- [x] Локальный management contract и CLI с явным разрешением в конфиге установки.
  Запрос привязан к установленному runtime и проверенному исходному пакету.
  [Руководство](../../guides/installed-updates.md).
- [x] Отдельный контракт MCP для admission и наблюдения той же операции.
  [Настоящий TEST переход, сохранность и дедупликация](../../validation/updater-agent-entry-204-2026-11-28.md);
  production rollout этого API проверяется отдельно.
- [ ] Native faults: locked exe, disk full, partial rename, crash после каждого
  file intent/receipt, manual launch при mixed set, lost reconnect/confirmation.
- [ ] Rollback только до нового journal owner/effects и при доказанной целостности;
  update заканчивается ошибкой, автоматически повторно не устанавливается.

### U3 — desktop и миграции

- [x] Уведомление о подготовке и Save/Exit с фактическим подтверждением процесса.
  [Нативный Save/Exit .203](handoff-main203-through-2026-11-21.md#2026-11-18-обычный-windows-standard-saveexit-прошёл).
- [x] `--background` в скрытый tray, повторный запуск оставляет окно скрытым.
  Офлайн WebView показывает сохранённый статус и команду чтения журнала.
  [Нативный офлайн-прогон](handoff-main203-through-2026-11-21.md#диагностика-сбоя-после-остановки-прежнего-worker).
- [x] Сквозной Windows-прогон значка supervisor при заблокированном Desktop.
  Исходный supervisor зарегистрировал значок, сохранил предупреждение с ID
  той же попытки и оставил скрытое окно. Нативный тест проверил события Explorer.
  [Квитанции](handoff-main203-through-2026-11-21.md#диагностика-сбоя-после-остановки-прежнего-worker).
- [ ] Visible/tray/absent desktop; сохранение drafts, quiet hours, error report link.
- [ ] Consistent backup и effect-free migration rehearsal на актуальной копии,
  поддерживаемые schema transitions в release metadata; old binary refusal.
- [ ] Native crash migration/desktop save/tray failure, unchanged config/history/keys.

### U4 — bootstrap и installed update

- [x] Один согласованный ручной bootstrap worker/desktop/updater; source baseline
  принят и подтверждён. User auto-update policy включена для WinBridge packages.
  [Отчёт .203](../../analysis/updater-legacy-bootstrap-203-2026-11-18.md#рабочая-установка-подтверждена).
- [x] Рабочий переход запущен агентом через обычный management. Установленный
  комплект обновился по стабильным путям, новая и историческая задачи проверены.
  [Доказательство перехода .203](handoff-main203-through-2026-11-21.md#рабочий-экземпляр-успешно-обновился-14a8f679--67d33425).
- [ ] Отчёт доказывает все этапы, исходы UI/delivery отдельно; ошибку можно разобрать
  без работающего worker. Написать понятную инструкцию ручного восстановления.
- [ ] Обновить guides/architecture/readiness и вернуться к installed A4.3 gate.

## Повторное ревью до реализации

Уточнены исходные риски: `-PrepareOnly` не build-only; updater нельзя выполнять как
обычный task; updater itself не входит в заменяемый комплект работающей копии;
две SQLite не образуют общую transaction; DB backup делается после final quiesce,
а rehearsal до этого лишь предварительный; пользовательская pause/config pending
не снимаются обновлением. Source plan не даёт разрешения apply. Опасный apply
остаётся заблокирован до U1–U3 gates. Стоимость основной части — lifecycle/fault
recovery, а не копирование файлов. Новая actor library для U0–U4 не требуется.

[Compiler actor и безопасная отмена до установки](../../plans/worker-self-update/compiler-actor-abort.md) — U1 internal v3/v4, config 3, journal 5; native gate пройден.

[Bounded compiler output](../../plans/worker-self-update/compiler-output.md): trusted readonly API; native проверка пройдена вместе с compiler actor и PowerShell path fix.

[Artifact identity и ограниченные probes](../../plans/worker-self-update/artifact-identity.md): readonly query четырёх exe и compiler-tree проверка;
[133 native tests / полный candidate build](../../plans/worker-self-update/windows-artifact-identity-gate-2026-10-18.md) пройдены, runtime installation не включена.
