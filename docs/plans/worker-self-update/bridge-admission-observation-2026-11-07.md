# Original admission COMMIT observation

2026-11-07/.205. Source in progress; future capability=None/public install off.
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
Windows retention regression and full Windows component gates are pending.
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
