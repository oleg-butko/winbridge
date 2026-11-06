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

## Native origin observation passed

Clean source `60ddea5865975104e7e6755a61bcf5c38a6d1a55`, archive
`winbridge-20261106T153137Z-60ddea5-afeaa233.zip`, SHA
`1177274944e055ad63982bf12ef068d9ddab5ddbf28aa266a0d414c7337f70da`.
Task `7f711a69-ff9b-4019-b115-930e7b53ef0e`, run
`20261106-153158-16377084` succeeded0. One exact ignored Windows origin fixture
passed; the real opaque receiver object was constructed before any updater SQL,
five actual IPC replies were checked, and all retained children/Jobs had known
exit/empty observations. The same-parent unrecorded sibling was rejected.

Independent readonly audit passed30 negative mutations and verified3 files twice;
installed worker/source/context unchanged. Report SHA
`e44b2320de644bd01a5b6033e364aa30a399e4d8255dc50920e9a211b7c46b99`,
proof SHA `890998a5e2bc32c3f7c43f357ccfaa6aa94d5d51685ecc542332c1e361a61f82`.
Windows free60,769,710,080→60,741,009,408 bytes. Normal source48/gen47d2d8e3
remains connected/idle0/errors=null; no test windows/listeners/runtime applied.
Context `.winbridge/update-preparation/keeper-creation-20261106-153158-16377084`;
log main `.winbridge/bridge-admission-205/sdk25-creation-native-drain.log`.
Synthetic role/Start metadata scope remains explicit; production bridge Start,
actual current worker authorization, fresh SDK26 admission and mixed workflow
are still unproved. This result does not advertise future bridge1.

Mandatory full Windows protocol check on the same clean60ddea5 snapshot is now
running. Saved context `.winbridge/updater-dev/20261106-153359-4a08c9e9/accepted-run-info.json`;
continue that same task, never submit a second full run on unknown outcome.

## Full Windows protocol gate passed (SDK25)

Task `9dfa39ef-01b2-4e5c-b2cb-4d5e4280685f`, run
`20261106-153359-4a08c9e9` succeeded0, same clean60ddea5 archive/SDK25/full.
448 updater/21 ignored,33 worker control/7 ignored,4 startup/2 actual CLI tests
passed. All four new portable creation/receiver tests ran exactly once. Four
clean worker/updater/fixture/desktop query identities and desktop build passed;
warm workspace/desktop each rebuilt0. Timings ms: build48013/warm1401,
updater310990/control199448/startup18960/link1027/CLI13094,
desktop44179/warm2124. Windows free60,662,710,272→60,402,274,304 bytes.

Independent audit verified19 files twice and four replaced/missing/duplicate/
ignored/failure coverage mutations (four negative selector cases); report SHA
`7966c1aabe6a1f0611dcd7c29dc5facdfaa1d682524b460a518169d265f0498c`.
Audit main `.winbridge/bridge-admission-205/sdk25-creation-full-independent.json`;
log `.winbridge/bridge-admission-205/sdk25-creation-native-full.log`.
Normal worker source48/gen47d2d8e3 remained connected/idle0/errors=null; no windows
or network listeners remain and no runtime was installed. Only normal worker and
controller8403/.205:1143 remain required. This closes SDK25 protocol/file/model
checks together with the separate actual creation-origin fixture; production
Start/current worker authorization/SDK26 migration/Handoff/mixed workflow remain
open. The merged SDK26 source requires its own source-bound checks.

## SDK26 integration checkpoint

The main worktree now combines the SDK25 preparation/client/origin implementation
with genuine updater schema26 migration/admission. Genuine SDK25 remains a separate
branch/source for compatibility tests. Native profile conflict resolution preserves
both keeper-creation and fresh-admission plus the actual retained SDK25 reference;
all mixed selections reject before RPC. No legacy SQL/owner guard was relaxed.

Merged source full local1178/18 ignored/138 groups/contracts/typecheck/UI
and Linux/MSVC updater all-target Clippy/-D warnings passed. Reader161/36 files
and profile3 passed. Report `.winbridge/updater-dev/local-20261106-103942-45eb5ef2/report.json`;
Debian free22,765,654,016→22,749,384,704 bytes. This is
local source26 proof; SDK25 native evidence above does not substitute for a native
source26 check. Source26 native origin/full checks remain pending.
Actual current original-worker authorization and exact old parent/owner preflight
before migration, then CLI/Ready/Handoff/control/abort/mixed-SDK remain open.

## Merged SDK26 native origin passed

Clean source799c95a5ffc53440f2c94456d280564e2aab60de, archive
`winbridge-20261106T154717Z-799c95a-2dba588c.zip`, SHA
`1beac41d6b75182c2d7ac8d84579801d5103edb459bc433a5e32df1dd17b8a2e`.
Task9a8b6247/run20261106-154735-e2826319 succeeded0 on real SDK26.
Origin fixture/known owned exits/Jobs,30 negative audits/3 files twice passed;
report548327f950bc85ce17351bc31250bc3fba3fcb7fc6c9a0efa985d48bc538ab73,
proof4320d31d803060f98c7bf90149b95f73e930f4f6dec1d31254c86cf85675786f.
Windows free60,325,261,312→60,376,248,320 bytes; installed worker unchanged.
Original role/Start metadata remains synthetic, production/mixed proof still false.

Full SDK26 Windows task `bb11c98a-17db-496c-94a8-4ff218943126`, run
`20261106-155003-522b6285` is running on the same frozen799c95a snapshot.
Saved `.winbridge/updater-dev/20261106-155003-522b6285/accepted-run-info.json`;
observe this task on interruption, never submit another full run blindly.

## Full merged SDK26 Windows gate passed

Taskbb11c98a/run20261106-155003-522b6285 succeeded0 on clean799c95a,
explicit full/real worker19/updater26.458 updater/22 ignored,33 control/7 ignored,
4 startup/2 CLI tests passed. All four new creation/receiver tests ran once.
Four clean worker/updater/fixture/desktop query identities and desktop build passed;
warm workspace/desktop rebuilt0. Timings ms: build50484/warm3806,
updater327040/control218987/startup21654/link1214/CLI13061,
desktop22438/warm2091. Windows free60,296,863,744→60,477,853,696 bytes.

Independent report reader verified19 files twice and four negative exact-selector
mutations; report SHA
`ebe9cf4774b9bafadb16ed40cca09bc942ba83f93ccb6f707c78ad963b111a1c`.
Audit `.winbridge/bridge-admission-205/sdk26-creation-full-independent.json`;
log `.winbridge/bridge-admission-205/sdk26-creation-native-full.log`.
After info saved at `sdk26-creation-full-info-after.json` in that log directory:
source48/gen47d2d8e3, connected/idle0/errors=null, controller8403 remains running.
No active Windows tasks, test windows/listeners or installed runtime changes.
SDK25 and SDK26 source-bound component/origin checks are closed; production Start,
current original-worker authorization, exact old owner/parent preflight before
migration, Ready/Handoff/control/abort and actual mixed workflow remain open.
No future bridge1/public install is advertised. Broader updater goal remains active.
