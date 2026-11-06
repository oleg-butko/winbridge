# SDK25 original Handoff client and late same-attempt observation

2026-11-06/.205. Selective protocol/client backport from main SDK26e4e713d.
Worker journal19/updater25 stays unchanged. No SDK26 journal/coordinator/Active
receipt logic is copied. Future capability=None/install off; no Handoff effect
permission, live control interlock or mixed-SDK completion is claimed.

Client requires its internal actual Ready reply, original keeper ReadyConfirmed,
reserved original worker authorization and same held created process. One random
Handoff nonce/binding is stored before await; never resent after unknown ACK.
Observe uses same original process/peer/context/nonce and may confirm a timely
commit after startup expiry without creating another attempt or renewing20s.
Changed receipt/nonce/Ready/process and regression to Pending are refused. No
future Root/SQL layout or arbitrary paths occur in the frozen DTO; no updater
SQLite is read by this new client. Fixed startup/control endpoint UUID shapes
use separate SHA256 domains, control endpoint binds whole original Handoff.

Two additional metadata tests cover10 changed bindings,5 changed replies, strict
future Root rejection, late timely receipt vs expired new mutation and per-nonce
endpoint separation. Metadata is synthetic: no actual original live worker,
positive Handoff COMMIT/provider/Start or mixed-version proof is claimed.

Full local1178 passed/17 ignored/138 groups/contracts/typecheck/UI passed; report
`.winbridge/updater-dev/local-20261106-162842-90c0d630/report.json`.
Debian free22,650,679,296→22,673,674,240 bytes. Linux/MSVC updater+worker all-target
Clippy passed; main logs `.winbridge/bridge-admission-205/bridge-handoff-sdk25-clippy-{linux,msvc}.log`.
New full Windows on this SDK25 source pending. Prior Ready sourcee96700f full
Windows272081b6 PASSED455/34/4/2/19 files twice/8 coverage refusals; it does NOT
prove this subsequent Handoff source. Main SDK26e4e713d native no-COMMIT guard
passed63 mutations/3 files twice, synthetic authorization server/role/Start;
full Windows main snapshot currently running.

Next: actual fresh startup entry, live action/owner/phase interlock enforced on
all same-owner callbacks, exact abort cleanup and retirement of startup pins only
through known Handoff/phase custody. Actual live fixture must run old worker/
keeper BEFORE Main33's deliberate later-owner OS-lock probe; never rewrite its
final cold6/parent5 into a positive case or reconstruct Active from snapshots.
Preserve6s/20s/240s budgets, actual25→26 migration/old-reader refusal, same-attempt
unknown-outcome observation, owned process cleanup/max2 keeper proof and full
U2/U3/U4/install requirements. These component checks do not replace them.

## Frozen native client closure

Clean a27e0312890db7343764c2ffd38db61f09125f1f, full Windows task
b24a2046-90fb-4c49-9e2c-f6aec6f40a15/run20261106-214957-e92942a4 succeeded0:
457 updater/22 ignored,34 control/7 ignored,4 startup/2 CLI,desktop/four clean roles.
Independent19 files twice/8 coverage mutation refusals; both new Handoff wire
tests ran once. Report7d0f7643be914c08441362648f2029ec060130f9b0033bd35f4f05db1fe9c69b.
Windows free61,196,959,744→61,401,899,008 bytes. Installed source48/gen47d2d8e3
unchanged, .205 connected/active0/maintenance/recovery null. Leave ordinary worker/
controller running; no test windows opened. Main e4e713d full366dd1fe also passed
474/34/4/2 separately. Neither gate proves positive live Handoff/control/mixed SDK.
The subsequent b47b8dc cache-only backport has its own pending native gate.
