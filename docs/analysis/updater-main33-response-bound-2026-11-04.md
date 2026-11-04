# Main33: private supervisor reply exceeded the legacy32KiB client cap

2026-11-04/.204. Task `f521d937-fd9e-4e43-990d-d53673e38edd`, run
`20261104-134606-79ee0a71`, Aaf553e9/B04d7d1e/C2fcc49a, base60f510c,
worker19/updater25, explicit full. Failed1 after2436.147s (40m36.147s).
Full Main33 remains open; successful second finalization/keeper is not claimed.

All earlier boundaries passed. The second final backup succeeded with the8MiB
export thread and authenticated retirement of legacy Main fault environment.
B→C files were prepared/replaced. W2 Ready72.473s/StateOwned91.539s and actual
new controller session were confirmed. During second lifetime Ready-loss
observation, the client failed `Supervisor response too large` before accepting
the response DTO. Original first lifecycle remained successful (Ready66.083s/
StateOwned81.606s, independent Active and keeper).

The transport allowed the server to serialize/write replies up to the generic
1MiB frame cap, but its client silently imposed32KiB after already allocating/
reading that frame. Later versioned views include more original controller/
lifetime/keeper bindings and paths; no new process grant follows from a larger
observation. The rejected frame's exact byte count was not logged, so it is not
reconstructed or invented here.

## Prepared correction

- Requests retain32KiB; responses have an explicit64KiB limit on both writer and
  client, within the unchanged generic1MiB frame cap.
- Both request and reply readers validate the little-endian length header before
  allocating or reading a payload. Invalid/zero/oversized frames fail immediately.
- Errors identify direction, actual bytes and limit. Content-free diagnostics
  report only growing reply sizes above32KiB, without tokens/paths/payload.
- Same-user/PID/nonce validation, exact action versions, timeouts and no-replay
  policy remain. Server replies above64KiB are refused before sending a frame.

Four real-stream regressions cover32KiB request and64KiB reply exact boundaries,
reply growth beyond32KiB, oversized writes with no bytes sent, malicious headers
without bodies, and no second command after an invalid reply. All7 transport
Linux tests passed. Daily updater-dev also passed413 updater/32 control/4 startup
tests (4+3 ignored), with stage wall26.807/93.429/45.459/49.196s including compile.
Linux and Windows MSVC all-target Clippy passed.

Focused native task `e1906572-5328-4585-baef-a71134a8ff1c` passed all5 supervisor
tests on clean ffc1ecc: four frame regressions plus the actual busy named-pipe
case. Native logs show accepted32769/65536-byte replies, limit65536. Cargo/test
wall7.658s, execution0.42s. Two ready files verified twice; report SHA
`808adb332417eb36303949ac4f49b69e0f3068aae44da1d0a4aae3233fb41302`.
Windows free66.447GB before/66.342GB after. No network, desktop, installed update
or full workflow in this focused check.
Full successful two-generation validation still needs a fresh frozen run.

## Retention

140 ready files verified twice; report SHA
`99a3397aa5984d2e194c19b8302d462fffd150e3a0bb79901c4502663f492ed2`.
Original native exit confirmed, executionBodyCompleted=false, archivalOnly=true.
Automatic archive10 passed, oldPathsNotRewritten=true; plan SHA
`230bec39e9b03f4eda1adf928fcb31e8422c872eeeedfbd4ba0d972347d7edb8`.
Installed source48/genf0a8d843 unchanged. Fixture controller9908 stopped by the
original runner. Preserve this failure; never replay its lifetime Start or renew
its activation deadline. Normal worker only; no desktop/test windows.
