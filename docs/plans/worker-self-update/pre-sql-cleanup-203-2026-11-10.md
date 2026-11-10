# V2 child cleanup before SQL: additive contract checkpoint, .203

Branch `feat/update-pre-sql-cleanup-203`, worktree
`/home/user1/winbridge-pre-sql-203`, based on main26/7a1f2ee. This is experimental
source; native execution and support discovery are NOT enabled. Do not merge
the separate SDK25 fixture foundation into this branch/main26.

## Why this next boundary is separate

Original no-SQL V1 → actual V2 SQL25→26/owner5→7 passed on taskb2d3b220, with
193 files twice/38 mutations/four retired Jobs/installed worker unchanged.
Next admitted V1 owner7 → SAME V2 owner8 is currently running elsewhere:
taskc803794e-495f-44b8-99d7-4fcec0e8c009/run20261110-182414-6cb2d99f,
SDK25 worktree winbridge-admitted-203, runner47839/aux47840:1144.
Primary13783:1143/installed15084/source48/gen47 remain. No desktop/windows.
Main handoff and `admitted-native-203-2026-11-10.md` hold its exact frozen pins.

Current V2 opening cleanup requires an actual SQL attempt and retained writer/
lease/no-admission receipt. A created V2 child can fail authorization or endpoint
preparation BEFORE any SQL, with physical pins and early abort receiver retained.
It must not invent an Unchanged SQL opening receipt, treat a missing process or
exit1 as success, reopen SQL just for cleanup, or drop the original pins.

## Implemented source contract and review

Added explicit `UpdaterBridgePreSqlCleanupV2` challenge/confirmation/request/
response/command/result, strict serde, generated TypeScript, independent local
endpoint namespace and digest domain. Prepare/Observe/Confirm follow existing
cleanup semantics; listener/client state is NOT connected yet. No boolean from
the caller can request sqlAttempted=false/override ownership: this DTO has no
opening/writer/grant/SQL outcome fields. Intended eventual closing is existing
ClosingV2::NoOwnerWrite {sql_attempted:false}; no old contract changed.

Data-only validators bind actual keeper creation digest, original abort and
child stamp, target schema, and exact **current** owner from the original creator
(e.g.7, not historical keeper5). They reject ReadyConfirmed and reused correlation
IDs. Confirmation binds same worker generation/build/process, challenge/nonce
and a bounded timestamp no earlier than original preparation. Cleanup may occur
after startup expiry; validation grants no startup, SQL, Ready, Handoff or launch.
These functions only validate data and cannot construct opaque native grants.

Four new synthetic tests exercise changed owner/PID birth/schema/abort/creation/
Ready, stale worker/nonce/timestamps, cross-protocol decoding, unknown override
fields, duplicate fields and separated endpoint/digest. All34 related cleanup
unit tests pass on Debian. Windows-target updater lib/tests Clippy-D warnings
passes47.75s with update-validation/unbundled SQLite, compiling native cfg paths.
Bundled cross-check cannot find lib.exe here; no toolchain/system changes made.
Actual bundled SQLite execution remains a Windows gate, not a cross-check claim.
Rust→TS generation and strict standalone TypeScript check passed (explicit local
Node26 path; default shell has no node). Rust fmt/diff checks pass. Protocol
JSON-schema+TypeScript feature compilation is checked separately.

## Ordered continuation (same original resources throughout)

1. Finish/audit current admitted7→8 attempt first; never overlap stable slot1144.
   On reader-only failure audit same saved artifacts; otherwise preserve actual
   owned resources/partial evidence until scoped retirement is confirmed.
2. Implement retained producer/client FSM: Unprepared → Prepared → Confirmation
   issued → Confirmed; retain FIRST challenge/nonce/confirmation before every ACK.
   Lost replies use Observe on SAME object, never another Prepare/confirmation.
   Pure duplicate/changed-scope and mixed-version tests must preserve first state.
3. Bind a distinct pre-SQL cleanup receiver with the original early abort receiver
   before requesting worker authorization. Retain partial bind errors; no rebind.
   Move SAME state/listeners into OriginalReentryAdmission. Expose no public
   constructor from serialized flags: native producer must require latched abort,
   sql_attempted=false AND spec/writer/opening/owner/attempt/commit/migration/Ready
   absent. Once any SQL attempt was issued this path is permanently forbidden.
4. Add a lifetime-scoped actual creator/child/previous-closing worker view and
   opaque worker grant. SAME original worker observes its own journal/guard,
   requires no active update lease, confirms one nonce without writes and never
   opens updater SQL. Revalidate actual PID birth, config/build/generation/authority
   and pins around IPC. A copied challenge is never a worker permission.
5. After confirmation, SAME child reports NoOwnerWrite(false) directly to actual
   keeper; retain resources through unknown ACK, then use Observe. Keeper retains
   its last SQL-owner basis unchanged. Only known direct ACK + real normal0 +
   owned Job/pin retirement close the attempt. Never reuse the V1 NoSql authority
   constructor or send an OpenedWithoutAdmission closing for this case.
6. Native validation with real keeper5/current5+schema25 and keeper5/current7+
   schema26; abort before grant, after a lost grant reply but before SQL, endpoint
   preparation failure, startup expiry, dropped confirmation/closing ACK, sibling
   PID/config/worker rejection, zero SQL/old roots/tasks/output unchanged, actual
   four Jobs cleanup/archive and independent mutation audit. Use one new pinned
   helper26, stable runtime-test-204/1144; no timeouts/firewall changes.

## Explicit remaining gaps

Failure BEFORE successful keeper creator attestation still needs retained
partial creation pins/failure custody; this pre-SQL contract alone does not fix
that initial boundary. sql_attempted=true with no owner write needs a separate
actual retained opening proof; do not route it here. Committed V2 abort/Handoff,
V2→next current-owner succession, providers/all action families/full U2–U4 and
production installation/tray notifications remain. No public support advertised.

Leave installed worker and primary controller running. The independent admitted
run creates no windows; do not stop it or reuse its slot on observation timeout.
Stage review found no need to change schema26, frozen closing contracts, startup
20s/activation240s or deploy a different installed worker. New contracts cannot
be treated as native functionality until producer/worker/receiver gates pass.
