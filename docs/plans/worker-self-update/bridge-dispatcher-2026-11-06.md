# Retained bridge request dispatcher

2026-11-06/.205. Source in progress. Future bridge capability=None/public install
off. This implements the request receiver needed by the fresh owner entry;
CLI/provider/Start/abort, other action families/phase custody and actual mixed
SDK25→26 remain open.

Separate serve_ready_once/serve_handoff_once/serve_control_once methods force a
caller to pick one listener before awaiting. After lost ACKs, that can delay a
valid observation arriving on a different already-bound channel. Fresh admission
now has serve_next: one retained actor accepts Ready, Handoff or its original
optional control listener, then invokes the SAME typed private handlers as the
existing individual methods. Kernel-reported peer PID comes from the chosen
listener; a payload cannot choose its channel or fall back to another contract.
The listeners, journal, physical owner lease and pending attempts stay on self.
No listener/background SQL writer is spawned; no SQLite transaction or worker
Store mutex crosses IPC await. Cancelling an accept retains the same listeners.

Dispatch refuses before this process's own known new admission COMMIT, not from
cached authorization or existing rows. Original startup budget remains wall+
monotonic20s. After an issued Handoff, bounded observation keeps the same attempt;
the handlers still enforce timely Handoff mutation, exact peer/pins/token/nonce,
current owner/root/action and original completion. Routing never creates a grant.
An incomplete control bind stays disabled while Handoff observation is available;
it never aliases Ready/Handoff. Capture uncertainty remains on the original
execution, independently of the latest request reason. Existing individual
serve methods preserve their checks and use these same handlers.

Three real local IPC tests PASSED on Linux: each channel without waiting for a
different listener, cancelled accept plus competing Handoff/control callers,
and disabled control without fallback. They use actual same-process test IPC
peers and marker JSON, not original worker Active, business authorization or a
positive migration/workflow proof. Windows all-target updater+worker Clippy
(external SQLite/validation) PASSED. Four synthetic evidence-reader tests now
require66 negative mutations, including noDispatchFromCachedAuthorization.
The native opaque original-object fixture calls serve_next before admission and
requires refusal without accepting IPC/SQL. New native execution remains pending;
the synthetic reader tests are not evidence of that execution.

Full local1211/18 ignored/138 groups/contracts/typecheck/UI PASSED, compiled
schema26, report `.winbridge/updater-dev/local-20261106-214816-25221f06/report.json`.
Debian free13,610,504,192→13,581,144,064 bytes. Linux bundled-SQLite/validation
all-target updater+worker Clippy PASSED; MSVC result above uses external SQLite. No SDK25 SQL/coordinator/dispatcher port:
SDK25 uncertainty client remains frozen8edf0a1 and its full Windows task is live,
context `/home/user1/winbridge-sdk25-205/.winbridge/updater-dev/20261107-024642-74666255/accepted-run-info.json`.
Frozen previous mainb7e52ef full Windows92239cd3 PASSED486/34/4/2,
19 files twice/8 coverage refusals/all9 control tests; report SHA256
2542a4956148d02039a244afadfbce2deec561dffa68e69a43aee28faa44d076.
Windows free58,678,296,576→58,303,660,032 bytes. Installed source48/
generation47d2d8e3 unchanged/.205 connected/idle0/errors=null after that task;
no windows to close, normal worker/controller remain. That gate does NOT cover
the dispatcher. New native guard/full must use a clean frozen dispatcher source.

Next: connect a dedicated8MiB fresh owner entry to actual creator attestation,
original worker authorization, one admission and this dispatcher. Retain the
same object on per-request error/caller loss; do not return/drop the owner after
unknown effects. Add authenticated abort with known durable cleanup/custody and
lease retirement before advertising a provider. Test the real SDK25 original
Active before Main33's deliberate new-owner probe; preserve old cold owner6/
parent5 refusal and existing full Main33 ownership checks. Never attach from
cold JSON/SQL, normalize epochs, reuse an unknown Start or unlock generic callbacks.


Frozen dispatcher source00ddaebe3d61adbb97331211902e07d2e0c32d57 exported clean,
archive SHA256b6baba4d6ebd56710107fe7a089f2db31a54007341e0b03ef8686641e9d84c15.
Native guard01c26068-133f-477d-ab5e-a15bcba35616,
run20261107-025813-c51873f0 PASSED66 negative audits/3 files verified twice;
new noDispatchFromCachedAuthorization refusal executed on the actual opaque
original object before admission. Owned processes/Jobs drained; installed
unchanged/connected/idle0/errors=null after guard. No windows to close.
Authorization server/role/Start history remain SYNTHETIC; original Active/peer
positive, production bridge Start and mixed workflow NOT proved. Report SHA256
b4b64001e055a5d39ff3944f79d60ea9cdf0a0cae9209ade414a3b5b484867b3;
proof SHA256b9e24adc91b935224d13359594a90d04e7af275a9d7b7e2c8a13bf56d7931c9c.
Windows free57,913,196,544→57,925,488,640 bytes. Context
`.winbridge/update-preparation/worker-authorization-20261107-025813-c51873f0/run-info.json`
is terminal; never resubmit it.

Full Windows on that SAME dispatcher source is RUNNING, task5f1c8a00-b65e-4e5b-8c00-2e29017647fa,
run20261107-030051-e6c79926, original context
`.winbridge/updater-dev/20261107-030051-e6c79926/accepted-run-info.json`.
Observer session17543 remains live. Observe SAME task if its handle is lost;
never submit again because observation timed out. Then independently audit with
`.winbridge/bridge-admission-205/audit-dispatcher-full-sdk26.py`, source00ddaeb,
output a fresh `bridge-dispatcher-sdk26-full-independent.json`. It requires all3
actual IPC dispatcher units and all9 control tests plus older lease/parent/
Handoff/Ready guards. The native guard above does NOT execute those3 dispatcher
units, so actual Windows named-pipe cancellation/routing remains pending here.

SDK25 uncertainty client8edf0a1 full Windows6d44652e PASSED461/34/4/2,
19 files twice/8 coverage refusals/all4 pure client tests; source-bound closure
is in bridge-live-control. No dispatcher/SQL26 port. Its terminal context must
not be replayed. Normal worker source48/gen47d2d8e3 stays installed.
Next remains dedicated8MiB actual fresh owner entry/provider/Start/abort and
phase-specific custody, then genuine mixed-SDK/U2–U4; future=None/install off.


Frozen00ddaeb full Windows5f1c8a00/run20261107-030051-e6c79926 is terminal:
PASSED489 updater/24 ignored,34 control/7 ignored,4 startup/2 CLI, desktop and
four artifact identities. Independent19 files twice/8 coverage mutation refusals;
all3 actual Windows named-pipe dispatcher tests and9 control tests ran. Report
SHA256a97149993157644e82f648781a860ff35fcce87f5f225afb0deeb9df6da5b052,
free57,845,198,848→57,429,975,040 bytes. Installed source48/gen47d2d8e3 unchanged,
.205 connected/idle0/errors=null, no windows to close. Never replay that context.
New owner entry is separate work: [source/tests/next](bridge-entry-2026-11-07.md).
