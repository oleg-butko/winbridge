# V2 Ready observation and current-owner binding

2026-11-08/.204. Partial internal implementation, not an executable V2 updater
workflow. Current schema26, Future=None/query2 reentry=null/public install off.

V2 readiness uses separate strict DTOs and a separate ready.v2 endpoint namespace.
Request binds original session/launch/token hash and the canonical full V2 creator
digest. Response binds that exact creator, original request/worker and immutable
historical parent5, but migration starts from the current owner/schema captured
at V2 Start. Current7/schema26→new8/schema26 is valid. No-SQL parent5/schema25→7
requires actual migration. Nested V1 Ready fields remain data; V1's unchanged
parent-epoch validator rejects owner8. No V1 frame/parser/authority fallback.
Rust DTOs regenerate matching TypeScript types; no UI install capability added.

ReentryLaunchAttempt::observe_ready retains original closing/keeper/files and
SAME actual created child handle, requires outside both original Jobs, uses its
original wall AND monotonic startup window, and calls only the V2 endpoint.
ReadyClient retains the first valid immutable COMMIT observation BEFORE later
fallible native/scope checks. Changed subsequent valid replies are refused; a
failure cannot reset the child, input, first receipt or startup budget. Abort
already issued prevents a new Ready request. This method only reads readiness;
it does not confirm Keeper Ready, perform Handoff or authorize lifecycle effects.

Five pure tests cover actual current7→8 semantics, unchanged historical5/V1 rules,
no-SQL parent5→7, changed creator/current owner/schema/request/time, outer wire
correlation/strict unknown and duplicate fields, separated endpoint IDs, and
retained first COMMIT across later checks/changed responses/expiry. MSVC compilation
of the native observer passed. No actual V2 Ready server/session has been proved.
The producer, versioned Handoff/control/abort/closing and actual CLI remain open.

Full local initially stopped in an existing bootstrap_support_cli query fixture
with Linux ETXTBSY immediately after copying its executable. Serial diagnostic
passed all5 tests. Unix-only test mutex now guards BOTH independent image copies
and all subprocess launches in that test binary, removing cross-test fork/exec
writer-descriptor overlap. It does not retry commands or change any product or
startup budget; Windows retains its existing behavior. All5 default CLI tests
passed after this change. Final full local check passed1295 tests/18 ignored/138 groups/schema26,
contracts/TypeScript/UI, formatting/scaffold; Linux workspace all-target Clippy
passed. Build27.518s, tests289.914s, contracts1.056s, typecheck6.150s, UI1.488s.
Final review additionally refuses a new Ready update ID that aliases the closed
SQL root or previous session/launch/abort correlation. Its two coherent-alias
mutants are included in the same5 selected Ready tests, which passed after the review;
final Linux/MSVC Clippy passed for that small change. Native Ready
server/whole V2 is still unproved. Windows full component gate on the final clean
archive is next; it will require all5 Ready tests by name.

## Next integration

The actual complete SDK25 prefix5 and composed native SQL5→7→abort→8 gate are now
closed; see [SQL evidence](bridge-reentry-sql-2026-11-08.md). Those peer/closing
fixtures prove SQL only, not original native authority. The old cold6 fixture
must still refuse. Historical producer stays25; do not merge its DDL into26.

Introduce a private sealed execution-origin enum for the retained V1/V2 opaque
native scopes and shared SQL ownership state; preserve static separation of
wire/authorization. Do not pass nested V1 metadata to a V1 scope constructor.
V2 transfers the SAME already-bound abort receiver/latch and worker nonce into
the owner actor, never releases/rebinds them. Bind V2 Ready/Handoff/control phase
endpoints before SQL, then use open_existing_for_reentry_admission, retaining
journal/owner/migration/failure and known COMMIT before every fallible check.
The V2 Ready producer uses actual current-owner migration results and this
versioned observer, not the historical5 increment formula.

Add explicitly typed V2 Handoff/control/abort cleanup/closing routes for every
provider phase. SQL core permits may share invariant logic only after the actual
V2 peer/scope has been verified, never after deserializing a saved row. Preserve
unknown-COMMIT/Start/report observation and exact writer/lease retirement; no SQL
under old SDK25 after migration. Actual SQL-closing receipts update the keeper's
in-memory current owner while historical selection5 stays immutable. No-SQL
closing keeps the last genuine SQL owner or original parent if no SQL existed.
Only after the full retained V2 owner loop is safe add its internal CLI entry,
then selective SDK25 client support and real mixed native U2–U4 verification.
Keep discovery/install disabled until their actual complete route is proved.
