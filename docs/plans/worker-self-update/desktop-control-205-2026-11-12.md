# U3: actual desktop session и авторизованная подготовка выхода

2026-11-12, .205. Разработка изолирована в `feat/updater-desktop-control-205`,
`/home/user1/winbridge-desktop-control-205`, от validated query551b648.
**PrepareExitContract остаётся null.** Reservation broker реализован отдельно
ниже; Parent forwarding/PrepareExit receiver/ledger/pipeline ещё не реализованы.
Metadata query, broker observations и OS observations не дают exit authority.

## Authoritative base

Base query551b648 прошёл full e04471ca/run20261112-175258-b5912126:
39 files twice,589 updater/20 journal/5 lease/4 image/11 state/3 startup/34 control/
8 abort/3 opening/4 runtime startup/6 bootstrap/3 fixture/2 new CLI passed;
35+7 deliberate ignored. ReportSHA
4b3aedd5c69a2d75713741c253f3c15f1b97221268e3f0136fe83ed9f170c04f.
Actual query PID10516/birth134389806338799737/session1 связан с original probe;
launchLeaseContract1/prepareExitContract=null.7 query-directory files с3 invalid
config/state traps не изменились. Windows26,813,018,112→26,293,956,608 bytes.
No UI/network/install. Source pins остаются в support ветке; c3b native UI отдельно
прошёл2fab1a7b/24 files twice, normal save/quit и5 original captures retired.

Legacy actual PE probe bf7af7e3-1afa-4efe-b5cb-2a6ede4b1d21 succeeded0:
helper frozen551 updater copy SHAf28384aba65f3c83098107f2aa1c5bad8de0625678b9c850e83a80a9591e7b49;
legacy frozen c3b desktop SHA
cb650e83eff0aee3b9a67f4cb6e3fc97445718c2514ec78f40f9851b030deb43.
Marker absent, result null, WINBRIDGE_PROCESS_TRACE stderr empty; before/after
старого artifact-query directory совпали. Helper/old PE брались из verified
retained copies, не mutable Cargo cache. Windows free26,297,638,912 bytes.
Original context в support `.winbridge/desktop-support-205-20261112/legacy-3ece574e-9bfb-47a9-9351-87a01cd4d930/`.

## Что добавлено в этом source

LocalPeerStream для Windows NamedPipeClient возвращает server PID через ОС;
accepted NamedPipeServer по-прежнему возвращает client PID. Public constructor,
Deserialize и caller-supplied PID отсутствуют. Existing supervisor connect и
его проверки не меняются. Peer metadata сама не доказывает image/scope/authority.

PinnedProcess::image_path читает имя через original held handle, проверяя live
до/после. PID lookup/reopen fallback нет. Это НЕ mapped-image file ID/SHA256,
не installed runtime proof и не право завершать процесс. Caller обязан сверить
runtime/file pins и compiled desktop session; нельзя объявлять имя mapped bytes.
Linux adapter возвращает Unsupported, не имитирует Windows guarantees.

MSVC all-target platform/transport Clippy passed; новый cross-process тест
компилируется, native execution ещё нужен. Он создаёт original suspended child
в owned Job, сохраняет PID/birth/Job/image SHA/input до resume, обе стороны pipe
сверяют различные actual PID несмотря на ложный payload PID1. Foreign client
отвергается до frame. Child ждёт ACK, чтобы не закрыться до peer observation.
Только тот же owner завершает/ждёт original Job/process и drains output; context
retained даже при failure. Runtime/config/network/GUI не используются.

Linux unsupported process pin и Unix peer-from-socket tests passed;21 Python
profile/reader tests passed. Full-only группы desktop-local-peer (2 Windows
positive +ignored helper) и desktop-process-image-name (1 live self handle test)
добавлены; daily updater-dev не меняется. Windows group execution ещё впереди.

API references: [GetNamedPipeServerProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getnamedpipeserverprocessid),
[QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew).
Оба возвращают наблюдения, не установочную authority.

## Выбранная граница следующего реального сценария

Исходный updater должен отправлять запрос открытой GUI через dedicated local IPC,
а **worker broker** подтверждать право этого original supervisor. Для первого
same-SDK сценария основа — существующий `Worker::control_authority`: actual OS peer,
Supervisor Active/current owner ID+epoch, generation/build/config/scope и request.
Нужно также `require_control_current`/`require_control_config_current`, разрешённая phase и exact installed-set manifest
из validated RuntimeBaseline receipt +original runtime guard. Request expected
baselineManifestSha256 относится к SOURCE manifest, не runtime. Generic clean EXE/same-user/PID/старый
JSON не заменяют эту проверку.

Worker broker не переиспользует startup authorization как бессрочный grant:
`accept_original_worker_authorization` связан с remaining_startup и одноразовым
reserved frame; его deadline/NoSQL bounds не продлевать ради GUI. Genuine SDK25
foundation и forward NoSQL bridge не менять на SDK26 SQL fallback. Future-SDK
вариант требует своей original-session проверки; неподдерживаемый отказывает.

Порядок реализации:

1. Dedicated desktop session endpoint: user-only pipe, runtime directory identity,
   OS peer +original process pin и compiled image/session. Probe process из query
   не является этой session. Открытие/handshake не меняет forms и не закрывает GUI.
2. Broker создаёт original in-memory grant только из authenticated updater call,
   держит original supervisor/desktop pins и root/config bindings. Desktop проверяет
   grant через СВОЙ configured worker endpoint/actual server PID, а не по адресу,
   которому предложил доверять caller. Перед frame и окончательным разрешением —
   fresh root/owner/generation/config/phase +live original processes.
3. Durable exit-command intent до dispatch/ACK: update/launch/owner/epoch, request
   UUID, runtime/manifest, desktop stamp/session, ограниченный deadline и отдельный
   nonce. Ledger/receipt — новое schema изменение с migration/refusal gates, не
   скрытое расширение schema26. Opaque capabilities из ledger не восстанавливаются.
4. Backend резервирует pending request до I/O. UI показывает update reason,
   запрещает новые edits/submits и запускает существующий settings/scoped-save
   route. Error/dirty settings/timeout => window stays; updater request не получает
   recovery «без сохранения». Late callback проверяет ТОТ ЖЕ current request.
5. После save backend удерживает original store freeze +exact state file pin,
   записывает checked receipt до app.exit и ещё раз проверяет grant/deadline.
   Отсутствие state file требует явной materialization/absent-state policy;
   virtual default snapshot текущего core не считается saved-file proof.
6. Coordinator удерживает original desktop process handle, проверяет saved receipt
   И реальный exit. Затем получает exclusive launch lease и old/new image read
   exclusions, освобождая конфликтующие ordinary artifact read pins. Только этот
   непрерывный opaque guard может дойти до filesystem cutover. Receipt/PID/history
   сами его не создают; unknown outcome наблюдается в SAME attempt, не replay.
7. После replacement/worker confirmation/durable publication — отдельно владеть
   post-retirement exact next desktop launch --background; уведомления и ошибки
   остаются видимыми. Не менять SQL close → updater authority release ordering.

Lost ACK повторяет только observation исходной попытки; deadline не разрешает
создать новый grant/закрыть позже/переиспользовать слот. Callback от чужого request,
worker generation/root epoch/desktop session/birth/image/runtime и old recipe
flag должен быть отказан. Desktop/coordinator/worker crash, late save, duplicate,
reparse/hardlink, scope rebinding и новым launch между exit/gate нужны actual
native tests. Public install/U2–U4 и full goal всё ещё не завершены.


## Original native peer gate принят

Sourcecf877d8352f3644ac59367df6384cb592c6b20ec, clean archive
`WinBridge/sources/desktop-control-peer-205-2026-11-12/winbridge-20261112T183513Z-cf877d8-96d241d9.zip`,
SHA068f33495fe382298011d1ece59f7f232c3033b6ddaf4c0e923e0ccf07bb0fb5,
manifest147e8af213cc0b2d4059a2c4b0d19f67408e196b54c09b330cebce490755f891.
Official full taskb5df7c0b-a2ff-4b7c-9843-3f822e107142,
run20261112-183613-15b46a93, observer73987. Original context
`.winbridge/updater-dev/20261112-183613-15b46a93/accepted-run-info.json` в этом
checkout. Наблюдать SAME task, не Start повторно. Код/selector frozen не менять
задним числом. До terminal — никакого другого Windows Cargo.

Debian before submit7,195,750,400 bytes; last actual Windows26,297,638,912,
новые prebuild/storage guard measurement в отчёте. User предупреждён: ordinary
worker/controller only, no visible windows/network. After gate оставить ordinary
worker/controller. Expected43 data files; новые группы desktop-local-peer2
Windows positives/1 deliberate ignored helper, desktop-process-image-name1;
остальные full/query selections и exact no-write snapshots должны пройти.
MSVC all-target Clippy повторён после ACK/foreign-peer/write-marker changes и
passed; Linux unsupported/Unix peer tests и21 Python checks passed. Native
execution сейчас ещё не подтверждено. Minor doc typo имени freshness guard
исправлен после freeze: production code/архив cf877d8 не подменяются.


## cf877d8 native peer gate завершён

Original full b5df7c0b/run20261112-183613-15b46a93 succeeded0;43 files verified
дважды, frozen archive profile принят. ReportSHA
ce37b43fbe4d76df4fbe14033137462caabf984593d0531b6530be845585fbff.
Named-pipe group:2 passed/1 deliberate original-child helper ignored; distinct
actual client/server PIDs и forged payload PID1 проверены. Original handle image
name:1 passed.589 updater/20 journal/5 lease/4 image/11 state/3 startup/34 control/
8 abort/3 opening/4 runtime startup/6 bootstrap/3 fixture/2 query CLI passed;
35 updater+7 control ignored остаются explicit native cases, не успехи.
Actual query PID3988/birth134389831493875369, imageSHA
70b34bef08e7d5a5dd875e8f1bbfd7bd9464e9e2556096550259ec4d3795af48;
launchLease1/prepareExit=null, прежние7 config/image entries unchanged.
Windows free26,204,057,600→25,846,960,128 bytes. No GUI/network/install.
Audit `.winbridge/desktop-control-205-20261112/full-native-audit.json`.
Ordinary worker generation24c3972c remains connected; controller left running.

## Новый original updater admission (ещё НЕ broker/desktop grant)

`Worker::admit_desktop_exit_origin` — trusted Rust entry, Windows only. Принимает
sealed actual local stream, а не caller PID. Exact Observe contract/current
supervisor/root/owner epoch связываются с original PinnedProcess, Arc registration,
loaded RuntimeGuard и отдельными original config pins. Требуются verified candidate
(CandidateVerified/Draining/Quiesced), exact active root/revision и baseline manifest
SHA actual loaded worker. Before/after blocking verification проверяются same
root/epoch/config/Active/readiness/process. Failed check необратимо отзывает этот
объект; concurrent checks serialized.30-second maximum ceiling включает hashing/
SQL; wall rollback не продлевает original monotonic deadline. Drop не закрывает
процессы и не пишет SQL. Pins нужно освободить до последующего cutover.

Это НЕ слушающий endpoint, не desktop session, не UUID deduplication registry,
не durable save intent/receipt и не exit permission. Новый объект не должен
подменять broker actor reservation/ledger. Genuine SDK25 bootstrap/forward NoSQL
path и startup authorization не менялись; новый API использует только legacy
same-SDK authority. `PrepareExitContract=null` остаётся обязательным.

6 Linux tests passed: exact Observe/canonical ID,18 lifecycle phases, bounded
clock/late verification/rollback, permanent revoke и concurrent revoke. MSVC
all-target worker Clippy-Dwarnings passed; Windows admission execution и positive
actual installed-session path пока НЕ проверены. Daily/full profiles теперь
явно выбирают worker-desktop-origin;22 Python reader/selection checks passed.
Debian before local build7,195,254,784, before MSVC6,810,664,960 bytes.
Следующий код: actual desktop session endpoint +broker original reservation,
затем новая ledger schema/migration и UI save request. Нельзя выдавать metadata
этого admission за право закрытия GUI или доказательство physically exited.


## Original admission native daily run принят (пока не результат)

Clean source84823af8f65a6e70bfebfcd4b06b3f1704e96be0,
archive `WinBridge/sources/desktop-origin-205-2026-11-12/winbridge-20261112T210756Z-84823af-add1abbb.zip`,
SHA1edb7cf682318248781939c121780bec6e4fea9366265fb5e89fb57e6873faac,
manifestc1186f341b43b0d8d15c9ad92396cd78f9a02009c2194373d4fc1f7e3171bf92.
Task9c47995a-47e0-440f-b3d8-6f510e30dc7c/run20261112-210809-4b494230,
observer89717, original accepted context `.winbridge/updater-dev/`
`20261112-210809-4b494230/accepted-run-info.json` здесь. Official updater-dev,
no desktop/frontend/controller build. Ordinary worker/controller нужны, никаких
окон/новых сетевых listeners. Before submit Debian6,787,436,544 bytes; fresh
Windows measurement в итоговом отчёте. Наблюдать SAME task, не повторять submit,
не запускать другой Windows Cargo до terminal. Expected daily21 verified files,
new worker-desktop-origin6 tests (scope/deadline/revocation, не actual installed
positive path). После оставить ordinary worker/controller. PrepareExit=null.


## 84823af admission daily gate завершён

Task9c47995a/run20261112-210809-4b494230 succeeded0;21 ready data files verified
дважды с frozen profile source84823af. ReportSHA
577d82440276ef032477bef294991b57350e690420d7ef23aaea8614da07dd28.
589 updater/35 ignored,34 legacy control/7 ignored,6 desktop-origin,8 abort,
3 opening,4 runtime startup,6 bootstrap,3 fixture,2 readonly query CLI passed.
Windows26,048,466,944→25,666,473,984 bytes. No GUI/network/install; ordinary
worker generation24c3972c остаётся connected, controller3896 работает. Audit
`.winbridge/desktop-control-205-20261112/original-admission-native-audit.json`.
6 admission cases проверяют request/deadline/phases/revocation; это НЕ positive
actual installed origin/desktop/receipt/exit/cutover proof.

## Actual primary session: текущая реализация

Primary Tauri setup открывает dedicated SID-only pipe по original runtime file
identity, удерживая PinnedDirectory. SessionUUID создаётся в процессе; descriptor
compiled, PID/birth/host/session — current process. --artifact-info/--desktop-support
возвращаются до Tauri setup, следовательно endpoint не создают. Shared runtime
presence всё ещё регистрируется до config/state. Handshake только readonly;
unknown/duplicate fields и exit command не проходят typed Hello DTO. Single
bounded exchange32/64KiB/3s, serialized listener; failed/busy/missing pipe НЕ
доказывает exit. Diagnostic ready/unavailable сохраняется, launch при ошибке
этого optional control channel не закрывает UI.

Updater observe принимает original PinnedInstalledSet, сам выбирает desktop
role/runtime/endpoint. ДО frame OS server PID → actual process stamp → original
PinnedProcess; проверяются process image NAME +separate held installed file
identity/bytes/hash/single-link. После random UUID challenge ответ обязан совпасть
с original process, exact compiled descriptor и runtime. Никакого stateless probe
или повторной команды/launch при отказе. Original process/image/directory pins
сохраняются в opaque ObservedDesktopSession. Image name отдельно не объявляется
mapped-image proof. Scope current pins и known set остаются обязательными.

DesktopExitOrigin::bind_desktop потребляет original updater admission и связывает
его с этой actual session; DesktopExitSession повторно проверяет обе стороны
под permanent-revocation guard и тем же deadline. Caller не выбирает PID/path
через payload. Это ещё НЕ broker listener/reservation/dedup/save intent/receipt;
PrepareExitContract=null, закрытия GUI/cutover нет. Genuine SDK25 foundation не
менялась. Read pins будут требовать явного освобождения перед image exclusions.

Новые full-only группы: desktop-session-contract, desktop-session-wire,
desktop-live-session идут первыми, до длительных updater cases. Последняя
исполняет реальный Tauri session server в test process (без GUI): original peer,
повторные challenges/same session, duplicate-listener refusal, exit-field rejection,
no draft/log/state writes и explicit server-task join. Actual GUI/installed origin
full scenario остаётся отдельным будущим proof, не подменяется этими unit tests.
23 Python profile/reader checks passed. Локальный desktop MSVC Clippy остановился
на отсутствующем llvm-rc в Tauri build script, до Rust module checking; resources
не обходились, build.rs/системные инструменты не менялись. Native Windows full
должен проверить этот модуль настоящим Windows resource compiler.

Debian before new checks7,673,270,272 bytes. Разрешённая очистка6 старых unused ELF
test executables (<2026-11-04) освободила1,030,453,184 bytes. No active Rust build,
controller/running process inodes excluded; manifest main checkout
`.winbridge/desktop-control-205-20261112/debian-unused-test-cache-20261112T211213Z.json`.
Windows validation dirs/runtime/config/reports не очищались.


Проверки session source: Linux contract1/wire2/binding1 passed, MSVC all-target
worker/updater/transport Clippy-Dwarnings passed после явного типа параметра
closure в mutation test. Rust→TS contracts regenerated; typecheck/build UI и
scaffold проверяются до source freeze. Desktop excluded workspace отдельно
отформатирован `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml --all`.
Native full должен дать51 verified data files, new protocol1/wire1/Tauri server2,
updater590, original admission6; legacy groups/counts сохраняются. Positive actual
GUI/installed origin admission и Save/Exit/U2–U4 этими проверками не закрываются.


## Primary session native full принят

Source23a597eb592c19ed4d1fd10de9a3c38d01bf22d9, clean built-UI archive
`WinBridge/sources/desktop-live-session-205-2026-11-12/winbridge-20261112T212553Z-23a597e-7f24234d.zip`,
SHA052385afd2009e16e5c13f9c848e4447268a5269fbd5704d1e2a6f0d11530057,
manifestdc3782de8cdef0ebf47cca9d6c45a13201258a8b5d89d01c4379c5d568dbe897.
Taskdffe8fe1-d0af-422a-bb84-60d500e2c6f4/run20261112-212611-d4e9c729,
original observer91352, accepted context
`.winbridge/updater-dev/20261112-212611-d4e9c729/accepted-run-info.json` здесь.
Сейчас это pending gate, не результат. Наблюдать SAME task, не submit повторно,
не выполнять другой Windows Cargo до terminal/retirement. Expected51 verified
files; new session protocol1/wire1/server2; updater590/35 ignored, origin6,
old peers2/1 helper ignored и остальные baseline selections. Daily9c47995a уже
закрыт succeeded0. User предупреждён: ordinary worker/controller only; никаких
GUI windows/network/install, desktop запускать не требуется. После оставить
ordinary worker/controller. Debian before submit7,488,409,600 bytes; Windows
last25,666,473,984, runner делает fresh6GiB check. Typecheck/build UI/scaffold433
passed, generated TypeScript соответствует new DTO. Source code stays branch-only.

После native gate перейти к actual worker broker reservation/dedup и desktop
callback по configured endpoint; никакие readonly observations или объект
DesktopExitSession сами не разрешают save/exit. Новый durable intent/receipt
и physical original exit/cutover/launcher всё ещё нужны, public install off.


## 23a597e session full gate завершён

Original taskdffe8fe1/run20261112-212611-d4e9c729 succeeded0.51 data files verified
дважды, frozen20-test profile accepted. ReportSHA
5d0b8272f582dfeaba450ec0d5a986315df82ee78208e7370cffdfd7bb31bef1.
New protocol1/wire1/actual Tauri test server2 passed;590 updater/35ignored,
34 legacy control/7ignored,6 origin,20 journal,5 lease,4 image,11 state,3 startup,
2 peer/1ignored helper,1 image-name,8 abort,3 opening,4 runtime startup,6 bootstrap,
3 fixture,2 query CLI passed. Windows25,573,400,576→24,371,412,992 bytes.
Query PID20292/birth134389935227557893, imageSHA
9b928c05586dac059c642297091e6bbe641f87b65ce8929dd9b1b70322755a22,
prepareExitContract=null,7 trap/image entries unchanged. No GUI/network/install.
Audit `.winbridge/desktop-control-205-20261112/live-session-native-audit.json`.
Actual Tauri server unit execution removes the local llvm-rc compile limitation
for THAT frozen source. This does not prove original installed admission, broker,
save/exit/physical cutover. Ordinary worker/controller left running.

## Broker source и найденный regression в original admission

Broker отдельный от legacy supervisor v1–6. Endpoint derives from configured
normal worker, SID-only ACL inherited. It is started ONLY for an attached loaded
runtime guard; binding the listener never opens/migrates SQLite. Original book
reserves before desktop I/O, retains one active attempt, immutable request/root/
deadline and original requester/process/runtime/config handles. Same ID with new
payload refuses; lost ACK observation never inserts/reissues. Explicit Retire
only releases a reservation (contract cannot dispatch GUI); retains tombstone,
no old ID resurrection.64 observation bound, no eviction. Invalid caller never
consumes slot. Callback checks actual desktop pipe peer +original held process,
exact session/correlation and current root/config/epoch/deadline. Serialized DTO
alone creates no authority. Shutdown aborts/joins actor, then waits callbacks AND
live admitted scopes to drop Worker/file references before flight reaches0.
This prevents a cancelled blocking observer from retaining locks after a claimed
control shutdown. Live scopes are not stored in Worker/Registration (no Arc cycle).

Configured callback first pins original worker, authenticates the configured
normal pipe and Info build/generation/context, then the broker of that SAME
process. An updater payload cannot nominate another worker endpoint. No malformed
reply/timeout triggers replay. The reply remains only a reservation observation,
not PrepareExit permission. Parent supervisor forwarding and GUI PrepareExit are
not yet wired; no durable intent/receipt is silently added to schema26.

Review caught an important source-only admission bug: it compared loaded runtime
manifest SHA with UpdateRequest.expected.baselineManifestSha256, which is the
SOURCE snapshot manifest. Valid installations would refuse. The corrected check
uses the existing validating RuntimeBaseline reader, binds its exact owner/
launch/request/config/loaded-worker/installed-set receipt to the original current
RuntimeGuard, and independently revalidates physical pins. Source and runtime
hashes stay separate. New binding regression accepts differing source/runtime
hashes and refuses8 owner/request/manifest/runtime/file/birth/launch mutations.
The test is metadata binding only; it creates no process/installation authority.
The previously green six origin cases did not cover this positive binding and
are NOT evidence that the old admission could run. Protocol field now documents
its SOURCE domain explicitly. Genuine SDK25 no-SQL foundation is unchanged.


Broker/source-baseline checks:10 Linux origin+book cases, protocol1/wire1,
Linux worker all-target Clippy и MSVC worker/updater/transport all-target Clippy
passed. Configured callback's camelCase fields explicitly tested and generated;
24 Python selection/reader cases passed.2 Windows native broker cases compiled:
actual configured-worker exchange/refused forged PID +Observe missing without
creation, and original callback retained after observer abort while global control
close waits flight. Test-only pause absent in production; no counters weakened.
Their actual Windows execution ещё pending. TypeScript/UI/scaffold checked before
freeze. Default daily now selects broker contract/wire/book without GUI/controller;
next daily expects27 data files, worker control36/7ignored (new2 native cases),
origin7 (baseline regression), book3/protocol1/wire1, updater590/35ignored.

Durable exit intent must precede any GUI-save dispatch. Current original scope
pins exact root revision; a later revision is revoked. When wiring the ledger,
commit the matching intent before reservation (using original desktop observation),
or add an explicit original-custody transition; never refresh root from history
or silently accept a changed revision. Parent supervisor still needs to retain
its own original desktop handle across dispatch and actual exit; worker's JSON
reservation cannot recreate it. SDK/schema migration and old SDK25 NoSQL path
remain explicit separate work, not “covered” by a daily/component pass.


## 290f9bc broker/native daily принят

Clean source290f9bc5383523651e482bf7ff14e1deebd6139a,
archive `WinBridge/sources/desktop-broker-205-2026-11-12/winbridge-20261112T220053Z-290f9bc-c26c4c87.zip`,
SHAf27c58487550e7237e2306cd74afb7fb77a09b88a389c3e864691e7edc6ac798,
manifestb92d9e11b55a1229eef6d7f7bb451834d4e14488cf243ad8d7b3ceac9d97d82e.
Taskb6bcdf47-da06-48c2-adbf-9cbd2ed299d6/run20261112-220123-545130ae,
observer24025. Original accepted context
`.winbridge/updater-dev/20261112-220123-545130ae/accepted-run-info.json` здесь.
Official updater-dev,27 expected files; protocol1/wire1/book3/origin7 and native
worker control36/7ignored (forged peer/absent Observe +close-after-aborted-observer),
updater590/35ignored and old daily groups. Наблюдать SAME task; не повторять submit
и не запускать другой Windows Cargo до terminal. Desktop/windows/network не нужны;
ordinary worker/controller оставить работать. User предупреждён. Debian before
submit7,457,705,984 bytes; Windows last24,371,412,992, fresh prebuild6GiB guard
в отчёте. No Windows dirs/runtime/config cleanup/install. PrepareExitContract=null.
Final source MSVC all-target worker Clippy passed after the new test-only pause
and extra Observe refusal check; Linux all-target worker Clippy passed. Source
contracts regenerated;24 Python/typecheck/build UI/scaffold433 passed. Daily gate
ещё pending; positive actual original supervisor→broker→GUI/save/exit и full
migration/cutover этим прогоном не подтверждаются.

Следующая разработка: original parent/supervisor route и durable exit intent/receipt
со schema/migration/refusal guards, затем UI save/exit и original OS exit/gates/
launcher. Не тратить следующую итерацию на ещё один readonly wrapper: broker
listener и configured callback уже существуют. Нужен реальный lifecycle request,
с сохранением SDK25 NoSQL foundation и continuous original ownership.


## b6bcdf47 native daily FAILED; cleanup fixture исправлен

Taskb6bcdf47/run20261112-220123-545130ae failed1, observer24025 закрыт.
11 data files verified дважды; reportSHA
1b2696d2b9eda7ace4f54a3a267c0e9f8aedb25d41bd2cfa625d1f2b94339430.
Protocol1/wire1/updater590 прошли; control34 passed/2 failed/7ignored. В обеих
новых cases panic только в Fixture::stop, update_control.rs:1364:46:
Option supervisor=None, потому что эти fixtures специально НЕ запускают child
supervisor. Assertions перед cleanup достигнуты; это не делает suite успешным.
No installed worker failure/GUI/network/install. Windows24,286,425,088→23,592,079,360.
Audit `.winbridge/desktop-control-205-20261112/broker-failed-native-audit.json`.

Fix: локальный stop_worker_only asserts no supervisor, stop +await SAME worker
serve task; обе native cases вызывают его. Counter wait/forged peer/Observe-no-
create assertions не удалены; последняя counter0 assertion выполняется после
успешного join. Общий stop для launched fixtures не ослаблялся и не получал
молчаливый fallback. MSVC all-target worker Clippy послеfix passed;24 Python
checks passed. Следующий запуск full, потому что broker меняет IPC/protocol;
daily не считается достаточным. Old task НЕ replay. No Windows cleanup/reuse
слота204; actual test binary/cargo уже terminal и original reports retained.

Отдельный UNVALIDATED WIP4385608 в feat/updater-desktop-exit-205,
/home/user1/winbridge-desktop-exit-205: durable two-stage model, schema по-прежнему26,
не запускается. Schema27/migration/ledger/parent/UI/physical gates ещё впереди;
никакой готовности из этого WIP не следует. Cleanup fix нужно перенести туда.


## 17c4e79 full Windows: broker cleanup и baseline regression passed

2026-11-12: task56e04042-3545-4cfb-91e5-51ece580a48d,
run20261112-222600-2aeefe86 succeeded0; original observer завершён.
Clean source17c4e797bf302945f2566df1b38920e0933c63e1,
archive WinBridge/sources/desktop-broker-cleanup-205-2026-11-12/
winbridge-20261112T222510Z-17c4e79-2be09327.zip,
SHA38a62319084e80b5f4f3a715bf8d300d637c7496e699a1b3353d0032f2162697,
manifest50fe5e156187e5d58440554e813a15aca9cd31484493c55f7c0589931e18c349.
Independent57 data files twice, exact frozen full profile/provenance/query/effects
passed. ReportSHA790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Updater590/35ignored; worker-control36/7ignored (обе fixed native cases), origin7
(включая source/runtime hash regression), broker-book3, оба protocol/wire по1,
actual Tauri live-session2 и прежние groups passed. Audit здесь:
.winbridge/desktop-control-205-20261112/broker-fixed-native-audit.json.
QueryPID18272/birth134389969706021270 соответствует original probe, imageSHA
73b8c4985770b2c29e87e91d7c10525476d93125f8592640c6f8b3ad74f6c38b.
PrepareExitContract=null;7 query files/traps unchanged. Windows available
23,522,115,584→23,248,748,544 bytes; Debian before7,431,528,448. No GUI/network/
install; ordinary worker48/gen24c… connected to.205, active0/errors=null.
Обычные worker/controller оставить работать; тестовых окон нет.

Этот component gate не доказывает positive actual installed origin→broker→GUI
save/exit. Отдельная feat/updater-desktop-exit-205 из4385608+a4a4cff содержит
UNVALIDATED schema27 SQL/model WIP. Cleanup17c4e79 cherry-picked какa4a4cff.
Не смешивать её schema/готовность с frozen schema26 native proof выше.
