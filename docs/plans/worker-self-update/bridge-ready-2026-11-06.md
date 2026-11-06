# Original bridge Ready observation and keeper confirmation

2026-11-06/.205. Work in progress after parent preflight2a08d73. SDK26 producer
and both SDK25/26 clients; future capability=None, install off. No Handoff,
bridge control interlock or mixed-SDK completion is claimed.

## Actual source behavior

Frozen strict Ready DTOs contain original creation evidence, worker/request,
original owner/schema, actual acquired owner/schema, new update ID and admitted
clock. They never contain a future Root, SQLite row/layout or arbitrary paths.
Current contract1 requires one acquisition increment, plus one migration epoch
invalidation when schemas differ; parent+1 is not assumed for25→26. Every old
input/creation/source/config/ticket/owner/deadline binding is compared. Query
nonce/version/token/session are strict and unknown/duplicate fields rejected.
A DTO is observation, never process custody or a lifecycle permit.

FreshBridgeAdmission binds its fixed launch-derived local Ready pipe BEFORE SQL,
while retaining its same opaque creator context. It requires this process's
known new BridgeAdmissionCommit and original MigrationOwnership, checks same
actual authority/current durable row/Requested root/retained parent before each
Ready response, authenticates the original held worker handle/IPC peer, and
caches the same immutable observation before writing. All accept/read/write
calls use the original20s wall/monotonic budget. Cancellation retains listener,
original known COMMIT and OS ownership. Saved rows/Existing never create Ready.

Original BridgeLaunchAttempt observes that endpoint using its SAME held created
process handle and actual IPC server PID; original WorkerUpdateBridge requires
its reserved original worker authorization and current sealed Active/config
scope before/after. Changed/lost replies clear usable Ready observation and keep
the original attempt/pins. Keeper confirmation accepts only the internal known
Ready, never a caller-supplied DTO. Confirm mutation is issued once; a lost ACK
allows only Observe of that same slot/child. Monotonic status accepts confirmed
Ready only after this original confirmation attempt, refuses regression and
new Start. Bridge keeper additionally checks its original20s deadline immediately
before process validation and immediately before changing successor custody.
Legacy same-schema contract behavior is unchanged.

Diagnostics distinguish a bound Ready endpoint, current Ready observation,
known sent response and unknown confirmation. Ready does not change the generic
bridge lifecycle guard: source/file/runtime effects remain refused.

Shared protocol/validator/client/deadline guard is selectively ported into the
genuine SDK25 worktree; no SDK26 journal/coordinator/schema files are copied there.
SDK25 stays25 and must continue refusing actual SQLite26. Its existing native
creation/authorization fixtures and their scope remain distinct from new SDK26
FreshBridgeAdmission. Ready is not advertised as a complete future driver.

## Verification status

Four initial portable tests passed:38 changed Ready evidence cases across same-
schema and25→26 ownership,8 changed correlations, strict root/Handoff/duplicate
wire refusal, lost confirmation ACK with one same-process physical check and no
regression/reissue, and real SQL known-COMMIT/stale-owner/Requested-root checks.
A fifth portable keeper deadline test is included in full checks. No native
positive Ready producer/client whole-session proof yet. Full local/Clippy final
checks for both versions and new native/full gates are pending.

The SDK26 native authorization fixture now binds the actual Ready pipe and
requires serve_ready_once to refuse cached authorization WITHOUT a new admission
COMMIT and BEFORE any SQL or accept. Original six authorization exchanges stay
same nonce/peer, lost/changed replies still refuse SQL. Strict reader has61
negative evidence mutations;4 reader unit tests passed. This fixture still has a
SYNTHETIC authorization server/role/Start history, no actual old Active provider
or positive migration/new admission. Evidence from older frozen58-reader snapshots
is retained as that snapshot's proof, never upgraded to these new claims.

## Next complete scenario

Wire actual fresh startup entry/Ready loop, durable one-shot original Handoff,
then fresh-owned action/owner/phase interlock and exact abort cleanup. Do not relax
legacy effect/SQL guards to make those work. Common supervisor history currently
requires owner epoch=parent+1; bridge needs an explicit checked path for its actual
migration/acquired owner without falsifying parent epoch or changing legacy rows.
Retain original6s/20s/240s budgets and known-outcome-only continuation.

Positive live admission still requires real SDK25 retirement/history. Main33
`apps/worker/tests/update_shutdown/activation_keeper.rs` deliberately acquires a
new owner after writer release to PROVE the old OS lock is free. That is why its
final cold archive has current6 versus last original parent5. A new bridge scenario
must run from actual same old worker/keeper BEFORE this deliberate ownership probe,
without weakening the existing Main33 probe or normalizing its history. A cold
snapshot cannot recreate Active/creator/process custody. Combine that live
fixture with actual future managed provider and Start; then real25→26 source/
build/health/drain/shutdown/backup/replacement/Active and next-generation/max2
keeper proof. Existing component/native checks do not replace those requirements.


## SDK26 local checks

Full local1191 passed/18 ignored/138 groups, contracts/typecheck/UI passed; report
`.winbridge/updater-dev/local-20261106-153153-7f482d37/report.json`.
Debian free22,600,257,536→22,702,194,688 bytes. Linux/MSVC updater+worker all-target
Clippy passed. Logs `.winbridge/bridge-admission-205/bridge-ready-final-clippy-{linux,msvc}.log`.
Reader4 tests/61 negative evidence mutations passed. Full SDK25 checks are running
separately using the same target AFTER the SDK26 processes finished; no simultaneous
SDK25/26 Cargo builds. No native new Ready source or full Windows claim yet.
