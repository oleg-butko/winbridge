# Original V2 SQL owner and Ready producer

2026-11-08/.204. Source integration component; not completed mixed-SDK updater.
Future=None/query2=null/public install remain disabled. Original20s startup,
legacy10s and RPC budgets are unchanged. No installed worker/config changed.

`OriginalWorkerReentryAuthorizationAttempt::begin_reentry_admission` transfers
that SAME boxed actual creator/nonce/early abort listener into
`OriginalReentryAdmission`. There is no constructor from DTOs/saved rows and no
nested-V1 authority conversion. SQL resources drop before the creator pins.

The owner binds a separate V2 Ready endpoint and reserves a private V2 phase
slot before SQL. A failed bind/post-check retains existing listeners and refuses
replacement preparation. The phase slot is only a reservation: no Handoff
handler, control approval or effect permission is implemented or advertised by
this component. The actual V2 CLI entry is still not connected.

Admission refreshes the SAME worker nonce using the already-bound early abort
receiver. Before any SQL it latches `sql_attempted`; all later errors forbid
reissue. It calls the existing opaque-native-scope V2 SQL entry, retains the
original failure/writer/lease or successful authority/migration immediately,
then retains the exact admission attempt before issue and its new acknowledged
COMMIT before late scope checks. Existing rows remain observation only.
Authorization refresh failure before SQL can retry only the SAME nonce and
already-prepared listeners, never generate replacement resources.

`observe_original_sql` rechecks the SAME original physical creator/worker/input
pins without renewing startup. It observes only the retained opening operation
or the retained admission attempt/expected receipt. Known COMMIT is retained
before subsequent physical checks; regression is refused. Opening observation
remains DATA ONLY, grants no retirement and cannot become a new admission.
There is no reopen, rollback/commit of an outstanding transaction or lease release.

The Ready producer requires the actual known new non-serializable COMMIT/live
SQL authority and rechecks that original admission in the SAME journal. The
private projection binds every admission spec field, actual updater process,
initial root/request/timestamps and actual migration before invoking the strict
V2 Ready validator. Closed7→new8 stays separate from historical parent5; a
no-SQL predecessor keeps parent5 and requires actual25→26 migration to7.

Ready accepts only V2 frames, exact creator digest/session/launch/token and the
actual held original worker peer. It caches Ready before delivery/await; unknown
delivery keeps the same COMMIT/listeners/pins. Raw Ready/abort accepts are selected
before reading a frame: a Ready accept cannot cancel an already-consumed abort
frame in the other select branch. Abort is latched before its reply and still
uses the SAME early receiver. After expiry/failure `accept_abort` remains
available, but no further SQL/Ready authority is granted.

Two additional projection tests cover20 changed admission/migration/root fields,
expiry and both actual owner formulas. These are data/correlation tests, not
proof that the actual native V2 actor/CLI ran. All7 Ready tests passed in full local1303/18 ignored/138 groups; compiled schema26,
contracts/TypeScript/UI passed. Build26.577s/tests287.707s/contracts0.681s/
typecheck6.651s/UI1.807s. Workspace Linux/MSVC all-target Clippy passed33.63s/46.53s. Evidence is under
`.winbridge/migration-no-admission-204-2026-11-08/reentry-actor-*`.
Actual native V2 actor/Ready service execution is pending.

## Required continuation

Do not enable discovery from compilation or the projection tests. Implement
explicit V2 no-admission closing/current-owner representation and actual worker
cleanup/direct original-keeper report+ACK, close the SAME writer/pin/OS lease
exclusively, release input pins and observe the original normal child exit0.
Include successful acquisition before admission and unknown admission COMMIT;
the latter must observe its original attempt before choosing any no-row path.
Do not create a late fake root or reinterpret frozen V1 NoSqlAttempt/closing.
See [migration-without-admission requirements](bridge-migration-without-admission-2026-11-08.md).

Connect the V2 CLI owner loop and real Ready service, typed Handoff/control/abort/
closing and all effectful provider families. The forward effect driver still
implements RuntimeBaseline only. Then execute genuine mixed native U2–U4;
component tests/fixtures and same-SDK Main33 do not substitute for that proof.
The phase endpoint reservation is private until its strict V2 contract exists;
there is no V1 frame or permission fallback. No external blocker is known.


2026-11-08 follow-up: successful SQL opening now retains its original receipts
and complete before-effect history in the SAME journal. The native V2 no-row
observer retains the pre-SQL spec and verifies that history/own-session absence,
including unknown admission COMMIT vs rollback/duplicate. This remains data
only; no ACK/retirement/CLI claim. [Implementation and native continuation](bridge-opening-history-2026-11-08.md).
