# SDK25 keeper: отдельный V2 receiver для смешанной проверки

2026-11-08, .204. Этот checkout нужен для последующей проверки настоящего старого
keeper с новым updater. Он не обновляет установленный runtime и не возвращает
схему SQL из main к старой версии.

## Что переносится

Из main переносится отдельный V2 namespace keeper: Start/Observe reentry,
attestation фактически удерживаемого created child и прямой ClosingV2
Report/Observe. Keeper продолжает держать исходные Child/Job/file handles;
пересланный worker report не становится report от созданного updater.
Неизвестный ACK требует наблюдения того же результата. Следующий Start остаётся
закрыт, пока не подтверждены исходное закрытие и нормальный exit ребёнка.

Версия worker journal остаётся19, updater journal —25. SQL-модели,
миграция25→26, admission/owner claim и V2 updater entry из main сюда не
переносятся. Это принимающая сторона и stateless inspector, без нового SQL reader.
Проверка чужого executable по marker/image/process/schema не открывает его журнал.

V2 query явно отвечает `reentryContract:null`, обычный bootstrap query сохраняет
`futureSchemaBridgeContract:null`. Новая query обрабатывается до config loading;
лишние аргументы отклоняются до чтения конфигурации или создания state. Presence
marker без успешной actual query не даёт права Start. Full feature/discovery не
объявляется готовой по факту добавления receiver.

## Что ещё нужно

Компонентные проверки receiver не заменяют native OriginalUpdaterSession.
Нужно провести цепочку настоящего worker19/keeper25 и child26: исходный V1 abort
с direct ACK и normal exit, V2 Start с сохранённой session, реальный SQL
migration/claim/no-admission failure, подтверждение собственного worker journal,
ClosingV2 ACK и освобождение именно исходного writer/lease/creator pins.

Синтетический role/SQL/worker confirmation либо сохранённый SDK25 prefix не дают
такой проверки. Старт следующего SQL owner после V2 close, NoOwnerWrite,
post-admission abort/Handoff, остальные providers и mixed U2–U4 остаются отдельными
незавершёнными этапами. Установку и discovery пока не включать.

## Текущее подтверждение

Полный local component gate прошёл:1219 passed/17 ignored/138 groups,
compiled schema25; build27.734s/tests316.869s/contracts42.011s/
typecheck7.329s/UI2.184s. После переноса общего argv builder повторно прошли
34 keeper и4 actual readonly CLI cases. Workspace all-target Clippy Linux57.34s
и MSVC45.30s прошёл. UI/Rust contracts и scaffold384 проверены.

Windows-fixture дополнен данными будущей схемы26 при настоящем compiled schema25:
parent epoch3→claimed5, отдельный V2 report, неизменный не-SQL sentinel.
Stale-cache schema check выполняется до создания любого процесса/Job; результат
schema сохраняется в proof. Это synthetic SQL/worker-role fixture с настоящими
IPC/Child/Job/normal0, а не OriginalUpdaterSession/mixed workflow. На Windows
этот новый исходник ещё не запущен; требуется frozen clean native report.
Доказательства прежнего SDK25 parent-prefix/Main33 относятся к прежнему source,
не объявляются проверкой этих новых изменений.

## Native Windows receiver — завершён

Frozen source2892ad0886748f2ebf97008ffefb63fbb015c896, task
9a600273-035f-46b0-8db6-908d78995067/run20261109-034351-e80ddc64 завершился0.
Выбран ровно один ignored native test:1 passed/0 failed/514 filtered,
body3.11s/Cargo84.851s. Отдельный reader дважды проверил16 файлов, exact selector,
source/image/actual PID binding, compiled schema25, report schema26, epoch3→5,
worker relay rejection, прямой потерянный child ACK/Observe и normal0/Jobs drain.
Report SHA52fcc84082ec5ecd8c1943e466e871ff38dedb306b4786344b8cb0954a5bc0b2;
proof SHA401ebb8994d23a6066018b2b008b3ce88d9e9c0d09e1f6966d4b2cf2dfc7f30c.

Source archive:
`/mnt/hgfs/shared/WinBridge/sources/sdk25-v2-receiver-204-2026-11-08/winbridge-20261109T034324Z-2892ad0-5f82909c.zip`;
SHAe3a6375d983174b4eef51e84ff65fcc68388f8ea9c46b2384ab00f00121fa286,
manifest SHA31e054f3158742b6f846a5d20650d26d99687925a7f4ba274a7bbab94128ec62.
Context/auditor:
`.winbridge/sdk25-v2-receiver-204-2026-11-08/native-20261109-034351-e80ddc64/`;
reproducible driver `.winbridge/sdk25-v2-receiver-204-2026-11-08/run-native.py`.
Windows free45,740,654,592→45,704,507,392 bytes; installed source48/gen47d2d8e3
не изменён, connected/idle0/errors null. Окон нет; ordinary worker/controller
оставить работать. Это receiver/IPC proof с synthetic role/SQL/worker confirmation,
не actual OriginalUpdaterSession, не SQL retirement и не mixed workflow.

Последний pre-process schema guard дополнительно прошёл updater MSVC Clippy39.98s.
Проверочная ветка `feat/sdk25-parent-prefix-204` не сливается в main:
версия25 нужна для прежней стороны сценария, main продолжает использовать26.
Далее — Rust client/driver в той же original worker session, затем joined native
сценарий и оставшиеся updater paths; public discovery/installation выключены.
