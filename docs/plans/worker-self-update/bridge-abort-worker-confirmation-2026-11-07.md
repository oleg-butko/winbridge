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
