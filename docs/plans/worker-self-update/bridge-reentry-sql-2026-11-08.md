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
