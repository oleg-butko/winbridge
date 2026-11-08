# Next original launch after known abort closure

2026-11-07/.204. Implementation in progress; **complete reentry is not implemented**.
Prerequisite: [direct keeper closing](bridge-closing-2026-11-07.md).

## Keep historical parent and current owner separate

The original selected keeper remains bound to historical owner5/schema25. A
fresh25→26 migration/admission can leave owner7/schema26 after a known abort.
Changing the historical binding to7 would forge its selected Active history;
checking the current DB against5 would incorrectly prevent all later attempts.

The same keeper must retain a live lineage with two independent facts:

1. Its immutable original selected parent, worker, Jobs and source/input pins.
2. The current database owner/schema established by a directly reported closing
   receipt followed by exit0 of that same retained created child.

Only a live keeper operation can advance the lineage. Deserializing a closing
report, finding an unlocked file, querying a PID or reading SQLite cannot do it.
The old SDK25 worker/keeper never opens schema26 SQLite.

For a no-SQL closing, preserve the previous known database-owner fact. Before
the first SQL attempt this is the original parent5/schema25; after a known
owner7 closure it remains7/schema26. Never derive current owner from the latest
no-SQL child, and never discard an earlier genuine closing witness.

## Explicit versioned extension

Keep V1 launch/bootstrap/creation/Ready/Handoff/abort/closing meanings and strict
decoders unchanged. The reentry protocol needs its own discriminator and must
bind the new original ticket to the exact retained previous closing digest.
Do not add optional owner overrides to frozen V1 inputs. A new startup window
belongs only to a newly authorized launch after known closure; observing the
old launch must never renew its window.

The extension must cover the whole binding chain, including new child
attestation, worker authorization, Ready/Handoff and the next abort/closing.
Otherwise the existing parent+1/parent+2 ownership calculations would falsely
describe the next actual owner8 as7. Data-only nested V1 metadata is acceptable
only if a separate V2 validator checks the complete outer ticket/lineage; it
must not be passed to the V1 authority constructors as a substitute proof.

## One atomic actor transition before creation

Validate actual original worker peer and custody, the previous original child
handle/normal exit, exact closing digest, new distinct correlation/input pins
and new startup deadline. Archive the retired correlation **before** replacing
the slot or issuing OS creation. Keep retired correlations so late retries can
observe their own outcome without creating a process. Refuse a second new
ticket if the first creation is uncertain.

Reset old successor-confirmed state before clearing closing memory or creating
the new child: otherwise a previous Ready could retire the keeper during the
new launch. Preserve the max-two-keeper invariant and the original selected
custody. A child process handle from a newly looked-up PID cannot replace the
original retained one. Actor mutation must survive lost Start/closing returns;
the caller retains the same attempt and issues only its matching observation.

## Fresh SQL fence

The old-worker driver also needs an explicit ownership transfer. Its
`OriginalUpdaterSession` owns `RegistrationLease`; recapturing a second session
while retaining the closed attempt correctly fails the occupied launch slot.
After known original closing and revalidation of the restored original Active
guard, consume the old driver and move its SAME registration/config/Active pins
into the new original request context. Keep the retired attempt and correlation
as history. Do not drop/reacquire the registration or briefly expose an empty
slot while creating the new context. The new authorization uses a new private
correlation, but does not reconstruct original custody from saved metadata or
read future SQLite. This transfer is not implemented by the keeper ledger alone.

The new fresh child must obtain the original keeper's actual attestation for
this exact new ticket and live lineage, plus original worker authorization.
Under its one OS lease, validate the immutable historical selected parent AND
the current owner/schema separately before backup/migration. Verify that the
exact abort/root receipts from the current SQL-owner closing still match the
database, including terminal root and stopped/absent supervisor. Recheck file
identity/installation/scope and the same original authorization at existing
migration/acquisition checkpoints.

A same-schema26→26 acquisition after owner7 yields owner8. Cold owner6 with
selected parent5 remains rejected before backup or owner acquisition. A foreign
owner, changed receipt/root, unknown migration/COMMIT/cleanup or no live lineage
must retain the same failure resources and cannot acquire a replacement lease.

## Required proof

Pure actor tests: V1 unchanged; retired replay; unknown creation; duplicate or
changed reentry; foreign peer; no-SQL lineage preservation; old Ready reset.
Real SQLite/OS-lock tests: parent5/current7→new8, cold6 rejection, changed receipt,
schema/installation/file replacement, active root, lost migration/owner COMMIT,
no backup before the exact owner fence, same lease retained on every failure.
Native mixed gate: genuine SDK25 keeper/client, actual schema26 CLI, complete
first SQL abort/normal exit, then a new original request and real second
admission. The existing synthetic no-SQL closing gate cannot substitute for it.

This is still only part of the updater: production provider, all action families
and phase custody, commit/release and U2–U4 remain required. Keep future capability
None and public install off until their respective complete gates pass.


## Keeper transition implemented in progress

The separate `keeperBridgeReentryVersion=2` Start/Observe namespace has a new
canonical ticket hash domain. Its ticket binds the exact previous closing
correlation and report hash. The keeper derives current owner metadata from its
retained original report and child handle, never from a caller's owner override
or updater SQL. It keeps retired correlations and child handles, resets old Ready
before reserve/create and retains uncertain creation as the same slot. No-SQL
retains the last SQL-owner receipt. V1 namespaces and their budget rules remain.

A separate marker-bound `--bridge-reentry-support` query2 leaves frozen bootstrap
query1 unchanged. It currently reports `reentryContract:null`: fresh V2 entry,
authorization, SQL fence, Ready/Handoff/abort/closing are not yet connected. The
new keeper checks actual image support and refuses unsupported/downgrade images
before coordinator creation. Public install and future capability stay off.

Seven pure keeper/discovery tests passed: owner lineage, preserved no-SQL history,
retired replay, unknown creation, old Ready reset, changed closure, expired next
window, strict DTOs and marker absence. The epoch7→8 result in those tests is
synthetic metadata, **not** a real SQL owner acquisition or native V2 launch.
Actual CLI query tests passed (5 CLI tests total). Linux/MSVC workspace all-target Clippy and full local1265/18 ignored/138 groups/schema26/contracts/TypeScript/UI passed. New Windows execution is pending. Evidence:
`.winbridge/bridge-reentry-204-2026-11-07/`. The previously closed main8d566c2 and
SDK25 code63d927e gates do not certify this new source.


## Frozen5833ad8 Windows contexts

Code5833ad810165a3a17de3aa984f89347bd055450c; all local checks above passed.
SDK25 closing history54ef5da was merged with main preserving its schema26/V2
superset; only SDK25 evidence documentation was copied, no SDK25 schema downgrade.
Clean source archive:
`WinBridge/updater-dev/bridge-reentry-204-2026-11-07-sources/winbridge-20261108T033101Z-5833ad8-6d9a6a50.zip`,
SHA25684c9e496b9cd8a27b3e39b4842e79a552cd7621812f97ecc54fdb96d27873b06.

The V1 actual-CLI closing regression is accepted as task
f34bec44-2d08-4aa9-8f78-0bc4a459300d/run20261108-033154-8510e158. It is running;
observe SAME `.winbridge/update-preparation/bridge-closing-20261108-033154-8510e158/run-info.json`,
not a fresh submission. It proves only the existing original no-SQL closing
prefix, not actual V2 creation/SQL. After known owned cleanup, run explicit full
Windows on the same archive for the new actual query2 CLI and backend tests.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors=null before this run;
16.84GiB Debian/54.48GiB Windows free, no windows or network listeners.
