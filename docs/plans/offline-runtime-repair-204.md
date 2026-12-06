# One-time whole-set repair for the installed cold startup limit

2026-11-28, .204. This document records the original rehearsal and procedure.
On 2026-12-06, the same procedure repaired TEST-204 and the working runtime with
d190db41. The working runtime then completed a regular update to 024ffbeb.
[Current installation and acceptance receipts](../handoff.md).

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

Seven disposable Python scenarios cover partial replacement rollback, a newly
accepted task surviving later rollback, source mutation during staging, changed
candidate bytes, busy journal, mixed candidate source and rejection of an
internal journal-bound inspection passed in place of the public file receipt.
All7 pass on Linux and native Windows (3344c0ff-3af8-4053-b2ca-2e6cc5afc25a,
5.683s); PowerShell parser and Restore parameter discovery also passed.

Actual TEST apply/restore/apply/cold restart succeeded on runtime-test-204.
The first preparation stopped before any change because the helper expected the
internal candidate_artifact_inspection DTO; it now requires the CLI's actual
candidate_file_inspection with journalBound=false. Hash/path checks were kept.

Original service3bf10c33 ended1 only at final retention marker comparison:
Python wrote CRLF and the one-off caller expected LF. The worker had already
connected and completed its fixture. Separate service7d0c8b73 ended0 after
checking the same process and normalizing line endings when releasing only its
own pins; no installation or restart was repeated. These results must remain
separate; do not relabel the original package as exit0.

Combined frozen report:
WinBridge/finish-offline-repair-test-204-20261128T102223Z/result.
Current worker5880/birth134403348386964035, launcher11748/run22, sourceb5241565,
full manifestc3915628..., same journalf712 and configc00c690e.... All5 historical
task rows and15 output rows/414 bytes match after restoration and replacement;
a sixth fixture9c6edaf3 succeeded0 after cold startup. The COMPLETE updater SQLite
snapshot also matches before/after:65 tables,496 rows, schema27, logical SHA
8d61de1c9ac295cc27fea299c55c4975a41a33e652bf2f207a1fe3368b63a645
(native188c8dae). Configs and both journals were preserved; no journal init ran.

A separate November updater cycle (root67e1cd07-b8c4-4796-a1e5-9e49240305c3)
passed supervisor Ready and accepted preparation. At the time of that report,
production was still on de57 and the cycle was pending. Before applying the
production repair, first drain/pause admissions
across controllers and verify the concrete candidate/current installation/rollback;
do not stop another agent's active work. The repair alone is not ordinary update
success or full Main33 readiness.


Final production review: terminal tasks do not imply that a Ready application
has exited. The repair now also checks the COMPLETE applications table for
starting/ready/stopping, rather than relying on the last10 applications returned
by the user-facing list. A new regression proves a Ready app prevents any repair
intent even when all tasks are terminal. All8 disposable scenarios pass on Linux
and native Windows (f974cf41,5.598s); the original successful apply/restore used
an empty applications table. This guard does not grant permission to terminate
applications. Production orchestration must still pause admissions, drain accepted
roots and verify ownership/whole execution-domain exit before file changes.
