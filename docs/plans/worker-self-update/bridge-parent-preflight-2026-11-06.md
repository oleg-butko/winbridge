# Bridge parent preflight and retained fresh SQL admission

2026-11-06, .205. SDK26 only; SDK25 worktree stays genuine25. Internal Rust
integration, no CLI/provider/Ready/Handoff/control route or public install.
Future bridge discovery remains None. Existing legacy SQL guards stay enabled.

`OriginalWorkerAuthorizationAttempt::begin_bridge_admission` synchronously moves
its actual original creation/file/process scope into `FreshBridgeAdmission` before
any await. `admit(&mut self)` refreshes the same worker nonce before all SQLite
inspection. Unconfirmed/lost/changed replies retain that original object and do
not inspect SQL. Runtime path comes from the original opaque attestation, never
an incoming arbitrary database path. Source/request/old owner/schema are immutable
original authorization/bootstrap data. Compiled target schema must match input.

Once SQL begins, a permanent per-object fence forbids reissuing migration or
admission. No await/foreign IPC is held across SQL ownership/COMMIT. Dedicated
fresh owner thread must run this synchronous SQL, outside UI threads. The
coordinator stores journal/authority/migration or the original failure box before
returning any error. It retains known new COMMIT before a subsequent scope check;
Existing is observation only and never manufactures that new-COMMIT type.
`new_commit_current` requires the same still-current origin and a known COMMIT;
it sends no Ready/Handoff and grants no generic lifecycle effects.

Core `open_existing_for_bridge_admission` invokes its live-scope callback before
ALL SQLite inspection, then holds the same actual OS lease through the existing
full coherent/no-active-root preflight, exact retained parent validation, consistent
backup, schema migration and fresh owner acquisition. Parent snapshot additionally
matches durable old owner ID/epoch with selected role and lifetime/finalization
binding. Request/worker config must also match Confirmed Active config, even when
request and worker DTO are consistently changed together. Parent history/role,
selection digest, worker process/config/build, installation/scope and original
startup deadline are checked; saved data alone never supplies live authority.

The retained database identity is rechecked after the before-migration checkpoint
and before any backup/migration. A Unix replacement regression covers that race;
Windows retains the existing no-DELETE database handle guard. Failure-box field
order closes its journal/database pin before dropping the OS lock. No effects or
external abort commands are automatically retried.

## Verification scope

- Three portable preflight tests passed: positive parent SQL snapshot on synthetic
  causal prefix (schemas25/26),14 changed owner/role/build/process/config refusals,
  live-scope refusal before SQL/lock, absent/stale parent with no backup/migration/
  epoch change and retained lease. Prefix25 is explicitly a synthetic downgrade,
  not an actual SDK25 writer proof.
- Full local1186/18 ignored/138 groups/contracts/typecheck/UI passed, including
  the additional Unix pre-backup replacement regression. Linux/MSVC updater and
  worker all-target Clippy passed. Report:
  `.winbridge/updater-dev/local-20261106-150634-2be8cbe4/report.json`; Debian free
  22,708,768,768→22,710,108,160 bytes. Windows checks for this integration pending.
- Main Windows opaque-client fixture now transfers its actual original object
  into FreshBridgeAdmission. Exchanges5/6 lose ACK/change owner; no SQL/owner lock/
  COMMIT/Ready/Handoff is allowed, same six-exchange nonce and actual peer retained.
  Its authorization server and role/Start history remain synthetic. Reader has58
  negative mutations;4 reader unit tests passed. Native execution pending.

## Genuine SDK25 cold history

Read-only discovery/export uses retained successful Main33 run
`20261106-091547-06e99520`, archive
`runtime-archive-ae966803-7389-4bd2-8eb0-e0261cf454d8`. Verified completed archive plan
SHA `a91d34e00ebd37ec1c4e65eb32a745138ed90258dee60379bd7f7e6be674a0f6`,
retirement proof, actual named Job-empty/process absence, directory/file identities,
and original hashes before/after copying. All original cold sidecars were pinned
against writes/rename; archived SQLite was never opened or modified. New generated
export only: `/mnt/hgfs/shared/WinBridge/bridge-parent-205-20261106`.
Database SHA `dcef1362be6e57951d6d7eabae2c87490cef6f5684725a250873227a2644a1be`.
Export task `9ce37b00-fdbc-412c-aa3d-c81175a28dc4` succeeded0.
Logs/context: `.winbridge/bridge-admission-205/retained-parent-{discovery,export}-1`.

Direct readonly metadata shows real schema25, retained parent epochs2 and5,
current owner epoch6. This final Main33 archive is therefore a REQUIRED REFUSAL,
not a valid original owner for a new bridge. It is not rewritten to make a positive
case. New explicit Windows-only ignored test
`journal::bridge_preflight::retained_tests::genuine_sdk25_history_refuses_retired_parent_owner_before_backup_or_migration`
will use consistent VACUUM copies, validate the full historical graph/parent and
require stale-owner refusal before backup/migration/new epoch. It has not yet
passed on Windows. A first Linux diagnostic refused Windows path scope while
validating the full graph; those platform checks remain unchanged, and the test
is correctly Windows-only. No cross-platform success claim from raw SQL metadata.

Input environment `WINBRIDGE_BRIDGE_PARENT_COLD_INPUT` must be an absolute JSON
path with directory (verified cold export), databaseSha256 and new proof path.
Manual test selector is exact/ignored/test-threads=1; it creates only disposable
consistent copies, never a real live origin or process/control permission.

## Next actual end-to-end work

Run native tests/full checks on this clean source, then capture a genuine SDK25
parent snapshot BEFORE Main33 cleanup changes its owner, without altering the
original history. Prove migration/new admission with the actual retained old
worker/keeper session. Wire actual managed future provider and Start, fresh CLI,
versioned Ready/Handoff, root/action/owner control interlock, exact abort cleanup,
then mixed SDK generations and release gates. Preserve original6s/20s/240s budgets,
owner locks, single launch slot and unknown-outcome observation. Current partial
SQL/native component checks do not close any of these whole-session requirements.
