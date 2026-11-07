# Retained fresh bridge owner entry

2026-11-07/.205. Source in progress; future capability=None/public install off.
The actual internal CLI accepts fixed session/launch/token arguments and uses a
separate8MiB named owner thread/current-thread Tokio runtime. It loads only the
intrinsic updater config and fixed supervisor/bootstrap.json through bounded
64KiB read pins. CLI/input/config/scope/SDK/token are compared before actual
creator attestation and original worker authorization; saved input grants no SQL.
Artifact pinning now bounds the original read as well as the later JSON read.
No token is printed by entry errors/diagnostics.

The same object owns original pins, journal and physical lease through admission,
Ready/Handoff and the retained dispatcher. Admission is issued once; any error
keeps the original actor alive and emits bounded/deduplicated heartbeat diagnostics,
never reopens SQL or repeats migration/COMMIT. Baseline dispatch is marked before
calling the physical driver, including preflight failure. Lost approval ACK still
owns that one accepted capture; later caller loss never releases the barrier.
Only baseline reads are implemented. Other action families and phase-specific
retirement of BOTH startup/entry input pins remain required. Errors before creator
attestation exit without SQL; process crash/panic grants no cleanup/retry permission.

This entry intentionally has no production abort/release/provider advertisement
until durable source/compiler/process cleanup and exact lease/custody retirement
are wired. Internal baseline entry does not finish an update or public installation.
Actual original SDK25 Active/peer positive/migration/workflow remains unproved.

Three loader tests PASSED with synthetic build/process data and real pinned files:
fixed read-only input, ten malformed/foreign/alias/limit/hardlink refusals, and bad
IDs/tokens before any config read. SQLite sentinel remains unchanged; no owner lock.
Actual CLI target adds negative bad-argument/missing-config/no-state/token-disclosure
checks. Initial private getter visibility compile error was fixed before final
checks. Full local1215/18 ignored/138 groups/contracts/typecheck/UI PASSED, actual
compiled schema26, report
`.winbridge/updater-dev/local-20261106-221604-07a0bfe9/report.json`.
Debian free13,579,272,192→13,580,713,984 bytes. Linux bundled/validation and
MSVC external-SQLite/validation updater+worker all-target Clippy PASSED.

A separate explicit bridge-entry native profile calls the actual entry FUNCTION
inside the original retained created test helper, with a synthetic authorization
server/role/Start. It drops the single authorization reply, observes the actual
named owner thread alive with immutable read pins and no SQL/owner lock/repeated
request, then terminates ONLY that isolated owned root through its fixture Drop
and confirms exit plus original/domain Job drain. This is NOT an actual CLI binary
launch, actual OriginalUpdaterSession authorization or application abort proof.
The exact source-bound reader requires those exclusions and50 evidence mutations;
4 reader tests,3 profile-selection tests and4 prior authorization-reader tests
PASSED. Windows execution is pending, not implied by the synthetic reader data.

Frozen dispatcher00ddaeb Windows5f1c8a00 PASSED489 updater/34 control/4 startup/
2 CLI, desktop/identities;19 files twice/8 coverage refusals, all3 real Windows
named-pipe dispatcher tests and9 control tests ran. Report SHA256
a97149993157644e82f648781a860ff35fcce87f5f225afb0deeb9df6da5b052.
Windows free57,845,198,848→57,429,975,040 bytes. Installed source48/gen47d2d8e3
unchanged/idle0/errors=null afterward. Worker/controller8403 remained connected
when rechecked2026-11-07; no windows to close. That frozen gate does not cover
this new entry. Next: actual retention native profile, clean full Windows with
new CLI negative case; then authenticated abort/provider and real original Active
SDK25→26 workflow. Preserve Main33 full guards and cold owner6/parent5 refusal.


Frozen source2eacf6ea1f5737835aec2922cac7117f8abe31bf,
archive SHA256f66449238d12a6c7bf9ccc2573fc7cedbcd7e6249e49e6e6799b3da54c98d0ae.
Native retention taska135cdea-c88b-4794-8f68-6d274c2a979c,
run20261107-100717-b75e06c0 PASSED50 negative evidence audits/3 files verified
twice. The actual owner function executed on its named8MiB thread, remained alive
and kept input pins after the single lost authorization reply; no repeat request,
no owner lock or SQL effects. Owned fixture termination and both Jobs confirmed.
Authorization/role/Start history remain SYNTHETIC; actual CLI binary launch,
OriginalUpdaterSession authorization, production Start, mixed workflow and app
abort are explicitly NOT proved. Report SHA256
c2263010795a2de7e9f9c11e3a42755552c3fbf3a6c52e2f169260baad6671cc;
proof SHA256cd1788907eb2a4c7e742df59b9755450bf938109bf37723d449fb885c9c983ec.
Windows free58,485,092,352→58,573,074,432 bytes. Installed source48/
generation47d2d8e3 unchanged/.205 connected/idle0/errors=null after guard; no
windows to close, normal worker/controller remain. Terminal context:
`.winbridge/update-preparation/bridge-entry-20261107-100717-b75e06c0/run-info.json`.
Never resubmit that task.

Full Windows SAME source is running task8b1d2877-017a-4cfe-8740-0f71ce7497c9,
run20261107-101117-784dd21d. Original accepted context
`.winbridge/updater-dev/20261107-101117-784dd21d/accepted-run-info.json`;
observer session98701 is live. Observe the SAME task if a handle disappears or
observation times out. Independent reader prepared at
`.winbridge/bridge-admission-205/audit-owner-entry-full-sdk26.py`: requires3 input
units,3 dispatcher units,9 control units, old ownership/parent guards and all3
actual CLI cases. It expects12 selector mutation refusals,19 report files twice.
New source-bound full Windows result is pending; no positive baseline/full update
claim follows from the retention fixture. No SDK25 entry/SQL26 code port.

Abort design must also address next admission after a migrated owner closes:
the selected old Active/keeper parent epoch remains historical. Releasing the
fresh owner alone must not fabricate old epochs or imply the old keeper can
reopen future SQLite. Require an actual keeper-owned live closing/current-owner
fence and verified process/lease retirement for the next admission, or retain the
same unresolved actor. Cold owner6/parent5 still MUST refuse; saved rows or DTOs
cannot manufacture such a live witness. This remains implementation work, not an
advertised abort/retry path. Future=None/install off; U2–U4 remain open.

## Closure of the frozen2eacf6e full Windows gate

Task8b1d2877/run20261107-101117-784dd21d is now terminal PASSED492 updater/
25 ignored,34 control/7 ignored,4 startup/3 actual CLI cases, desktop/four
artifact identities. Independent19 files twice/12 selector refusals, all3 entry,
3 dispatcher and9 control units selected. Report SHA256
 e3603ff8ff3c2872b3b583c28b5c20070adf112ef0d20487b33432bfe3d8ae0f.
Windows free58,492,219,392→58,183,299,072; installed source48/gen47d2d8e3
unchanged/connected/idle0/errors=null. Context is terminal; observer98701 closed0.
No windows to close; normal worker/controller remain. Earlier running statements
in this document are historical. This is a component gate, not positive original
Active authorization, production Start, application abort or mixed workflow.
New source and current work are in
[admission observation](bridge-admission-observation-2026-11-07.md).
