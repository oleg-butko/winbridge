# Preserve the original SQL opening before no-admission retirement

2026-11-08/.204. Recovery foundation, not completed native retirement. No wire
or DB schema changed; schema26/Future=None/query2=null/public install off.
Original startup/RPC budgets remain unchanged. No installed runtime changed.

A successful `open_existing_for_admission` previously discarded its original
migration/claim receipts. That made success followed by pre-admission failure
harder to reconcile than opening failure. The journal now retains that SAME
in-memory `Progress` and a weak reference to its actual owner lock. This adds
no strong authority/lease reference and preserves the existing exclusive abort
retirement counts. Ordinary/cold openings have no such memory and cannot restore
it from a row. SQLite close failure returns the SAME journal including this
state; successful SQL close drops it before the caller releases its owner.

The locked, coherent initial snapshot captures all SQL table contents and schema
objects before any migration callback/write. Row hashes retain SQLite storage
classes, byte boundaries and duplicate multiplicity, independent of row order/
physical pages. All indexes/triggers and sqlite_sequence are included. Object
keys distinguish trigger and table/index namespaces, even when names coincide.
Only installation.owner/epoch are normalized; their exact own before/expected
values remain checked by the original operation receipts. Schema25→26 expected
additions come from the actual schema26 migration on an isolated memory DB,
never a second migration of the retained original writer. Schema25/26 originals
are supported; older generic opens keep legacy behavior without this proof.

`observe_original_history` (failed opening) and `observe_original_opening`
(success) verify the complete original logical before-effect state under a read
transaction and the same physical DB/OS lease. A success must supply the SAME
actual authority, not equal metadata on another Arc. Open transactions are
refused without implicit COMMIT/ROLLBACK. New rows, altered historical content,
DDL, sequence, owner, scope and changed resolved observations are refused. Hashes
and returned JSON are diagnostic data; native/retirement permission stays false.
The old lightweight diagnostic matcher remains explicitly data only.

The V2 native actor retains its exact spec before SQL. Its late observation first
resolves its original admission attempt, if issued, before choosing a no-row
branch. That branch rechecks the same actual creator/worker/input pins without
renewing startup, then verifies original complete SQL history, selected immutable
parent, installation/scope and absence of its own session/launch admission. A
pre-existing terminal root with a repeated idempotency key is allowed only as
unchanged historical data: it cannot become this process's admission/Handoff.
Rejecting such an unchanged root would strand an ordinary duplicate after claim.
A committed new root changes the complete history and cannot pass this branch.
The first actual read is retained before late physical rechecks, never as a grant.
No new timer/polling, re-open, replacement nonce/owner, SQL write or unlock added.

## Verification scope

Three new normal SQL tests cover retained success/no extra strong references,
real SQLITE_BUSY close failure and retry of SAME writer, refusal of cold or
metadata-equivalent foreign authority, all SQLite value types, multiplicity and
row reordering, coherent old record rewrites with unchanged owner/sequence, and
DDL/sequence changes. Selected7 original-opening tests passed. Full final local1306/18 ignored/
138 groups/schema26/contracts/TypeScript/UI passed: build26.476s/tests302.763s/
contracts0.897s/typecheck6.347s/UI1.752s. Workspace all-target Linux/MSVC Clippy
passed34.39s/45.10s; scaffold405 docs/links and formatting passed. Evidence is in
`.winbridge/no-admission-history-204-2026-11-08/` (local-full-final, local-summary,
clippy-linux-final.log, clippy-windows-final.log). No actual native retirement claim.

The explicit genuine SDK25 Windows component has been extended. It checks actual
parent5 before first admission7 and before second opening8, and three retained
opening failures (migration6, known claim7, actual COMMIT return loss7). Each
requires full original history and own-session absence, not just owner summary.
Four additional fresh consistent copies test acknowledged admission COMMIT,
actual COMMIT return loss, deferred foreign-key COMMIT rollback, and a duplicate
historical root key. Committed outcomes must be observed as that original
admission and refuse no-row proof; rollback/duplicate must preserve the exact
pre-effect snapshot. Reissue is always refused and reads write nothing. Native
execution on this source is pending.

The existing scoped `closed` fixture intentionally has incomplete causal history.
A positive generic opener test correctly refused it before any lock/backup. No
history guard was relaxed; positive full-history cases use the verified complete
genuine SDK25 prefix instead. Cold6 remains a mandatory refusal fixture.

## Next native step

This work does NOT issue a keeper closing report, confirm worker cleanup, release
a SQL owner or prove normal child exit. Implement an explicit V2 report/current
owner receipt, using actual original worker confirmation and direct original
keeper ACK, with same-scope revalidation after IPC and exclusive close/pin/lease
retirement. An unknown COMMIT/close/report/ACK retains the same resources.

The V2 report namespace must also cover the first V1-created schema26 child if
its initial migration expired before admission. Do not restrict recovery to
reentry children, reinterpret V1 NoSqlAttempt, create a late fake root, or embed
an ever-growing recursive chain of V2 creation/current-owner reports. Historical
selected parent5 remains distinct from actual closed SQL owner6/7/8. Keeper25
must not open future26 SQL. Persist bounded current-owner receipts and previous
correlation digests, with actual held child/slot and normal exit proof.

Then connect V2 CLI/Handoff/control/abort/closing and all provider families; the
forward effect driver still implements RuntimeBaseline only. Genuine mixed
native U2–U4 are required before discovery/install. No external blocker known.
