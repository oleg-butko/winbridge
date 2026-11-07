# Keeper forward launch на настоящем SDK25

2026-11-06/.205. Worktree `/home/user1/winbridge-sdk25-205`, branch
`feat/bridge-client-sdk25-205`, base15fef76, journal SDK25 без изменения номера или
ослабления old-reader refusal. Эта ветка нужна для настоящего old-worker/new-updater
gate; migration/admission SDK26 развивается в основном worktree отдельно.

Добавлен отдельный strict `KeeperBridgeLaunch1`: authenticated original-child
Probe/Start/Observe/ConfirmReady. Launch ticket содержит session/launch UUID,
image/config/envelope/output file evidence, private token и original20s deadline.
В нём нет будущего updater Root, SQLite rows, путей или произвольных argv.
Debug/token hashing сохраняют private correlation, unknown fields отказывают.
Legacy launch1/2 и discovery1 envelopes не менялись.

Keeper использует **тот же** `Machine`, original slot/child/excluded Job. Typed
protocol identity связывает слот с legacy1/2 или bridge1; reserve выполняется до
любой OS create. Known failure/unknown create/exit не позволяют другой Start.
Exact повтор читает original outcome, не продлевая budget. Authenticated Probe
и bad Observe не резервируют и не очищают слот. Проверка actual peer/Job/custody
остаётся прежней; keeper не открывает updater SQL.

Новый create использует fixed `update-bridge/<session>/supervisor` и pinned
`winbridge-update.exe`, `bootstrap.json`, config и output. Actual descriptor и
bootstrap-support query должны подтвердить тот же pinned image и bridge1.
Unsupported/marker-negative image не получает новый CLI flag. Единственный
набор аргументов — config, `bridge-internal`, original session/launch/token;
создание исключает обе existing Jobs и сохраняет actual child/readers.

**Не завершено:** trusted worker preparation/consuming client, fresh SDK26 CLI,
flat Ready/Handoff и live control interlock. Fresh updater продолжает сообщать
futureSchemaBridgeContract=None; фактический bridge Start пока отказал бы до
создания coordinator. Probe Available означает поддержку launch envelope,
не full updater compatibility и не разрешение effects. Windows execution нового
keeper path ещё не выполнен. Public install выключен.

На Linux12 launch unit tests passed: existing legacy6 +new bridge6. Проверены
оба порядка и все create outcomes для общего слота, no replay/deadline renewal,
readonly Probe, cross-protocol Observe/Confirm refusal, bad scope/files/expiry,
wire unknown Root/path/argv и token redaction. Creation здесь synthetic;
это не native original process/Job/Ready proof. Updater all-target Linux/MSVC Clippy и generated TypeScript (strict standalone
tsc) passed. Daily updater-dev passed430 updater/32 control/4 startup/2 CLI (7 ignored total). Debian23,066,361,856
bytes free перед проверками, основной target повторно используется; новых Windows
прогонов на этой ветке пока нет.

Final daily report:
`/home/user1/winbridge-sdk25-205/.winbridge/updater-dev/local-20261106-053833-08c7cb3e/report.json`.
Free22,950,821,888→22,947,143,680 bytes. Final12 launch tests include both legacy1
and2 in both bridge orders and all create outcomes. Additional strict-wire negative
found serde unit Probe accepted extra fields despite enum deny_unknown_fields.
Changed Probe/Available to empty struct variants (same JSON shape), verified unknown
request/response fields and duplicate version rejection; final12 passed, updated
MSVC Clippy and strict generated TypeScript/check passed. Initial failed test and
all logs retained under main `.winbridge/bridge-admission-205/sdk25-*`.
No new Windows test run or installed runtime/config modification in this branch.

Next source checkpoint implements [original-session preparation/consuming client](forward-bootstrap-2026-11-06.md).
Bridge Probe now includes predecessor identity from original retained handle;
Start still requires that same predecessor exited, no SQL/cold PID adoption.
Full local1164/17 ignored/138 groups/contracts/UI passed; native new file sharing
and actual mixed-SDK workflow remain separate.
