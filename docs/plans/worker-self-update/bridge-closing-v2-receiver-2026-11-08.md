# V2 direct-child closing receiver

2026-11-08/.204. Source component, not a completed no-admission cleanup/reentry
path. No DB migration or installed runtime change. Future=None/query2=null/public
install stay off. Startup/RPC budgets are unchanged.

The frozen V1 report/NoSqlAttempt is unchanged. Separate strict V2 DTOs use
keeperBridgeClosingV2Version=2 and a domain-separated closing digest. Flat origin
metadata identifies initial BridgeV1 or ReentryV2 creation; a reentry carries
creator digest and previous binding/digest rather than the whole recursive
current-owner/creation chain. Original selected parent remains distinct from
before/current opening owner stamps.

Subjects distinguish no own owner write (including a pre-write SQL inspection),
opened without new admission, and completed owned before-source abort. Opening
receipts include installation/scope, actual before/current owner+schema, mutation
phase and full history hashes. The receiver checks unchanged/migration/claim
formulas against its known current owner, including5→6/7 and7→8. Same-schema
claim preserves the normalized history hash; unchanged outcome cannot change
owner/schema/hash. Data/hashes cannot manufacture SQL/native authority.

The keeper router has a separate V2 branch, without V1 fallback. Native Actor
requires its actual retained created child for Report, original keeper/worker
custody, original slot/ticket/creator lineage and process birth/live/outside-Job
pins. The original worker can Observe, but cannot relay a Report. A child
Observe requires that same live peer and its exact report digest. The actual
ReentryV2 creator digest is reconstructed from the retained original ledger,
not caller metadata. Historical keeper schema/owner still match its own role.
No updater SQLite reader is added to the keeper.

The first validated report is retained BEFORE ACK; lost ACK observes the same
report, conflicting replacement and mixed V1/V2 reports refuse. Report/ACK do
not close a writer or release a child/Job/slot/lease. Only the original Child
try_wait result can mark normal exit0; nonzero/unknown exit keeps a reason and
no normal closure. A V2 closing also prevents successor_confirmed from allowing
premature keeper retirement. The old V1 behavior and exclusive SQL retirement
are preserved.

Five synthetic state/DTO tests passed: phase/epoch formulas and immutable parent,
known current7 vs historical5, lost ACK/same report, normal vs nonzero exit,
18 changed creator/owner/scope/receipt cases, strict versioned wire/duplicate
fields, mixed versions, no-owner-write and rejection of the prior root as a new
abort. These are NOT actual peer/SQL/normal-process-exit proof. TypeScript DTOs
were regenerated, jsonschema check passed19.46s; full local1311/18 ignored/
138 groups/schema26/contracts/UI passed (build27.987s/tests320.368s/contracts0.798s/
typecheck6.403s/UI1.804s). Workspace all-target Linux Clippy passed55.68s;
MSVC checks including the explicit native fixture compiled successfully.
Evidence:
`.winbridge/closing-v2-204-2026-11-08/`.

## Still required before enabling support

Native V2 receiver execution subsequently PASSED. Explicit local-IPC-only
fixture: `closing_v2::native_tests::direct_created_peer_report_survives_lost_ack_and_observes_normal_exit`.
It starts owned worker/domain Jobs and a real held child, publishes actual PIDs,
rejects worker Report relay, drops only the first child Report ACK, then observes
the same report and original normal exit. Jobs must drain; an invalid SQL sentinel
must remain unchanged. Role/SQL/worker-confirmation metadata is synthetic, with
explicitly false actualOriginalWorkerAuthority/sqlRetirementProved/mixed flags.
Helper processes remain test-only/ignored; no GUI/network is used. Run this fixture with an actual held created child, real worker Job/custody and direct
report/unknown ACK/Observe/normal child exit. Synthetic SQL/worker confirmations
must remain labelled as such; existing V1 CLI/peer regression is a separate gate.

Connect actual worker no-admission cleanup confirmation to the SAME original
session/abort nonce and retained creator/input pins. The child must first resolve
its own unknown admission, then derive a typed opening receipt from its original
in-memory operation and full before-effect SQL proof. Do not deserialize a JSON
snapshot into a retirement permit. Cover both initial V1-created schema26 child
and V2 reentry child. No hidden source/effect/Handoff handles may survive.

After actual worker confirmation, issue one direct original-keeper Report;
unknown delivery only Observes its exact digest. Revalidate peers/SQL after each
foreign await. Retire SAME writer/database pin/owner references/OS lease
exclusively, retaining them on close error, then input pins, then normal child
exit0. Failed/unknown outcomes retain the original resources and cannot reissue
migration/claim/admission.

The current-owner ledger/reentry transition does NOT yet consume V2 reports:
its existing V1-closing requirement deliberately refuses another launch after
a V2-only closing. Implement bounded genuine SQL receipt succession while
preserving the last real SQL owner across no-own-write/no-SQL children; no foreign
owner adoption, no unbounded nested history. Add matching SQL preflight against
the actual last closed owner/history before any new mutation. Keep keeper25
independent of future SQL. This incomplete transition is code work, not an
external blocker and not a reason to enable discovery.

Then connect V2 CLI/Handoff/control/abort/closing and all provider families. The
forward effect driver still implements RuntimeBaseline only. Genuine mixed
native U2–U4 remain mandatory. [Original opening proof and native evidence](bridge-opening-history-2026-11-08.md).


## Actual Windows receiver proof

Clean source d357ca065e3078e4c5a41f475359b2ec63707840,
archive `winbridge-20261108T214629Z-d357ca0-df8621c7.zip`, SHA
0e771699b2c13b49a352fbba6444e232d954eb49ec2fd02afc321a744a7db5fe,
manifest538f3d9efea63430fc4dd28ed7528aebfac44fdb8260cf4aff90f0177a254b1a.
Task878faefc-ea88-4833-9abd-e3c900208a65/run20261108-214632-45224107 PASSED:
1 passed/0 failed/0 ignored/608 filtered; body3.65s/Cargo130.497s including compile
2m05s. Actual keeper/test PID9700, worker helper4860, created helper12380 were
captured from their original handles. Six verified IPC frames include actual
worker Report refusal, one direct child Report with ACK lost, same child Observe
with exact digest and original-worker Observe of original Child exit0. Worker/
domain Jobs drained; invalid SQL sentinel unchanged. Normal-exit alone did not
allow premature successor/keeper retirement.

Sixteen files verified twice independently, including exact source/build/task/
selector/canonical report digest, actual peer trace and captured helper hash.
Report SHA0a9c10c3e3cc715b4b81d895cb657f9b9a8eb1db0c16bafb6565453abed13d67;
proof SHAb60c7fdedd539ccf775dabdf38e118ab837812132d0f0a3b22ee4ae22f88b94c.
Native free47,580,553,216→47,455,166,464 bytes. Original accepted context:
`.winbridge/closing-v2-204-2026-11-08/native-20261108-214632-45224107/`.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors null afterwards,
no GUI/network; leave ordinary worker/controller running. Synthetic role/Start/
SQL/worker-confirmation metadata remains explicit. This is actual receiver/peer/
Job/normal-handle-exit proof, NOT production worker authorization, SQL retirement,
V2 current-owner succession or mixed native U2–U4 proof. Only Initial origin was
executed natively here; Reentry creator handling has data tests/MSVC coverage.

## Current full Windows gate: same accepted task, no resubmission

The SAME d357 archive full component task616f248f-b38c-40c1-8bd7-95c57d7c614f/
run20261108-215138-b498fbda is accepted; final result is pending at this checkpoint.
It does not run Main33/mixed updates and opens no GUI/network. Original observer
session79185/log `.winbridge/closing-v2-204-2026-11-08/windows-full.log`.
If interrupted, observe only:

```sh
python3 scripts/check-updater.py --observe .winbridge/updater-dev/20261108-215138-b498fbda/accepted-run-info.json
```

After actual terminal0, independently verify all7 opening +7 Ready +5 V2 closing
cases, exact source/selector and every ready-marker file twice:

```sh
python3 .winbridge/closing-v2-204-2026-11-08/audit-windows.py --meta .winbridge/updater-dev/20261108-215138-b498fbda/accepted-run-info.json --archive /mnt/hgfs/shared/WinBridge/sources/closing-v2-204-2026-11-08/winbridge-20261108T214629Z-d357ca0-df8621c7.zip --output .winbridge/closing-v2-204-2026-11-08/windows-independent-audit.json
```

Do not reuse its cache/context from an observation timeout. Recheck actual task/
owned process cleanup, then installed health, save exact counts/hashes/timings,
and continue the real same-session worker confirmation/direct ACK/exclusive SQL
retirement/current-owner transition. First actual worker Job/peer facts above
must not be promoted to actual OriginalUpdaterSession/SQL proof. No external
blocker is known; all provider families/actual mixed workflow remain in scope.


## Full Windows gate completed

Task616f248f/run20261108-215138-b498fbda finished0. Independent auditor passed:
628 tests (updater577/32 ignored, control34/7 ignored, abort8/startup4/CLI5),
21 verified files twice, 16 negative selector audits; all opening/Ready/closing
cases required. Report SHAb106942210ecb7551a385346881310d64a4f5ecc6d7ef9ac3efe7eb2a6617a7e.
Installed source48/gen47 unchanged/connected/idle0/errors null. No GUI, leave
ordinary worker/controller. No pending task from this d357 gate.
[Next original SQL-retirement work](bridge-opening-retirement-2026-11-08.md).
