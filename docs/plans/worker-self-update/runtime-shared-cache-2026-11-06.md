# Shared target runtime identity guard

2026-11-06/.205. During first-action reservation validation, full local
`local-20261106-164958-84894fa0` FAILED: nine supervisor subprocess tests exited
before Ready. The actual updater reported current e4e713d dirty build identity
but updaterJournalSchema25, whereas the source/test crate was26. The failed
report is retained; it is not counted as a passed check or an external blocker.
No installed runtime or configuration was changed.

Root cause reproduced independently with two tiny Rust workspaces sharing one
target: first SDK25 built25; switching to an already existing SDK26 source tree
reused25 without recompiling. An ordinary same-workspace external-source edit
DID rebuild correctly. The issue is therefore shared-target/worktree reuse, not
a claim that Cargo always ignores source outside a package.

Both reusable runtime packages now have build scripts watching their actual
external app source directory and WINBRIDGE_BUILD_WORKSPACE. check-updater.py
sets that variable in local_check to its own absolute root. The local runner queries the actual compiled
updater's stateless --bootstrap-support after build, before tests, compares its
integer schema against the current source constant, saves the reply, and fails
closed on a mismatch. It uses Cargo metadata for the actual target directory.
No cache is deleted, no epoch claimed, no runtime command replayed and no
verification guard weakened.

Reproduction `.winbridge/bridge-admission-205/runtime-shared-target-reproduction.json`:
without guard25→requested26 returned25; with actual workspace environment and
external source tracking four switches returned25→26→25→26. This only proves
build-cache behavior. It creates no updater worker/keeper or migration authority.
Seven Python runner tests passed, including wrong25/future schema, bool/string/
missing schema, foreign kind/role and unsupported query contract refusals.
Corrected full local `local-20261106-165443-54ae4c0a` is running and already saved
compiled-updater-support.json with actual schema26; final tests pending.

Use the guarded check-updater.py when switching SDK worktrees over the shared
target. For direct Cargo commands set WINBRIDGE_BUILD_WORKSPACE to the absolute
checkout root too. Keep the existing ban on simultaneous SDK25/26 Cargo builds.
This fix is suitable for selective SDK25 backport; it copies no SDK26 journal.

## Corrected local closure

Corrected full local1199 passed/18 ignored/138 groups, contracts/typecheck/UI
passed, actual compiled updater schema26. Report
`.winbridge/updater-dev/local-20261106-165443-54ae4c0a/report.json`.
Free22,415,265,792→14,057,930,752 bytes; no cache cleanup performed.
`scripts/test-runtime-source-tracking.py` now exercises BOTH actual runtime build
scripts using two pre-existing minimal SDK trees and a shared target. Four
switches25→26→25→26 passed; seven runner/negative guard tests passed separately.
The baseline reproduction without the guard remains saved as its own observation.
Linux/MSVC Clippy and native checks for this new source are pending.

Final Linux updater/worker all-target Clippy passed with bundled SQLite and
update-validation; MSVC all-target Clippy passed with update-validation and
external SQLite (the initial bundled cross request failed for missing lib.exe).
This cross-check is not Windows execution; actual new-source native gate pending.

## Selective SDK25 backport

This worktree is genuine SDK25, source b47b8dc (selective f82b2b3), worker19.
The SDK26 failure/reproduction/1199 evidence above belongs to main; it is not an
SDK25 result. No SDK26 journal/Active receipt/action reservation is copied.
SDK25 corrected full local1178/17 ignored/138 groups/contracts/typecheck/UI passed;
actual compiled schema25, report
`.winbridge/updater-dev/local-20261106-170348-5a470898/report.json`.
Free14,004,441,088→14,028,357,632 bytes. Seven guard tests and actual runtime
build-script four-switch regression passed. Linux/MSVC Clippy/new native full
for this build-script backport remain pending. Frozen a27e031 Handoff Windows
b24a2046 succeeded0 on its own earlier snapshot, independently19 files twice/8
selection refusals; it does not cover this subsequent build-script source.

SDK25 Linux bundled/validation and MSVC external-SQLite/validation updater+worker
all-target Clippy PASSED. No simultaneous SDK25/26 Cargo checks used the shared
target; after SDK25 full the actual runtime remained25. New native full pending.
