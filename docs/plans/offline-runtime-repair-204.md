# One-time whole-set repair for the installed cold startup limit

2026-11-28, .204. Work in progress; no production repair has been performed.

The existing cold worker launches its installed updater. A timeout fix in the
incoming ZIP cannot change that first launcher. The production attempt f170191b
stopped before cutover, with the original worker and both journals intact.

The chosen bridge is an explicit offline whole-set repair through the already
running external launcher. It preserves both journals, their installation/scope,
all current tasks/output, and every configuration byte. It does not initialize
SQLite, restore an old task DB, commit an updater root, or claim a normal update
succeeded. After the bridge a real ordinary update remains required.

`repair-windows-runtime.ps1` has three explicit parameter sets:

1. Prepare verifies the exact full candidate/source, checks candidate worker
   config support and the old native installed set, then freezes a new set plan.
2. Apply requires the owner to have stopped the runtime and confirmed its whole
   Job empty. The script itself never kills a process or starts worker. It must
   run outside Job, takes worker/updater/archive locks and refuses active work.
   It retains a verified recovery kit and fresh consistent snapshots of both
   journals before staging all files. Staged hashes are rechecked. Source and
   four images are replaced, worker last after the complete set manifest.
   Native verification must confirm the new set and unchanged updater info.
3. Restore is an explicit same-plan action after interruption. It returns the
   old images/source while preserving the CURRENT databases, including any task
   accepted after repair. A repeated completed restore only verifies its receipt.

Ordinary file-copy exceptions trigger restoration while the same locks are held.
A crash leaves the create-only intent, rollback files and retention pins; there
is no automatic reapplication. Native verification failure restores the original
set and leaves worker stopped, with the original diagnostic available.

The owner must restart exactly once, observe actual connection on the existing
firewall path, compare full task/output history, and execute a new fixture.
Only then may it release `.keep` markers created by THIS operation (never an
older pin). No archive rotation occurs in the repair script.

Initial review found and fixed an important staging race: hashing the origin
before copying is insufficient. Both staged source and images must match the
frozen manifest after copying, before any installed file changes.

Six disposable Python scenarios cover partial replacement rollback, a newly
accepted task surviving later rollback, source mutation during staging, changed
candidate bytes, busy journal, and mixed candidate source. All six pass on Linux.
Native Windows six-scenario run and PowerShell parser/Restore parameter discovery
passed in task2f4bc98d-5a34-49e6-9ea0-6a64f0e47bdd. A subsequent retention-pin
bookkeeping adjustment still needs native rerun before use.

Remaining gate: repair + explicit restore on stopped runtime-test-204, preserve
its same journals/history, restart via launcher, then normal updater operation.
Production repair is not authorized by a test success alone: its concrete full
candidate, current installation and rollback kit must also be verified.
