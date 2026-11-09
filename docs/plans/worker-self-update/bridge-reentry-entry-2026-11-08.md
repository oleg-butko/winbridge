# Внутренний entry для V2 reentry

2026-11-08, .204. `bridge-internal` теперь выбирает отдельный V2 constructor по
закреплённым bootstrap bytes. Нового пользовательского update command/flag
fallback нет; stateless future/reentry support остаётся None. Публичная установка
выключена. Реальное исполнение всей V2 native цепочки пока требует отдельного
сценария с настоящим OriginalUpdaterSession.

## Загрузка

`bridge_entry/input.rs` хранит `Input<E>` и enum `Entry::Initial/Reentry`.
Config читается из того же bounded pinned handle, bootstrap — из фиксированного
`runtime/update-bridge/session/supervisor/bootstrap.json`. Путь не поступает из
wire. Заголовок только выбирает decoder: полный строгий DTO снова разбирается
из **тех же оригинальных bytes**, а не из Value map. Поэтому duplicate/unknown/
mixed fields не теряются при выборе версии и V2 не превращается в V1 metadata.
Проверки CLI/session/launch/token, SDK, installation scope и исходного config
identity/hash/bytes общие. Обе версии сохраняют read pins до закрытия actor.

V1 остаётся на прежнем `attest_current_bridge_creation` и том же owner loop.
V2 идёт только в `attest_current_bridge_reentry_creation`; nested original DTO
не передаётся V1 native factory. Это read/dispatch refactoring, а не перенос
SQL/creator полномочий между версиями или восстановление их из файла.

## V2 owner loop

Один прежний dedicated owner thread хранит исходные creator/process/input pins,
worker nonce/early abort listener и SQL actor. Ошибка подготовки worker receiver
передаёт тот же opaque failure обратно в actor; bind не повторяется. SQL admission
вызывается один раз. Неизвестный COMMIT наблюдается через тот же attempt; нового
open/migrate/claim/admit после ошибки нет.

Loop обслуживает Ready в исходном startup window, затем abort/cleanup наблюдения
после expiry. При несуществующем cleanup listener остаётся прежний abort receiver.
Прямой keeper V2 report/ACK и original SQL retirement используют соединённый
no-admission handler. Нормальный0 возможен только после true retirement результата
и повторной проверки независимых entry pins; actor и затем Input явно drop до
return. Повреждённый input/неизвестный close удерживают прежние ресурсы. Повторные
ошибки получают backoff1→2→4→8→15s, чтобы не создавать idle spin на постоянном
scope failure. Reporter сохраняет token redaction, state/change/15s diagnostics.

Этот entry пока обслуживает Ready и no-admission cleanup. Handoff и abort
**committed** admission ещё не соединены; diagnostics отмечают оба false. При
таком исходе loop сохраняет оригинальные ресурсы, не выдаёт успех и не подменяет
его V1 abort. Initial/no-owner-write, V2 current-owner succession, providers и
mixed U2–U4 остаются обязательными продолжениями. Discovery не включать только
по факту появления entry.

## Проверки

Пять reader проверок прошли: прежние V1 cases плюс positive V2 fixed pinned input
и12 negative V2 variants (дубли root/nested fields, mixed/missing/wrong version,
CLI/token/SDK/config mismatch, hardlink/limit). SQLite и installed-updater sentinel
не открывались/не менялись. Native entry ещё не доказывается этими data/read tests.
Полный local1320 passed/18 ignored/138 groups: build27.093s, tests299.313s,
contracts0.848s/typecheck7.025s/UI1.811s. Linux all-target Clippy37.08s прошёл.
Окончательный MSVC all-target Clippy прошёл47.74s. Scaffold409/links прошёл.

Предыдущий frozen240 gate taskd5d2825f/run20261109-024605-008a2014 завершился0:
635 passed (updater581/35 ignored, control34/7 ignored, abort8, opening3,
startup4/CLI5). Независимо проверены23 files twice/24 selector mutations,
включая actual local IPC bind/call; async test names учитываются при извлечении
из frozen source. Report SHA
7b711d7cb143d3f2be75903c83e1d7edf1174d03934ffa02bcf5718ea3bee2dc.
Build80.889s/warm1.451s, updater487.823s/control208.893s/abort4.163s/
opening1.821s/startup19.193s/CLI16.239s, desktop47.280s/warm2.568s.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors null;
окон нет, обычный worker/controller оставить работать. Этот component gate
не объявляется native joined-session/mixed proof; pending240 задач больше нет.

## Windows-проверка8ca и найденная ошибка запуска

Frozen8ca1f86 task9eeae6ec-3486-44e2-afa6-898b7607aa2e,
run20261109-031908-4904e160 завершился0:637 passed, включая583 updater,
34 control,8 abort,3 opening,4 startup,5 CLI. Независимо проверены23 файла
дважды и24 отрицательные подмены selectors; все пять entry reader tests
найдены в исходном архиве и реальном log. Report SHA
4b2a5ea4d843ca00ac6b4722f01f5b6d672f5718ecfd867d8fbd4ed9d9c03b76.
Build49.762s/warm1.680s, updater486.168s/control198.061s/abort3.927s/
opening1.681s/startup18.886s/CLI17.565s, desktop18.091s/warm2.011s.
Обычный installed source48/gen47d2d8e3 не изменён, connected/idle0/errors null;
окон нет, worker/controller оставить работать.

Дополнительное ревью при переносе receiver в SDK25 выявило ошибку стыка:
keeper `create_mode` использовал `bridge-reentry-internal`, отсутствующий в CLI.
Component gate выше не исполнял этот native Start и потому её не выявил.
Producer переведён на общий `bootstrap::bridge_internal_arguments`, который
формирует `bridge-internal` и для V1, и для V2. CLI использует ту же operation
константу; полный pinned wrapper по-прежнему выбирает отдельный V2 constructor.
Новое поведение не подменяет creator/authorization и не ослабляет discovery.

Actual CLI regression передаёт именно аргументы keeper builder в собранный
executable, проверяет вход в проверку identities до config/SQL, отсутствие
state effects и утечки token. Это проверка argv dispatch; настоящая original
session и весь native Start ещё остаются непокрытыми. Исправление сделано после
архива8ca, поэтому637 не объявляются его Windows-проверкой.

После argv fix прошли6 actual CLI cases (9.16s), включая общий keeper builder
→actual internal CLI; Linux34.07s/MSVC47.00s workspace all-target Clippy,
fmt/diff checks. Отдельная Windows CLI-проверка этого исправления завершена ниже.
SDK25 receiver backport2892ad0 отдельно прошёл actual Windows IPC/normal0;
[его границы и результаты](sdk25-v2-receiver-fixture-2026-11-08.md) не означают
готовность всей новой updater session. SDK25 fixture находится в отдельной
ветке; main сохраняет updater schema26.

## Actual Windows argv/CLI проверка — завершена

Frozen7b5857b56b6a3d8d67c8a4f788c831874501c6db task
13f9c126-075f-4724-a3ef-aa37565b59b3/run20261109-034933-a3a09679 завершился0.
Шесть actual CLI cases passed/0 failed/0 ignored/0 filtered: body7.32s,
Cargo53.242s. Вызван именно общий keeper argv builder; actual CLI дошёл до
internal identity validation до config/SQL. Независимо дважды проверены report/log,
точный selector без фильтров, все6 имён из frozen source и actual query schema26/
sourceCommit/manifest/clean build/managed probe cleanup. Report SHA
0e260807d6dd8b570d358e047996ecfbb7a63c06b187a2a4c702e770c894f33c.

Archive:
`/mnt/hgfs/shared/WinBridge/sources/argv-cli-204-2026-11-08/winbridge-20261109T034832Z-7b5857b-8c29a564.zip`;
SHAa5aed1a5736ac8815ba68b3188b5c1799a19db526911928ca2f187459da8c3ee,
manifest SHA33ae1a9ace2ed129903fd659ba1d345b51490222e4f599094c318f912058e688.
Context/auditor:
`.winbridge/argv-cli-204-2026-11-08/native-20261109-034933-a3a09679/`;
driver `.winbridge/argv-cli-204-2026-11-08/run-native.py`.
Installed source48/gen47d2d8e3 unchanged, connected/idle0/errors null; no GUI/network,
обычный worker/controller оставить работать. Все упомянутые задачи завершены;
не повторять их из-за старых pending-строк в исторических checkpoint.

Ограничения прежние: это actual argv/query/no-effects proof, не native creator/
OriginalUpdaterSession/SQL retirement/mixed workflow. SDK25 receiver code2892
и docs37385b1 сохраняются отдельно; его SQL25 не сливать в main. Далее —
SDK25 Rust client/driver при сохранении того же original worker context, joined
native проверка, NoOwnerWrite/committed abort/Handoff/current-owner succession/
providers/mixed U2–U4. Public discovery/installation выключены; внешнего блокера нет.
