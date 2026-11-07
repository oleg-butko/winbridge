# Original authenticated bridge abort intent

2026-11-07/.205. Implementation in progress. This adds the original intent,
NOT application cleanup, lease release, normal child exit or next-owner transfer.
Future capability=None/public install off. SDK25 selective client port pending;
no SQL26/coordinator code is to be ported to that old SDK.

A distinct abort endpoint is bound before Ready/Handoff and before authorization,
migration or SQL. Only actual original worker IPC peer, original retained process/
config/input pins, exact session/launch/envelope and token can produce a private
non-serializable OriginalAbortRequest. Late abort validates those same pins but
does not renew the original20s mutation budget. Token Debug is redacted. Frames
are strict and contain no root, owner/cleanup flag, caller path or argv.

The client retains its original request BEFORE the first await. Lost ACK or
cancellation permits only Observe with the same nonce/input; no Request replay,
new Start/Handoff/approval or fabricated pending reply. Server latches the first
verified intent BEFORE any reply. Duplicate same Request is idempotent, changed
correlation is rejected, and Observe alone cannot create a latch. Pending says
nothing about cleanup; process/file/SQL resources and ordinary callback gates
remain held. A later rejection cannot erase the client's original observation.

One pinned authorization future is multiplexed with ONLY abort accept. Invalid
peer/frame/Observe is read and rejected without cancelling that authorization
future or sending another nonce/query. A valid Request interrupts it before SQL.
After connection selection, its frame is read separately: readiness of another
channel cannot drop a partially received abort frame. Known-admission dispatch
also selects abort accept; after startup expiry and in the unknown-admission
failure loop, that same endpoint remains available. No migration/admission retry.
Latched intent fences admission, Ready, Handoff, control approval and baseline
capture; the owner reports abort_pending while retaining all resources. Binding
failure uses bounded backoff rather than a busy loop.

Two data/latch tests PASSED with synthetic causal metadata, real unchanged SQLite
sentinel/config files: lost ACK, exact same observation, cold Observe refusal,
foreign bindings/replies/version/correlation/token, duplicate JSON/unknown fields,
endpoint separation and token redaction. Actual kernel peer authentication is
NOT proved by these tests. Full local/contracts/UI/Linux+MSVC Clippy running.
Initial Windows-target check passed; after select refactor a missing Result error
type annotation was fixed, and latest all-target MSVC check including the new
native fixture passed. No production boundary weakened. Reader3 tests/43 evidence
mutations and previous entry4/profile3/authorization4 reader regressions passed,
synthetic reader data only.

New explicit bridge-abort native fixture invokes the actual retained entry owner
function/thread in its owned copied helper, with real kernel peer/Jobs/pins and a
synthetic original role/Start/authorization server. It keeps the SAME authorization
RPC pending, rejects an unrecorded sibling, premature Observe, wrong token/input,
writes one valid Request and deliberately loses its ACK, then observes the SAME
latched binding and rejects a changed request nonce. Authorization is interrupted
without a second query. Actual SQL is never opened. The fixture confirms live
resource retention and input WRITE/DELETE denial before forced OWNED fixture
termination/drain. This is explicitly NOT application abort, normal exit/lease
retirement, original Active authorization, actual CLI launch or mixed workflow.
New native execution and clean full Windows component checks are pending.

The dedicated reader binds the actual source/processes/creation trace, request,
responses and negative observations, and refuses cleanup/lease/closing-witness
claims. Native runner/verifier select the exact single ignored test; other
profiles retain their original strict selection. Full mode is required for these
protocol/IPC/ownership changes; no updater-dev result substitutes for it.

Next: run the new original-peer intent fixture and source-bound full Windows,
selectively port the client into genuine SDK25 without future SQLite access,
then implement the actual scoped abort cleanup/COMMIT observation and direct
keeper closing report/verified exit/current-owner witness described in
[abort closure plan](bridge-abort-closure-2026-11-07.md). Only the complete
provider/Start/control/abort and genuine mixed workflow can unlock advertisement.
Remaining families/phase custody/U2–U4 remain open. Preserve cold owner6/parent5.
