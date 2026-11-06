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


## SDK25 backport and SDK26 native guard

SDK25 clean `e96700fe97f5d15461edb7b5dd1406d737d6cb73` preserves actual schema25.
Full local1176/17 ignored/138 groups/contracts/typecheck/UI and Linux/MSVC updater+
worker Clippy passed; report sibling
`.winbridge/updater-dev/local-20261106-153854-e7f1d420/report.json`, Debian free
22,701,711,360→22,710,251,520 bytes. Its Ready client/keeper guard is shared;
SDK26 migration/coordinator/Ready producer remain ONLY in main26. SDK25 source
archive prepared for subsequent full Windows checks:
`winbridge-20261106T205036Z-e96700f-2bea50d6.zip`, SHA
`93068e8533c3191315dea7da16424ac788d53a58866c2dbea04473a61abfcc5a`.
New SDK25 native/full verification pending; its old48-reader fixture is distinct.

SDK26 clean `4c1fac1729952d28d4003de9ebd69a44d5dde283`, archive
`winbridge-20261106T204009Z-4c1fac1-f67e05a1.zip`, SHA
`5a7f75454dea0a28b0e5b5c3debeb0c6c2f04caee362271d8ff4b30d7bc208f8`.
Native task `273e7b16-63d8-4655-ae8d-0665cf5e3340`, run
`20261106-204013-2d3407c1`, succeeded0. Actual original fresh object binds Ready
pipe before SQL and serve_ready_once refuses cached authorization without new
COMMIT, before accept/SQL; six same-nonce actual-peer exchanges, lost/changed
reply handling and known owned exits/Jobs passed. Reader61 negative mutations/
3 files verified twice; installed worker unchanged. Report SHA
`5c2ae0c8b395f074721ae9c44fcad23d7783cef2511940411e79c5af4834c140`;
proof SHA `30d9eda3409b46b5b82a4c395baa428038b6c2027156503be239879dbe7161ce`.
Windows free59,766,431,744→59,559,411,712 bytes. AUTHORIZATION SERVER/ROLE/START
HISTORY ARE SYNTHETIC; no actual old Active provider, positive migration/admission,
positive Ready producer/client or mixed-SDK claim. Proof reader is from this frozen
source, older58-reader proofs retain their older scope.

Full Windows on the SAME4c1fac1 snapshot is running, context
`.winbridge/updater-dev/20261106-204707-c102d309/accepted-run-info.json`, live tool
session51633; observe that task, do not resubmit on observation loss. Log
`.winbridge/bridge-admission-205/bridge-ready-sdk26-native-full.log`.
After terminal success use `audit-ready-full-sdk26.py` under that directory,
`--root /home/user1/winbridge --meta <accepted-run-info> --source 4c1fac1729952d28d4003de9ebd69a44d5dde283 --output <new-audit.json>`.
It verifies19 files twice, all five exact new Ready/deadline tests plus parent/
authorization/WAL/abort guards, and8 selector mutation refusals. A corresponding
SDK25 audit helper `audit-ready-full-sdk25.py` requires its four shared Ready/
deadline tests; SDK25 Windows full can start only AFTER the current main run is
terminal and its owned cleanup is known. No new test windows/network/installation;
leave the normal worker/controller running.


## Completed Ready full gates (before Handoff source)

SDK26 source4c1fac1 task `614fe0a3-3bff-4ecf-b8f3-a6114fd3193b`, run
`20261106-204707-c102d309`, succeeded0:469 updater/24 ignored,34 control/7 ignored,
4 startup/2 CLI, desktop/four clean artifact identities. Independent19 files twice/
8 selection mutation refusals includes all five Ready/deadline cases plus parent/
authorization/WAL/abort guards. Report SHA
`717166fd0e6ea78746c22dc94ab190297c01a388cfbb441215da5a2aa0ee9a28`;
Windows free59,480,248,320→59,291,615,232 bytes.

SDK25 sourcee96700f task `272081b6-274b-4449-bab5-8152a48ef7c3`, run
`20261106-210433-e0444234`, succeeded0:455 updater/22 ignored,34 control/7 ignored,
4 startup/2 CLI, desktop/four clean artifact identities. Independent19 files twice/
8 coverage mutation refusals. Report SHA
`a0538d46e94f7cf8fe7113320fe7f78e1974c73ef5312d4733f5bf898da67dc4`;
Windows free59,168,030,720→59,551,977,472 bytes. Normal source48/gen47d2d8e3
unchanged; controller.205 connected/idle0/maintenance and recovery errors null.
No windows to close; keep normal worker/controller running.

These two full gates prove Ready source regressions, not actual positive live
Ready or mixed generations. Subsequent Handoff implementation is separate and
requires its own checks; no future1/public install marker was enabled.
