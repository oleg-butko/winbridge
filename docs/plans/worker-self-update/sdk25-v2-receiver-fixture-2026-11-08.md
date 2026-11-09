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
