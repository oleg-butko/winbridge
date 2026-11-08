# Direct keeper closing and normal abort exit

2026-11-07/.204. Component implementation; Windows execution pending. Public
install remains off and the advertised future bridge capability remains None.
This implements closing/retirement from steps6–7 of
[the abort plan](bridge-abort-closure-2026-11-07.md), with an observation-only live
witness. It does not yet implement the next-owner admission or versioned launch.

## Behavior

- A distinct frozen `keeperBridgeClosingVersion=1` namespace carries the exact
  original creation, abort correlation, historical owner/schema and receipt
  digests. The no-SQL variant carries the same worker-confirmation digest and
  makes no claim about a current database owner.
- Only the actual retained created child can report to its original keeper.
  The keeper stores that report before ACK. A lost return permits only Observe
  of the same report; copied worker/sibling reports are rejected.
- After positive ACK, the fresh process rechecks the same peer and current
  cleanup subject. SQL retirement first requires exclusive original authority,
  attempt and action references, then closes the same SQLite connection before
  dropping the OS lease. SQLITE_BUSY retains that connection and its authorities.
  Entry input and creator pins are dropped before normal CLI exit.
- The keeper observes exit using its original `Child::try_wait`, and the original
  worker additionally checks its held child pin. A serialized observation, PID
  lookup, missing process or forced termination cannot grant the live witness.
- The existing V1 slot remains single-shot. Closing suppresses stale
  successor-confirmed custody retirement. No new process is authorized by this
  component, including after successful normal exit.

## Verified locally

Full Linux: **1256 passed,18 ignored,138 groups**; schema26, generated contracts,
TypeScript and UI build passed. Workspace/all-target Clippy passed for Linux and
Windows MSVC. The three new real SQLite/OS-lock tests cover exclusive retirement,
outside authority/gate references and a genuinely busy SQLite connection. Nine
new pure closing/observer tests cover correlation, sender, lost ACK and monotonic
observations. Logs and exact timings are retained in
`.winbridge/bridge-closing-204-2026-11-07/`.

## Windows scenario prepared, not yet proven

`scripts/run-update-bridge-closing-native.py` builds the actual updater CLI and
runs the ignored exact native closing test. It uses only local IPC/filesystem;
the ordinary installed worker executes the recipe, desktop is unnecessary, no
windows or TCP listeners are opened and the installed runtime is not changed.

The test deliberately waits beyond the original20s startup deadline without
renewing admission. It loses the first closing ACK, rejects worker and sibling
report relays, observes the same report, requires actual CLI exit0, checks input
pins released after that exit, and refuses a fresh V1 launch. Its strict reader
checks receiver logs, CLI diagnostics, source-bound image descriptor and report
digests, including28 negative mutations. Test-only role history, Start,
authorization and no-SQL worker confirmation are synthetic. Therefore a passing
result will prove this component's native closing/exit behavior, **not** genuine
application SQL abort, mixed SDK25→26, production Start or end-to-end updating.

Run against a clean exported source archive:

```sh
python3 scripts/run-update-bridge-closing-native.py \
  --source-archive /absolute/path/to/winbridge-source.zip \
  --controller-config .winbridge/controller-snapshot.local.json \
  --cache-root 'K:\_proj-26\winbridge\cache\validation-v1'
```

Observe the same accepted task after an unknown return; never blindly resubmit.
Run explicit Windows full checks on the same source after owned cleanup is known.

## Next required work

Backport only the frozen client/keeper contract to genuine SDK25, without its
opening schema26 SQL. Implement a separate versioned launch that binds the next
original request to the live retained closing slot and retains old correlations.
Then check historical selected parent5 separately from actually closed current
owner7/schema26, under the one retained lease before backup/migration. A same-schema
next admission acquires epoch8; cold owner6/parent5 must still be refused. The
no-SQL result must never invent that current-owner proof. Preserve max-two-keeper
custody and reset old successor-confirmed state before any new child creation.

Production provider, complete action families/phase custody and genuine mixed
workflow/U2–U4 gates remain necessary before advertising the future capability.
