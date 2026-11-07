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
  negative mutations;4 reader unit tests passed. Native execution PASSED on clean2a08d73; details below.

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
require stale-owner refusal before backup/migration/new epoch. It subsequently PASSED on Windows (details below). A first Linux diagnostic refused Windows path scope while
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


## Native component results, clean2a08d73

Frozen source `2a08d7307ba0c438dc3bcf39cab223843157e256`; archive
`winbridge-20261106T201310Z-2a08d73-a1bef054.zip`, SHA
`0b1a46658f461b70e4904ef09378969f21f2886088f887796a4c9af051af2391`;
manifest SHA `d80dcbfc6a281d0e3e455eec51bba5d34a2be75f49df46240fbfecfdee84be12`.

Opaque native client task `ac07875f-8c4b-4917-a982-33387cb84bc0`, run
`20261106-201319-58bd90de`, succeeded0: six same-nonce/actual-peer exchanges,
FreshBridgeAdmission retains the original object and refuses SQL after lost or
changed refresh. Reader58 negative audits/3 files twice; all owned child exits
and Jobs known empty. Report SHA
`3a2138789c50570b7622ffaf5693d30c128b8b341475550a693be99b15d82a06`,
proof SHA `18d64e245cfd72c8c4652f91ce2318687723a6c581bffbc70e1ff78eb64733fa`.
Windows free60,289,695,744→60,256,739,328 bytes. Authorization server/role/Start
history remain synthetic, actual original worker Active is NOT proved.

Genuine SDK25 historical graph test task `9aab7d64-05d2-42eb-abb8-4f4bf86399cc`
succeeded0: exact ignored selector1 passed/0 ignored in10.27s on the same clean
source. Test validates full real two-generation SDK25 history, makes consistent
VACUUM copies on LOCAL Windows disk, requires refusal of both parent2/5 against
current6 before backup/migration/new owner, and holds its original lock until
close. Export files pinned/unchanged, original archived database never opened.
Native proof SHA `0e9a5611098bc14ac226bd50d0c647dd8b99cf6ee965cf09c06087695caf2387`;
new generated proof `/mnt/hgfs/shared/WinBridge/bridge-parent-205-20261106/genuine-parent-native-2a08d73.json`.
Windows free60,257,062,912→60,253,245,440 bytes. Saved request/acceptance/terminal/
output and independent audit under `.winbridge/bridge-admission-205/genuine-parent-native-1`.
No actual live worker authorization, positive migration/admission or mixed claim.
Normal installed source48/gen47d2d8e3 unchanged; no windows/network/installation.

Full Windows checks on this SAME frozen source are running, run
`20261106-201651-a975defb`, saved context
`.winbridge/updater-dev/20261106-201651-a975defb/accepted-run-info.json`.
Observe the original task/session; never submit a new command after observation
loss. Log `.winbridge/bridge-admission-205/sdk26-parent-native-full.log`.
Independent coverage audit after completion:
`python3 .winbridge/bridge-admission-205/audit-parent-full.py --root /home/user1/winbridge --meta .winbridge/updater-dev/20261106-201651-a975defb/accepted-run-info.json --source 2a08d7307ba0c438dc3bcf39cab223843157e256 --output .winbridge/bridge-admission-205/sdk26-parent-full-independent.json`.


## Full Windows completed, same clean2a08d73

Task `ffdf9391-7bf0-47b3-a177-91fa0f50fa12`, run
`20261106-201651-a975defb`, succeeded0. Updater464 passed/24 ignored, worker control34/
7 ignored, startup4 and CLI2 passed; desktop and all four clean artifact identities
verified. Independent19 files twice/8 coverage mutation refusals includes all three
parent preflight tests plus actual WAL guards/authorization/abort regression.
Report SHA `44be3a3bd2a1538feed5f4008062683968a528868f726b63137535958f70001a`;
Windows free60,170,428,416→59,847,135,232 bytes. Normal source48/gen47d2d8e3
unchanged; controller.205 connected/idle0/no maintenance or recovery error.
Nothing to close; leave the normal worker/controller running. New Ready source
changes are subsequent work and are NOT covered by this frozen full gate.
