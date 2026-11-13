# Original supervisor desktop driver

2026-11-13/.205, feat/updater-desktop-driver-205. Основаa0d40e9/224eb3b:
GUI receiver component full Windows5946ecc4/run20261113-104327-5ac94e40
passed63 файлов дважды, report0e1f6770451f27086d73f51068ef85a1675b2f5e84bb85bb08c289375a374f6f.
Это не native proof нового driver. Main23eb932 содержит только UI queue fix.

Driver создаётся только в actual Active supervisor process под его исходным
UpdateJournal/UpdateAuthority. Historical outbox возвращается как Observed,
не создаёт новый driver. Удерживаются original parent/self/GUI handles,
installed set/config pins, свежий journal permit и исходный monotonic deadline.
Readonly GUI discovery предшествует durable intent, а Reserve/Save — следуют ему.

Reserve выдаётся один раз; lost ACK можно читать тем же immutable spec.
Save/Exit memory flags выставляются до SQL issue и никогда не сбрасываются.
Только Fresh после COMMIT позволяет один frame. Успешный connection-only wait
удерживает тот же stream через SQL issue; новых command bytes при ожидании нет.
Наблюдение Saved проверяет exact session/intent/receipt и реальный bounded JSON
file pin. Pin/receipt сохраняются ДО ACK COMMIT: потеря ответа не теряет custody.
Неподтверждённый Saved ACK не даёт Exit. Unknown GUI/COMMIT не повторяет команду.

ExitRequested не считается OS exit. Наблюдается исходный kernel object без PID
lookup. После actual exit берётся exclusive launch gate; failed acquire оставляет
ту же попытку/handles. Private borrowed OriginalDesktopExitGuard требует original
exited handle, held gate и original pinned state. Только он принят новым private
Exited writer; boolean/receipt/холодная строка не создают этот объект. Guard
остаётся внутри original supervisor. Позднее наблюдение не продлевает dispatch.

Отдельный parent mailbox проверяет actual OS peer ДО payload, затем original
parent stamp/token/Active revision ДО любого SQL/status read. Legacy
SupervisorRequest/versions не менялись. Actor держит один immutable attempt;
дубликат StartSave возвращает состояние. StartSave и RequestExit используют
existing owned Work callback/journal, поэтому legacy Busy/status остаются живы.
Observe — metadata only; ObserveSaved/ObserveExit отдельно сверяют ту же попытку,
не отправляют Save/Exit. Replies не экспортируют физическую authority.

Пока typed read-pin/custody handoff не реализован, opted-in desktop workflow
не может запустить ReplaceRuntime или keeper retirement. Эти guards не меняют
legacy workflow без desktop attempt. Mandatory headless disposition ещё отсутствует;
Missing GUI endpoint не означает отсутствие процесса. Public install и
prepareExitContract по-прежнему выключены/null.

Проверено: parent protocol1, Linux all-target updater Clippy с bundled SQLite,
MSVC all-target updater/worker Clippy без linker execution, TS/UI build и24
profile tests. Новый native full ещё нужен. Actual GUI save/exit/relaunch,
delayed/lost ACK, wrong parent и scope faults ещё не выполнены.

Следующий изолированный native сценарий: новый local IPC-only test worker с
реальным RuntimeGuard/known installed manifest, actual supervisor launch/handoff,
tiny fixture source/candidate до CandidateVerified (не runtime installation),
отдельное заметное Tauri validation окно. Unicode command/delivery/workflow/
preferences ставятся в настоящие renderer queues; save ACK задерживается. Только
после original-parent StartSave/known Saved запрашивается Exit. Проверить SAME
GUI handle, SQL receipt, real state bytes и held gate, отказ foreground/background
launch до освобождения и восстановление форм после. Candidate является fixture:
это не genuine SDK/compatibility/installation proof.

Для этого нужен отдельный feature-gated worker validation hook/env namespace
(не менять Main33 fixture/SDK26 guards) и GUI validation scenario через existing
internal eval/probe helpers, без debugger port. Все процессы принадлежат новому
test context/Job; при unknown cleanup сохранить PID/birth/image hash/logs и не
переиспользовать слот. Windows directories не удалять. Ordinary worker48/gen24c
и controller.205 остаются прежними. Дальше — headless disposition, continuous
image exclusion/cutover transfer, keeper/launcher и genuine SDK25/26 coverage.

2026-11-13/.205: **47c6934 full component gate passed**. Native task
1f5325db-eede-4296-b862-75534d85f2d8/run20261113-113106-74795770 succeeded0;
65 файлов проверены дважды, report SHA256
0b2d9821b3e5e0557841e767fbae2362cf986f1f0c16d6c6c1f90188b24e9868.
Frozen archive/profile, all role provenance and query effects independently checked.
Updater602, worker-control36, desktop core12/file7/coupled3, parent protocol1,
Tauri session2 and all selected tests/builds passed. GUI/network/install false;
prepareExitContract=null. Ordinary worker gen24c3972c active0 unchanged.
Actual GUI scenario is separate WIP in feat/updater-desktop-native-205; this
component proof does not cover its new hooks or real Save/Exit/reopen behavior.

Local full: 1391 passed, 19 ignored, 142 groups; contracts/TS/UI passed. Debian free 8448966656→8397221888 bytes. Windows storage: `{'availableBytesBefore': 32283054080, 'availableBytesAfter': 31762501632}`.
