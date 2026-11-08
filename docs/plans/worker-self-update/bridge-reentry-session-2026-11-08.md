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
