# V2 original launch client, worker authorization and startup abort

2026-11-08/.204. Partial implementation. No public install/provider enablement;
query2 reentry=null and future bridge=None. No actual V2 CLI entry/SQL claim yet.

## Native client and original worker

`ReentryLaunchAttempt` retains the new files, ticket, monotonic deadline and child
handle. Every operation requires the original V1 closing witness, its retained
keeper/worker custody, and the original worker checkpoint. Its explicit V2
Start is latched before any await; after an unknown result only Observe of the
same ticket is allowed. The first valid Created metadata is stored before a
fallible physical pin check, so later Observe cannot substitute another PID.
The native pin must match the whole process identity and be outside both Jobs.
Responses must keep the exact previous closure/current owner/schema/budget.
Ready is refused here until its distinct V2 operation is implemented.

`WorkerReentrySession` binds a V2-only authorization listener before writing
input/starting the child and retains failed/partial binding. Only its actual held
Created peer can send a frame; peer rejection precedes waiting for the frame.
The original Active/config/registration and closing witness are rechecked before
reserving the grant. The exact request/evidence is reserved before ACK; lost ACK
can only refresh the same nonce/child/input/current-owner lineage. V1 and V2 use
one private immutable correlation helper instantiated with distinct wire types;
there is no conversion between authority objects and no future updater DB read.

## Actual fresh scope and abort

The opaque `OriginalKeeperReentryCreation` can synchronously create a fresh V2
worker authorization attempt. It owns the actual original process/file/keeper
pins and a new immutable nonce; no deserialized DTO can construct it. The V2 abort
listener is bound BEFORE outgoing authorization. A failed post-bind check retains
the same listener and original scope in the failure object. Taking that original
scope allows abort observation; it cannot retry preparation or mint a new nonce.

Every refresh invalidates the locally usable observation before its first await,
uses the remaining original wall/monotonic startup budget and the same pending
RPC future. Invalid abort frames do not restart the RPC. A valid original-worker
abort is latched before ACK and interrupts authorization before SQL. The listener
can later observe that same pending abort, including after startup expiry, using
retained physical pins and the actual original peer. This does not renew startup
or grant admission/cleanup authority. Worker-side abort Request is also latched
before await and permits only Observe after an unknown ACK; further Start or
authorization is forbidden after the abort was issued.

Explicit V2 abort outer frames carry the exact original creator digest and a
frozen inner V1 abort payload as data. Outer version/origin validation always
precedes the private shared intent latch; no V1 authority constructor is used.
Debug formatting keeps the nested raw token redacted. The startup receiver accepts
only Request/Observe. SQL cleanup/challenges/closing remain separate open work.

## Current checks and limits

Five new pure tests cover lost Start/ACK, first PID retention after native pin
failure, correlation/owner/budget/version changes, strict V1/V2 wire rejection,
write-once ticket bytes, expired startup versus abort intent, worker response
changes and same pending abort. All21 selected reentry tests passed. Existing
worker immutable-grant test now exercises both distinct V1/V2 instantiations.
These tests use synthetic DTOs and do not prove actual native V2 original-Active
worker authorization, SQL acquisition, abort cleanup or a mixed workflow.
Full local1281 tests/18 ignored/138 groups/schema26/contracts/TypeScript/UI,
formatting/scaffold and final Linux/MSVC all-target Clippy passed. Recorded in
`.winbridge/bridge-reentry-authorization-204-2026-11-08/`.

The previous a8abbe6 source passed full Windows594 tests/21 files twice/16 selector
mutations, with installed worker unchanged; see [session gate](bridge-reentry-session-2026-11-08.md).
This old-source result is not proof for the new authorization code.

## Continue to the whole updater

Introduce a private typed execution origin containing the genuine V1 or V2 native
authorization. Move the SAME V2 abort receiver/latch, original creator pins and
worker nonce into admission before any await; never reconstruct a new listener
or grant from saved evidence. Retain an immutable Created receipt for V2 origin
hashing when later Ready changes the live keeper status. Only genuine V2 origin
may provide the actual keeper's current-owner basis; historical5/schema25 stays
immutable. Under one OS lease, fence current7/schema26 plus exact abort/root/
supervisor receipts before any backup/migration, and acquire8 on same-schema
reentry. Cold6/parent5 and unknown COMMIT/owner outcomes remain refused.

Then connect V2 entry/Ready/Handoff/control/SQL abort/closing and every provider
phase with original custody. A created child that fails before ordinary creator
attestation still needs its own late no-SQL abort-only original-peer handshake;
this new scope only covers children whose actual attestation already succeeded.
Known-clean pre-coordinator rejection and arbitrary later V2 closing witnesses
also remain required. Selectively port only frozen client/keeper contracts to the
genuine SDK25 source and run actual SDK25→26/U2–U4 gates. Keep all enablement off
until the whole required chain is proved. No external blocker is known.

## Frozen source and live Windows context

Code e6ce82e4aa6fac3e59cdd9e0dfbc871c412c7ec2 is pushed in main.
Clean archive `WinBridge/updater-dev/bridge-reentry-authorization-204-2026-11-08-sources/winbridge-20261108T101337Z-e6ce82e-9355218a.zip`,
SHA256 0d6e07670c2a85a1c3c3116e45197cca17c80290753bb08516b232331ef8f531.
Full local1281/18 ignored/138 groups: build27.134s, tests310.090s,
contracts0.759s, TypeScript6.348s, UI1.572s. The source-bound local audit also
requires every new test and the V1/V2 grant-reservation test by name. Final
Linux/MSVC all-target Clippy and formatting/scaffold passed. Before Windows:
Debian17.63GB/Windows56.87GB free; installed source48/gen47d2d8e3 healthy/idle0.

Full Windows on the SAME archive is terminal succeeded0 as
6884721e-2407-49cd-b1ec-515135b15cfa/run20261108-101425-8855b518.
Observe SAME `.winbridge/updater-dev/20261108-101425-8855b518/accepted-run-info.json`;
no resubmit after an unknown observer result. Retained log `windows-full.log`.
After terminal success, use the stage's retained `audit-windows-full.py --meta ...
--archive ... --output ...`. It requires all5 added tests and the shared V1/V2
nonce reservation by name, plus prior SQL/closing/creator checks, all8 own-worker
abort tests and exact original full selectors. No weakening of ownership guards.
The source's component gate passed599 tests:548 updater/27 ignored,34 control/7
ignored,8 own-worker abort,4 startup,5 CLI. Independent21 files twice/16 negative
selector mutations, all5 new tests and V1/V2 nonce reservation required by name.
Report SHA256662cd6e2f1c6fa2cdeefb707063519f1d193f6cf39a51da8390471fc39f0363f.
Total954.471s; build96.248s/updater464.111s/control220.774s/desktop65.863s.
Installed source48/gen47d2d8e3 freshly unchanged/connected/idle0/errors=null;
`windows-independent-audit.json` and `info-after-full.json` retain the evidence.
Actual V2 native original-Active/SQL/mixed proof remains open. No test windows/network listeners;
ordinary installed worker/controller remain running.
