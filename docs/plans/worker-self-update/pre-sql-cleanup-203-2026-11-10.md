# V2 child cleanup before SQL: additive contract checkpoint, .203

## Own-worker confirmation and after-exit observer source checkpoint (after821b2a5)

Implemented OriginalPreSqlWorkerGrant/Scope, constructible only inside the trusted
original update-control module from actual OriginalReentryPreSqlCleanupView plus
SAME Active/registration/request. No wire/serde or caller-supplied scope factory.
WorkerReentrySession exposes prepare_pre_sql_cleanup, drive_pre_sql_worker_confirmation,
observe_pre_sql_closing and diagnostics/closing observation. Actual driver/native
validation selector still needs wiring; these source APIs are not a release gate.

PreSqlWorkerAttempt uses retained NotIssued→Issued→Confirmed state and one nonce.
It reads SAME own worker Store, requires no active update lease even if a prior
confirmation is cached, and rechecks original authority/guard/instance identity
before and after snapshot. FIRST result exists before IPC. Failed delivery or
changed scope cannot release a lease, rewrite a guard or replace the known nonce.
No future updater DB access or worker journal mutation.

Refactor: shared physical policy is independent of both cleanup protocols in
update/bridge_no_admission.rs; shared original Active/registration capture is in
update_control/bootstrap/native/forward/reentry/no_admission.rs. Opening and
pre-SQL grants/receipts remain separately typed. Scope checks Arc identity,
inspection/stop, exact authority/process birth/build/generation, current
instance/incarnation context, original finalized Active/instance lock and guard.
Review added explicit request-context instance/incarnation checks alongside
existing authority fencing. fixture_origin bypass exists ONLY cfg(test), never
update-validation executables. Original opening behavior retains its checks.

Native pre-SQL closing observer mirrors the existing original opening observer:
SAME predecessor/held child/ticket/creation and first outside-issued own-worker
confirmation → exact expected report/digest → actual original keeper/PID reply.
It remains usable AFTER child exit/unknown Confirm ACK, checks monotonic known
report/normal exit and actual pinned child exit, and never reissues Confirm or
creates another process. Producer and observer share one data-only report builder
whose only subject is NoOwnerWrite(sql_attempted=false). No native authority from
that builder. Original context callbacks around IPC; no Store mutex across await.

Checks on final source:15 worker bridge regressions (8 prior abort,3 prior opening,
4 new pre-SQL),10 updater pre-SQL models, final Windows-target updater+worker
lib/tests Clippy-D warnings32.34s passed. New worker tests use actual own SQLite/
guard/sentinel and verify zero total_changes, exact guard bytes, same nonce,
foreign worker/build/generation/PID/context/authority/previous-guard refusal,
active-lease preservation before/after known result, and no guard restoration.
They use test-only origin, not a native creator grant. fmt/diff pass. Logs in
main .winbridge/review-2026-11-09/pre-sql-worker-final-regressions.log,
pre-sql-worker-update-model.log and pre-sql-worker-final-msvc.log.
Actual native pre-SQL execution/after-exit/fault behavior NOT PROVED yet.

### Current external state and next exact work

Old immutable f81 admitted gate c803794e/run20261110-182414-6cb2d99f is FINAL
succeeded0:194 files twice/53 mutation audits, actual4 Jobs empty/archive11 entries,
stable slot base markers only. Readonly e298f2a6 confirms sole installed15084/
source48/gen47 unchanged, free19514224640bytes. Aux47840/runner47839 exited0;
primary13783:1143 remains. No current Windows task or windows, worker stays.
Main report original-admitted-verified-203-2026-11-10.md and main commitc160582
are authoritative. Earlier active-run statements below are historical.

1. Add separate stateless strict pre-SQL capability DTO/query/marker/inspect probe;
   old reentry2/bootstrap1 reports unchanged. None/marker absence/unknown version
   never guessed or launched. Only explicit validation helper support after source
   checks; production None until whole workflow gates. Bind image/descriptor/
   process/flavor/schema and bounded stdout/empty stderr/known probe cleanup.
2. Backport only compatible protocol + data validators/client/native consumer +
   worker grant/read/observer to a NEW SDK25 validation branch from8e02810. Do NOT
   copy main26 journal/schema/owner SQL code. Helper producer stays in main26.
   Add explicit pre-SQL selector/mode; legacy no-SQL/admitted modes unchanged.
3. Freeze clean main26 helper NEW image and three genuine clean SDK25 A/B/C sources
   supporting the client/driver. Do not reuse old f81 helper or old Cdfc. No SQL
   prefix hydration/cold grant. Same stable runtime-test-204/port1144, fresh scope/
   marker/run/config and actual empty slot confirmation; disk>=6GiB before build.
4. Genuine current5/schema25 and current7/schema26 cases: keep original keeper5,
   hold V2 worker authorization, actual created child/guardian barrier, abort
   before SQL, prepare challenge, actual own-worker result, direct keeper ACK and
   actual normal0. Final raw readonly owner/schema/old roots/tasks/output unchanged
   except first V1 admitted root in the current7 case. No SDK25 future model.
5. Add expiry, lost authorization/Confirm/closing ACK, endpoint preparation/late
   entry-pin failure and sibling/config rejection; uncertain path stays owned,
   never guesses from missing Ready or changes cleanup families. Independently
   audit actual receipts/4Jobs/archives/SHA twice; old opening regression with
   NEW helper too. No startup20s/activation240s/firewall/deployment changes.

Pre-attestation partial scope, SQL-attempted no-owner-write, committed V2 abort/
Handoff/current-owner succession/providers/full U2–U4/public installation/tray
success/failure notifications remain afterward. Keep full objective active.

## Client/native view source checkpoint (after981e74d)

Retained client enum Preparing→Prepared→ConfirmationIssued(acknowledged) now
stores exact original input/creation and pending request BEFORE actual IPC.
Unknown Prepare/Confirm permits only Observe on SAME logical state; fresh readonly
request ID never replaces first challenge/worker confirmation. ACK must match
exact pending request body, input, creation, version and correlation. Delayed
ACK for a superseded query is rejected; outside-issued confirmation cannot be
adopted. Rejection leaves all state unchanged. No new Confirm over an unresolved
read: first resolve that read via Observe. This is deliberate uncertainty, never
permission to choose another cleanup path or replay a command.

ReentryLaunchAttempt now exposes prepare/confirm/diagnostics and an opaque
OriginalReentryPreSqlCleanupView. It requires actual predecessor closing witness,
held created child PID/birth/outside-Job checks, original abort/no Ready and exact
retained creation/challenge. It cannot be made from JSON. IPC stores client before
await, binds actual child endpoint/PID and retains learned ACK before late scope
checks. Closing may race Confirm ACK/child exit; the forthcoming observer must
query SAME original keeper, not poll/relaunch a dead child or replay Confirm.

Pre-SQL and opening cleanup clients are mutually exclusive, including unknown
attempts; neither API can reinterpret another protocol's receipt. Do not infer
pre-SQL safety merely from missing Ready or an unknown authorization reply. Actual
producer still proves latched abort/zero SQL/resources; wrong/unknown path remains
retained and requires reconciliation, never a fallback to another client.

Review: callbacks retain original native scope before/after await, no SQL or Store
mutex used in client layer, no startup refresh and no grants from this data FSM.
Three new client models cover lost Prepare/Confirm ACKs, reordered replies, mixed
wire decoding, changed owner/PID/input/version/correlation, outside confirmation,
and unresolved-read/changed-worker rejection. All10 pre-SQL tests passed59.55s
build/.32s bodies; final Windows-target updater lib/tests Clippy-D warnings
passed47.01s. Rust fmt/diff pass; no DTO/schema/TS change in this stage. Native
client IPC execution is not certified by cross-check. Production support off.
Logs: main .winbridge/review-2026-11-09/pre-sql-client-model.log and
pre-sql-client-msvc.log. Actual admitted c803794e is still running independently:
both generation activations/lifetime/finalization/keeper succeeded; second resident
needed one bounded readonly retry with SAME command/process. V1 is authorizing.

Next ordered work: actual OriginalUpdaterSession/WorkerReentrySession must create
an opaque grant from this native view + SAME registration/Active/startup guard;
worker reads only its own original journal, requires no active update lease,
retains first nonce/outcome before delivery, and never writes or reads future
updater DB. Connect prepare/confirmation methods and after-exit original keeper
observer, with held actual child/exact expected NoOwnerWrite(false) report/normal0
and monotonic observations. Then explicit readonly capability negotiation, NEW
pinned helper26 + SDK25 driver and native current5/current7/expiry/late input pin/
endpoint failure/lost grant/Confirm/closing ACK/sibling rejection gates. Run old
V2 opening regression on NEW helper too before merge; current admitted gate uses
old immutable f81 helper and does not validate these new source changes.

Earlier checkpoint sections below are design/history; client/view are now source-
implemented, worker own-journal grant/observer/native tests remain incomplete.

## Producer/early receiver source checkpoint (after4f07dd6)

Implemented retained enum FSM Unprepared→Prepared→Confirmed. FIRST challenge,
closing ID and worker confirmation survive lost ACKs, duplicate frames and
rejected mutations. Direct report always NoOwnerWrite(sql_attempted=false),
historical owner5 preserved; keeper remembers its existing current7 basis and
actual child slot. This source does not prove a fresh SQL owner observation.

Actual created child binds a separate pre-SQL receiver alongside early abort,
before requesting worker authorization. SAME listeners/creator remain after a
partial preparation error and move into the existing admission actor. Native
receiver authenticates actual original worker PID before frame use; strict abort/
creation/token/version correlation before preparing challenge. Guard requires
latched abort, sql_attempted=false and ALL SQL spec/writer/opening/owner/attempt/
commit/migration/Ready components absent. Once SQL issued, pre-SQL route is
permanently unavailable; original opening cleanup path remains separate.

After actual worker confirmation, SAME child uses existing direct ClosingV2
client: unknown ACK means Observe, retained report unchanged, post-IPC original
scope/no-SQL checks, then entry-pin validation and normal0. No SQL opens or
retirement constructors. Native early loop services original abort/pre-SQL
frames after expiry with existing bounded wait/backoff, no renewed startup.
Worker-facing Client/view/opaque own-journal confirmation/closing observer are
NOT yet connected, so no complete native pre-SQL success is claimed.

Review found a real pre-existing custody issue: entry input.require_unchanged()?
after keeper attestation could return and drop that original creator before
constructing its actor. The check now becomes a retained preparation error AFTER
transferring the original into the actor; no new startup/SQL follows it. Changed
entry pins remain visible in loop diagnostics. Failure during/before attestation
and before early listeners bind still needs its separate retained partial scope.

Checks on final source:7 pre-SQL tests (4 contract,2 retained FSM,1 keeper current7
basis/child slot),6 existing ClosingV2 regressions, final Windows-target lib/tests
Clippy-D warnings47.37s passed. Actual execution of new early receiver/entry fault
is not covered by cross-check; must add genuine native gates below. StageA's
34 related cleanup tests/schema+TS checks remain; no schema/DTO changes in this
producer stage, Rust fmt/diff pass. Logs in main .winbridge/review-2026-11-09/
pre-sql-producer-final-model.log, pre-sql-closing-regression.log and
pre-sql-producer-final-msvc.log. All source/production discovery stays disabled.

Next: finish admitted c803794e gate; add retained worker-facing Client FSM and
actual creator/previous-closing view, opaque original-worker own-journal read
without writes/future DB access, plus direct keeper observer that still works
after child exit/lost Confirm ACK (do not poll a dead child or replay Confirm).
Add explicit readonly capability negotiation; do not infer pre-SQL support from
old reentry2. Then freeze a NEW helper26 and genuine SDK25 validation driver;
exercise current5/schema25 and current7/schema26, startup expiry, failed endpoint
preparation, lost grant/Confirm/closing ACK, sibling/config rejection and the late
entry-pin failure. Actual original session/4Jobs/history/SHA-twice evidence and
negative independent audits required. No20s/240s/firewall/installed runtime change.

The original ordered plan below is retained as design context; producer/receiver
items above are source-implemented, client/worker/native gates remain pending.

Branch `feat/update-pre-sql-cleanup-203`, worktree
`/home/user1/winbridge-pre-sql-203`, based on main26/7a1f2ee. This is experimental
source; native execution and support discovery are NOT enabled. Do not merge
the separate SDK25 fixture foundation into this branch/main26.

## Why this next boundary is separate

Original no-SQL V1 → actual V2 SQL25→26/owner5→7 passed on taskb2d3b220, with
193 files twice/38 mutations/four retired Jobs/installed worker unchanged.
Next admitted V1 owner7 → SAME V2 owner8 is currently running elsewhere:
taskc803794e-495f-44b8-99d7-4fcec0e8c009/run20261110-182414-6cb2d99f,
SDK25 worktree winbridge-admitted-203, runner47839/aux47840:1144.
Primary13783:1143/installed15084/source48/gen47 remain. No desktop/windows.
Main handoff and `admitted-native-203-2026-11-10.md` hold its exact frozen pins.

Current V2 opening cleanup requires an actual SQL attempt and retained writer/
lease/no-admission receipt. A created V2 child can fail authorization or endpoint
preparation BEFORE any SQL, with physical pins and early abort receiver retained.
It must not invent an Unchanged SQL opening receipt, treat a missing process or
exit1 as success, reopen SQL just for cleanup, or drop the original pins.

## Implemented source contract and review

Added explicit `UpdaterBridgePreSqlCleanupV2` challenge/confirmation/request/
response/command/result, strict serde, generated TypeScript, independent local
endpoint namespace and digest domain. Prepare/Observe/Confirm follow existing
cleanup semantics; listener/client state is NOT connected yet. No boolean from
the caller can request sqlAttempted=false/override ownership: this DTO has no
opening/writer/grant/SQL outcome fields. Intended eventual closing is existing
ClosingV2::NoOwnerWrite {sql_attempted:false}; no old contract changed.

Data-only validators bind actual keeper creation digest, original abort and
child stamp, target schema, and exact **current** owner from the original creator
(e.g.7, not historical keeper5). They reject ReadyConfirmed and reused correlation
IDs. Confirmation binds same worker generation/build/process, challenge/nonce
and a bounded timestamp no earlier than original preparation. Cleanup may occur
after startup expiry; validation grants no startup, SQL, Ready, Handoff or launch.
These functions only validate data and cannot construct opaque native grants.

Four new synthetic tests exercise changed owner/PID birth/schema/abort/creation/
Ready, stale worker/nonce/timestamps, cross-protocol decoding, unknown override
fields, duplicate fields and separated endpoint/digest. All34 related cleanup
unit tests pass on Debian. Windows-target updater lib/tests Clippy-D warnings
passes47.75s with update-validation/unbundled SQLite, compiling native cfg paths.
Bundled cross-check cannot find lib.exe here; no toolchain/system changes made.
Actual bundled SQLite execution remains a Windows gate, not a cross-check claim.
Rust→TS generation and strict standalone TypeScript check passed (explicit local
Node26 path; default shell has no node). Rust fmt/diff checks pass. Protocol
JSON-schema+TypeScript feature compilation is checked separately.

## Ordered continuation (same original resources throughout)

1. Finish/audit current admitted7→8 attempt first; never overlap stable slot1144.
   On reader-only failure audit same saved artifacts; otherwise preserve actual
   owned resources/partial evidence until scoped retirement is confirmed.
2. Implement retained producer/client FSM: Unprepared → Prepared → Confirmation
   issued → Confirmed; retain FIRST challenge/nonce/confirmation before every ACK.
   Lost replies use Observe on SAME object, never another Prepare/confirmation.
   Pure duplicate/changed-scope and mixed-version tests must preserve first state.
3. Bind a distinct pre-SQL cleanup receiver with the original early abort receiver
   before requesting worker authorization. Retain partial bind errors; no rebind.
   Move SAME state/listeners into OriginalReentryAdmission. Expose no public
   constructor from serialized flags: native producer must require latched abort,
   sql_attempted=false AND spec/writer/opening/owner/attempt/commit/migration/Ready
   absent. Once any SQL attempt was issued this path is permanently forbidden.
4. Add a lifetime-scoped actual creator/child/previous-closing worker view and
   opaque worker grant. SAME original worker observes its own journal/guard,
   requires no active update lease, confirms one nonce without writes and never
   opens updater SQL. Revalidate actual PID birth, config/build/generation/authority
   and pins around IPC. A copied challenge is never a worker permission.
5. After confirmation, SAME child reports NoOwnerWrite(false) directly to actual
   keeper; retain resources through unknown ACK, then use Observe. Keeper retains
   its last SQL-owner basis unchanged. Only known direct ACK + real normal0 +
   owned Job/pin retirement close the attempt. Never reuse the V1 NoSql authority
   constructor or send an OpenedWithoutAdmission closing for this case.
6. Native validation with real keeper5/current5+schema25 and keeper5/current7+
   schema26; abort before grant, after a lost grant reply but before SQL, endpoint
   preparation failure, startup expiry, dropped confirmation/closing ACK, sibling
   PID/config/worker rejection, zero SQL/old roots/tasks/output unchanged, actual
   four Jobs cleanup/archive and independent mutation audit. Use one new pinned
   helper26, stable runtime-test-204/1144; no timeouts/firewall changes.

## Explicit remaining gaps

Failure BEFORE successful keeper creator attestation still needs retained
partial creation pins/failure custody; this pre-SQL contract alone does not fix
that initial boundary. sql_attempted=true with no owner write needs a separate
actual retained opening proof; do not route it here. Committed V2 abort/Handoff,
V2→next current-owner succession, providers/all action families/full U2–U4 and
production installation/tray notifications remain. No public support advertised.

Leave installed worker and primary controller running. The independent admitted
run creates no windows; do not stop it or reuse its slot on observation timeout.
Stage review found no need to change schema26, frozen closing contracts, startup
20s/activation240s or deploy a different installed worker. New contracts cannot
be treated as native functionality until producer/worker/receiver gates pass.

## Retained creator observation before V2 authorization

После успешного захвата файлов и процессов прежний entry завершался при любой
ошибке ответа keeper. Теперь `OriginalReentryAttestation` удерживает исходные
дескрипторы, один запрос Attest и первое проверенное доказательство Created.
После ошибки RPC entry повторяет то же чтение с паузой. После полученного
доказательства повторная проверка использует сохранённые данные и текущие
физические дескрипторы. Ready из ответа не принимается как исходное создание.

Чтение о созданном процессе и привязка его каналов отмены могут выполняться
после истечения startup deadline. Исходные wall/monotonic ограничения по-прежнему
действуют для worker authorization и SQL. При истечении срока подготовка
возвращает исходный объект с уже привязанными каналами и ошибкой startup.
Обработчик может закрыть процесс через существующий pre-SQL протокол.

Прошли 48 Linux reentry проверок и MSVC Clippy updater/worker. Коммит относится
к source stage. Сквозной Windows `20261110-234845-05e91198` использует прежний
helper f137467. Для новой ветки нужны отдельные проверки lost Attest, expiry и
физических отказов. Ошибка до полного захвата исходных дескрипторов пока
завершается отказом. Она остаётся отдельной границей для работы с частичным
захватом. Scope выхода из SQL, journal и public install сохраняют прежние правила.
