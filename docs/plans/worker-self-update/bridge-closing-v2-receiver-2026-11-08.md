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

Native V2 receiver execution is not yet tested. An explicit local-IPC-only
fixture is prepared: `closing_v2::native_tests::direct_created_peer_report_survives_lost_ack_and_observes_normal_exit`.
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
