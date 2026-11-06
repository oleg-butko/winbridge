# First bridge action reservation

2026-11-06/.205. Core component in progress after Handoff e4e713d. Not a
worker decision/control protocol, action callback permit, effect driver, active
workflow, production provider/entry or mixed-SDK completion. Future=None/install off.

The original known Handoff COMMIT and actual current process/held owner can reserve
one first runtime-baseline action against Requested revision0. The reservation
binds its one action nonce, original Handoff request, root revision/phase, family
and input SHA256. No constructor from rows/DTO, Clone or Deserialize. The actor
must retain it before foreign RPC. Issued is set before send; another issue fails.
No approval/unlock or cold reconstruction API exists yet.

A small authority gate fences ordinary check_authority callbacks, including other
same-owner writers, after reservation. Actual owner/epoch/directory checks remain.
Only original read-only Handoff observation uses the narrower owner identity
check; it cannot write a root or grant permission. Reservation takes SQLite
IMMEDIATE before the short gate lock, in the same order as ordinary writers.
No Store mutex, SQLite transaction or gate lock remains across caller RPC.

The original File is retained through Arc, never reopened/cloned as another OS
lock or used to claim an extra epoch. Dropping the action object does not clear
the owner's fence. Dropping ordinary authority while the reservation remains
does not release the OS lock. Retirement/approval/effect callback implementation
must later prove physical quiescence before any release; unknown replies cannot
be turned into a new action. This API is not yet called by the fresh actor.

Three new component tests use real SQLite and an actual OS file lease, with the
existing explicitly synthetic causal/process prefix (including modeled migration
epoch). Together with five Handoff tests:8 passed. They cover no SQL changes,
same-owner write/close refusal, one issue/no replacement, original Handoff
observation, cancellation fence, original lease after authority drop, unchanged
epoch, bad input/foreign process/stale owner. This partial fixture cannot claim
whole-history readiness or actual migration; lease release is checked directly
instead of constructing missing production tables. Full local/native checks pending.

Next: native lease gate, actual worker decision and exact owned callback
capability, then active workflow/abort cleanup and actual original SDK25
Active/provider/Start plus positive25→26. Existing lifecycle bridge guard remains
closed, so this reservation by itself enables no source/runtime/process effects.

## Local checks

Corrected full local1199/18 ignored/138 groups/contracts/typecheck/UI PASSED,
actual binary schema26 verified before tests. Original failed full report stays
failed: a shared-target SDK25 runtime had been reused under SDK26 outer identity.
[Cause, regression and selective fix](runtime-shared-cache-2026-11-06.md).
Report `.winbridge/updater-dev/local-20261106-165443-54ae4c0a/report.json`;
free22,415,265,792→14,057,930,752 bytes. Linux/MSVC Clippy/native new-source checks
are pending. Existing frozen Handoff Windows gates cover e4e713d, not this change.

Final Linux updater/worker all-target Clippy passed with bundled SQLite and
update-validation; MSVC all-target Clippy passed with update-validation and
external SQLite (the initial bundled cross request failed for missing lib.exe).
This cross-check is not Windows execution; actual new-source native gate pending.
