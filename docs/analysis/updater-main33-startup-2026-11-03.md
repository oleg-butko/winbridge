# Main33: fresh C helper created, startup expired before Ready

## Actual result

Run20261103-034735-6304cc8d, task b7c9dd26-a641-4fa0-a55f-465b717cae93,
frozen A3a1aae8→B7c11d23→C3c7394c, exact worker19/updater25. Normal installed
worker source48/genfa49 remained unchanged/connected/idle0. Auxiliary controller
35477 and the original observer exited after the task became terminal failed1.
No submission was replayed.

306 preliminary test executions/67 command groups passed, including the separate
production-v19 refusal. The positive body reached first replacement, actual new
worker/controller, independent Active and keeper. Fresh helper C compiled in about
66s; its clean descriptor, source/manifest and image match the requested C and the
created coordinator's Spawned record. Its original compiler PID12808/Job exited,
was empty and readers joined before bootstrap. The original B/C mismatch is fixed
and was crossed on real Windows. This is NOT two complete updater workflows.

Coordinator PID2900 was actually created once, published Spawned and exited before
Ready. launchStatus.phase=exited has the same PID/birth/host/session, launch ID and
ticket as the original Created/Spawned phases. The original session was retained;
no Ready/Handoff or second workflow was proved. This was a budget refusal, not a
firewall failure or failed helper compilation.

99 ready files verified twice, report SHA
`3dca60b97e6d2b561145f9af161822592dbc33533c59e374ae35e396eabba88d`.
Windows available bytes21735452672→18773835776. Shared namespace:
`WinBridge/workflow-validation/20261103-034735-6304cc8d`.
Local evidence: `.winbridge/review-204-2026-11-02` and the same run-info under
`.winbridge/update-preparation/main33-204-20261103-034735-6304cc8d`.

## Measured startup

Original10s starts from the immutable reservation timestamp, not from process
entry. Child startup initially had about6.3s left. Its fixed stderr checkpoints:

| Checkpoint | Elapsed from child startup, ms | Remaining, ms |
| --- | ---: | ---: |
| bootstrap_inspected | 58 | 6266 |
| spawned_receipt | 2063 | 4262 |
| predecessor_captured | 2080 | 4244 |
| scope_verified | 2096 | 4228 |
| source_verified | 5255 | 1069 |
| image_verified | 5376 | 948 |
| listener_journal_opened | 5964 | 360 |
| owner_acquired | 6609 | 0 |

Then: `Original supervisor startup budget expired before Ready`. The measured
miss is about0.3s BEFORE the Ready transaction; merely saving that amount would
still provide little or no reliable margin. Source verification consumed3159ms,
wait for Spawned about2005ms, listener/journal+owner1233ms. This is consistent with
the earlier successful Main32's thin253ms margin; no timeout was renewed/enlarged.
Parent admission/publish diagnostics also show repeated complete hashes under
the original3s capture. Existing sha2/memchr optimizations and four joined source/
runtime readers are already enabled; do not present them as new optimizations.

## Review fixes for future attempts

The fixture cleanup helper recognized failed-no-Start and successful Active, but
classified this confirmed Created→Spawned→Exited edge as unknown creation merely
because report.supervisor=null. Added a narrow data-only scope path: typed failed
original_session, exact six phases, known original commit, Created/Spawned/Exited
process/launch/ticket/budget agreement, writer close/owner release and original
worker/context/build must match. It returns the original Spawned metadata, never
Active or physical ownership. Unknown/missing/foreign/Ready ambiguity still fails
closed. The caller additionally checks immutable spec/process against the actual
readonly journal, then still requires original guardian empty, actual activation
Job queries and original sentinel exit/empty/readers. Successful two-cycle cleanup
still requires both activation Jobs/four Jobs. This fix cannot retroactively
create the old native retirement or reclaim its original Reservation.

Five portable tests cover known exit and fifteen changed/foreign fields plus
repeated phases. Main33 preliminary selection now requires all five named tests.
Windows cross compilation and targeted Linux Clippy passed; this new cleanup edge
has not yet executed as part of another native lifecycle.

Added begin/complete timings around activation entry, controller, lifetime,
resident, finalization, keeper and next generation. The frozen attempt did not
contain these later diagnostics. Logs remain non-authoritative observations.
The PS report preserves the failing command/exit/log before any secondary archive
error. Existing cleanup still runs even after a failed native command.

Cargo/test timings are inclusive, not additive: this pipeline reported982099ms
wall,66880ms reported Cargo and980940ms test bodies. The66s helper build ran INSIDE
the Rust test; adding those columns double-counts it. The PS console/report now
explicitly labels nested inclusive work. No checks/flags were disabled.

## Current restriction and next work

Reservation `70dcd425-8611-4f59-b0d4-6167f4361c25` remains blocked: the frozen cleanup
panicked and no runtime-retirement/archive was produced. The earlier user approval
covered the different06092f1f plan, already completed; it is not approval to replay
that script or conserve a different run. Retain current runtime/config/journals,
original Spawned/exit evidence and all partial logs. Do not synthesize retirement,
reopen a closed Reservation or resubmit the old accepted request.

Next independent work before another full Main33:

1. Profile the remaining startup SQL/metadata work with the existing offline
   journal/source benchmark infrastructure. The initial comparison kept3s/10s/240s;
   later [user steering](updater-run-timeout-diagnostic-2026-11-03.md) permits larger
   NEW budgets. All full content/path/current-owner checks remain. No network/activation slot is needed for
   independent readonly/copy-based profiling; never write a retained live database.
2. Review duplicate full reads during Intent polling and open/acquire-owner.
   A metadata-only wait could select WHEN to run one full coherent snapshot, but
   cannot grant Ready/owner/effects itself. An existing-schema claim path may
   avoid repeating full graph validation only if the actual write transaction
   independently revalidates it. These are proposals, NOT implemented fixes.
3. Establish adequate measured margin, review/test the change, then prepare a
   separate exact preservation route for70dcd425 before any NEW A/B/C native run.

Public production drivers, U2 fault/management matrix, U3/U4 and installed
self-update remain unfinished. Keep the normal worker running; desktop is not
needed and there are no test windows to close.

## Validation of review fixes

Five portable Rust retirement tests and19 Python methods (bootstrap/Main33 graph/
wiring) passed, including101 graph corruption audits. Targeted Linux and Windows
MSVC Clippy passed; the final schema check and readonly SQL binding also passed
Windows cross-checking (38.95s). PowerShell metadata task420e38f0 succeeded0:19 checks/53
export mappings and parser checks passed. fmt/scaffold353/local links passed.
This is source validation, not a second actual native bootstrap/cleanup run.
