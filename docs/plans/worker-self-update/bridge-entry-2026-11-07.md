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
