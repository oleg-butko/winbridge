# Обычный вход updater через установленный worker

2026-11-16/.204 checkpoint: genuine Standard97→7ea normal update committed,
history/output and new dispatch preserved, original supervisor retired to keeper.
Next normal7ea→83 failed BEFORE any new root: compiler exited0/Job empty/readers
joined, but Cargo's hard-linked export was rejected before independent copy.
The fix copies only the fixed compiler export under its original cache lease;
execution still requires an independent single-link image and FreshUpdater checks.
Windows copy regression and another genuine normal update remain mandatory.
The old running manager cannot abort this helper-only failed attempt: retain
its ledger and processes until explicit test-runtime recovery, never fake cleanup.
Native committed-journal CLI stack regression83 passed separately; GUI/future
schema and full release remain open. Earlier statuses below are historical.

2026-11-15/.204. WIP в feat/updater-production-coordinator-204, поверх064f4d4.
Main06dc802 и установленный worker48 остаются прежними. Linux full1406 tests/19
ignored + contracts/TS/UI passed; final Linux/MSVC all-target Clippy passed.
Windows full component gate исходного22365d2:786 passed/43 ignored,71 report files
verified twice. Новый normal update путь ещё не исполнен.
Это НЕ готовый release и НЕ доказательство обычной установки.

## Что подключено

Updater config schema4 содержит явную installation policy1: absolute local
Cargo executable и отдельный local compiler cache. Schema1–3 не включают новый
management server. Обычный serve получает updater path/hash из SAME проверенного
installed set; activation готовит такой же listener до Active, но Start до
действительного Active отвергается. Validation worker не запускает ordinary
installation. Неизвестный внешний Job cold worker по-прежнему запрещает launch;
никакого breakaway или ослабления этого guard нет.

Отдельный same-user endpoint выведен из configured worker pipe, не из JSON.
CLI update-info/update/update-status/update-abort захватывает реального server
process и передаёт его исходную generation/build/context/config binding.
Legacy LocalRequest и private SupervisorRequest не меняют смысла. Запрос задаёт
source pin, installation preconditions, reason и явный headless/save_and_exit;
EXE paths, policy, nonce или native custody принять в нём нельзя.

До эффектов create-only записываются request.json и origin.json под SHA256 key
в runtime/update-state/management. Exact duplicate наблюдает тот же Entry;
другой payload/mode или новый key при незавершённом original Entry запрещены.
Сохранённый запрос после рестарта — только history, включая случай без root
COMMIT. Незавершённый historical helper запрещает новый key и reuse cache;
отсутствие root не выдаётся за доказательство отсутствия compiler process. Из него нельзя заново построить helper, получить owner или запустить
supervisor. Result receipts immutable; исторический error не подменяет actual
Committed root. Config pins и original handles удерживаются после неизвестного
исхода; холодное восстановление native полномочий из JSON не добавлено.

Cold worker сохраняет SupervisorHandle до Ready/Handoff. Activated worker берёт
OriginalUpdaterSession, собирает genuine Standard fresh updater из requested
verified archive в owned compiler Job, затем использует existing keeper bootstrap
и SAME session.finish(). Helper build завершается до bounded startup grant;
stdout/stderr читаются параллельно, исходный cache lease удерживается до actual
root/tree exit и reader joins. Unknown cleanup наблюдает тот же Job, не новый run.

После этого original supervisor готовит candidate одной командой. При Prepared
worker выбирает настоящую GUI/headless custody и отправляет один Continue.
Дальнейшую цепь ведёт исходный supervisor после parent exit. Manager продолжает
readonly наблюдение до выхода старого worker; он не держит Worker Arc, который
мог бы задержать освобождение instance lock. Ошибка до stop видна через status
и позволяет explicit original pre-cutover abort. Lost Start/Ready/Handoff ACK
проверяются Observe, повтор mutation не разрешается. Исходные startup deadlines
не обновляются, общего 120-second timer нет.

В этой WIP ветке aggregate activation/controller/desktop support=1 означает
installed-management v1 с полной цепью и original GUI/headless paths. Это отдельные
aggregate contracts, не private stage numbers20–29. SameSchemaInstallV1 остаётся
полным набором; старые missing contracts, Validation и неверные версии по-прежнему
блокируют production. Старые synthetic isolated profiles теперь явно сохраняют
свои partial executor snapshots, не подменяют историю latest defaults.

## Cache и обычный build

CompilerCacheDirectory — отдельный параметр fixed build script. Он сохраняет
normal Desktop build profile. ValidationCacheDirectory и ValidationWorkerBootstrap
по-прежнему явно обозначают тестовый путь; смешивать cache modes нельзя.
Helper и candidate используют общий cache lease/source mirror, Cargo path из
installation policy, CARGO_INCREMENTAL=0 и исходный build timeout. Workspace env
задаётся дочернему PowerShell, глобальные настройки инструментов не меняются.
Перед каждым тяжёлым command проверяются6GiB; неизвестный nonempty unmarked cache
не усыновляется. Поддержан отдельный runtime cache marker с тем же compiler-only
layout; старые validation markers/lock paths сохраняются.

## Что ещё обязательно

1. Windows full/component checks исходного22365d2 passed. Четыре новых management
   cases дополнительно исполняются отдельной явной группой; это не normal actor proof.
2. Genuine Standard normal operation и следующий normal update на runtime-test-204.
   Isolated Validation seed или старый v13 Main33 не являются таким proof.
3. Cold Standard worker нельзя автоматически выдать за outside-Job процесс,
   запущенный owned test harness. Если потребуется ручной старт, сначала подготовить
   полный проверенный пакет и простую команду, затем сообщить точную причину.
4. Coherent manual bootstrap package, recovery-инструкция и проверка обычного GUI
   пути. Первый helper/launch failure без acknowledged supervisor пока удерживает
   original custody и отказывает abort вместо недоказанного discard; эту границу
   нельзя объявлять автоматическим recovery.
5. Future updater-schema bridge пока не подключён к этому same-schema normal
   entry. Не заявлять SDK migration/весь updater готовым по этому milestone.

Дополнительный fault matrix, automatic GUI reopen и общий mailbox refactoring
отложены. Current working runtime и firewall этим изменением не затронуты.

Review дополнительно восстановил исходную launch reservation через весь Spawn/
Ready/Handoff: bundled result и manager Resources удерживают guard до known Active
или original cleanup. Это не даёт второму запросу украсть owner epoch в startup gap.
45 actual Linux worker-control tests/3 ignored passed, включая новый real-process
reservation case. Headless completion проверяет отсутствие GUI Exit receipt; GUI
mode требует свой Exited/custody/outbox. Explicit abort разрешён и в Prepared,
чтобы не оставлять SourceHeld после failed Desktop; running continuation по-прежнему
не допускает interleaving. Targeted coordinator8 tests passed после этих правок. Final Linux и MSVC
all-target Clippy, fmt и diff-check passed. Actual Windows checks ещё нужны;
прежний full report не выдаётся за их native proof.

Review выбора тестов: прежний `update_control::tests` не выбирает новый соседний
`update_control::management::tests`. В daily/full добавлена отдельная Windows-only
группа worker-installed-management; local runner не запускает её с нулём тестов.
27 Python runner tests passed, включая frozen-profile audit. Native run исходного
22365d2 сохраняет свой прежний профиль; четыре новых cases выполняются отдельно
перед Standard build с тем же clean snapshot и compiler lease. Успех прежнего
профиля сам по себе не выдаётся за выполнение новой группы.

## Native component gate 22365d2

Task68d1e0f8-59e5-4283-9a21-0e983894a1c1, updater-dev/20261116-023023-d1626d9d,
mode full, succeeded0. Report SHA256
e670be61da8a14cd6c5aea259fce27214277236917ca64014ef3631448edbcdf.
786 successful test executions/43 ignored;71 files verified twice. Real free
Windows bytes11181461504→11120545792. No runtime install/Main33/GUI/network probe.

| Этап | Секунды |
| --- | ---: |
| Workspace build |88.038|
| Unchanged workspace build / rebuilt0 |4.710|
| Updater unit group, включая compile |531.003|
| Worker control group, включая compile |226.804|
| Native validation Desktop build |59.700|
| Unchanged Desktop build / rebuilt0 |4.588|

Separate explicit management selection in task44af7abf-787f-4117-8116-b41ae0fb878e:
four tests passed/0 ignored, actual execution0.88s. Outer preparation failed because
its diagnostic expected5 instead of4; no candidate/runtime effect. Original report
preserved. Corrected preparation731653b0-443a-47c9-8ffc-341e90cac7ce repeats this
small group and builds genuine Standard artifacts in a new directory. Do not
report the first outer attempt as successful or adopt its directory for install.

## Important native refusal before runtime preparation

Corrected preparation731653b0-443a-47c9-8ffc-341e90cac7ce ran management4/0 again
(actual execution0.74s). Standard Rust build89.315s and production Desktop149.446s
completed and all four identity queries passed. Final exact-file inspection safely
rejected `unknown field compilerCacheDirectory`: the newly emitted runtime cache
diagnostic had not been declared in the strict Rust BuildReport parser. This is
an installation blocker, not a performance or cleanup issue. Task ended failed1;
no runtime slot was changed. Failure evidence collected read-only in task
5d4ff6b8-4b08-4cc5-982d-f6741c917dd2 (succeeded0), under shared
installed-management-204/20261116-22365d2-v2-failure; original bytes preserved.

Fix adds only the optional typed compilerCacheDirectory diagnostic. It grants no
cache/payload/installation authority; unknown fields and every original exact-file
check remain. Candidate-artifact suite7/0 passed, including changed-payload refusal
with this field present. The baseline package must be rebuilt from the new clean
source; do not edit the old report or relabel its artifacts to continue.

After the parser fix, Windows MSVC workspace/all-target Clippy passed without
update-validation/bundled-SQLite confusion (bundled not used for cross compile).
Fmt/diff-check passed. Original22365d2 and aa5b096 snapshots lack this fix and
must not be used as the baseline or target of the normal installation gate.

## Standard package and manual-start boundary

Fixed clean source97d41ab built/query-verified all four genuine Standard images:
taskaeeb533e-506f-4ecf-9efe-543133b5f69f succeeded0, Rust51.434s/Desktop79.632s,
12 report files verified twice; candidate report SHA256
635963d405bb252cfdf68ed280fa772f483ecd1d6f5a05f4c86c4d3c6b55757f.
Initial config preparation1208a740-6bac-4a8f-9e6e-a8e028f30d07 refused linked
rustup shim14 before journal init. Only our never-started initial test config was
preserved and corrected to actual toolchain Cargo, leaving the hard-link check.
Final preparation4679a05c-4f8f-4f66-ab35-926ce5a8505b succeeded0;6 reports verified
twice, report SHA25648f807af2ea7d8beedb8b7942219a8abbaffd7dbac7cfc90124aa79a66b16393.
Known installed manifest verified by actual worker; no worker journal/scheduler/
update authority started. Test runtime ready for one manual outside-Job start.
This is bootstrap preparation, not an installed update proof.

Separate controller158981/.204:1144 is live and waiting (no peer/error). Working
worker48/controller4117 unchanged. First ordinary target is genuine7ea36f7 with
parser fix + management bind log, not the obsolete22365d2/aa5b096. Confirm actual
network connection before any bounded updater grant. Normal A→B/next update,
GUI path and future schema remain unproved; do not merge into main or mark updater
complete from this package. See top handoff for exact command/owner/reports.

## Resumed manual start: real connection, external-Job refusal

User-started97d41ab connected to .204:1144 with generation8c3fe6ff/PID15088.
Management info captured real installation9e18f358-9f11-400a-838e-424787dde77f;
fixture4a5e47d1-eec1-437a-8f53-09ce31e1225e succeeded0/83bytes before update.
Start normal-204-97d41ab-to-7ea36f7-v1 was known rejected before any proposal:
external Job, operation=null. Readonly Win32 Job/CIM query confirmed all three
live processes worker15088→pwsh8512→WindowsTerminal18476 have Job membership;
parent18860 had already exited, no claim about it. Original operation directory
absent; separate update-status returned null/errorNone. No update occurred.

Manual PowerShell startup alone therefore was insufficient. Asked for Ctrl+C
only test worker and explicit conhost launch through Windows Run, then actual
new process Job/connection observation. No global terminal setting change,
elevation or automatic breakaway. Source startup diagnostic now warns for cold
Job membership; native Start and activated-worker keeper rules remain unchanged.
Cross MSVC worker/all-target Clippy and fmt/diff-check passed. IPC-only observer
runs from independent pinned copy outside the mutable runtime, avoiding an
additional loaded image during replacement. Original failed Start/context/output,
request bytes, job diagnostic and observer pointer preserved in shared normal-cycle
report directory. Normal update and second cycle are still required.

## 2026-11-16: first normal Standard cycle completed

Independent conhost launch worker6004→conhost1456→Explorer5492 actually had no Job.
Exact first request, previously known refused with no proposal, was admitted once
with fresh original generation0b18661a. Update8a1e8593-5fe0-49ef-ad87-692deaf2c936
97d41ab→7ea36f7 committed revision17 after670001ms. All coordinator stages confirmed;
original supervisor18052 then logged keeper/roleSelectionKnown/writerClosed/
authorityReleased and completed. New worker3736/generation46e23b83 connected;
original task output exactly preserved; post-update fixturebb0d30e0 succeeded.
This is actual standard management/cutover, not Main33 or a validation seed.

| Stage | Seconds |
| --- | ---: |
| Baseline/preimages/source |1.761 /8.729 /28.515|
| Candidate build |154.904|
| Artifact/health/support |5.667 /19.646 /15.702|
| Drain/old-worker stop/state backup |34.398 /10.964 /6.160|
| Prepare runtime/replacement |23.449 /129.992|
| Activation preparation/files/launch |6.975 /43.174 /18.914|
| State/writer/service |14.122 /16.153 /33.017|
| Controller/lifetime/resident |26.164 /39.162 /15.017|
| Finalization |21.693|

Runtime trace preserves all hash/graph checkpoints; no deadline was refreshed.
The disconnected interval was real backup/replacement/activation work. A passive
observer task alone was cancelled after its original process tree finished; root
supervisor/new worker were not killed. Final sourceD actual dispatch works.

Additional standalone CLI regression found stack overflow with this fully populated
journal: old updater status variants and runtime worker verify-runtime. PE headers
measured exactly1MiB reserve/4KiB commit for both old images. Native graph owners
already use8MiB, hence their successful actual update does not prove small-stack
CLI/cold restart. Fix applies bounded8MiB command owners to both binaries and8MiB
Tokio handler stacks in normal worker; process identity, grants, native owners,
protocols and global thread/environment settings remain unchanged. Linux updater-dev
684 passed/8 ignored; Linux/MSVC workspace all-target Clippy passed. Need actual
same-journal native CLI regression and second ordinary update before merge.
