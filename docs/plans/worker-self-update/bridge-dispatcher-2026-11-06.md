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
