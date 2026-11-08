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
pre-effect snapshot. Reissue is always refused and reads write nothing. Native execution on clean123d4a2 subsequently PASSED; see evidence below.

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

## Bounded wire follow-up recommendation (not implemented)

Keep the frozen V1 report/subject meanings. A separate V2 closing request/report
must cover an actual original child created by either BridgeV1 or ReentryV2. Its
minimal creation data and versioned origin bind the actual held created child;
a reentry origin additionally binds its creator digest and previous closing
binding/digest. Do not put the entire recursive V2 creation/current-owner chain
inside each closing report.

Represent no own SQL mutation separately from opened-without-new-admission and
from a completed owned before-source abort. Opening outcome includes its real
before/observed owner+epoch+schema and history digests, with the actual migration/
claim formula validated against the keeper's known current owner. No-own-write
or a later no-SQL child preserves the last genuine SQL receipt; it cannot adopt
a foreign actual DB owner. A genuine new opening/abort receipt supersedes the old
SQL receipt with bounded flat data and correlation digests. Historical selected
parent remains separate. Any V2 extension to current-owner DTOs must remain
strict, distinguish V1/V2 receipts and reject contradictory simultaneous claims.

Keeper acceptance still requires direct IPC from its actual held created child,
original slot/ticket/custody and same report after lost ACK. No SQLite/future DDL
reader is added to keeper25. The actual worker confirms its own guard/lease/
registry/domain state through the same original session and abort nonce. The
child revalidates original SQL/peers after each foreign await, closes the SAME
writer exclusively, drops DB/owner/input pins in order, and keeper observes the
original Child normal exit0 before another launch. None of these native facts
can be reconstructed from the opening JSON/hash or a deserialized closing row.


## Genuine Windows opening-history evidence

Clean123d4a23e78c5eeb77d89ce48a554a4b4279ba2e archive
`winbridge-20261108T204220Z-123d4a2-9d274a04.zip`,
SHA399ef9fa3a5d8e34b37feb661939c8d38fbd7171bc3e69fe921e256ad8a4dcbc,
manifest2f0ce69e9ac6ea112984cf14e316ad663ef8020b0f05f23c37f1d370d0598889.
Task6e341999-07d5-4d95-9a30-ea993ea7ed57/run20261108-204335-d7899f97 PASSED:
explicit ignored test1/0 failed/0 ignored/600 filtered; body99.47s, Cargo total
192.536s (compile1m31s). Actual initial6/7/7 full-history snapshots and all four
admission outcomes known/lost/rollback/duplicate were checked. Reads issued no
writes and every reissue was refused. Three report files verified twice with
exact test selector/source/build/task/closed-prefix pins. Parent5/source bytes
unchanged; no native worker authority/closing/retirement/mixed claim.

Report SHA12720c2bb5af936a649e36dd094f94054596c17803c88c3ead604839426f4e11;
proof SHAd11bd2d869cb87ba70aa700a46866aa6b516e0a57194f4cadbe64a7c745e9e1e.
Native free space47,767,146,496→47,659,126,784 bytes. Original context and audits:
`.winbridge/no-admission-history-204-2026-11-08/genuine-prefix-20261108-204335-d7899f97/`.
Installed source48/generation47d2d8e3 unchanged/connected/idle0/errors null after
completion. No GUI/network, leave ordinary worker/controller running.

Same-source genuine5→7→abort→8 regression PASSED separately:
taskb4024e54-d136-41ec-8b30-cc43c3b1126a/run20261108-205007-af80144d,
1 passed/0 failed/0 ignored/600 filtered; body27.58s. Both successful openings7
and8 verified full initial history/own-session absence. Existing exclusive SQL
abort retirement passed with the new weak opening receipt. Source/parent stayed
unchanged; three files twice. Report3633fc7bc79c231eb8d9c2b8fd0cd77195f45c3cef8aa93d133c6b986235422b;
proof5f11a37855a2038fd5276caf4de5c819a0fae4a2c78ef6371b3fb107485c678c.
This is genuine SQL/lease proof with fixture peer/closing metadata, not actual
native worker authorization/direct ACK/child normal-exit or mixed U2–U4 proof.


## Full Windows gate completed on the SAME task

Task8040a52f-c470-4a35-95d6-e4e47c7b93d4/run20261108-205135-a91569ee completed
successfully on the SAME clean123d archive. It is a
full component gate, not mixed Main33; no GUI/network/runtime installation.
Original process/tool session31101 is observing it; log
`.winbridge/no-admission-history-204-2026-11-08/windows-full.log`.
If that observation is interrupted, use:

```sh
python3 scripts/check-updater.py --observe .winbridge/updater-dev/20261108-205135-a91569ee/accepted-run-info.json
```

Do NOT resubmit or reuse its context/cache slot from an observation timeout.
Check actual task/process/cleanup first. After terminal0 run the independent
source/selector/report audit (requires all7 opening + all7 Ready tests):

```sh
python3 .winbridge/no-admission-history-204-2026-11-08/audit-windows.py --meta .winbridge/updater-dev/20261108-205135-a91569ee/accepted-run-info.json --archive /mnt/hgfs/shared/WinBridge/sources/no-admission-history-204-2026-11-08/winbridge-20261108T204220Z-123d4a2-9d274a04.zip --output .winbridge/no-admission-history-204-2026-11-08/windows-independent-audit.json
```

Native storage before gate47,572,815,872 bytes; Debian15,149,965,312 bytes. Full Windows623 passed (updater572/29 ignored, control34/7 ignored, abort8,
startup4, CLI5); all7 opening +7 Ready tests independently required. Twenty-one
files verified twice/16 negative selection audits. Report SHA
010752e1203ac5853fd8c512638d1bda5e72d09bc09198a0995ba18fc6132271.
Build47.488s/warm1.434s, updater467.588s, control220.789s, abort4.417s,
startup21.131s, test-link1.229s, CLI17.232s, desktop21.910s/warm2.035s.
This gate predates the separate V2 closing receiver source component. Installed source48/gen47d2d8e3
is unchanged; leave ordinary worker/controller running. After verification save
actual counts/hashes/timings/health and continue the real versioned no-admission
cleanup/direct ACK/exclusive retirement and V2 entry/all provider phases. Do not
replace that task with more metadata-only readiness claims. No external blocker.


After the full gate, installed build48/generation47d2d8e3 were independently
rechecked unchanged/connected/idle0/errors null. No native run remains from this
gate. Native cleanup/closing/mixed proof is not inferred from those623 tests.
[V2 receiver source scope and exact next native work](bridge-closing-v2-receiver-2026-11-08.md).
