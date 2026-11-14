# Desktop drain: потеря тела ACK

2026-11-13/.205, test/desktop-drain-lost-ack-205. Base882def1 содержит typed
WRITE_DATA image-check fix, его full gates пока наблюдаются отдельно.
Actual963990d GUI Save/Exit/drain/reopen proof не доказывает этот новый fault.

Private native worker fixture посылает original v13 DrainCandidate frame ровно
один раз, через обычный authenticated supervisor connect, от SAME original
parent process. Дожидается только4-byte bounded response header и закрывает
stream, не читая ни одного body byte. Это отличает потерю ACK от преждевременного
закрытия до чтения request/PID сервером. Тело не парсится и не создаёт admission
claim; далее только original status observations до Quiesced. После известного
Quiesced выполняется отдельная duplicate/no-op проверка исходной попытки.

Published marker не содержит token/request payload: только hash исходного frame,
original parent/server stamps, supervisor revision и реальные header/body byte
counts. Independent reader связывает их с original supervisor/worker/outbox и
всеми3 SQL drain receipts; новый cold driver из них не создаётся.

Все прежние реальные проверки остаются: early SQL/worker refusal, Saved queue,
original GUI kernel Exited, retained gate/state/image handles через root transition,
foreground/background refusal, original abort Released/Stopped, Unicode reopen
и whole owned Job retirement. Ни timeout, ни production/source/GUI dispatch,
ни replacement/keeper admission не расширяются. Response-header RPC budget не
возобновляет исходный Save/Exit deadline и не разрешает повторить request.

Fmt и data-only reader2 tests/38 negative mutations passed. MSVC all-target,
new source full component gates и actual native GUI fault ещё pending.
Public installation/prepareExitContract остаются off/null, SDK27 не переносится
в main. Результаты предыдущих источников этому fault не приписывать.

## Fixture corrections found by Linux full runs

Base882def1 Windows full task03512fa6 succeeded0,71 files twice,
report1d0f0338ab9fdc0f8a6251d1075c655a1e606de0ca4b8f5a433254ed59528ae3.
The14 native runtime-files cases include the corrected mapped-image case.
Original native data read separately (no replay) confirms legacy READ+DELETE
allowed, corrected desktopOwnerAllowed=false/native32, writeData native32,
original Unmap and owned suspended loader Job retirement.

Two Linux full attempts are retained as FAILED, not credited: parallel2
`.winbridge/updater-dev/local-20261113-193422-265a0874` in mapped-image WT
expired the5s controlled-gate staging wait; isolated exact recheck passed1 test.
Serial1 `local-20261113-195047-0ed8ae68` got TimedOut/cleanup_verified but the
1.5s tree command expired before its nested child printed a PID. Existing code
correctly reported the early timeout; that run did not exercise descendant
cleanup. Both failures are outside the new Windows-only access-mode change.

Only fixture inputs are corrected here: gate staging budget15s, actual mailbox
response assertion still2s; tree command20s, nested child still60s. The same
TimedOut, exact child no-longer-live, cleanup_verified and duplicate/no-replay
assertions remain mandatory. No production/startup/ownership timeout is renewed
or relaxed. A new source full run must validate these corrections; old reports
remain preserved with their actual failed outcome.

## Compiler fixture root cause established from original output

Serial full8ce9dc4 still failed with20s command budget. Diagnostic commitde541e4
retained original fixture `/home/user1/winbridge/target/debug/deps/.tmpJrHFOr`.
Its actual stdout contained `test compiler::compiler_process_helper ... ` before
`compiler-child` on the SAME line. Child PID341870/birth14315985 existed, parent
PID341866, TimedOut/cleanup_verified=true; both were no longer live. Missing
prefix match did not mean child absence. Old1.5s budget was not established as
the cause. Serial libtest formatting caused the parse failure.

47415fe moved only the machine PID marker to stderr and restored the original
1500ms tree command timeout. The diagnostic closure then exposed its own TempDir
capture/drop error before duplicate lookup;31dc1eb changed it to an explicit
match, retaining the original directory only on an actual failure branch.
Current corrected case passed with both1 and2 test threads (same compiled binary,
1500ms timeout, same exact child/cleanup/duplicate assertions). No production
or startup deadline changed. Gate staging15s/mailbox2s is a separate fixture fix.

8ce9dc4 Windows full task04023915 succeeded0,71 files twice,
report52073b4364a9cda7818c3dc54c67fd340a8f48dcbf97b33d5dbf6999a1956b15;
Windows15544725504→15006445568 bytes. Frozen source8ce9dc4 actual GUI ACK-body-loss
run20261114-012912-b9ff871d now pending; do not submit again. It does not contain
the later Linux-only integration fixture parser change; scopes stay explicit.
New full Linux validation of31dc1eb remains required, not credited from failed
runs. Original retained failure and every failed report remain preserved.
