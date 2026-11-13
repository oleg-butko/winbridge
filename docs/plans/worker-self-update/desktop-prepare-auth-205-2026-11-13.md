# Intent-aware GUI preparation: текущая разработка

2026-11-13/.205, feat/updater-desktop-prepare-auth-205, основа51e6c0a. Работа
изолирована; main остаётся SDK26. Не устанавливать этот WIP в ordinary runtime.

База51e6c0a прошла official full local1387/19ignored/142groups +contracts/TS/UI;
Windows97ecc0bc-2d1e-46f2-b478-18b2419f1658/run20261113-095615-835a361e succeeded0,
61 файлов дважды, reportSHA c71523563185b80ab96feff65a941c6b0ced5913c086c12060fc49e3ee2e758b.
Updater602/state12/file7/coupled3/Tauri build passed. Windows GUI/network/install
false. База НЕ содержит новый receiver/auth/frontend этой ветки.

## Новый source

Отдельный broker inspection2 не меняет reservation-only v1. Парсинг маршрута
выбирает версию, typed parser затем читает исходные bytes: duplicate/unknown
fields не теряются через JSON Value. Вход разрешён только исходному OS peer GUI
под live broker reservation. Strict SQL27 reader сверяет committed intent,
историю и runtime baseline. Original root revision/owner/epoch/config, supervisor,
worker, session и исходный deadline должны совпасть. Только SaveIssued даёт
PrepareSave, только ExitIssued даёт ExitSaved. SaveUncertain/ExitUncertain не
выдают новую команду; наблюдение не продлевает срок и не создаёт попытку.

GUI receiver имеет отдельный endpoint, привязанный к runtime identity и
случайному primary session UUID. Исходный OS supervisor handle захватывается
до чтения payload. Настроенный normal worker независимо захватывается при
startup receiver, затем сверяется с fixed image/config и installed manifest,
связанным с actual compiled GUI descriptor. Worker/process из пакета не выбирает
этот сервер. Original worker handle не меняется после restart: нужен новый GUI
session. Manifest/worker/GUI read handles удерживаются, write/delete запрещены;
worker config проверяется кратким pin/hash и не блокируется на всю жизнь GUI.
Отсутствие manifest/worker не ломает обычный offline UI: control unavailable.

GUI attempt book хранит до64 tombstones без eviction и один active attempt.
Дубликат возвращает исходное состояние, не Save/Exit повторно. Admission
записан в памяти до renderer event. Frontend drains все queue scopes, основной
window ACK проверяет существующий attempt; ACK сам не создаёт authority.
Backend rechecks broker before/after файловой операции, сохраняя исходный
wall+monotonic deadline, store freeze и materialized file pin. Unknown ACK
не отменяет background save. Пока blocking save не вернулся, слот не освобождается.

Только retained SavedDesktopState + committed ExitIssued + original bindings
могут вызвать App.exit. Ответ ExitRequested не является OS exit proof. Expiry
до Exit освобождает file pin прежде store freeze; ExitRequested не размораживается
автоматически. Renderer показывает реальные waiting/freezing/saved/failure
состояния backend, после WebView reload восстанавливает admission barrier и
не повторяет Ready для уже Freezing/Saved. Ошибка IPC не снимает live barrier.

Shared InstalledSet metadata и DesktopSavedReceipt перенесены в protocol без
изменения JSON/SQL shape; прежние updater пути сохранены re-export. Миграция
остаётся schema27. Full profile добавляет desktop-control-contract; old guards
и SDK26 Main33 не ослаблены.

## Проверено и что дальше

Protocol routing1/origin delivery8 tests прошли; после shared DTO переноса Linux
all-target worker/updater Clippy-D warnings прошёл. Повторные protocol1/wire3/origin8 tests прошли, TS/UI также passed. Новые Windows-specific receiver/image pins пока не
скомпилированы: native full требуется до любых выводов о работоспособности.
В Debian отсутствует llvm-rc; системные инструменты не меняются, actual Windows
compiler доступен через ordinary worker runner. Debian available около9.2GB.

Нужны: Windows component full, actual GUI Unicode save/exit/reload/negative-peer
тест в отдельном runtime и original supervisor parent route. Затем physical
Exited writer должен потреблять SAME original process handle, headless disposition,
exclusive launch gate и continuous old/new image exclusion. Ни SQL запись, ни
PID lookup/свежий open не создают cutover custody. Launcher, public install и
genuine SDK25/26 compatibility остаются открытыми. prepareExitContract=null.

Ordinary worker48c834c/gen24c3972c active0 healthy и controller.205 продолжают
работать. Windows directories не удалялись; runtime/config не устанавливались.


## Native747eb70: обнаружен Windows-only compile error

Task2b9fd94c-8ad1-4402-ba8e-66e79d90de45/run20261113-102752-f237710f failed1;
initial-workspace-build cargo101/E0063: ConfiguredWorkerObservation::binding
не заполнил SupervisorWorkerBinding.endpoint. 3 файла failed report дважды,
SHA b5d2b1b11213df12cae6fb7a55fd68f71b3dd6ca0cf0ddf8ad322708a8040f45,
passed=false; никакого native GUI/receiver proof. Windows31,821,987,840→32,951,365,632.
Это source compile error, ordinary worker не затронут. Исходная попытка terminal,
повторной отправки её idempotency key нет. Linux747eb70 идёт на original source.

Fix вынесен в fix/updater-desktop-worker-binding-205:
GUI читает WorkerConfig под original config pin, запоминает stateDirectory,
instanceId и SHA. Update-control endpoint выводится через ipc::endpoint из этих
trusted inputs и independently observed server generation. Normal endpoint
должен совпасть с actual desktop config; reply binding сверяет instance/control
endpoint. Конфигурация не закрепляется deny-write на всю жизнь GUI.
TS/UI checks passed; native compile/full для fix ещё нужен. Старые archives,
Windows directories и source reports сохранены.


Native9b60caf/21184576-133c-46c4-ab43-5ec1e843ddbf,
run20261113-103416-1d30e3fd: initial workspace +Tauri receiver/session tests и
protocol/control groups passed. Updater lib-test compile failed101: private
Windows native_revalidation benchmark derived Serialize through parent import,
removed by DTO move. Fixed direct serde::{Deserialize,Serialize} in THAT test
module; no selector/assertion/guard skipped. Failed report verified twice;
full success не утверждается. Новый clean archive/native full нужен.


## a0d40e9 component gate closed

Native task5946ecc4-75be-446e-90fa-79f9e61a08a1,
run20261113-104327-5ac94e40, sourcea0d40e90e14e97dce844a008e3b0023bdc549144,
archive96bf19ec52ac7a640c6dbbcca1ed02452b8c992f96252eb1b880e233edb53c55,
manifest00e7a6015e6b2ff06eb4d48b63fc019993c44d0ff37f4f1769e9ecdc3a610b6f.
Succeeded0;63 files verified twice; frozen profile/provenance/effects checked.
Report0e1f6770451f27086d73f51068ef85a1675b2f5e84bb85bb08c289375a374f6f;
audit .winbridge/desktop-binding-205-20261113/native-full-authority-audit.json.
Updater602/35ignored, control36/7ignored, origin8, broker3, core state12,
file7/coupled3, control protocol1, Tauri session2, final/warm GUI builds passed.
Windows32,727,007,232→32,383,492,096 bytes. No GUI/network/install; prepareExitContract
null, query trap effects unchanged. Ordinary worker48/gen24c active0, healthy;
controller.205 unchanged. Failed747/9b reports and Windows directories preserved.

Original local747 full1390/19ignored/142groups, contracts/TS/UI passed,
Debian9,018,822,656→8,655,650,816 bytes. Sourcea0 adds only Windows binding/import
fixes. No actual GUI preparation/cancellation/reload/exit proof is claimed.
Next driver work isolated in feat/updater-desktop-driver-205; it is NOT covered
by this component gate. Public install, physical cutover/launcher and genuine
SDK25/26 compatibility remain open.
