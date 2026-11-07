# Original bridge SQL abort intent

2026-11-07/.205. Frozen source cfe8f597f86412131f9832f4fe339bdf31e8becd;
future=None/public install off. This is
BeginAbort intent ONLY, not physical cleanup, worker release, final abort,
process/lease retirement or a next-owner fence. Schema26 DDL is unchanged.
No SQL/coordinator/authority code from this change is ported to genuine SDK25.

An actual original-peer abort request can mint one private non-Clone/non-Serde
OriginalBridgeAbortApproval inside the native handler. Only the same known
admission, process, owner, immutable session/input, runtime directory identity,
Requested revision0..2 and implemented no-source/build/candidate prefix can
reserve a BridgeAbortIntentExecution. Reservation retains the SAME Arc<File>
physical lock and installs an abort gate shared with ordinary and derived
baseline authorities. Dropping a request/execution does not clear the gate.
Baseline reserve/approval/CAS and every ordinary callback remain fenced.

The sole exception is BeginAbort through an abort-intent-only callback: exact
root/session/request/owner/lease/process/runtime/effects checks precede the
existing transaction. It cannot mark cleanup, advance the abort record, release
worker lease, finish/fail an abort or enter another driver. Legacy ordinary
abort remains under its existing authority rules. No generic bypass or clearing
of the action gate is used. No public constructor/Serde grant from saved rows.

Original intent and exact new root are remembered BEFORE COMMIT. Issue flag is
stored before SQL; unknown return observes only that same captured pair under
the same actual process/physical handle/gate/owner and read-only snapshot. Open
prior transactions are refused without commit/rollback. No captured receipt,
missing row or an identical row issued outside this attempt grants cleanup or
another issue. First native error remains diagnostic history after a later
same-attempt confirmation. No foreign IPC crosses a SQLite transaction.

The retained entry drives its original abort intent before replying and while
pending. If original admission return was unknown, it may still observe that
SAME admission attempt, then proceed only with abort; no refreshed authorization,
startup budget, new migration/admission or baseline capture. State remains
abort_pending, including the transition out of admission uncertainty. New abort
intent diagnostics appear only when that SQL stage was actually bound, retaining
the existing no-SQL intent fixture's exact evidence scope.

Five new real SQLite/OS-lock tests PASSED, with synthetic causal/process prefix:
ordinary/derived baseline callbacks fenced before SQL; actual COMMIT with lost
return observed without reissue; ignored INSERT/deferred COMMIT failure and no
retry after fault removal; open transaction/foreign handle/changed owner or
receipt refusal; retained physical lease after authority/action Drop; identical
outside-issued receipt cannot attach. The sixth constructor binding/runtime/process/owner refusal test also passed
in full local1228/18 ignored/138 groups. The first
compile exposed an old fixture destructure missing its new admission field;
fixed explicitly. Windows-target check exposed a private module path; changed
to the same crate-private re-export pattern as baseline approval. No production
boundary weakened. Full local/contracts/TypeScript/UI and actual compiled schema26 PASSED;
Linux bundled/validation and MSVC external-SQLite/validation all-target Clippy
PASSED. Report `.winbridge/updater-dev/local-20261107-062326-9db97791/report.json`;
Debian free13,560,373,248→13,522,051,072 bytes. Clean new native/full Windows
source-bound checks remain pending.

Frozen predecessor5e23f55 full Windowsa7b1313c/run20261107-110612-acf7508f
PASSED499 updater/26 ignored,34 control/7 ignored,4 startup/3 CLI, desktop/four
artifact identities. Independent19 files twice/12 selector negatives; both abort
data units and previous ownership/parent/admission/Ready/Handoff/control/
dispatcher/entry/CLI guards selected. Report SHA256
98cec2386d9fefbf01815f38bfec1b809ad77627d7b01fd941a728252db37630.
Windows free57,611,382,784→57,895,239,680 bytes. Context is terminal;
observer24392 closed0, never resubmit. Installed source48/gen47d2d8e3 unchanged/
connected/idle0/errors=null before the next SDK25 gate; no windows to close.
This does not cover the new SQL intent or prove original Active/app abort/mixed.

Genuine SDK25 client427f9b8 passed full local1184/schema25/contracts/UI and
Linux/MSVC Clippy. Its full Windows taskaae87880-77e7-4ca1-ae6c-a5a9b40372e1,
run20261107-112002-91adeb92 is running. Original accepted context is in
`/home/user1/winbridge-sdk25-205/.winbridge/updater-dev/20261107-112002-91adeb92/accepted-run-info.json`;
observer56600 is live. Observe the SAME task, never replay on observer timeout.
Archive SHA256316e71da8f3d3033a6895b3e0709fea70402299968cd8233b460dc76cfb4acc8.
Independent helper `.winbridge/bridge-admission-205/audit-abort-client-full-sdk25.py`
requires both new client tests/prior required client/owner/path guards and8
coverage selector negatives. It must not require SDK26 SQL/server/entry units.

Next: complete source-bound checks, then actual original cleanup/worker lease
confirmation WITHOUT future SQLite reads in SDK25, followed by the direct
keeper closing report/normal exit/current-owner witness. Source/family/phase
custody, provider/Start/mixed and U2–U4 remain open. Preserve cold owner6/parent5.

## Frozen cfe8f59 checkpoint

Export `WinBridge/sources/bridge-abort-sql-intent-205-2026-11-07/winbridge-20261107T113114Z-cfe8f59-67f49540.zip`,
SHA2568c34938f462a6102a1515faff4d340a009ce892534e33e4a3664898eb33702a7.
All local checks/Clippy are terminal PASSED; observer69376 closed0. No Debian
Cargo check is active. Full local includes all6 new abort-intent tests.
Source-bound no-SQL original-peer guard is running task976d3948-73dc-4b5e-a60d-9317d2551885,
run20261107-113208-52cafe96; original context
`.winbridge/update-preparation/bridge-abort-20261107-113208-52cafe96/run-info.json`.
Observer16616 is live. Never resubmit because an observation expires. Same guard
has synthetic role/Start/server and forced fixture termination, so even a pass
will not prove actual SQL/original Active/application cleanup or mixed workflow.
After known terminal cleanup and healthy installed-worker preflight, run full
Windows on SAME archive. Independent helper
`.winbridge/bridge-admission-205/audit-abort-sql-intent-full-sdk26.py` requires all6
new intent units plus previous guards,19 files twice/12 coverage selector
negatives. New full Windows has NOT been submitted at this checkpoint.

SDK25 client427f9b8 full Windowsaae87880/run20261107-112002-91adeb92 is now
terminal PASSED463 updater/22 ignored,34 control/7 ignored,4 startup/2 CLI,
desktop/four identities. Independent19 files twice/8 selector negatives; both
client data tests and prior guards selected. Report SHA256
08c8db0f42a4e05333dedb7d04546b96f4823e4bc4e2c0d1f393f14bc91eee46;
Windows free57,803,800,576→57,721,278,464 bytes. Observer56600 closed0, never
replay. Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors=null before
new cfe8f59 guard; no windows. SDK25 HEAD226d12d docs, code427f9b8, clean.
Only client/DTO port; no new SQL intent/server/coordinator code. Future=None/
install off. Normal worker/controller remain. Earlier running statements above
are historical. Actual cleanup/own-worker confirmation without future SQL and
keeper closing/current-owner witness remain the implementation work next.

## cfe8f59 no-SQL original-peer regression PASSED; full Windows running

Task976d3948/run20261107-113208-52cafe96 is terminal PASSED43 evidence
negatives/3 files twice, independently repeated. Report SHA256
a4e62a600820abae89faea58ea314bd1560dcdbb359af84bc938a54eef99e4e5;
proof SHA256d454a1fecc6d3f06244743762a0e39e807bfaedf15864cb09a1b7c332c24aa20.
Windows free57,649,651,712→57,635,966,976. Observer16616 closed0, never
resubmit. Actual original-peer intent/unknown ACK/pins remain observed, with
synthetic role/Start/server and forced fixture termination. This guard did not
open SQL and does NOT prove the new SQL callback, original Active, cleanup,
lease release, closing witness or mixed workflow. Installed source48/gen47d2d8e3
unchanged/connected/idle0/errors=null on recheck; no windows to close.

Full Windows SAME cfe8f59 archive is now running task44eb03b5-b7f1-4655-af31-c7a0cace8b2a,
run20261107-113503-481ad01a. Original accepted context:
`.winbridge/updater-dev/20261107-113503-481ad01a/accepted-run-info.json`.
Observer31061 is live. Observe the SAME task, never replay on observation timeout.
Prepared independent helper is `audit-abort-sql-intent-full-sdk26.py` in
`.winbridge/bridge-admission-205`, requiring all6 new SQL intent units and every
previous selected guard/CLI test,19 report files twice/12 selector refusals.
Earlier pending/unsubmitted statements are historical. No Debian Cargo is active;
main/SDK25 worktrees are clean. SDK25 code427f9b8/docs226d12d remains genuine25
and its full compatibility gate is closed. Actual cleanup/own-worker challenge
without future SQL, keeper close/verified exit/current-owner witness and complete
provider/mixed workflow remain next; future=None/install off.


## cfe8f59 full Windows closure

The original task44eb03b5-b7f1-4655-af31-c7a0cace8b2a/run20261107-113503-481ad01a
is terminal PASSED505 updater/26 ignored,34 control/7 ignored,4 startup/3 CLI,
desktop/four executable identities. Independent19 files verified twice and12
selection mutations refused; all6 intent tests and previous guards selected.
Report SHA2561ad8cf3476768e00e5d4101376972c72c49f30c003044f3a892224bc05ea9af9;
Windows free57,554,853,888→57,690,103,808 bytes. Independent audit:
`.winbridge/bridge-admission-205/bridge-abort-sql-intent-sdk26-full-independent.json`.
Observer31061 is closed0; never resubmit this accepted task. Earlier running
statements are historical. This is a component gate, not original Active,
application abort, keeper closing or mixed-SDK workflow proof. Ordinary installed
worker/controller remain; no test windows to close. Worker source48/generation
47d2d8e3 was freshly rechecked connected/idle0/errors=null at15:16 UTC.
The next own-worker cleanup challenge is tracked separately in
[worker confirmation](bridge-abort-worker-confirmation-2026-11-07.md).
