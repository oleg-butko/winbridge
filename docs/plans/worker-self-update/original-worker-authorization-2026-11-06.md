# Original worker authorization before fresh SQL

2026-11-06/.205, genuine SDK25 worktree. Source is wired; actual original Active
server/production Start/migration/Handoff/mixed-SDK success is not claimed.
`futureSchemaBridgeContract=None`; public install off.

## Lifetime and endpoint

The same `WorkerUpdateBridge` owns a fixed per-session local IPC listener, bound
before keeper discovery/input/Start. Its endpoint is computed from original
runtime/update-state and the original session UUID. This is a named pipe on
Windows; it opens no TCP port and adds no caller-supplied path to the envelope.
The resident trusted driver retains that same object across cancellation/lost
ACK and services messages after the original Start/Observe has known Created.
No strong Registration→bridge reference or Worker/Registration/session cycle
is introduced. The original registration launch lease is dropped last.

`BridgeAuthorizationView` borrows the original held `PinnedProcess`, known
Created outcome, original input/file pins, ticket hash and keeper capture. There
is no constructor from a status/PID/serialized evidence. It requires the listener
process to be the original worker, the real accepted client PID to be that held
child, and the child to remain outside both old Jobs. Process/metadata alone does
not authorize worker mode: the worker method checks its same opaque original
Active/session/config/request twice before reserving the first decision, with
no Store/mode/runtime/domain mutex held across IPC or foreign updater SQL.

`WorkerBridgeAuthorization1` carries only worker binding, original creation
observation/token hash and one nonce. No Root/layout/argv/path/Handoff field.
Worker keeps one exact request/evidence correlation before write. A lost ACK or
cancelled future retains that slot; another nonce/input/owner cannot attach to it.
The server checks the original20s deadline before reservation and positive reply.
Running tasks remain legitimate for admission; drain is a later action.

Fresh transfers its real `OriginalKeeperCreation` synchronously into an opaque
non-Clone/non-serde `OriginalWorkerAuthorizationAttempt` before I/O. Refresh always
uses the same nonce/worker PID and clears usable confirmation before first await.
It checks exact old owner/schema/input/creation, preserves origin/file/process
pins and the original wall/monotonic20s budget. Wrong reply/expiry/cancellation
cannot expose a usable authorization from the previous cached observation.
This is startup authorization only; no SQL owner, Root COMMIT or control/Handoff
permit is constructed by these DTOs or observation getters.

## Verification scope

Two portable consistency/strict-frame tests (21 metadata mutations plus strict
wire extras/duplicates) and eleven bridge tests passed. Original correlation-slot
case checks lost ACK/same request and changed nonce/birth/input/owner. This case
is selected by normal `update_control::tests` in updater-dev and full, on both
platforms. Linux/MSVC updater+worker all-target Clippy/-D warnings passed.
Generated TypeScript updated; full local protocol checks are in progress.

New explicit native profile `run-update-worker-authorization-native.py` runs an
actual fixed-path opaque client with real original keeper attestation, process/
config/input pins and four same-nonce exchanges: dropped first reply, success,
wrong owner epoch, same original success. Actual accepted pipe PIDs and known
children/Jobs exits are required; the invalid future updater SQLite sentinel
must remain unchanged and no owner lock may appear. Readonly verifier has48
negative evidence mutations and refuses any claim of a real Active authorization
server. Role/Start history and this authorization server are **synthetic**; this
fixture does not invoke the real worker's OriginalUpdaterSession server factory.
It proves opaque client/IPC/pins/retry behavior, not that missing actual-session
integration. Native execution is pending at this checkpoint.

## Remaining integration

Keep genuine SDK25 for the old generation. Merge the stable source into SDK26
without changing its real schema or weakening legacy control versions1–6 and
old SDK25 future-reader refusal. Fresh must consume this live authorization and
OriginalKeeperCreation before touching SQLite. Add exact original parent/selected
role/old owner preflight under the same OS lock before VACUUM/migration; generic
open_existing_for_admission alone is not that bridge preflight. Migration may
advance owner epoch by2, not always1.

Then connect fresh CLI, flat Ready/Handoff, current owner/action-phase interlock
and durable abort cleanup, and run actual25→26 and26→26 workflows. Keep capability
None until the whole provider/consumer path and those guards are implemented.
A real Active factory/keeper Start check remains required; synthetic server or
readonly current owner DTO must never replace that proof or the phase interlock.

Full local protocol check passed: 1171/17 ignored/138 groups,
contracts/typecheck/UI, report `.winbridge/updater-dev/local-20261106-112534-8011647f/report.json`.
Debian free22,637,375,488→22,749,184,000 bytes.
Both updater and worker all-target Clippy passed for Linux and MSVC.
Native client execution is the next proof; actual Active server/mixed remains open.

## Native opaque client passed

Clean88568db738550328b14603a296d9becedea41336, archive
`winbridge-20261106T163332Z-88568db-a7314c6c.zip`, SHA
`e51d74aa9dd72bfb7f3e34559b9c8b093d3f0092583c2ba77ccd9bad8ef0858f`.
Taskeeab0f75/run20261106-163354-1f7a9708 succeeded0: actual client/pipe peers,
origin/pins/four same-nonce exchanges, lost reply/changed owner refusal and known
children/Jobs cleanup passed without updater SQL. Reader48 negative audits/3 files
twice; reportbeba22762c2caffced64a651154f47b0ac22b9625ce0d5cf9237a9e412d8525d,
prooff74bad6de3b409321803407d7904464e871d9c40585f18373836312ddec291b7.
Windows free60,386,189,312→60,191,002,624 bytes; installed worker unchanged.
Actual Active authorization server and production bridge Start remain unproved;
synthetic authorization server scope is explicit, including a negative audit that
refuses upgrading that claim. Log main `.winbridge/bridge-admission-205/sdk25-authorization-native.log`.

SDK25 full Windows on the same snapshot is running, saved context
`.winbridge/updater-dev/20261106-163656-843dec9b/accepted-run-info.json`.
Observe the original task; no new submission after a lost observation.
Reader162/36 files and profile3 tests passed locally; daily test selectors unchanged.

## SDK26 integration

Main source26 includes the same original actor-owned listener/view/client. SQL
migration/actual retained SDK25 refusal profile is preserved with the new client
profile; no legacy control/schema guard changed. Full local1181/18 ignored/
138 groups/contracts/typecheck/UI and Linux/MSVC updater+worker all-target
Clippy passed; report `.winbridge/updater-dev/local-20261106-114106-4b0a967c/report.json`.
Debian free22,745,198,592→22,728,265,728 bytes.
Source26 native checks still pending.

SDK25 full05cf407e/run20261106-163656-843dec9b FAILED in existing
abort_without_file_effects_releases_only_its_pending_lease: readonly abort result
inspection reported hard-linked updates.sqlite-wal. Original abort may already
have run; it is never replayed. New cache test passed; updater group passed.
Readonly observationdb0f9c4f confirms original Cargo PID13716 absent/no test
processes; fixture no longer present, no cleanup performed. Logs/context retained
under main `.winbridge/bridge-admission-205/authorization-full-failure-observation-1`.
Suspected missing classification of an already opened zero-link/deleted file
will be tested; real multi-link rejection must remain. Failed evidence stays failed.

## Full gate failure and zero-link file repair

SDK25 full task05cf407e/run20261106-163656-843dec9b failed in the existing
abort_without_file_effects_releases_only_its_pending_lease result observer.
Updater group passed; worker group33 passed/1 failed/7 ignored. Error was a
hard-linked WAL refusal while reading the abort receipt. Original abort outcome
may already be durable; it was not replayed. Readonlydb0f9c4f confirmed old test
PID13716 absent and no remaining test executables; fixture already absent from
its own TempDir lifecycle, no manual cleanup. Failed logs/context remain saved.

Actual Windows probe88dcd29a observed1→0 links through an already opened handle
for both classic DeleteFile and POSIX-style unlink, without runtime/network/UI
changes. Zero links are not multiple directory aliases. Old platform code refused
all links!=1 as Other/hard-linked, bypassing the existing complete readonly path
revalidation for optional WAL/SHM. New classification still REFUSES0, as NotFound;
1 alone succeeds; links>1 remain refused with the actual count in diagnostics.
It does not retry DB/file effects or accept an unlinked file as a valid pin.

New real filesystem regression failed against old code (Other vs NotFound) and
passed after fix, including hard-linked replacement on the second complete path
validation and unchanged canary bytes. All8 path guard cases passed on Linux;
platform/updater/worker all-target Linux/MSVC Clippy passed. Logs main
`.winbridge/bridge-admission-205/{zero-link-probe-1,sdk25-wal-zero-before,sdk25-wal-zero-after}.log`.
Full local and native checks on the new clean fix are pending; old failed full
is never counted as success. Native whole-session authorization/mixed remains open.

The identical platform/path regression repair is carried into main SDK26.
Source26 full verification will follow; SQL schema and command replay unchanged.


## Completed foundation checks (source-bound; before bridge parent integration)

SDK25 corrected full task `67a6c22f-661d-48f5-b534-0323a04cd83a`, run
`20261106-170500-492ba40f`, clean `17c51e8`, PASSED:451 updater/34 control/4
startup/2 CLI; desktop and four clean artifact roles checked. Independent reader
verified19 files twice and8 coverage mutations. Report SHA
`b0cf2b1be94395377def52d7ac9b938ecab165a53b6d892d48d6dbf34a611a84`.
Windows free59,948,363,776→60,112,207,872 bytes. Full local1172/17 ignored/
138 groups/contracts/UI and Linux/MSVC Clippy passed. Failed05cf407e remains failed.

SDK26 clean `2a134c730d86e4d317e6b97ed88017aece5d4d2c` full local1182/
18 ignored/138 groups/contracts/UI and Linux/MSVC platform/updater/worker Clippy
passed; local report `local-20261106-121206-79c74b64/report.json`.
Actual opaque client task `79a6dca9-58a0-4a6b-bbde-534f851fea8c`, run
`20261106-171709-f22db24b`, PASSED48 negatives/3 files twice; synthetic
original authorization server remains explicit. Report SHA
`bee54c2bf6cbaf970d12aea4f294a1106e48b08b10c440a5c19589711be39a90`.

SDK26 full task `e4896ab0-1e58-4048-8d95-6fdd5e62b53d`, run
`20261106-172001-4858f11b`, same2a134c7 archive, PASSED461 updater/34 control/
4 startup/2 CLI and desktop/clean role checks. Required authorization, actual
unlink, classic delete-pending, hard-link refusal, cache and earlier abort tests
all ran exactly once. Independent19 files twice/8 coverage mutation refusals.
Report SHA `e71e1411b9254569af140866b8b8aece973baf244e0c23f9383e35136cc2d3d7`.
Archive SHA `9f677021269fa2fdec1c8446b43c8440014e48b9e7105581f2633af7f5cbeac3`;
manifest SHA `d9e8f8bde73cf097f280664a15924d9b90d1269d812e0c35a6fb74d42049b2e0`.
Windows free60,265,758,720→60,223,963,136 bytes. Normal installed source48/gen47d2d8e3
unchanged, controller.205 connected/idle0/errors null. No test windows/network;
keep the normal worker/controller running. Logs/audits under
`.winbridge/bridge-admission-205/sdk26-wal-zero-{native-full.log,full-independent.json}`.
These checks do not cover the subsequent parent preflight/typed SQL coordinator;
no actual original Active provider, production Start or mixed-SDK completion claim.
