# Original worker session transfer for V2

2026-11-08/.204. Partial implementation; query2 reentry=null,
future bridge=None and public install remains unavailable.

`WorkerUpdateBridge::into_reentry_session` moves the SAME registration lease,
Active/config pins and worker reference after a genuine original closing witness.
It checks the own-worker confirmation against that closing, revalidates the
existing worker journal receipt and restored guard, and requires a new request
key for the same original Active expectation. No second registration is acquired;
there is no release/reacquire gap. A rejected transfer returns the original driver.
The old request, child handle, authorization, abort attempt and private correlation
are retained; the context/registration drops last.

The worker receipt recheck reads only the worker's own journal. It cannot issue
another release or restore the guard again. Two real SQLite/guard tests cover
absent/present leases, repeated observation, unchanged SQLite total_changes,
unchanged guard bytes/file identity, and refusal of a changed guard or missing
restore latch. They do not prove native session transfer.

`ForwardReentryUpdater` requires actual marker-bound support2 advertising a
complete V2 implementation. Current images advertise null and are refused;
there is no flag fallback. `PreparedReentryFiles` requires the actual original
closing witness, identical config file identities/content and historical
worker/parent, a new request key, and no known schema downgrade. A shared private
write-once encoder writes the strict V2 wrapper directly, without overwriting a
V1 file or converting nested V1 metadata into launch authority. Encoding failures
retain the same bind attempt. Two staging tests verify V2 bytes/hash, strict V1
rejection, no rebinding after success/failure and unchanged runtime/SQL sentinels.

## Evidence and limits

Evidence directory `.winbridge/bridge-reentry-session-204-2026-11-07/`
retains the session-start date. Selected tests passed:16 updater reentry and
8 own-worker abort; Linux and Windows MSVC all-target Clippy passed.
Full local1276 tests/18 ignored/138 groups/schema26/contracts/TypeScript/UI
passed; formatting and scaffold checks passed. Source-frozen Windows checks
remain required before declaring this component gate closed. No actual V2 child/authorization/SQL claim has run.
The prior creator source dbb6f85 full Windows is closed:590 tests/21 files twice/
16 selector negatives; see [creator evidence](bridge-reentry-creator-2026-11-07.md).

## Next vertical

Connect a retained V2 Start/Observe client and original worker authorization2,
binding the abort receiver before authorization or SQL. Lost Start ACK permits
only Observe of the same attempt. Preserve the original startup deadline.
Then implement the actual current-owner SQL fence under one retained lease and
share phase execution through typed genuine V1/V2 origins. Historical parent5
must remain distinct from closed current7 and next claim8; SDK25 never opens the
future journal. Versioned phase families, provider, late no-SQL cleanup and genuine
SDK25→26 abort/reentry/U2–U4 proof remain required. Do not advertise support before
those boundaries work. No external blocker is known.

## Frozen source and native regression

Code a8abbe640fffb1845af4ae2b20495882ee4a8264 is committed/pushed in main.
Clean archive `WinBridge/updater-dev/bridge-reentry-session-204-2026-11-08-sources/winbridge-20261108T050521Z-a8abbe6-1b936b69.zip`,
SHA256 ae74357ee34d4130e20c285da889538247c7cfd25c44d6675a756271a3072707.
Local full: build26.253s, workspace tests289.497s, contracts0.785s,
TypeScript6.620s, UI1.749s;1276 passed/18 ignored/138 groups, schema26.
Clippy Linux/MSVC, formatting and scaffold passed. Debian free17.65GB;
Windows free57.33GB before native build (both exceed6GiB).

Actual V1 CLI regression task9b1ea178-f0bb-4cf7-8134-0080c786e3b6,
run20261108-050535-ea137d0f terminal succeeded0. Independent5 files twice/
28 negative mutations; report SHA256
dcb3c47707153d55a7654cb6a61e91a559384e53050f17da209076bc7259fbc6.
Native task179.672s: updater build42.666s, native command115.348s (includes
worker compilation). Original worker+sibling rejection, lost ACK/Observe,
normal exit0 and input pin retirement passed. This is a V1 regression;
actual original worker Active authorization, V2 Start, SQL and mixed proof
remain false. Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors=null
in `info-after-native.json`; no windows, ordinary worker/controller left running.

Explicit full Windows on the SAME archive accepted as
55414f42-6477-4503-b999-4b1358babb96/run20261108-050908-b0f715ab.
Observe SAME `.winbridge/updater-dev/20261108-050908-b0f715ab/accepted-run-info.json`;
do not submit another run after an unknown observer outcome. Retained log is
`windows-full.log`. After terminal success, run retained `audit-windows-full.py
--meta ... --archive ... --output ...`: it requires the two new encoder tests
and two worker revalidation tests by name, with exactly8 own-worker tests,
in addition to existing SQL/closing/creator checks. Test selectors/ownership
guards are unchanged. Full Windows is now terminal succeeded0:594 tests (543 updater/27 ignored,
34 control/7 ignored,8 own-worker abort,4 startup,5 CLI),21 files verified twice,
16 selector mutations. Report SHA256
8b8037c19d13095f6db7d10517cfc09f981ccc1eacd2131a6df76e17d306d9ee.
Task706.408s. `windows-independent-audit.json` and `info-after-full.json`
confirm the source and unchanged installed worker48/gen47d2d8e3, connected/idle0,
maintenance/recovery errors=null. No windows; ordinary worker/controller remain.
This proves component compatibility of a8abbe6, not a V2 launch/authorization or
whole mixed-SDK update. [Next client/authorization work](bridge-reentry-authorization-2026-11-08.md).
