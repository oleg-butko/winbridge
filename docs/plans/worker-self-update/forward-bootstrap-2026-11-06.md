# Original session → forward bootstrap: SDK25 client

2026-11-06/.205, worktree `winbridge-sdk25-205`, genuine updater SDK25.
Source for preparation/consuming launch is connected; actual mixed-SDK execution
is still pending. `futureSchemaBridgeContract=None`; public install off.

## Original scope and files

`Worker::prepare_next_update_bridge` captures the same opaque
`OriginalUpdaterSession`; the consuming entry accepts that original object only.
Sealed Active/loaded worker/config/installation/request and the existing launch
slot remain owned by it. No updater journal open/inspect/accept, future Root or
saved SupervisorRecord participates in these entries.

`ForwardUpdater::from_managed_build` queries the actual pinned requested clean
image/descriptor/support. It requires bridge1, a non-downgrading SDK and accepted
build flavor. Marker-negative/unsupported image gets no guessed internal flag;
legacy `FreshUpdater` retains its exact same-schema guard. Current executables
advertise no bridge1, so they cannot yet produce a positive ForwardUpdater.

Preparation binds both original config file identities/hashes, intrinsic runtime
and installation scope, verifies the loaded baseline source, and creates only
`update-bridge/<session>/supervisor/{winbridge-update.exe,stdout.log,stderr.log}`.
Create-new staging never replaces the installed updater or an earlier attempt.
Full original process/image/content checks run at preparation boundaries; every
copy chunk checks original mode/runtime/domain/config state. The chunk fence
does not rehash four installed EXEs per64KiB. Existing full checks are preserved.
Worker Store/runtime/domain mutexes are not held across copying or IPC callbacks.

## Original keeper and one Start

Discovery supplies the original keeper selection from live custody. Bridge Probe
returns predecessor identity from that keeper's retained original process handle,
without SQL. This is data, not exit proof: Start still checks the same held
predecessor has exited. Fresh SDK26 must later capture its own incoming original
keeper handle before that keeper retires; legacy SQL-based predecessor capture
cannot substitute for the new path.

The write-once `UpdaterBridgeBootstrap1` input carries original request/source,
worker/keeper/owner pins, old/new SDK, exact image/config evidence and one original
20s deadline. It contains no future Root, SQLite layout or caller argv/paths.
Worker-control endpoint is checked against the actual generation. Only token SHA
is written; private token remains in the original object/fixed internal launch.

`WorkerUpdateBridge` retains files/capture before each borrowed async call. A
cancelled discovery/probe/bind cannot create a fresh capture automatically. Start
is marked attempted before sending; lost reply permits only Observe on that same
attempt. Responses must preserve ticket/hash/deadline/process and monotonic phase.
Created PID is pinned and checked outside both original Jobs. Premature keeper
ReadyConfirmed is refused; no flat Ready/Handoff grant is implemented yet.
Capture6s and startup20s remain unrenewed; full checks are repeated immediately
before Start. Readonly capability observation itself grants nothing.

## Verification and remaining work

Eight portable tests passed: real file copying/pinning, unchanged invalid future
SQLite sentinel, scope/source/config/domain/schema refusals before staging,
write-once binding/failed copy fence/no overwrite,16 invalid envelopes, extra
Root/argv/path rejection, lost reply/no Start replay and foreign/premature Ready
rejection before physical query. Worker/build/keeper metadata in these fixtures
is synthetic; they prove neither actual Active session nor managed image query.
Linux/MSVC updater all-target Clippy/-D warnings and strict generated TypeScript
passed. Windows-specific replacement/write sharing has a separate native test;
its execution is still pending. Local updater-dev result follows below.

Next: native SDK25 file/negative checks; then merge the stable client into SDK26.
Implement fresh CLI with actual original-worker authorization **before** migration/
SQL admission. A guessed parent/PID or saved bootstrap file must not authorize it:
the original worker first pins the keeper-created process, then authenticates the
same live attempt. Flat Ready/Handoff, current-owner/action-phase control interlock
and durable abort cleanup remain mandatory before advertising bridge1. SDK25 must
keep refusing future SQLite; only fresh SDK26 may migrate/admit its root.

Local final checks: updater-dev438 updater/32 control/4 startup/2 CLI (7 ignored),
report `.winbridge/updater-dev/local-20261106-062805-af247ec9/report.json`.
Full1164 passed/17 ignored/138 groups/contracts/typecheck/UI, report
`.winbridge/updater-dev/local-20261106-063551-1bf72b39/report.json`; free
22,843,985,920→22,792,540,160 bytes. Per-chunk fence loss test preserves partial
create-new staging and never creates ticket/SQL. Windows temp fixtures drop config
pins before their TempDir so cleanup is not blocked by retained read handles.
Final namespace qualification/MSVC and generation endpoint checks are compiled;
clean-source Windows full remains a separate next result.

Before migration, fresh must prove that its exact process is the original
keeper's retained created child, not merely a process claiming that parent PID.
A flat attestation from the original keeper launch slot plus current original
worker-session authorization must be connected in the next protocol/receiver
step. Neither saved bootstrap JSON nor parent-PID matching is sufficient.
Do not advertise bridge1 while those source/admission/control paths are absent.
