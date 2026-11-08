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
