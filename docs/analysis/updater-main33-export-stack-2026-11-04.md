# Main33: final backup helper exhausted its ordinary Windows stack

2026-11-04, Debian .204. Task `02764b60-ea8c-44fc-a317-f6bdfb115039`, run
`20261104-084909-62bb7071`, A931da21/B1cfcb5b/Ccaf9546 (base63bdca1),
worker19/updater25, explicit full mode. Result **failed1**, 2076.613s total.
Full Main33 remains unproved; W2 was not created and B→C replacement did not start.

The earlier fixes passed their actual boundaries. First A→B reached independent
Active and keeper (732.417s from fixture start). Ready72.128s/StateOwned89.507s;
first backup8.072s, preparation27.339s, replacement132.426s. Fresh C helper built
in39.16s. Original bootstrap and second source/build/artifact/health/support/
drain/shutdown passed. K0 exit was observed through its original handle, with
empty original Job and joined readers; its event truthfully reported
outputIncomplete=true/outputReadFailed=false. The next coordinator remained
alive. These facts do not establish second activation readiness.

The second backup helper exited with `thread 'main' has overflowed its stack`.
The shared process-probe error incorrectly suggests an artifact identity query;
it is also used for the actual `--export-update-state` operation. Keep its saved
receipt unchanged and add operation/image/process/cleanup diagnostics at the
backup driver boundary.

## Read-only probes

The archived exact B worker SHA is
`4ed92c1242006c20e12d9e1290019b3fa15dc894927a162f9d05801d292b24b1`.
PE32+ header records a1MiB main stack. Probe42adbbb4 confirmed ordinary artifact
identity and bad-SHA export rejection without creating data. Probea7d4c2a2 copied
the saved7010-byte intent into a foreign create-only location: typed parsing/
validation succeeded, then exact old-image/runtime-derived input checks refused
it before any backup could be created. Both original process exits confirmed;
no attempt to resume the old accepted export, no original paths rewritten.

These probes localize the crash beyond input decoding/physical identity checks;
they do not yet identify a single failing journal frame or reproduce the full
export. The debug exporter also traverses the full updater journal graph. Its
ordinary1MiB stack is smaller than the8MiB owner boundary already used by the
activation receiver and supervisor.

## Prepared correction and validation

Windows export is moved onto one named8MiB owner thread, before guard/SQL/backup
work begins. Pins, connections, validation and copy remain on that same stack;
no owner is reconstructed from history. Process timeout120s, admission and
single-attempt rules are unchanged. Linux follows the same synchronous body.
A narrow native read-only regression reads the retained real updater graph
through this boundary from a1MiB caller, checking the database hash before/after.
Successful actual export still requires a new full owned attempt, never replay.
Local updater-dev passed:413 updater/32 control/4 startup tests (4+3 ignored).
Stage wall times33.911/96.176/42.516/44.888s include compilation. Linux and Windows
MSVC all-target Clippy passed; focused native regression is pending. The latter
uses a manifest-verified, closed native DB+WAL snapshot, materialized offline in
a private directory, then SQLite's backup API to retain uncheckpointed state.
All original DB/WAL/SHM hashes are checked before/after; the graph reader queries
only the consistent private copy. It cannot authorize export or update the
archived runtime.

First focused task97333c5c passed2 CLI rejection tests, then its graph fixture
correctly failed NotFound: immutable=1 had omitted uncheckpointed WAL when
creating the private backup. The new fixture copies the frozen closed snapshot
before opening a private SQLite connection, then takes the logical backup.
No original export was replayed. After the interrupted session the Debian
controller was restarted with the same frozen binary/config (PID8060); installed
source48 remained unchanged, new generationf0a8d843 was admitted only through a
fresh fencing context.

Corrected native task `940f11e0-0729-44d7-9a8a-853a775fbf9f` passed on clean
9a0b481 source. Two actual export CLI rejection tests passed; one retained-graph
test read schema25/update revision14 from a1MiB caller through the8MiB owner
boundary. Source DB/WAL/SHM unchanged. Stage wall9.397/32.068s includes compile;
graph execution1.14s. Three ready files verified twice; report SHA
`6e4afd954027f03b534cfa890fed7f4d5c55443d17785a8050fae83f3f0e2fd4`.
Native source/archive/compiled test identity matched. No network/desktop/runtime
installation;75.316GB free after test. This proves the stack/read-only graph
boundary and negative export entry, not a successful backup or full Main33.
Next: new full A/B/C run after ownership preflight, same original budgets.

## Retention

137 ready files verified twice; report SHA
`a5be055820808f4e670d31e5a0bf2cf16ad3fa7d6f9750117b6d2e9de0b4546d`.
Original retirement confirmed, executionBodyCompleted=false, archivalOnly=true.
Automatic archive10 complete, oldPathsNotRewritten=true; plan SHA
`fad0b220012bc252ff6137c9ee7bf5e408af5ea95cfc7c00317dca6b0fedc004`.
No manual Windows cleanup. Fixture controller117343 stopped by original runner;
installed source48/genfa49 unchanged, idle, no desktop/test windows.

## Export-stack attempt reached the legacy fixture scope check

New full task `e229141c-1ceb-47e6-a717-15270c960e3a`, run
`20261104-130643-579caad1`, A16c075b/B0993a88/C2bf4da7, base18a1bf2,
failed1 after2032.569s. The second export no longer overflowed: its full guard/
SQL/source-receipt validation reached `export_before_copy`, which rejected the
initial Main fixture's source/runtime binding. No B→C replacement or W2 creation.

W1 clears legacy WINBRIDGE_SHUTDOWN_MAIN_INPUT and its SHA at activation, but
its next coordinator is physically spawned by K0 and inherits K0's original
source-A environment. That process then passed A's fault input to B's export.
The strict fixture binding correctly refused; do not relax it or rewrite A's
reservation/source metadata.

Correction: only in Windows update-validation builds, after incoming bootstrap
process/nonce/predecessor/input/image validation, a successor retires that pair
of initial-Main fault variables before listener/owner/effects. Partial pairs are
rejected. Initial coordinators preserve them; generation-aware bootstrap and
finalization hooks stay intact. Ordinary builds are unaffected. Startup deadline
is not renewed. Windows MSVC all-target Clippy and formatting passed; a new full
native check is pending.

137 ready files checked twice; report SHA
`b63b4d3a9d4284f25709429c39ac0c81ea839d072cb69582d01f74ac52f13d11`.
Native exit confirmed, executionBodyCompleted=false. Automatic archive10 passed,
oldPathsNotRewritten=true; plan SHA
`b5dec806d9c114aa5807942a55d37c0819d25d4969b565c3d11c6a2a38ae433f`.
Installed source48/genf0a8d843 unchanged. Keep failed exports/attempts failed;
never replay their accepted export or remove their guards.
