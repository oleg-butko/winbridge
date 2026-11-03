# Manual conservation proposal for failed Main33, 2026-11-02

Status: **explicitly approved and completed**. The user authorized the prepared
10-entry move; successful conservation/verification is recorded below. Earlier
sections preserve the proposal and its limits as reviewed before approval. This is a one-run
operator decision, not a new recovery/activation API. Main33 is still incomplete.
The installed worker remains unchanged and should stay running; desktop is not
needed and no test windows remain.

## Why a decision is needed

Failed task `068f30f8-4403-471e-a90d-bd1202bc2cf2`, run
`20261102-173114-2e898f30`, reached first Active/keeper then failed before the next
Start. A second panic prevented runtime-retirement.json. Its original native
owners and slot Reservation are gone. The ordinary archive helper requires those
original objects and the original native receipt; it must not be cold-adopted.
The previous unstarted-slot conservation recipe does not apply to this activated
runtime. Missing named Jobs remain unknown, not reconstructed native completion.

[AGENTS.md](../../AGENTS.md) requires: «Если завершение owned test process/Job не
подтверждено, не переиспользовать слот». Hence moving these files and permitting a
fresh run needs an explicit user decision overriding that test-slot restriction
for this exact failed attempt. Ordinary script/test repair authorization is not
being treated as permission for that exception. Approval was the later explicit user message «Разрешаю выполнить подготовленный
перенос 10 записей (~312 МиБ) в архив», not elapsed time or goal continuation.

## Exact proposed action

Preserve these ten entries from `K:\_proj-26\winbridge\runtime-test-204` by
same-volume, no-overwrite moves, in the order shown:

| Entry | Bytes including descendants |
| --- | ---: |
| update | 255961665 |
| update-state | 1519616 |
| winbridge-desktop.exe | 19298304 |
| winbridge-fixture.exe | 349696 |
| winbridge-installed-set.json | 2217 |
| winbridge-update.exe | 21176320 |
| winbridge-update.local.json | 791 |
| winbridge-worker.exe | 28768256 |
| winbridge-worker.local.json | 1028 |
| winbridge-activation-runtime.json | 748 |

Total327078641 bytes, approximately312 MiB,1483 snapshot nodes. The base runtime
root, `winbridge-test-runtime.json` and `.winbridge-test-runtime.lock` remain.
Root identity must stay `2765797879:1835008:72775`.

Destination, currently absent:

```text
K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-main33-204-20261102-173114-2e898f30\shutdown-main-cases\manual-conservation-06092f1f-293e-4e94-9460-6c524825ea46-v3\preserved-runtime
```

All existing config, SQLite state and private test state keep their original
bytes. No database is opened through SQLite, no plaintext copies of credentials
are made, no files are deleted or overwritten, and serialized old paths are not
rewritten. This is file conservation, not an installed-runtime update or a
claim that the old attempt succeeded. Production `runtime` is outside the scope.

## Frozen plan and code

Plan SHA-256:
`3d5f8494eff1abdab077261b614d96364360f384552baf80fb59262bdbab3376`.
The plan is499422 bytes and was read/hashed twice from its public metadata copy.
It contains file identities, sizes, SHA-256 and helper/code pins, not file contents.

The Windows original is `plan.json` in the destination's parent. Reviewable shared
copy and its exact executor are under:

```text
K:\VMs\shared\WinBridge\workflow-validation\conservation-plan-204-a7f70925\plan.json
K:\VMs\shared\WinBridge\workflow-validation\conservation-plan-204-a7f70925\scripts\conserve-main33-06092f1f.ps1
```

Executor SHA-256:
`10c66f278fe61455d58147334f46c86943fddb131b4a71c1590577c9c97b86b8`.
The same code and its seven SHA-pinned dependencies were copied create-only to:

```text
K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-conservation-plan-204-a7f70925\scripts
```

The executor is a frozen one-off artifact for this reservation, not a generally
available project command. Source helpers used are the existing session-runtime,
build-cache and test-activation/archive/native/retirement helpers. Only their
path/identity/hash/MoveNew primitives are used; no original Reservation is
fabricated and Archive-TestWorkerActivationRuntime is not called.

## Guards and validation

Before every move: maintenance slot lock must be held, no runtime/old-run image
processes may be present, no queried old scoped Job may be occupied or
inaccessible, and source identity/tree/bytes must match the frozen plan.
The Job query is only a veto: the legacy error2-to-zero result never turns into a
native cleanup proof. Reparse points, hard-linked files, unexpected entries,
changed source receipts, changed code, occupied destinations and cross-volume
moves refuse conservation. Directory/marker/plan pins protect the checked paths.
Each move uses existing MoveNew (WRITE_THROUGH, no REPLACE/COPY_ALLOWED), records
issued intent before the move, then checks actual destination identity and bytes.
An apply-started marker prevents automatic replay after any uncertain outcome.

Default mode only inventories and writes a new proposal. VerifyOnly rechecks a
recorded proposal without permitting execution or moves. Apply requires the exact
approved SHA and an explicit Apply switch. A SHA string alone cannot promote
planning into Apply. This CLI guard does not replace obtaining user permission.

Actual Windows evidence:

- Planning task `dfc2ca61-e2fb-4c98-b576-5fdffa19b58b` succeeded0; exact inventory,
  source receipts, free maintenance lease, no scoped processes/occupied Jobs.
- Verification task `1ca8ae07-a6b0-4218-b528-476edb56c66d` succeeded0; saved/current
  file/code/identity graph matched, wrong SHA and busy lease refused.
- Unapproved Apply and implicit Apply were separately refused before runtime work.
- Both successful receipts explicitly state runtimeChanged=false,
  slotReusable=false and original cleanup unknown. **Apply has NOT run.**
- First draft planning wrote a proposal then failed formatting its summary;
  v1 retained. v2 succeeded; v3 adds old-run process and scoped-Job vetoes.
  An earlier verification wrapper failed on Python's backslash-r escaping before
  its lease check; terminal failure retained, corrected wrapper ran separately.
  No failed attempt moved or rewrote runtime files. Do not use v1/v2 proposals.

## After a user decision

If approved, recheck the installed provider/current fenced context/idle state and
original terminal failed task. Verify all frozen code/dependency SHA values, then
run the frozen script with Apply and the approved plan SHA through one retained
fenced task. Observe that exact task to terminal; never replay it on timeout.
Confirm every issued/done move and final complete.json, unchanged base/root and
installed provider before considering a NEW clean A/B/C Main33 submission.
Do not replay the old accepted command or synthesize its missing retirement.

The reviewed Apply invocation (NOT authorization to run it) is:

```powershell
$code = 'K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-conservation-plan-204-a7f70925\scripts'
& (Join-Path $code 'conserve-main33-06092f1f.ps1') -LibraryDirectory $code -Apply -ApprovedPlanSha256 '3d5f8494eff1abdab077261b614d96364360f384552baf80fb59262bdbab3376'
```

If declined or unanswered, retain everything and keep the test slot blocked.
If any current bytes/identities/code differ, stop for another review; the approval
would apply only to this exact plan. A future restore would also require an
explicit decision, exclusive maintenance lock, absent destinations and matching
preserved identities/bytes; no automatic reverse moves are included.

## Approved execution and verification

User approval applied to the exact ten-entry plan3d5f8494… . Execution task
1dade6cd-b761-46c7-86d7-90955e0316c3 succeeded0; verification task
ae7da9d8-9adb-4453-8b53-4bf3f6f01980 succeeded0. All ten issued/done pairs and
complete.json agree with the approved SHA. All1483 archived node identities,
file bytes/SHA and base marker match the original plan. Runtime root ID remains
2765797879:1835008:72775, only the base marker and lock remain, and the new
maintenance lease was free. No deletion, overwrite, original actor resume or
reconstructed native retirement occurred. This is the approved manual exception,
not an upgrade of the old failed attempt to success. The installed worker stayed
source48/genfa49/connected/idle0.

Public metadata is under conservation-plan-204-a7f70925/applied in the same shared
workflow-validation namespace:24 ready files verified twice. Existing config,
SQLite and private test state are retained in preserved-runtime at their original
bytes/identities, with serialized old paths unmodified. The old script has an
apply-started marker and MUST NOT be replayed.

Next authorized development action: a NEW clean A/B/C Main33 run with the fresh-C
helper fix, newly acquired normal fixture Reservation and actual1144 connection.
Preserve the old failed report and manual-conservation evidence independently.
