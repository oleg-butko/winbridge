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
