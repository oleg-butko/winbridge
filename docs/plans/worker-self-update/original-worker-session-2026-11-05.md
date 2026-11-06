# Original worker session без updater SQLite

2026-11-05/.205. Реализация следующего блока
[future-SDK bridge](future-sdk-bridge-2026-11-05.md) после native query/files gates.
Код подключён к существующему bootstrap, native execution новой session пока pending.
Future bridge не объявлен: contract=null, production/public install остаются off.

`Worker::original_updater_session` создаёт `OriginalUpdaterSession` только из
actual sealed Active/loaded RuntimeGuard/actual process+Job и уже готовой
original update-control registration. Конструкторов из DTO, JSON, saved rows,
PID или старого report нет. Это подготовка, не updater owner/admission/Start.

Session удерживает original Active owner и process/runtime pins, обе exact
конфигурации (read handles), generation/incarnation, installation/scope,
request/source pins, launch-slot lease и private correlation. Correlation наружу
попадает только SHA в checkpoint diagnostics. Ни capture, ни require_current
не открывают updater SQLite. Worker Store authority проверяется прежним Active
witness; busy Store/mode/config/registration/recovery locks дают отказ без wait.

Expected installation/config/build/baseline берутся из sealed Active, проверенного
loaded descriptor и installed-set guard. Новый requested source валидируется и
сохраняется отдельно от loaded baseline. Обе конфигурации должны быть различными,
не иметь hardlinks, быть <=64KiB и иметь exact SHA/file identity. Windows handles
запрещают write/delete; Unix повторно проверяет inode/bytes/hash. Pins освобождаются
до освобождения original launch slot. Session не clone/serde; отмена I/O не
создаёт новый capture или fresh Start.

`prepare_next_update_supervisor` использует эту session. Отдельный trusted Rust
adapter `prepare_update_from_original_session` потребляет тот же original object
и проверяет фактический Worker Arc. Adapter пока сохраняет legacy same-schema
SQLite admission/Ready/control; применять его к будущей schema нельзя. Первичная
resident registration и legacy history/control остаются SQL-bound. Cold запуск
старого SDK на будущей schema по-прежнему должен отказать.

## Проверки

Portable config pins3 и Active/request5 tests прошли. Проверены wrong installation,
scope/build/config/baseline/request contract/source/key, changed inode с теми же
байтами, hardlinks, oversized/aliased configs, contention, lost Active/keeper,
recovery/stop и unchanged worker authority. Existing registration tests сохраняют
проверку slot ownership и no blocking Store lock.

Подготовлен отдельный `run-update-session-configs-native.py`: ровно3 Windows
config-pin tests в одном invocation, без network/windows/installation. Строгий
reader сверяет названия, Cargo argv, однократность и6 негативных вариантов.
Configuration proof не объявляет actual Active session или future schema.

Main33 fixture теперь до legacy admission эксклюзивно блокирует собственную
updater SQLite, подтверждает SQLITE_BUSY/LOCKED у независимого reader, затем
создаёт/rechecks actual session в worker B и отвергает второй capture/config
write. Worker authority/request неизменны. SQLite lock снимается и readability
подтверждается до admission. Весь probe — только update-validation; ordinary
production factory не открывает DB и не выполняет этот fixture hook.

Probe сохраняется в существующем `fresh_updater` phase data. Independent reader
сверяет actual worker/generation/context/request SHA, actual reader error и все
custody/cleanup flags;15 negative mutations. Новый Main33 source B с probe marker
обязан иметь proof; frozen старые sources сохраняют прежний контракт. Reader3
regressions и153 tests/32 reader suites passed; новый config reader1/profile3
также прошли. Native result не предсказывается по portable tests/Clippy.

Следующий Windows gate — config pins, затем новые frozen A/B/C и full Main33,
включающий bootstrap-support query и actual session под excluded SQLite reader.
Даже его успех не завершит fresh-updater-owned admission/migration, stable
Ready/Handoff/control interlock/abort proof и mixed-version gate. U2–U4 открыты.


2026-11-06: full local1150 passed/17 ignored/138 groups, contracts/typecheck/UI
build и Linux/MSVC all-target Clippy/-D warnings passed. Report
`.winbridge/updater-dev/local-20261105-204915-8290433c`, free23,735,324,672→
23,734,198,272 bytes. Финальные config guards (regular/nonempty/size) отдельно
перепроверены3 tests.154 tests/33 reader suites/profile3/daily6 passed.
Windows preflight9c36724a succeeded0: marker+lease only, no slot process,
worker17 reference exact,65,152,868,352 bytes free; перед Main33 нужен свежий
ownership check. Новый source пока не исполнялся на Windows.


## Native execution2026-11-06

Implementation `15fef766078dbb94c11261cc1816adfb14f68c04`; clean archive
`WinBridge/sources/original-session-205-2026-11-06/winbridge-20261106T091250Z-15fef76-9b2e7689.zip`,
SHA `c59c4fc27bed6248f11f8cd82e121eb4ddf4679d4336343517ad7cf397c109e9`.
Native config pins task061c6ac4-a777-4ccb-a943-58dac63a258c,
run20261106-091258-993d69a4 succeeded0:3 tests/6 negative audits/2 files twice,
report SHA `c33ff1c489e783422b429826f78887a3ec842b493aa9729497dde7fa6dafde71`.
Windows free64,978,870,272→64,984,715,264; installed worker unchanged.
Context `.winbridge/update-preparation/session-configs-20261106-091258-993d69a4`;
log `.winbridge/original-session-205/native-configs-observer.log`.
No windows/network; normal worker/controller left running.

После readonly ownership preflight9ef3ba17 принят full Main33
`40460000-7916-4523-aea2-bd4c4b60ebd9`, run20261106-091547-06e99520:
Afd0af5cb893e0f42fbfb6c0ce72d80c22a2416cc,
B2281a63574f2c1313a99cf6502a350813e67f99b,
Cddc4c3c8904b2c610a81a6d1465bf06e3351e284, base15fef76.
Worker19/updater25/explicit full, original6s/20s/240s budgets unchanged.
Windows64,984,600,576/Debian23,619,878,912 free before run.
Fixture controller65662 at.205:1144; normal8403 at1143 remains.
Context `.winbridge/update-preparation/main33-204-20261106-091547-06e99520`,
log `.winbridge/main33-original-session-205-2026-11-06/run-observer.log`.
**PASSED.** Same task succeeded0; original exit/leases and fixture controller exit0
confirmed. Independent audit143 files twice/102+10 negatives/15 session mutations;
actual original session under excluded reader proved. Installed worker unchanged.
[Final evidence/hashes/limits](../../analysis/updater-main33-original-session-205-2026-11-06.md).
Only normal worker/controller8403 remains; no windows. Next is fresh-owned migration/
admission and live Ready/Handoff/control; mixed-SDK/public install still unproved.
