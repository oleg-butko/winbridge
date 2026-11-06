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

## Corrected SDK25 full verification passed

Clean17c51e8b8427c3e24faf5fd47fd8992c7d863a0c, archive
`winbridge-20261106T170418Z-17c51e8-0e1f7874.zip`, SHA
`c2e51deae2496948134facd7bd97f5606e26ef60dbe781f5516e287430335219`.
Full local1172/17 ignored/138 groups/contracts/typecheck/UI passed; report
`.winbridge/updater-dev/local-20261106-120445-5d95641f/report.json`;
Debian22,714,912,768→22,740,361,216 free. Linux/MSVC platform/updater/worker
all-target Clippy passed. Reader162/36 files, profile3 passed.

Full Windows67a6c22f-661d-48f5-b534-0323a04cd83a,
run20261106-170500-492ba40f succeeded0:451 updater/22 ignored,34 control/7 ignored,
4 startup/2 CLI. Exact original abort test, zero-link handle/hardlink replacement,
classic delete-pending boundary and authorization metadata/nonce tests ran once.
Four clean worker/updater/fixture/desktop identities and desktop build passed;
warm workspace/desktop rebuilt0. Timings ms build54987/warm3349,
updater301533/control206176/startup20701/link945/CLI13330,
desktop45047/warm2097. Windows59,948,363,776→60,112,207,872 free.

Independent19 files twice/8 required-coverage mutation refusals, report SHA
`b0cf2b1be94395377def52d7ac9b938ecab165a53b6d892d48d6dbf34a611a84`.
Audit main `.winbridge/bridge-admission-205/sdk25-wal-zero-full-independent.json`.
Source48/gen47d2d8e3 normal worker unchanged/connected/idle0/errors=null. No windows,
network listeners or installation; normal worker/controller8403 remain running.
Old05cf407e remains failed; no original abort replay/Windows directory cleanup.
This closes SDK25 component/client/guard checks, not real Active server or mixed
update. SDK26 source has its own verification; capability staysNone/install off.
