# V2 actual creator binding

2026-11-07/.204. Partial implementation; complete reentry remains unavailable.
Public install stays off, future bridge=None and query2 reentry=null.
[Overall reentry requirements](bridge-reentry-2026-11-07.md).

## New boundary

The strict V2 wrapper contains historical V1 bootstrap metadata plus the exact
previous closing binding/hash. There is no caller-supplied current-owner field.
A separate `keeperBridgeReentryCreationVersion=2` namespace attests the actual
retained V2 child. Original worker, keeper, sibling, wrong slot/input/token,
changed correlation and V1 responses cannot substitute for that child.

Keeper evidence includes the immutable historical parent and its retained
current-owner lineage separately. Parent5/schema25 remains historical;
closed7/schema26 is expected current state, not permission to acquire owner8.
No-SQL may keep parent5 without a SQL receipt or preserve the last genuine SQL7
receipt. It cannot invent a different owner or replace a SQL receipt with a
no-SQL report. Current metadata also cannot describe the new living child as
an already closed SQL owner. The fresh SQL fence is still required.

`OriginalKeeperReentryCreation` is opaque, cannot be deserialized/cloned and is
constructed only after actual keeper IPC with retained process/file pins.
Data validators return DTOs only. They do not invoke a V1 authority constructor.
The nested V1 fields retain their original meanings and strict V1 decoders are
unchanged. The new namespace is not a public install/provider operation.

V1 and V2 share only a private physical pin implementation. It validates fixed
helper/runtime/config/image paths, single links, actual worker/keeper/self Job
membership, the original wall/monotonic deadline and immutable files. Bootstrap
bytes are now bounded-read and parsed from the SAME pinned file handle, with
length/hash verification. Sharing these read/process pins does not share creator
authority. Each version still needs its own actual keeper response.

## Checks so far

Four fresh-data and three keeper-data tests were added; all14 reentry-selected
tests passed including the prior7. These use synthetic metadata and do not prove
a native V2 launch, worker authorization, SQL acquisition or mixed workflow.
Full local1272/18 ignored/138 groups/schema26/contracts/TypeScript/UI and Linux/MSVC workspace all-target Clippy passed. After source
freeze, rerun the actual V1 CLI closing regression because physical pins changed,
then explicit full Windows on that same source. Evidence directory:
`.winbridge/bridge-reentry-creator-204-2026-11-07/`.

## Closed prerequisite gate

Previous keeper source5833ad8 passed full Windows task
38085a95-3383-4aca-8feb-8518065ce5a4/run20261108-033646-352062fe:
534 updater/27 ignored,34 control/7 ignored,6 worker-abort,4 startup,5 CLI
(**583 tests**). Independent21 files twice/16 selector negatives checked all7
new keeper/discovery and both query2 CLI tests by name. Report SHA256
bc2f5433fc446df8ae11bc5e9932c19827893a33ce2cc6c60a4fb0350a63c0a8.
Total726.711s: updater346.006s/control208.975s/workspace49.650s/desktop44.199s.
Installed source48/gen47d2d8e3 freshly unchanged/connected/idle0/errors=null;
no windows, ordinary worker/controller left running. This result does not certify
the new creator/pin-refactor source.

## Continue toward the whole workflow

Transfer the SAME old-worker registration/config/Active custody into the next
original request while retaining its closed predecessor. Connect versioned
worker authorization and bind the V2 abort receiver before authorization/SQL.
Use the actual creator's current-owner basis for the one-lease SQL preflight,
then versioned Ready/Handoff/control/abort/closing. Frozen V1 DTOs may carry data
inside an explicit V2 wrapper, but V2 validators must check the complete outer
origin/lineage and must never turn them into V1 authority. A private typed origin
variant can share core execution after each version's own native authorization;
it must not expose a caller-selectable owner override.

The preflight must validate historical parent5 AND exact closed current owner7,
root/abort receipts and physical DB identity before backup/migration; a same-schema
next claim is8. Preserve cold6/parent5 rejection and one retained lease through
unknown outcomes. SDK25 never opens the future updater DB.

Handle both known-clean pre-coordinator rejection and created-child failure
before ordinary creator authorization. Unknown work must retain its same slot;
known no-SQL cleanup needs its own original-peer closing handshake, including
after startup expiry, without minting admission/Ready/Handoff authority. Exit1,
missing PID or a legacy may-have-created flag alone cannot prove that cleanup.
Then connect the provider/all action families/phase custody and run the genuine
SDK25→26 abort/reentry and U2–U4 gates. No blocker is presently known.


## Frozen dbb6f85 native regression passed

Source dbb6f851ff9ef41a595388d955de19b29d8b21c8, clean archive
`WinBridge/updater-dev/bridge-reentry-creator-204-2026-11-07-sources/winbridge-20261108T041425Z-dbb6f85-d4e5ef4e.zip`,
SHA25672e6b9e30a5b3556311474c32eff46c6a360065843a3a86fd8cddb9d153946fd.
Full local1272/18 ignored/138 groups/schema26/contracts/TypeScript/UI and Linux/
MSVC all-target Clippy passed on this code. Seven new pure tests/14 reentry total.

Actual V1 CLI regression task7939d6f1-ee37-40c4-b9a3-8fcf7a839d99/
run20261108-041642-ea5830ef terminal succeeded0. The shared pin implementation
preserved lost closing ACK/Observe, original worker+sibling rejection, actual
normal exit0 and input pin retirement. Independent5 files twice/28 mutations;
report SHA25643b95c204cd26848425aecc65bfe175aabcaa13fec51acbe3f5e156d805b1fb8.
Total215.834s: CLI build72.587s/native command120.716s (includes compilation).
Installed source48/gen47d2d8e3 unchanged/idle0 in the post-check; no windows,
ordinary worker/controller remain running. This is explicitly a V1 regression;
actual V2 creator authorization/entry/SQL/mixed proof is still open.

Full Windows on the SAME archive is terminal succeeded0:
task1874b55b-ccfc-4ec4-993c-b231e07538aa/run20261108-042752-ef131d7f.
590 tests:541 updater/27 ignored,34 control/7 ignored,6 worker-abort,4 startup,
5 CLI. Independent21 files twice/16 selector mutations, all7 new creator tests
required by name. Report SHA256
d654fc0d8b7d1d73300a0b908a41905e72a85c68559abfb0ca0bd2c4f466d845.
Total744.928s: updater360.704s, control210.004s, initial build48.915s,
desktop44.874s. Installed worker48/gen47d2d8e3 unchanged/connected/idle0/errors=null;
no windows. Evidence `windows-independent-audit.json` and `info-after-full.json`
in this stage's evidence directory. This closes component compatibility only;
actual V2 entry/authorization/SQL/mixed proof remains open.

## Recommended shared execution refactor

After the V2 original worker authorization is connected, share execution through
an internal typed origin variant containing either the genuine V1 authorization
object or the genuine V2 authorization object. Both may expose historical V1
metadata for immutable admission specs; only the V2 variant supplies its actual
keeper-confirmed current-owner basis. Do not rewrite historical parent/schema to
appease V1 epoch formulas. Keep explicit V2 outer frames and validators; frozen
V1 DTOs inside them remain data, with V1 authority constructors unavailable.
This lets the provider/action-family drivers share real execution without
copying or weakening V1 checks. The same-slot worker context transfer and real
one-lease current-owner SQL fence precede any V2 action dispatch.
