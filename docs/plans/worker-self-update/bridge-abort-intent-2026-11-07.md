# Original authenticated bridge abort intent

2026-11-07/.205. Frozen source5e23f55e83a20222077c22b153ef1386b7ef8f05. This adds the original intent,
NOT application cleanup, lease release, normal child exit or next-owner transfer.
Future capability=None/public install off. SDK25 selective client source is ported but its checks are running;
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
NOT proved by these tests. Full local1222/18 ignored/138 groups/contracts/TypeScript/UI/schema26 and
Linux bundled/validation plus MSVC external-SQLite/validation all-target Clippy
PASSED. Report `.winbridge/updater-dev/local-20261107-055906-89a27395/report.json`;
Debian free13,436,223,488→13,534,068,736 bytes.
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
New native execution PASSED as recorded below; clean full Windows is running.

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

## Source-bound native intent proof

Archive `WinBridge/sources/bridge-abort-intent-205-2026-11-07/winbridge-20261107T110236Z-5e23f55-aebac803.zip`,
SHA256ab2cfd9308f0f19e079da379c0b0992cbd7688698f2ad4b0d804ee4877c02175.
Taskc2595180-d5a1-4bef-b4ad-5cdbc2bf5065/run20261107-110238-552407fb PASSED.
Independent43 evidence mutations/3 files twice; same result on independent repeat.
Report SHA256258c0c402ff31be32c64b3cb3c3add6f7eb8ab9b0180cb2dc77f2dfed686b4ef;
proof SHA256008679f8bfa535d8293f027aaec7b2fdc1dd6a6b6f47243b2620e6a5e952b304.
Windows free57,809,788,928→57,647,423,488 bytes. Actual original IPC peer intent,
invalid-peer/frame refusals, one Request write/lost ACK/same observation and SAME
authorization interruption before SQL were observed. Synthetic role/Start/server
and forced owned fixture termination scope remains; no real OriginalUpdaterSession,
application cleanup/lease release/closing-owner fence/actual CLI/mixed proof.
Context `.winbridge/update-preparation/bridge-abort-20261107-110238-552407fb/run-info.json`
is terminal; observer39344 closed0, never resubmit. Installed source48/gen47d2d8e3
unchanged/connected/idle0/errors=null afterward; no windows to close.

Full Windows SAME archive is running taska7b1313c-9c4e-4858-9031-861db889297f,
run20261107-110612-acf7508f. Original accepted context:
`.winbridge/updater-dev/20261107-110612-acf7508f/accepted-run-info.json`.
Observer24392 is live; observe the SAME task if interrupted, never reissue because
of an observation timeout. Independent helper
`.winbridge/bridge-admission-205/audit-bridge-abort-full-sdk26.py` requires both
new abort data units plus all previous admission/parent/owner/path/Ready/Handoff/
control/dispatcher/entry/CLI guards,19 files twice/12 coverage selector negatives.
Full Windows remains pending; no new SDK26 source changes since frozen5e23f55.

Selective genuine SDK25 client is dirty in `/home/user1/winbridge-sdk25-205`,
based on1fb3983. No server/latch, entry or SQL26/admission code was ported.
Sequential full/schema query/Linux+MSVC Clippy started only AFTER main Cargo
observer79001 closed0. SDK25 observer62590 is running; do not start another
Debian Cargo build over the shared `/home/user1/winbridge/target`. Logs are
`.winbridge/bridge-admission-205/bridge-abort-sdk25-*.log` in the main workspace.
Client checks, source commit/export and source-bound full Windows remain pending;
wait for the running SDK26 Windows task before another Windows gate.
