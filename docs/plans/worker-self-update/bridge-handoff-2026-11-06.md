# Original bridge Handoff, retained COMMIT and late observation

2026-11-06/.205. Work in progress after Ready4c1fac1/e96700f. Not a public
install/future driver completion: control interlock, actual fresh entry/provider/
Start/live mixed workflow and abort cleanup remain open. Future capability=None.

## Source behavior

Frozen request carries one original nonce, session/launch/token hash, canonical
Ready digest and original keeper ReadyConfirmed status; never future Root/SQL
layout/arbitrary paths. Dedicated startup and control endpoint UUID shapes are
computed with separate SHA256 domains; control endpoint binds the WHOLE immutable
Handoff binding (including nonce/Ready/keeper). Commit and Observe share it.

Old SDK25/26 client can issue Handoff ONCE only from its internal actual Ready,
known original keeper confirmation and held original created process. It persists
nonce before await, preserves caller's same original Active/config scope across
borrowed calls/cancellation and checks actual fresh IPC peer. A lost reply only
observes that same retained attempt. Receipt/correlation/Ready changes and
regressions are refused. Late observation may confirm an original timely commit;
it cannot create a new attempt or renew original startup. Mutation remains20s.

Fresh coordinator retains one Handoff object on self before control-pipe binding
or SQL, and its actual original worker peer/pins throughout. Original admission
COMMIT/current owner/Requested root and immutable Ready precede Handoff. Bind and
SQL errors keep original listener/attempt/journal/owner. Observe never constructs
an attempt; already issued core attempt can confirm its own durable result after
lost COMMIT return without reissuing SQL. Pending/cached authorization or a saved
Active row does not create a grant. Sent/known/unknown state is distinguished.

## Existing durable storage, honest parent and actual acquired owner

No new SQLite layout or fake legacy Intent/Spawned receipts. The existing
supervisor table receives Active revision0 + immutable Active receipt atomically
for this NEW bridge Root, with exact request-derived endpoint, original parent
worker/owner/epoch, actual creator process and acquired owner. Shared reader has
an EXPLICIT bridge branch tied to immutable bridge_admissions and old retained
selection; it validates actual acquired owner and the original timely Active
receipt. Legacy parent+1 checks remain for EVERY non-bridge row. Generic legacy
supervisor preparation refuses bridge Roots. Existing26 files/legacy rows keep
their layout; this conditional semantics completes the previously unadvertised
schema26 bridge path, not a second schema or falsified parent epoch.

Core BridgeHandoffAttempt has no Deserialize/Clone, captures current actual self
and original held owner, requires known new admission and ABSENT supervisor at
construction; it cannot attach to existing rows. Issued flag is set before SQL.
A private owned attempt plus same process/owner can observe its exact durable
receipt; cold data/changed process/other nonce/new owner cannot reconstruct it.
No peer IPC or await occurs inside SQLite transaction. File lease stays held.

Handoff fact ALONE does NOT unlock generic effects: bridge_admission pending
lifecycle guard still refuses all old effect drivers until the actual live action/
owner/phase interlock is implemented. Control listener is bound and retained but
no control effect handler is advertised. Ready/Handoff row/DTO alone never grants
process/Job/task/control authority. Startup file/process pins have not yet been
promoted/retired into a full active workflow lifetime.

## Tests and remaining proof

Five initial portable tests passed: real SQLite/file lock with SYNTHETIC causal/
process metadata tests same-schema and modeled migration epoch delta, preserved
actual old parent, immutable Active0, no reissue or attach from cold rows, injected
lost COMMIT return + exact original observation, other nonce/process/new owner
refusal and12 bad bindings/expiry/no Active receipt. Modeling an extra epoch is
NOT a genuine SDK25 migration/live worker proof. Two pure wire tests check10 bad
bindings,5 replies, strict future Root refusal, late timely receipt vs expired
mutation and domain-separated per-nonce endpoint. Full final checks pending.

SDK26 no-SQL native authorization fixture adds Handoff pipe binding and requires
serve_handoff_once to refuse cached worker authorization without new COMMIT,
before accept/SQL; diagnostics have no invented Handoff state. Reader63 mutation
refusals/4 unit tests passed; new native execution pending. Its authorization
server/role/Start history remains SYNTHETIC, not actual old Active admission.
Shared protocol/client validator is selectively ported to genuine SDK25; no
SDK26 journal/coordinator is copied. SDK25 still schema25; its checks pending.

Next: finish checks/native gates on clean source, wire fresh startup entry and
actual live action/owner/phase interlock + exact abort cleanup, retire startup pins
ONLY through known original Handoff/phase custody, then actual old Active/provider/
Start and positive25→26 workflow. Main33 deliberately acquires another owner in
activation_keeper before returning; positive new fixture must execute the bridge
from that same real worker/keeper BEFORE this probe, without weakening Main33's
existing ownership tests or normalizing cold6/parent5. Retain6s/20s/240s and actual
same-attempt observation/owned process cleanup/max2 keeper requirements. These
component tests do not replace whole native workflow/U2/U3/U4/install gates.


## SDK26 final local checks

Full local1196 passed/18 ignored/138 groups, contracts/typecheck/UI passed, report
`.winbridge/updater-dev/local-20261106-162031-ed2b260c/report.json`.
Debian free22,588,055,552→22,650,769,408 bytes. Linux/MSVC updater+worker all-target
Clippy passed. New63-reader4 tests passed. SDK25 selective shared client/protocol
checks are running separately, AFTER these SDK26 Cargo processes finished.
No native/full Windows Handoff source check yet; older Ready full gates stay
bound to4c1fac1/e96700f and do not cover this source.

The remaining control interlock must be enforced on the actual retained owner/
root/action capability across ALL same-owner CAS callbacks, not just a handler
boolean or a readonly owner/phase reply. Keep a reservation across foreign RPC
without keeping a Store mutex or SQLite transaction locked. Callback writers must
carry the exact issued action capability; new/cold authority must not reconstruct
it. Existing UpdateAuthority owns one File; sharing the SAME original handle by
Arc for owned callbacks is an implementation option, never opening a second owner
lock or claiming an extra epoch. This interlock is NOT implemented by Handoff.

## Frozen Handoff SDK26 native closure

Clean source e4e713d1ede543b63d6f25c7db7c3dcd8ac7aa6c, archive SHA256
9104bbbbc23f62de92fdb60c3d3432482ef83213f9f7fd41b5a0c489b4a5c6d9.
Native authorization guard task7c032a63-c87c-4c6d-be10-6105a769290c,
run20261106-213344-8a5494b2 passed63 negative audits/3 files twice. No Ready or
Handoff from cached authorization; actual original process/peer/file pins and
owned exits/Jobs checked, but authorization server/role/Start history synthetic.
Report02be38f9d9f6bf54d8c7a27c45a31d8a52840f9250c8b760d39bc046c526b8bf,
proof644d9e976e8a9efa7814d95cf4267790dadd473a49930976bad142bbf0fa8e64.

Explicit Windows full task366dd1fe-1953-46e7-bbad-db078b62996f,
run20261106-213742-06a1db36 succeeded0:474 updater/24 ignored,
34 worker control/7 ignored,4 startup/2 CLI, desktop and four clean EXE roles.
Independent19 files verified twice/8 coverage selector mutation refusals;
all five Handoff tests ran once. Report SHA256
981c5107851c72028858712b302944dc7640d51ed57269df3701642d274ca47f.
Windows free60,835,176,448→61,279,072,256 bytes. Normal installed source48c834c/
generation47d2d8e3 unchanged, .205 connected/active0/maintenance=null/recovery=null.
No test windows opened; leave ordinary worker/controller running.
Context `.winbridge/updater-dev/20261106-213742-06a1db36/accepted-run-info.json`;
audit `.winbridge/bridge-admission-205/bridge-handoff-sdk26-full-independent.json`.

SDK25 selective shared client a27e0312890db7343764c2ffd38db61f09125f1f:
full local1178/17 ignored/138 groups/contracts/UI and Linux/MSVC Clippy passed.
Genuine schema25 retained; no SDK26 SQL/coordinator copied. Its new Windows full
is running separately, context in SDK25 worktree
`.winbridge/updater-dev/20261106-214957-e92942a4/accepted-run-info.json`.
Observe that same task; never resubmit after an unknown return.

These frozen gates do not cover the subsequent first-action reservation changes,
and do not prove live original Active admission/Handoff/control or mixed SDK.

## Frozen SDK25 Handoff native closure

Clean a27e0312890db7343764c2ffd38db61f09125f1f, Windows full
b24a2046-90fb-4c49-9e2c-f6aec6f40a15/run20261106-214957-e92942a4 succeeded0:
457 updater/22 ignored,34 worker control/7 ignored,4 startup/2 CLI,
desktop/four clean roles;19 files twice/8 coverage selector mutation refusals.
Both new shared Handoff wire tests ran once; report SHA256
7d0f7643be914c08441362648f2029ec060130f9b0033bd35f4f05db1fe9c69b.
Windows free61,196,959,744→61,401,899,008 bytes. Installed source48c834c and
generation47d2d8e3 unchanged, .205 connected/idle0/maintenance/recovery null.
No windows to close; keep normal worker/controller running. SDK25 remains25.
This closes the frozen shared client gate, not positive original Handoff/control.
