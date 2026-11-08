# Historical keeper and current-owner SQL fence

2026-11-08/.204. Partial implementation. Future=None, query2 reentry=null,
public install/provider stays off. Current journal schema remains26.

## Claim transaction fix

The generic migration opener now captures the exact actual owner ID/epoch after
its own migration and BEFORE the next external checkpoint. Its claim uses an
IMMEDIATE transaction and rechecks that stamp, absence of active root/supervisor,
and a version-specific history predicate inside the same transaction before
writing the next owner. A changed owner at the same epoch is refused too.
Refusal/unknown post-COMMIT return retains the exact writer/database pin/OS lease;
there is no reopen/retry token. The valid initial unclaimed epoch0/empty-owner
state is preserved for generic admission. Native bridge still requires a genuine
nonzero selected parent. V1 meanings and the legacy three callback stages remain;
V1 additionally revalidates its selected parent before its actual claim.

The same transaction's already validated installation view is passed into the
claim predicate, avoiding another complete history walk. No cross-transaction
cached readiness is introduced.

## V2 boundary

The production opener requires `OriginalWorkerReentryAuthorizationAttempt`.
It derives update-state from that scope's actual runtime pins and compares the
whole spec with the actual bootstrap/worker grant before touching SQLite.
There is no supplied current-owner override. The scope is revalidated before
all SQL and at every checkpoint, with no foreign IPC under the SQL lease.
The eventual application driver must bind all V2 phase endpoints before SQL
and retain its one original SQL attempt after uncertainty; that connection is
still open work.

Historical selected parent5/schema25 and keeper nomination remain immutable.
The actual keeper's current-owner receipt can be closed7/schema26. Before any
backup/migration, a consistent SQL snapshot verifies current DB owner/schema,
original parent role, exact old admission/request/created process, terminal root
and completed abort canonical hashes, no source/build/candidate effects, and
absent or same stopped supervisor including image/config/token/worker binding.
Historical/root/abort/supervisor evidence is checked again inside the claim
transaction. A no-SQL closing cannot invent current7 or discard an earlier SQL
receipt; without one, current must remain the original parent/schema.
A same-schema current7 claim yields8; a first no-SQL parent5/schema25 still needs
actual migration before claiming7. No historical binding is rewritten.

## Diagnostics

On-demand stderr JSON `updater_admission_phase` records milliseconds/outcome for
initial/locked history inspection, lock acquisition, original preflight,
backup+migration, post-migration checkpoint, claim and its history predicate,
and post-claim checkpoint. `updater_admission_complete` records total time,
fromSchema, whether the original lease is retained and a possible backup.
It exposes no raw token/config contents and adds no idle timer. Startup budgets
are unchanged. A possible backup or retained lock is not a success claim.

## Checks and the actual remaining positive gate

Five selected SQL-snapshot tests and12 migration tests/1 ignored plus3 V1-parent
tests passed. Nine tests were added. Real SQLite/OS lease checks cover exact
parent5/closed7 receipt snapshots, changed same-revision terminal content,
refused cold6/no-SQL lineage, refusal before any SQL, actual generic claim7→8,
changed owner/active root after migration, and unknown owner-COMMIT return.
The original epoch0 case is also tested. Metadata/prefixes are synthetic.
A test-only optional epoch parameter rebuilds the causal commands/digests from
the chosen source epoch; defaults are unchanged and no stored selection/digest
is patched to fake an epoch.

The old scoped fixture embeds a PARTIAL lifetime ledger. The full opener
correctly refuses it before backup/lock. This refusal is now tested; production
history readers are not relaxed to make the positive case pass. Snapshot checks
and generic7→8 claim are separate component proofs. They DO NOT prove the
composed reentry opener on full SDK25 history or any native original-Active/V2
workflow. Full local1290/18 ignored/138 groups/schema26/contracts/TypeScript/UI, final
Linux/MSVC all-target Clippy, formatting/scaffold passed. Evidence recorded in
`.winbridge/bridge-reentry-sql-204-2026-11-08/`.

## Next genuine fixture, then application integration

Do not rewrite the old genuine cold6 SDK25 archive into a positive owner5 case;
it remains the mandatory refusal fixture. Capture a NEW consistent SDK25
snapshot before Main33's diagnostic owner acquisition. Concrete hook:
`apps/worker/tests/update_shutdown/activation_keeper.rs`, after actual original
coordinator retirement/selection readback and BEFORE `UpdateJournal::open` /
`acquire_owner` (currently just after `drop(sql)`). At this point the real
original keeper/worker/Job remains live and the owner is2 or5. Export using the
read-only SQLite consistent mechanism into a new owned file, validate schema25,
full history/selection/owner, hashes and unchanged original files, then publish
verified evidence. The second generation provides the actual parent5 prefix.
Use the genuine SDK25 worktree/compiled SDK, never change modern schema constants.
Extend the explicit full Main33 fixture/reader to require this export. Preserve
stable worker slots/actual network probes and all existing ownership guards.

Use the new complete owner5 prefix in explicit Windows SQL component tests for
migration/admission/abort and reentry to8 under one lease, clearly distinct from
live original-peer authority. Then connect typed V1/V2 execution origin, the SAME
V2 abort receiver/latch/nonce, actual current-owner SQL entry, V2 Ready/Handoff/
control/SQL abort/closing and all provider phases. Native SDK25→26/U2–U4 remains
required. No external blocker is known.

## Frozen source and live Windows run

Code f934182ab21785fbe9484255eb58938bd23e4c9d is committed/pushed in main.
Clean archive `WinBridge/updater-dev/bridge-reentry-sql-204-2026-11-08-sources/winbridge-20261108T110104Z-f934182-82e221eb.zip`,
SHA256357088f2cf97b439a2594de0d36cbfac20e2198bf11ddc266cbb7f93c3a0adcc.
Full local1290/18 ignored/138 groups: build26.081s, tests294.882s,
contracts1.232s, TypeScript6.637s, UI1.872s. All9 new tests are independently
required by name. Final Linux/MSVC workspace all-target Clippy and formatting/
scaffold passed. Before Windows: Debian17.61GB, Windows56.50GB free; unchanged
installed source48/gen47d2d8e3 connected/idle0/errors=null.

Full Windows SAME archive PASSED608 tests (557 updater/27 ignored,34 worker
control/7 ignored,8 own-worker abort,4 startup,5 CLI). Task
7b0a9658-b15f-4cc1-8807-18af9be9237c, run20261108-110401-daed0697. All21 files
verified twice;16 negative selector audits; all9 new SQL/claim tests independently
required by name. Report SHA256
c6cd65643a0c3ae83a0ebf6ff710fc6beadd1159a6ebcbbb308fd76ea696e067.
Initial/warm build45.486/3.756s; updater488.869s; worker control216.878s;
abort3.861s; startup20.805s; CLI16.298s; desktop build/warm20.852/2.205s.
Windows free56.45→56.12GB. Fresh installed health: source48/gen47d2d8e3
unchanged/connected/idle0/errors=null. No windows to close; leave ordinary
worker/controller running. This is a component gate, not full Main33 or nativeV2.

The separate actual SDK25 producer is being extended on
`feat/sdk25-parent-prefix-204` in `.winbridge/sdk25-closing-204` (base54ef5da,
code63d927e). Its schema constants remain25/worker19. New fixture capture holds
the SAME short copy lease without acquiring a database owner, uses read-only
SQLite VACUUM INTO, validates the full source/copy graph and exact selection,
checks source main DB bytes/identity unchanged, and releases the lease before
the unchanged diagnostic owner claim. Main33 exports both owner2/5 snapshots
with hashes; the reader requires actual bytes, producer pin, schema25, matching
owner and immutable selection. No actual new snapshot has yet been certified.
Do not use the old cold6 archive as a positive case, merge SDK25 DDL into main,
or infer live keeper/worker custody from these closed SQLite bytes.

## Genuine producer and composed SQL test prepared

SDK25 capture code72d78c560f4bb9fb6f86437d154765f72e68817b is pushed on
feat/sdk25-parent-prefix-204, with unchanged actual updater25/worker19. Archive
WinBridge/sources/sdk25-parent-prefix-204-2026-11-08/winbridge-20261108T113612Z-72d78c5-2617c346.zip,
SHA c875cbd9fcd13bf75e99240b3809bf75579e569e31019fe674c2b01ffcc682ce.
Explicit full Main33 task998f9717-8b49-4755-8c2d-704777eec319 is running;
run20261108-113653-9c69116d. Original saved context:
`.winbridge/sdk25-closing-204/.winbridge/update-preparation/main33-204-20261108-113653-9c69116d/run-info.json`.
Observe the SAME task; do not resubmit if observation times out. Target B2281a63
and Cddc4c3c are the original distinct genuine SDK25 archives from the retained
successful Main33. Separate worker17 reference/hash stays required. The first
local launch refused BEFORE submission because the explicit worker17 pin was
omitted; the accepted command provides the exact retained reference. No guards
were changed. Before actual run: Debian16.95GB and Windows56.11GB free. Leave
ordinary installed worker/controller running; desktop unnecessary, no GUI.

Main26 adds an explicit ignored Windows SQL test below the private data boundary:
`journal::activation_finalization::tests::keeper_tests::handoff_tests::abort_cleanup_sql_tests::reentry_preflight_tests::genuine_prefix_tests::genuine_sdk25_parent5_migrates_admits_aborts_and_reenters_owner8_without_rewriting_selection`.
Input env WINBRIDGE_BRIDGE_PARENT_PREFIX_INPUT points at a JSON with directory,
databaseSha256, launchId, new proof path. Only pass a verified CLOSED exported
parent5 snapshot after the whole SDK25 Main33 audit succeeds. The test validates
the full actual historical graph/selected owner, makes a consistent disposable
VACUUM copy, calls real migration+new claim5→7 and actual admission COMMIT,
completes before-source abort SQL under the same original lease, closes that
writer/authority, then exercises the same-schema reentry fence7→8. Historical
selection/source bytes must remain identical. Runtime budgets remain20s.

Its worker/creation/closing metadata and scope callback are deliberately fixture
inputs; it does not reconstruct or prove live original custody, native V2 entry,
Job ownership or mixed SDK workflow. Only the historical prefix is genuine.
The shared cleanup fixture now accepts an explicit test runtime directory so
this full-prefix test needs no invented supervisor row or changed old selection.
Selected15 cleanup/reentry regression tests and MSVC Clippy passed; new genuine
native SQL execution is pending the producer snapshot. Future=None/query2=null,
public install remains off; no external blocker known.

## Genuine native prefix and composed SQL gate PASSED

SDK25 Main33 task998f9717/run20261108-113653-9c69116d succeeded. Independent
audit: fullMain33=true,148 files twice/106 report negatives/15 original-session
negatives/10 native-marker negatives, actual original Job retirement/queue/history
and production refusal retained. Report SHA
 e2a6bcca68021e2e518d70808e9c62d942567d756dbc8d1397fedc74e4e8a6d6.
Actual closed parent5 launch27eabf5d-bbd4-4d66-9445-2f55c48d0efd,2,527,232bytes,
SHA2de2de4f97130968efe9f5c1d4cdd70e4c5e156af9467eedb306d5cd8cf240b7.
Its .sqlite/.json are under WinBridge/workflow-validation/20261108-113653-9c69116d/
with stem main33-parent-prefix-27eabf5d-bbd4-4d66-9445-2f55c48d0efd.
Producer source72d78c5 unchanged; SDK25 doc checkpoint9e7fa04 records both snapshots.
The older running/pending entries above are historical and superseded here.

Modern26 SQL component on clean source e5157570e9bea2522620a4ecbc73650c7821a0aa
PASSED on Windows: taska890773a-0565-4d69-a31b-35e910c48d83,
run20261108-154136-8761b964. Exact ignored selector ran1 test/0 failed/0 ignored,
584 filtered. The actual complete SDK25 graph migrated25→26, real admission
claimed7 from original5, original before-source abort SQL completed and exclusive
writer/authority retired, then same-schema reentry claimed8. Original keeper
selection and source bytes remained unchanged, original lease guarded each
attempt. Peer/closing metadata was fixture data: no actual live worker authority,
V2 CLI session or mixed workflow was proved.

Archive winbridge-20261108T114650Z-e515757-a84b08ad.zip,
SHA2e9c89a586c10fae7523ce128c2bc3131957d3ca8a117a41238b1a66c9ba8ce0.
Native report SHA72e78bbdfa39864392cbb0f1f7dbe63d220337237ecbef411bcddf2d21ade8f9;
SQL proof SHAba8722787592d12943ec0da96a11ab6c5e6c85fcbd829dd7720d504c0e7f6e8c;
all3 report files verified twice and exact source/build/manifest/parent/task bound.
Evidence/context/commands under
`.winbridge/bridge-reentry-sql-204-2026-11-08/genuine-prefix-20261108-154136-8761b964/`.
No shared/live DB opened: the reader verified a CLOSED export in memory and the
native SQL test used only disposable consistent local copies. No runtime applied,
network or GUI. Installed worker48/gen47d2d8e3 unchanged/healthy/idle0; leave
ordinary worker/controller running. Windows48.87→48.72GB free.

Timing: complete Cargo command148.071s, test body23.73s. First admission10.994s:
input inspection1.262s, lock0.009s, locked inspection1.224s, parent preflight0.018s,
backup+migration7.232s, claim1.215s. Same-schema second admission5.976s:
input1.195s/locked1.173s, preflight0.025s, backup_and_migration stage2.373s
(no backup/migration was created), claim1.169s. These stages are sequential in
each attempt; the Cargo command includes build time. Original20s startup windows
remain unchanged. Next: V2 Ready producer/typed phase execution, same abort
receiver/latch and actual native entry. Future=None/query2=null/install off.
