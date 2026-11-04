# Main33: bounded output is not a reader failure

2026-11-04/.204. Corrected run `20261104-080044-de622dc7`, task
`8b13ef0d-949a-40f7-a5af-797a7b4f44ff`, A03e9116/B5e93537/Ca04c8f2
(base1ef7d27), worker19/updater25, explicit full mode. Result **failed1** after
2066.692s (34m26.692s); no complete second activation or full Main33 proof.

The cache metadata fix passed the actual former failure boundary. Fresh C helper
compiled in46.01s, original bootstrap completed, and the second coordinator
completed baseline/preimages/source/build/artifact/health/support/drain/shutdown.
The startup guard rotation therefore ran on Windows. First workflow reached
independent Active/keeper; Ready70.711s/StateOwned87.163s. Second W1 exit and exact
K0 exit were observed; K0 reported empty original Job, readers finished, successor
Ready known, workerAlive=false. W2 was not created.

Failure: second_workflow.rs required `outputIncomplete=false` in K0's exit event.
That field comes from bounded diagnostics and also becomes true when the visible
tail exceeds512 characters; it is not an indicator of reader completion. The
fixture incorrectly treated ordinary tail truncation as a failed drain. The old
event cannot separately establish whether there was an underlying read error.

Prepared correction separates actual stream/read/join failure from bounded
prefix/tail truncation. Keeper exit logs add `outputReadFailed`; Main33 and its
independent reader require it to be exactly false, require the existing
outputIncomplete to remain a typed boolean, and preserve original worker exit,
empty Job, joined readers and known-successor checks. No output limit is raised,
no bytes are fabricated, and a true read failure still refuses proof. Existing
real stream tests distinguish a1MiB drained/truncated stream from injected read
failure and clean Unicode EOF. Three portable stream tests passed; all33
Main33 reader/wiring tests and5 keeper-exit reader tests passed, including102
full-graph corruption audits. Linux all-target Clippy passed; Windows compilation
passed. Focused native keeper exit initially failed in the added flood fixture:
70KiB output was emitted before the fixture attached readers, blocking its own
leaf-ready handshake. Output is now emitted only after server-start, which is
published after both readers exist. Failed taskcab596dd remains failed; readonly
inspection7a7c53bf confirmed no process for its exact test image remains,
39.998GB free, no cleanup/kill/runtime change. Corrected native task `ae0bca9b-592c-479b-9e6a-2a1fb0c5463c` passed0 on clean
63bdca1: dual-Job guard0.16s and actual keeper exit3.75s execution. Both confirmed/
unconfirmed modes exercised,70KiB on each original stream; natural exit emitted
outputIncomplete=true/outputReadFailed=false. Eight ready files reread twice,
40 corruption audits passed; report SHA
`2223ffcb3a5c8e71d5fe0b90088a244b5133b5ec2d2c0d48c8d5ef1cd22f2b68`.
No windows/network/runtime installation,39.916GB free afterwards.

The first Debian audit of that successful native task refused the no-built-UI
archive because the focused verifier had not received the runner's explicit
require_built_ui=false admission. Fixed the verifier, added a real archive
regression, and independently reread the SAME retained reports without Windows
replay. Full package admission still requires built UI. Native results were not
edited; the initial audit failure remains in its original local audit files. Existing historical OS-only keeper
reports remain readable; a new optional flag, if present, must be false. Main33
requires the new flag and never grants a full proof from a legacy event.

136 ready files verified twice; report SHA
`a6160cc1513256e5e822ddebac7803a05858b583e48ccdf201e15727e9bfc6f7`.
Original native retirement confirmed; executionBodyCompleted=false, archivalOnly
true. Automatic archive10 passed, oldPathsNotRewritten=true, plan SHA
`dfecf196d9824c10ea8d139c32ea25951319738e6a2286ce72bb0675eda14533`.
Missing second activation exports were reported, not reconstructed. Fixture
controller114692 stopped by the original runner. Installed source48/genfa49
worker unchanged and idle; no desktop or test windows.

## Timings

These are nested stage measurements, not independent additive totals.

| Stage | Seconds |
| --- | ---: |
| All native task |2066.692|
| Initial full SDK + old-set shutdown gate |102.761|
| Main33 body through failure |1073.230|
| First source/build/drain through old worker exit |182.229|
| First final backup |7.639|
| Runtime preparation |27.174|
| Runtime replacement |127.355|
| Activation entry |146.040|
| Controller confirmation |32.343|
| Lifetime including original-deadline wait |107.364|
| Resident connection |29.867|
| Finalization |27.785|
| Coordinator to keeper |11.066|
| C helper/bootstrap/second workflow through failed output assertion |353.587|

Next: validate reader-error distinction and keeper exit on Windows, then a new
frozen full attempt after current ownership preflight. Never replay old Start
or renew a frozen deadline. Preserve this failed report and archive.
