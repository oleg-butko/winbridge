# Original keeper creation attestation

2026-11-06/.205, genuine SDK25 branch `winbridge-sdk25-205`.
This step adds live creation observation before future updater SQL. It does not
implement fresh admission, original worker authorization, Ready/Handoff or a
mixed-SDK workflow. `futureSchemaBridgeContract=None`; public install remains off.

## Original live authority

`KeeperCreation1` is a separate strict readonly envelope, preserving the frozen
legacy probe/discovery/launch contracts. Probe accepts only the actual original
worker in the retained keeper custody. Attest accepts only the actual IPC peer
matching the original `Actor.child`, bridge slot and original ticket. An unknown
creation, missing child, legacy slot, different input/token digest or process is
refused. No new launch slot, PID-only reconstruction or SQL lookup is introduced.
The real original child is pinned live and checked outside both original Jobs.

Fresh `OriginalKeeperCreation` has no Clone/serde/public constructor. The receiver
checks its actual process and fixed helper path, compiled updater descriptor/SDK,
original input and current image/config file pins, original live worker/keeper
identities and Jobs. IPC targets the original keeper PID. The original wall-clock
and monotonic startup deadline is retained, never renewed. The resulting object
and its serialized observation grant neither SQL admission nor Handoff.

The original worker client probes this capability before writing input or sending
Start, so a keeper without this contract cannot create a fresh unsupported attempt.
Current original-worker authorization is still required **before** SDK26 migration;
this source must not advertise future bridge1 without that next step.

## Verification

Pure creation tests reject changed scope/correlation/slot/process/phase and strict
wire extras/duplicates. Nine bootstrap bridge tests include fresh recipient
checks for eleven changed attestation fields. Python reader fixtures check exact
selector/peer identities, all five replies, original 20s deadline, cleanup and
scope claims, including 30 negative evidence mutations. These are synthetic data
regressions, not native Windows proof.

Explicit native profile:

```bash
python3 scripts/run-update-keeper-creation-native.py \
  --source-archive /mnt/hgfs/shared/WinBridge/sources/ARCHIVE.zip \
  --controller-config /home/user1/winbridge/.winbridge/controller-snapshot.local.json
```

The ignored fixture uses actual Windows named-pipe peer IDs and actual retained
created child/Jobs. Actual old worker may probe but cannot attest; keeper itself
and an unrecorded sibling created by the same parent outside both Jobs are refused.
Only the retained created process receives exact evidence and constructs the real
opaque fresh-side object. A future SQLite sentinel must remain byte-identical;
no owner lock is created. All actual children/Jobs must have known exits before
success. Fixture files and ownership traces are preserved for failures.

Role and original Start history are **synthetic**: the fixture constructs its
private test Actor with the actual child. It does not execute production bridge
Start, worker Active authorization, fresh SDK26 migration or update workflow.
It opens no network/window and applies no installed runtime. Readonly verifier
rereads verified files and checks unchanged installed worker/context.
Native execution and full protocol checks are pending at this source checkpoint.

Full local checks passed: 1168 tests/17 ignored/138 groups,
contracts/typecheck/UI; Linux and MSVC updater all-target Clippy/-D warnings passed.
Report `.winbridge/updater-dev/local-20261106-102012-94ab3958/report.json`; Debian free
22,672,113,664→22,769,799,168 bytes. Reader158 tests/35 files,
profile3 and daily-selector6 tests passed. Native execution remains pending.

## First native attempt and owned cleanup observation

Source0cfbb1b task `0d99b5d3-d610-422d-9fee-84ca4a429c54`, run
`20261106-152640-7a6955b8` failed after the real receiver/peer assertions at an
immediate Job-empty assertion following known worker exit0. This is not a passed
native proof. Source fixture now polls the same original Jobs within the existing
cleanup deadline; the original startup20s and all custody guards remain intact.
Initial suspended domain-holder identity is also traced before preparation.

Before any retry, readonly task `ea44ca93-de31-40c9-87df-f134063af3c3` checked this
exact attempt: keeper9204/worker14516/created19196/rogue5128 no longer present,
both original named Jobs absent, no Cargo test processes. Fixture files preserved,
no cleanup/runtime mutation performed; Windows free60,851,740,672 bytes.
Saved context/output under main `.winbridge/bridge-admission-205/creation-owned-observation-1`.
New source must get a separate native attempt; old failed evidence stays failed.
