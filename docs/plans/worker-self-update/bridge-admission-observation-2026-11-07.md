# Original admission COMMIT observation

2026-11-07/.205. Frozen source fe07754606f3d626385144d22d868e61f4471272;
future capability=None/public install off.
This is required for later abort/recovery after unknown admission, not an abort,
lease release, next-owner transfer or mixed-workflow completion.

Fresh admission now keeps a non-Clone/non-Serde BridgeAdmissionAttempt BEFORE
its SQL issue. It holds the SAME Arc<File> owner handle (no reopen/new epoch),
original process/spec/observed pin and the exact record remembered BEFORE COMMIT.
The issue flag is stored before invoking SQL. Lost return never reissues admission.
A read-only observer can confirm only that same expected immutable row/root under
the same actual process, Arc identity, owner and selected parent. Existing/cold
rows cannot construct an attempt; even a perfect row inserted outside its issue
never becomes its COMMIT. An open prior transaction is refused without committing
or rolling it back. None is not cleanup/retry permission; uncertain barriers stay.

The native coordinator stores the original attempt before SQL. Only a captured,
unknown original COMMIT is observed by the retained entry's failure loop; there
is no authorization refresh, migration/admission retry or new owner acquisition.
Confirmed observation may resume servicing the SAME original channels. Original
Ready/Handoff mutation deadlines still apply; no renewed20s window. Diagnostics
add attempt metadata only when it exists, so pre-SQL authorization failure remains
without an admission attempt. SQL never crosses a foreign IPC await.

Five real SQLite/OS-lock tests PASSED with synthetic causal/process prefix:
actual COMMIT followed by injected return loss and same-attempt confirmation;
ignored INSERT and deferred COMMIT failure, no reissue after removing faults;
open transaction, foreign process/handle, changed owner/root refusals; same OS
lease after base authority Drop; identical outside-issued row cannot attach.
The first fault test used a wrong test-only column name and was fixed before the
passing run; no production boundary was weakened. Acknowledge-loss injection is
cfg(test) only; no wire/environment fault hook or serialized grant was introduced.
Full local PASSED1220/18 ignored/138 groups, contracts/TypeScript/UI and actual
compiled schema26. Report `.winbridge/updater-dev/local-20261107-052726-7c4f8f1b/report.json`;
Debian free13,579,558,912→13,574,119,424 bytes. Linux bundled/validation and MSVC
external-SQLite/validation all-target Clippy PASSED. Clean source-bound native
Windows retention regression PASSED; full Windows component gate is running
as recorded below.
No SDK25 SQL/coordinator/attempt code is ported. Old SDK25 still refuses future DB.

Frozen owner entry2eacf6e full Windows8b1d2877/run20261107-101117-784dd21d
PASSED492 updater/25 ignored,34 control/7 ignored,4 startup/3 CLI, desktop and
four artifact identities. Independent19 files twice/12 coverage selector refusals;
all3 entry-loader/3 dispatcher/9 control units and3 actual CLI cases ran. Report
SHA256e3603ff8ff3c2872b3b583c28b5c20070adf112ef0d20487b33432bfe3d8ae0f.
Windows free58,492,219,392→58,183,299,072 bytes; installed source48/gen47d2d8e3
unchanged/.205 connected/idle0/errors=null, no windows to close. That frozen gate
and its50-audit retention fixture do not cover the new SQL observer. Original
entry retention still scopes out actual CLI binary launch/OriginalWorkerSession/
production Start/app abort/mixed workflow. Normal worker/controller remain running.

Next: source-bound checks; actual unknown-SQL observation under a live original
session, authenticated abort cleanup and a genuine keeper-owned closing/current-
owner witness for next admission. Preserve historical selected parent epochs and
cold owner6/parent5 refusal; no reconstruction from rows or optimistic release.
Then remaining action families/phase custody and real mixed SDK/U2–U4 remain.

## Frozen fe07754 native retention and full gate

Archive `WinBridge/sources/bridge-admission-observation-205-2026-11-07/winbridge-20261107T103849Z-fe07754-428a8240.zip`,
SHA25670d9918bdacaeb3b71062956e763eecc07d2fc1d2cdad76e1f7f408a62e42e94.
Entry retention task9bfd3873-21e8-4280-8e59-18cdb5fa4232,
run20261107-103904-f240e55a PASSED50 evidence negatives/3 files twice;
independent reader repeated the same result. Report SHA256
bc2eb1cede52ac1d52ff670aa8bc81348ed934363c762d2c778b345b8dc99141,
proof SHA256b7a825b88cdf92ca0ca15f78f187ad72ed2f429314074572cda838082820e6db.
Windows free58,098,081,792→58,188,406,784 bytes. This actual entry owner/thread/
pins fixture still has synthetic authorization server/role/Start, and forced owned
termination. It proves neither actual CLI launch, original Active authorization,
application abort, production Start, mixed workflow nor positive SQL observation.
Context `.winbridge/update-preparation/bridge-entry-20261107-103904-f240e55a/run-info.json`
is terminal; observer67249 closed0. Never resubmit. Installed source48/gen47d2d8e3
unchanged/connected/idle0/errors=null afterward; no windows to close.

Full Windows SAME archive is running task4f2f4ae3-b413-43db-875c-108c61a4d9de,
run20261107-104148-843e3b92. Original accepted context:
`.winbridge/updater-dev/20261107-104148-843e3b92/accepted-run-info.json`.
Observer75298 is live. Observe that SAME task if its observer is interrupted;
no new external issue. Full initial and warm workspace builds passed; updater
units running at this checkpoint. Independent helper
`.winbridge/bridge-admission-205/audit-admission-observation-full-sdk26.py`
requires all5 new attempt tests plus existing parent/owner/path/Ready/Handoff/
reservation/control/dispatcher/input/CLI guards,19 files twice/12 selector
mutation refusals. Final full Windows result remains pending.

[Recommended abort/closing-owner implementation order](bridge-abort-closure-2026-11-07.md)
is a plan only. No wire capability or production abort was added by that design.

## Closure of frozen fe07754 full Windows

Task4f2f4ae3/run20261107-104148-843e3b92 is terminal PASSED497 updater/
25 ignored,34 control/7 ignored,4 startup/3 CLI, desktop/four artifact identities.
Independent19 report files twice/12 selector negative audits, all5 new admission
attempt units and prior required ownership/Ready/Handoff/control/dispatcher/entry/
CLI guards. Report SHA2562a7e6669e49b355fe3c756b4fd100335b1f61aa31023daf80b0b4199f9b66750;
Windows free58,106,241,024→57,891,336,192. Observer75298 closed0; accepted context
is terminal. Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors=null.
No windows to close; normal worker/controller remain. Earlier running statements
are historical. This component result is NOT positive original Active/SQL bridge,
production Start, application abort or mixed workflow proof. New work is
[abort intent](bridge-abort-intent-2026-11-07.md).
