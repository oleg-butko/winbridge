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
