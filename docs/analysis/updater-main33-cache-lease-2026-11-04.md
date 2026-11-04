# Main33: metadata validation collided with an existing cache lease

2026-11-04/.204. Full task `d0ba7ef4-2ddf-4d56-9642-ca9660176605`,
run`20261104-070346-14b1995b`, A bcd94e3/B2c47fb9/C3e733fa (basee673706),
worker19/updater25, explicit full mode, new cache/validation-v1. Result **failed1**
after1851.290s. Daily updater-dev readiness is not two-generation update readiness.

The first real workflow reached independent Active and coordinator→keeper
retirement. Initial worker Ready68.017s/StateOwned84.893s were within activation
240s. Exact first-cycle timings remain in the verified source report. Failure
occurred before compiler C creation, at bootstrap_helper.rs:19 while resolving
`validation_compiler_cache`: Windows sharing violation32. Neither bounded C
bootstrap nor second source transaction began. The earlier guard-rotation fix
was not reached in this attempt and is not claimed newly proved.

Root cause: outer native PowerShell correctly holds `locks/tests.lock` with
FileShare.None throughout its test harness. Layout lookup validates both lease
paths using `require_safe_path`, which checks hardlinks by opening each regular
file with GENERIC_READ. That data read conflicts with the original legitimate
lease. The independent runtime lease was not itself busy.

Fix608837d: single-link path checks use a FILE_READ_ATTRIBUTES handle with
OPEN_REPARSE_POINT. They retain rejection of reparse/non-regular/multi-link files
and do not read contents, grant write authority, acquire a lease or weaken the
original exclusive data lease. Actual runtime lease acquisition remains exclusive.
New native regressions cover readable metadata/data access denied, locked hardlink
rejection and layout/runtime acquisition while original test/runtime leases live.
Lease-path errors additionally identify their path.

Targeted native task `a8ab84ee-00f1-41dd-9d78-0e1d6adb3f13` passed0 on clean
608837d/no-built-UI source. All4 platform file-link tests and5 cache tests passed,
including all3 new regressions. Stages3.978s/79.531s include compilation;
execution0.02s/0.99s. Three ready files checked twice, report SHA
`af63bb9bc801960ee5575552e347a5ba20adcbcda3f46b125eb8f7e6aa5a0241`.
Native root retained-lock-metadata-c64c3f85;43.005GB free afterwards.
No network/desktop/runtime installation. Linux cache4/platform1 passed; all-target
Clippy Linux and Windows MSVC with update-validation passed. Broader native
updater-dev regression is in progress before a new full Main33 attempt.

94 ready files verified twice; report SHA
`4485c9d22747676282b5c95deebf6c9d49430e32c01c9c67fd14f6c914c8b270`.
Missing second-generation exports remain absent and reported as incomplete; no
success evidence was reconstructed. Original native retirement confirmed:
`nativeExitConfirmed=true`, `executionBodyCompleted=false`, `archivalOnly=true`.
Normal automatic conservation archived10 entries with plan SHA
`0d4610ef968a1a0551c5d03af868b0bb2bfb4425ef207206c2cd36bf71f39714`;
archive complete passed, oldPathsNotRewritten=true. No manual Windows cleanup.
Installed source48/genfa49 worker unchanged. Fixture controller111969 stopped
through the original runner after terminal; no desktop/test windows.

Review also found Main32's fallback helper path still assumed legacy
`winbridge/target`. It now uses the same validated cache-layout resolver as
Main33 helper preparation, so both legacy and validation-v1 layouts select the
runtime target. The explicit prepared-C path and image provenance checks are
unchanged. Native Main32 fallback execution is not newly claimed here.

Next: finish broader updater-dev regression, then a new clean A/B/C full run. Preserve this failed run and its archive.
Do not replay any Start from this attempt or renew its original deadlines.
