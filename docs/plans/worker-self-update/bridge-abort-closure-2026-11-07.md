# Original bridge abort and live closing-owner fence

2026-11-07/.205. Implementation plan, NOT an implemented capability. Public
install stays off and future bridge capability stays None. SQL-attempt
observation fe07754 is a prerequisite only. No existing frozen wire contract,
Main33 ownership check or cold owner6/selected-parent5 refusal is relaxed.

Partial implementation now includes intent and the opt-in own-worker challenge/
confirmation; [current scope and checks](bridge-abort-worker-confirmation-2026-11-07.md).
WorkerConfirmed is not complete application abort or the closing-owner fence.

## Why releasing the lease is insufficient

The selected Active/keeper parent keeps its historical owner5. A fresh25→26
migration really leaves installation owner7. Closing the fresh process closes
its physical handles, but does not make current durable owner5 again. A later
attempt needs BOTH the original selected parent5 and a genuinely live keeper
observation of known closure of owner7. Saved receipts, arbitrary current-owner
fields and a newly acquired lock cannot construct that observation. The old
SDK25 keeper/worker must never inspect future SQLite to obtain it.

## Recommended order

1. Add a separate frozen abort namespace and deterministic endpoint bound before
   authorization/migration/admission. Do not add abort to a dispatcher that
   correctly requires a known admission COMMIT. The request identifies the
   original session/launch/input, correlation and token; it does not accept
   caller-selected root, phase, cleanup flags, filesystem paths or argv. Token
   Debug output is redacted. Store the original request before the first await.
2. Native receiver verifies the actual held original worker peer, token, same
   pinned input/config/processes and original creator. Late abort/observation
   does not renew the20s startup budget or authorize new admission/Handoff.
   The no-SQL branch additionally requires known absence of ANY SQL/migration
   issue. Unknown migration/admission outcomes retain the SAME resources and
   report unconfirmed; None from admission observation is not cleanup proof.
3. Latch the original abort before SQL/effects or a reply. A serialized owner
   stops issuing action work and never starts another baseline capture after
   that latch. Outstanding owned physical work must finish or have confirmed
   tree/Job cleanup; an RPC timeout is not that confirmation. Current baseline
   reads are synchronous; account for their completion before proving cleanup.
4. For a known admission, mint a private abort-only callback after exact native
   peer/session/root/action/owner checks. Keep the ordinary authority and
   baseline gate fenced, including any derived baseline capability. Never
   obtain an abort permit by clearing the action reservation. Initially support
   only the actually implemented no-effects/baseline-only prefix; source,
   compiler, cutover or unknown prefixes remain blocked until their real
   cleanup drivers exist. Reuse existing abort intent/receipt phases if their
   validation fits; changing schema26 DDL requires a new migration.
5. Remember the exact abort intent/receipt BEFORE COMMIT and issue each stage
   once. Observe only the same live attempt after an unknown return. Actual
   physical reads, owned source/compiler cleanup and worker-lease release each
   need their own known outcome. Existing legacy abort helpers require ordinary
   source authority/active supervisor; they cannot be treated as a blanket
   bypass for a pending bridge reservation.
6. Before exiting, the actual fresh child reports its known closing result to
   its ORIGINAL keeper via a distinct closing namespace. The keeper verifies
   actual IPC peer against its retained child/stamp/ticket/input and stores the
   report BEFORE ACK. A worker-relayed DTO or sibling PID alone cannot mint it.
   Report contains the historical parent binding, fresh owner/epoch/current
   schema, original admission/abort correlation and exact receipt digest.
   Unknown report ACK retains the same child/owner and only observes that report.
7. Only a positively acknowledged closing report permits ordered retirement of
   ALL journal/authority/attempt/action Arc<File> handles and both entry-input
   and original-creation pins, then normal child exit. Keeper holds the report
   but grants no next-owner witness until its same created child handle confirms
   exit and all owned cleanup is known. Forced fixture termination, missing PID,
   successful RPC or acquisition of a different lock is insufficient. Verify
   owner handles cannot be inherited into surviving descendants. Unknown exit
   retains the slot, process stamp, ticket, report and partial logs.
8. Keeper constructs an opaque live closing witness only at that point, without
   opening updater SQL. A separate versioned launch path can bind the NEXT
   original request to this exact retired slot/witness. Existing V1 single-slot
   replay/unknown behavior remains unchanged. Retain retired correlation so an
   old retry cannot create a new process; retire successor-confirmed custody
   only after verified abort closure. Preserve the max-two-keeper invariant.
9. Fresh next admission checks historical selected parent and actual current DB
   owner/schema separately under its one retained OS lease BEFORE every backup
   or migration. The actual current owner must equal the known live closing
   owner, never an arbitrary SQLite row. Next schema26→26 acquires epoch8 after
   known owner7, not parent5+1. The old SDK25 client carries verified metadata
   from its same live keeper/session and does not read future SQLite. Existing
   bootstrap/Ready/Handoff V1 fields assume the original parent/owner/schema;
   use an explicit versioned extension rather than silently changing meanings.

## Evidence needed before advertisement

Unit/SQLite tests must exercise exact abort CAS, lost return for each stage,
open transactions, gate/capability retirement, old receipt replay, foreign peer,
changed process/file/owner/root/input, unknown compiler/Job outcome and lock
retention through caller/authority Drop. Validate no-source/no-worker-lease cases
from internal state, not caller booleans. Tests using synthetic causal prefixes
remain component tests and say so.

Native tests must first prove real original peer/no-effects abort and normal
owned exit/lease retirement, then lost ACK observation with the SAME process.
A genuine SDK25 original Active session must demonstrate25→26 abort followed by
another admission through the live closing fence, without rewriting historical
parent epochs. Start from before Main33's deliberate new-owner probe; the cold
owner6/parent5 fixture must keep refusing. Run both source-bound full Windows
component gates and the explicit full integration scenario. Synthetic fixture
Start/server, forced process cleanup or individual green components do not prove
this workflow. Only then advertise the complete provider/Start/control/abort
contract and proceed with remaining families, phase custody and U2–U4.

## Worker lease confirmation must avoid the legacy future-SQL route

Code review2026-11-07: legacy `abort::AbortPermit::execute` forwards Observe/
Advance through `supervisor::forward_worker`. The worker's
`update_control::require_abort_proof` calls `UpdateJournal::abort_release_authorized`
against updater SQL. Do NOT reuse this route from the old SDK25 bridge merely
because its frozen worker DTOs still deserialize. The old bridge must not inspect
future SQLite, including for cleanup/release authorization.

Recommended implementation: fresh verifies its actual owned driver/physical
prefix and known intent, then exposes a frozen cleanup/lease challenge bound to
that SAME abort/session/held child/input/current owner. An opaque original-worker
client acceptance can observe its OWN worker journal and confirm absent lease,
or CAS-release only its matching allowed lease, without updater SQL. Persist
its original release command before await; lost ACK only observes that command.
Fresh accepts confirmation only from the same actual held original worker peer,
checks original challenge/correlation and actual known cleanup evidence, then
records Verified/Released/Completed under separately scoped typed callbacks.
A pending DTO or caller cleanup flag cannot create any of those grants. Future
source/compiler phases need real physical cleanup; current live actor implements
only the no-source/runtime-write/compiler prefix with synchronous baseline reads.
Journal migration/abort writes are effects and remain known/current-owner fenced.

No-SQL abort closure must NOT claim current DB owner equals historical parent5:
SQL was never inspected and a cold current owner6 may already exist. Report only
known absence of this attempt's SQL/migration issue; preserve any prior genuine
keeper closing witness without inventing one. A later admission still performs
its original parent/current-owner preflight, so cold owner6/parent5 refuses.
Unknown SQL/migration outcomes remain retained, not converted into no-SQL cleanup.
These decisions remain implementation work, not an advertised release path.
