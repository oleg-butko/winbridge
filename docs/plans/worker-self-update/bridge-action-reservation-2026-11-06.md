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

## Frozen native closure

Clean source6f8354cc41843023e0542bffc890a932c78bd65a, archive
`WinBridge/sources/bridge-action-205-2026-11-06/winbridge-20261106T220347Z-6f8354c-762fb106.zip`,
SHA256cc8720fa8e26c7888ee222908bfe5f617735bb7fd60e839723b69c400760447d.
Explicit Windows full taskf2f95ae6-1e98-4569-8388-d0cbc1463344,
run20261106-220350-181b038d succeeded0:477 updater/24 ignored,
34 control/7 ignored,4 startup/2 CLI,desktop/four clean roles. All three new
reservation tests and five Handoff tests ran once. Independent19 files twice/
8 selector mutation refusals; report SHA256
bc385e657920ae0850854f04e771d5426fe5737200159a23309a74063ec38cce.
Windows free61,310,738,432→60,676,014,080 bytes. Installed source48c834c/
generation47d2d8e3 unchanged, .205 connected/active0/maintenance/recovery null.
No test windows opened; leave ordinary worker/controller running.
Context `.winbridge/updater-dev/20261106-220350-181b038d/accepted-run-info.json`;
audit `.winbridge/bridge-admission-205/bridge-action-sdk26-full-independent.json`.

This proves the actual Windows OS lease/SQLite fences with synthetic causal/
process prefix, not actual original Active authorization or mixed25→26 execution.
No callback/effect permission is minted by the reservation. SDK25 cache-only
backportb47b8dc passed full local1178/schema25/Clippy and is running its own new
native gate; no SDK26 SQL/action code is copied to SDK25.

## Live control constraints for the next implementation

WorkerUpdateBridge owns its authorization listener and borrows itself mutably
while sending Handoff. A fresh-side RPC waiting for a worker decision must not
prevent observation of the same Handoff after a lost ACK. Keep original nonce/
lease on self; do not hold Store locks or SQLite transactions across a peer RPC.
Prefer a typed proposal/approval exchange through the already bound fresh control
endpoint once the original worker knows Handoff, with its sealed Active scope and
same actual held process. The frozen family/root revision/input digest and
original worker receipt must precede a non-serializable action-scoped callback
capability. Base owner callbacks stay fenced; no generic unlock on an ACK/DTO or
caller Drop. Retirement requires known physical action/readers/process cleanup.
Original startup pins need explicit phase-custody promotion/retirement, not a
renewed20s window or wholesale disabling of checks. Actual worker control/abort/
fresh CLI/provider/Start/live fixture and genuine25→26/U2–U4 remain open.
