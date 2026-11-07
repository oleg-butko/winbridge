# Original bridge abort: own-worker confirmation

2026-11-07/.205. Component implementation verified locally; future bridge=None and
public install stays off. Predecessor cfe8f59 full Windows closed505/34/4/3,
19 files twice/12 selection refusals. This change does not complete application
abort, fresh SQL cleanup/finalization, normal exit or the live closing-owner fence.
Schema26 DDL, Main33 ownership checks and cold owner6/selected-parent5 refusal
are unchanged. Genuine SDK25 receives only client/DTO/own-worker code.

## Challenge and actual origin

Separate opt-in PrepareCleanup/ObserveCleanup/ConfirmWorker commands reuse the
original authenticated abort endpoint. Request/Observe behavior stays Pending;
older clients are never sent unsolicited new result variants. A latched original
abort and the same held peer/process/input/config/creator are required. The native
fresh actor retains its challenge id before snapshot/reply; observers cannot
construct an unissued challenge. Repeated observations recheck its same live
subject rather than trust a cached owner/root. Unknown SQL/admission outcomes
remain pending; no replacement migration, admission or cleanup issue.

NoSqlAttempt is allowed only when this actor never issued ANY SQL/migration and
holds no journal/owner/open-failure/admission/action/Handoff state. It contains
no current DB owner claim: cold owner6 may already exist. BeforeSource instead
requires this same known abort-intent execution and its exact read-only observed
record. Only the implemented synchronous read-only baseline family qualifies;
adding a source/compiler/runtime-write driver requires its physical cleanup.
The challenge carries opaque root/owner/schema/intent digest, not a future SQL
row model. Client consistency validation is not an execution permit.

The old client retains Prepare and Confirm BEFORE their first await. Unknown
ACK permits only the same Observe, retaining challenge/confirmation and original
observation time. It refuses unsolicited confirmation, foreign binding/process/
owner/schema/receipt and regressions. OriginalBridgeAbortCleanupView is borrowed
from the retained actual child and pinned launch; copied DTOs cannot construct it.
Late observation does not renew the original20s budget or enable new work.

## Own worker journal and startup guard

Only a live OriginalUpdaterSession plus that view mints the private worker grant.
The worker captures its OWN journal authority, expected lease spec from registered
source and the previous guard from its actual sealed Active finalization. No
updater SQLite is read, including through the legacy release authorization route.
Test-only grants explicitly use a synthetic Active prefix and do not prove this
production origin path.

A retained BridgeAbortWorkerAttempt binds actual Worker pointer, original process,
instance lock, journal incarnation/epoch, sealed Active and original challenge.
It remembers its own snapshot before the read transaction commits, then issues
at most one release. Only its matching SourcePending revision0 lease may CAS to
Released revision1; another scope/phase/epoch is refused. Absent lease confirmation
also requires the original Active guard still physically present. NoSqlAttempt
checks for any active own-worker lease and cannot claim a release.

The exact release receipt is captured before COMMIT through a private Store hook;
normal callers retain their previous behavior and cached outside receipts cannot
mint a new confirmation. After a known matching release the original guard is
restored atomically over the owned pending guard. Publication is issued once:
unknown outcome observes its same expected receipt and actual guard, never repeats
publication or clears a guard blindly. Logical SourcePending release asserts no
physical source/compiler quiescence because source was never granted. No Store
mutex/SQLite transaction crosses an IPC await.

First worker error and held receipt/guard/confirmation state remain diagnostic
history. The confirmation contains one copy of the worker spec and fixed released
fields plus canonical digest; duplicating both full leases would exceed the32KiB
frame limit. Fresh verifies correlation/receipt and any source against its OWN
pinned fixed config, never a path supplied by the frame. It retains accepted
confirmation before ACK. WorkerConfirmed confirms only this worker observation;
it does NOT mark SQL cleanup Verified/Released/Completed or retire owner handles.

## Validation and next

Full local PASSED1237 tests/18 ignored/138 groups, including all3 synthetic
client and6 real own-worker journal/physical guard tests. Actual compiled schema26,
Rust/TypeScript contract match, typecheck and UI build passed. Report:
`.winbridge/updater-dev/local-20261107-102650-050280d3/report.json`;
Debian free13,088,882,688→13,088,415,744 bytes. Linux bundled/validation and MSVC
external-SQLite/validation workspace/all-target Clippy with warnings denied and
fmt passed; final free13,072,195,584 bytes. Additional8 profile and3 synthetic
native-reader tests passed. Clean new native/full Windows remain pending.

Tests cover deferred COMMIT rollback, ignored mutation, absent lease regression,
stale own journal epoch, lost physical guard publication return, cold adoption
of an existing release and foreign actual worker/process refusal. Sentinel future
updater data is preserved; no network or updater SQL is used. The first client
compile found a bool/JSON assignment in a negative fixture, fixed explicitly;
Clippy found a re-export placed after a test module, moved before it. Review
also aligned the release command with the existing AbortRecord identity
abort-release-<update_id>, preserving its validation for subsequent finalization.
The entire full local set was repeated after that change; no boundary weakened.

Full Windows now explicitly runs worker-original-abort; the earlier profile only
compiled these worker tests. Profile tests require that group in full and exclude
it from updater-dev. The independent full audit requires all3 new client and6
worker tests plus previous selected ownership/intent guards and16 selection
mutations. UI contracts are generated from Rust. This full gate remains a
component gate; synthetic original role/Start/server or forced fixture cleanup
cannot prove OriginalUpdaterSession, actual application abort or mixed execution.

Next implement separately scoped fresh Verified/Released/Completed callbacks
from the retained original challenge/known intent and actual worker confirmation,
with exact expected receipts retained BEFORE every COMMIT. Then direct original
keeper closing report, positively acknowledged ordered handle retirement, known
normal exit and live next-owner witness. SDK25 must keep using only its own worker
journal. Historical selected parent5 remains5 after a real migrated owner7;
next admission needs a versioned live closing fence and acquires8, never rewrites
the old parent. Preserve the no-SQL/no-current-owner distinction and the existing
cold refusal. Full provider/Start/control/abort, positive original Active/mixed,
other families, phase custody and U2–U4 remain open.


## Frozen source and original Windows context

Code799b877f808e917f48d5ebaf2a8a48b0ff268a35 is clean and frozen; local full/
Linux+MSVC Clippy/fmt are terminal PASSED. Export:
`WinBridge/sources/bridge-abort-worker-confirmation-205-2026-11-07/winbridge-20261107T153504Z-799b877-82b89417.zip`,
SHA256cf04762622b5b2c7cb8dbc7ce225637f0d985fe5d5002eb74043795ccad7a7f9.
Native no-SQL original-peer regression is running task
1e03a652-74ef-49ab-8115-82472490deea/run20261107-153520-3345b39d. Original context:
`.winbridge/update-preparation/bridge-abort-20261107-153520-3345b39d/run-info.json`.
Observer53951 owns that observation. Never resubmit after an observer timeout.
This old-command guard does not execute the new cleanup commands or prove SQL/
OriginalUpdaterSession/original Active/final abort/mixed; its synthetic role/Start/
server and forced fixture termination remain explicit. The new client/own-worker
cases must execute in the subsequent full Windows gate on the SAME archive.
No full Windows task for799b877 has yet been submitted at this checkpoint.

Installed source48/generation47d2d8e3 was rechecked connected to.205/idle0/errors
null before submission; ordinary worker/controller remain and no desktop/windows/
new network listeners are used. SDK25 selective port is prepared and its full
local schema25/provenance checks are running sequentially in the shared target.
No fresh SQL26/server/entry/coordinator implementation is ported there.


## Reviewed constraints for the next fresh SQL finalization

The old BeginAbort authority must remain intent-only after cleanup is authorized.
Do not add a mutable cleanup grant to its shared Arc<BridgeAbortState>: that would
silently elevate every retained intent capability. Use a separately scoped
non-Clone/non-Serde execution/authority created only from the actual accepted
original-peer challenge/worker confirmation and the same known original intent.
Ordinary and derived baseline authority stay fenced throughout.

Existing advance_abort assigns revision/time inside its transaction; it needs a
remember hook after exact readback and BEFORE COMMIT. finish_abort similarly
needs to retain BOTH exact terminal AbortRecord and new root from its original
advance_with_driver callback before the outer transaction commits. Each stage
is issued once, observes only its own expected pair under the same live physical
lease/process/owner, and refuses an open previous transaction, outside receipts,
foreign handles or regression. None after uncertainty is not a retry grant.

The worker release command now preserves the existing AbortRecord validation
abort-release-<update_id>. Reconstruct its exact Released record from the compact
confirmation and bind before/spec/command/revision/time/digest without opening
worker SQL in fresh or future updater SQL in the old client. No absent lease may
be represented by a fabricated Released row. The original synchronous read-only
baseline prefix proves no source/compiler/runtime-write issue, not generic
physical quiescence for future drivers.

After a cleanup execution advances, do not keep calling the old Intent-only
observer: its deliberate equality check must reject later phases. Retain the
challenge's original intent digest and transfer observation to that SAME scoped
cleanup execution, without weakening old intent observation. Likewise no-SQL
has no owner/root to finalize in SQL and cannot invent one for its closing report.
SQL Completed still does not release the OS lease or prove normal child exit;
only the separate original keeper closing protocol can authorize that retirement.


## 799b877 no-SQL original-peer regression closed; full Windows running

Original task1e03a652/run20261107-153520-3345b39d is terminal PASSED43 evidence
negatives/3 files twice, independently repeated. Report SHA256
abe1de7655a94c0881e7a708c3e66a6fe844657d83940c4d36fef4002479dc75;
proof f0c74d75efe83f7e09b4441eca8600ab72f934c676c879062ec2c2bcc05c3b35.
Windows free57,635,971,072→57,415,737,344 bytes. Observer53951 closed0;
never replay. Same original peer/intent/unknown ACK regression only, synthetic
role/Start/server/forced fixture termination, not new cleanup/SQL/actual original
Active/application abort/mixed proof. Installed runtime unchanged; no windows to
close, ordinary worker/controller remain.

Full Windows on the SAME799b877 archive is running task41d773d1-5a4a-4ff2-98cf-2f7e7e27677f,
run20261107-153917-ed7d7317. Original accepted context:
`.winbridge/updater-dev/20261107-153917-ed7d7317/accepted-run-info.json`.
Observer2936 owns this observation; after timeout observe the SAME task and never
resubmit. Independent helper `audit-abort-cleanup-full-sdk26.py` in
`.winbridge/bridge-admission-205` requires all3 client/6 own-worker tests, previous
ownership/intent/CLI guards and16 selection mutations. Full profile explicitly
executes worker-original-abort; success is still not a positive original Active/
complete application abort/mixed workflow. Earlier pending statements are
historical. SDK25 final full local is still running, actual compiled schema25
confirmed before its tests; no concurrent Debian Cargo.


## SDK25 selective client gate closed locally

SDK25 code83c4a92d5ee694af4f32b323b950bafe90c6d30c passed full local1193/17
ignored/138 groups, actual compiled schema25, contracts/typecheck/UI, Linux+MSVC
workspace/all-target Clippy/fmt,8 profile tests and scaffold381. Debian free
13,071,441,920→13,111,103,488 bytes; after Clippy13,112,016,896 bytes. The client/
OWN worker journal path does not port SQL26/server/entry/coordinator/intent or
finalization authority. SDK25 archive SHA25660884e281b90b1238559696b42fa76646cf8aa24e7943e9efc0921d0117b19f3;
metadata `.winbridge/bridge-admission-205/bridge-abort-worker-client-sdk25-export.json`.
Its source-bound full Windows has NOT been submitted: main41d773d1 is still
running. No second Windows cache owner/test run is allowed until terminal cleanup.

Current main scaffold390 passes after fixing two inherited cross-worktree links
in handoff to existing repository-relative documents. This documentation-only
fix follows the frozen799b877 archive; runtime code and its original full Windows
source/archive remain unchanged. No Rust recheck is needed for those link edits.
There is no active Debian Cargo; shared target is last selected SDK25, so select
main explicitly before the next build or binary execution. Controller8403 remains
its preserved running image. Complete fresh SQL finalization/keeper closing fence/
provider/mixed/families/phase custody/U2–U4 are still implementation work.


Finalization review also found an essential pre-Handoff case: legacy finish_abort
unconditionally calls supervisor::stop_after_abort, which correctly requires an
existing Active supervisor. A known original bridge admission can abort BEFORE
Handoff and have no supervisor row at all. Do not synthesize one or weaken the
legacy rule. The new opaque cleanup scope must capture exact optional supervisor
state in its original snapshot, revalidate that same absence/owned Active row,
and use its dedicated completion path. Existing Active retirement keeps the
exact owner/record checks. Expected snapshots/COMMIT observers must include any
original supervisor retirement as well as root and abort record; test both
pre-Handoff absence and post-Handoff Active/Stopped, unknown commit and outside
row/regression refusal. Missing supervisor is never generic cleanup permission.


## 799b877 full Windows closure

Original task41d773d1-5a4a-4ff2-98cf-2f7e7e27677f/run20261107-153917-ed7d7317
is terminal PASSED508 updater/26 ignored,34 control/7 ignored,6 own-worker abort,
4 startup/3 CLI, desktop/four executable identities. Independent21 report files
verified twice,16 selection mutations refused, all3 new client/6 own-worker and
prior required guards selected. Report SHA256
b31e2f1f9c112eb5063c863df49fa2a77d5e3c01b0fb15dedea13f50df681b03;
Windows free57,331,359,744→57,120,391,168 bytes. Observer2936 closed0, never replay.
Audit `.winbridge/bridge-admission-205/bridge-abort-worker-confirmation-sdk26-full-independent.json`.
These remain component tests with synthetic original Active/grant origin; they do
not prove production session authorization/fresh final abort/normal exit/closing
owner or a mixed workflow. Installed source48/gen47d2d8e3 freshly unchanged/
connected/idle0/errors=null after closure; no windows to close, ordinary worker/
controller remain. No Debian Cargo is active; last target build is SDK25.

SDK25 source83c4a92 full Windows is now running task28adffa0-864f-45af-baa7-2265bce4fd1c,
run20261107-155255-69595b48. Original accepted context:
`/home/user1/winbridge-sdk25-205/.winbridge/updater-dev/20261107-155255-69595b48/accepted-run-info.json`.
Observer66544 owns the current observation. Observe SAME task, never resubmit
because an observer expires. Prepared independent helper
`.winbridge/bridge-admission-205/audit-abort-cleanup-full-sdk25.py` requires all3
client/6 own-worker/prior guards and12 selection mutations, no SQL26/server units.
Earlier running/unsubmitted statements are historical. Future=None/install off;
complete fresh SQL finalization/keeper closing/provider/mixed/families/phase
custody/U2–U4 remain open.
