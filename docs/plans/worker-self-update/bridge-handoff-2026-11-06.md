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
