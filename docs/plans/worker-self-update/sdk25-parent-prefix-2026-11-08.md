# Genuine SDK25 prefixes before diagnostic owner claims

2026-11-08/.204. Validation-only change on feat/sdk25-parent-prefix-204.
Updater schema25 and worker19 are unchanged. Do not merge the old SDK/runtime
into main26; the branch produces real historical fixtures.

Main33 now sets WINBRIDGE_PARENT_PREFIX_EXPORT_V1=1 for its own test process,
restoring the original process environment afterwards. Other modes do not
capture snapshots. After the actual coordinator retired its writer/authority,
while original keeper/worker/Job remains live, activation_keeper captures each
complete prefix BEFORE the existing diagnostic owner claim. The original
owner.lock is held exclusively only for this consistent copy, with no
acquire_owner call. SQLite opens the local source read-only and VACUUM INTO
creates a new standalone destination under parent-prefix-<original-launch>.
Full history/schema/selection/owner are checked on source and copy, source main
DB bytes and physical identity are checked unchanged, and the copy lease drops
before the unchanged diagnostic claim. Sidecar bytes are not claimed unchanged.
This data never restores live custody, and cold owner6 remains a refusal case.

Public evidence adds snapshot.json and updates.sqlite for both original launches
(owner2 and owner5), bounded to8/64MiB. Export derives paths from the owned case
root and refuses missing/extra prefixes or overwrite. The report reader requires
all four files, actual clean producer pin, schema25, original owner/selection,
matching hashes and SQLite integrity. It deserializes only verified closed copy
bytes into an in-memory DB, never opens shared/runtime SQLite. Full graph
validation is performed by the genuine native SDK25 producer. Synthetic Python
fixtures exercise corruption/refusal; they do not establish native provenance.
The Main33 negative report audit increases102→106 for four missing artifacts.
PowerShell metadata tests cover all57 exports, missing snapshot and extra prefix;
they run before the real-set build as main33-parent-prefix-metadata.

Local: prefix3/history4/full reader11/wiring3/runner11/profile3/pipeline4/queue6/
sentinel7 tests passed. Linux and MSVC targeted Clippy for update_shutdown passed;
MSVC checks omit bundled-sqlite on Debian (actual Windows uses bundled). Formatting
passed. No genuine new native snapshot has been certified yet. Run explicit full
Main33 with this producer and distinct genuine SDK25 B/C archives, preserving
actual stable .204 slot, lease/network/Job guards. Leave installed worker running;
desktop is unnecessary, no GUI windows expected. Existing Main33 runtime replacement
is isolated, never installs into ordinary runtime. New EXE hash/port must establish
actual connection; do not change firewall rules or extend updater startup budgets.

After verified native export, use complete owner5 prefix in explicit modern26
SQL component checks for migration/admission/abort/reentry5→7→8. Closed snapshot
success does not prove an original live peer, V2 workflow or public installation.

## Native gate passed

Actual producer72d78c560f4bb9fb6f86437d154765f72e68817b; clean archive
winbridge-20261108T113612Z-72d78c5-2617c346.zip,
SHA c875cbd9fcd13bf75e99240b3809bf75579e569e31019fe674c2b01ffcc682ce.
Full Main33 task998f9717-8b49-4755-8c2d-704777eec319/run20261108-113653-9c69116d
PASSED: original keeper/worker Jobs retired, queue/history preserved, actual
controller connection, separate production refusal and worker17→19 retained.
148 files verified twice,106 report negatives,15 original-session negatives,
10 native-marker negatives. Metadata57-file export check passed.
Report SHA e2a6bcca68021e2e518d70808e9c62d942567d756dbc8d1397fedc74e4e8a6d6.

Closed snapshots under WinBridge/workflow-validation/20261108-113653-9c69116d:

- parent2: main33-parent-prefix-d3a4048c-1479-4d39-9cfe-e23dcd72594e.sqlite, 1490944bytes, SHAe198560d53833cb4b57e77c66cc4df6568de190fed799ee1a81d962fc4a4815c.

- parent5: main33-parent-prefix-27eabf5d-bbd4-4d66-9445-2f55c48d0efd.sqlite, 2527232bytes, SHA2de2de4f97130968efe9f5c1d4cdd70e4c5e156af9467eedb306d5cd8cf240b7.

Each has matching .json metadata. Original source main DB hashes unchanged.
Closed bytes never reconstruct live custody; old cold6 stays a refusal fixture.
Windows free56.03→48.87GB; old real-set build160.434s, separate production refusal
258.466s, two-cycle pipeline1643.777s. This proves genuine25/25 Main33, not
future25→26 bridge or V2. Installed worker48/gen47d2d8e3 unchanged/healthy/idle;
no windows, leave ordinary worker/controller running.

Modern26 SQL component e515757 consumes only a verified closed parent5 copy;
its peer/closing metadata stays synthetic and live authority remains false.
V2 Ready observer development continues in main. Do not merge this SDK25 runtime
into modern26 or change old constants to make fixtures appear genuine.
