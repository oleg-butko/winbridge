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
