# Проверка original session между SDK25 и updater26

2026-11-09, .204. Предыдущие Windows IPC/SQL/CLI проверки подтвердили части цепочки,
но не весь путь через настоящую original worker session. Для этого нужны старый
keeper/worker SDK25, новый child26 и тот же registration/config/Active context.
Рабочий установленный runtime менять не требуется: сценарий должен идти внутри
отдельного native fixture с явно удерживаемым guardian Job.

## Клиент SDK25

Проверочная ветка `feat/sdk25-parent-prefix-204` сохраняет worker19/updater25.
К существующему V2 keeper receiver добавлен Rust client/driver: после настоящего
V1 closing он перемещает ту же original session в WorkerReentrySession, сохраняя
предыдущие process/file/config/registration handles. Никакой constructor не
принимает сохранённый JSON как native custody. Start после неизвестного результата
не повторяется; Ready, abort, opening confirmation и closing наблюдаются через
тот же attempt/created child.

SDK25 читает только свой worker journal и исходный startup guard; подтверждение
opening cleanup не пишет lease/guard. Новый updater SQL reader/admission/owner
claim/native creator SDK26 туда не переносятся. В Ready перенесён только consumer,
а producer projection с SDK26 SQL-моделью исключён. V1/V2 correlation и формулы
historical5/current7/next8 остаются раздельными.

48 client/data tests и11 own-worker SQL/guard cases прошли; MSVC workspace
all-target Clippy43.72s прошёл. Ежедневный updater-dev прошёл555 tests (503 updater/33 control/8 abort/3 opening/
4 startup/4 CLI), compiled schema25, build26.551s; test groups100.321s/45.108s/
0.769s/0.428s/10.636s/13.882s. Linux all-target Clippy34.74s прошёл. Это ещё не проверка новой цепочки в реальной session.

## Helper нового процесса

Main содержит отдельный `winbridge-bridge-fixture`, собираемый только с feature
`update-validation`, compiled schema26 и validation flavor. Production build и
установочный payload его не включают. Обычный `winbridge-update` по-прежнему
возвращает future/reentry support null. Default cargo run остаётся за обычным
`winbridge-update`.

У fixture подменены только ответы discovery: future bridge1/reentry2. Отдельная
query `--fixture-scope` явно сообщает `discoveryStubbed:true`,
`fullWorkflowProved:false`, `publicInstallEnabled:false`. Это средство вызвать
ещё не объявленную готовой реализацию в изолированном тесте; оно не доказывает
готовность полного контракта. `bridge-internal` вызывает тот же настоящий
`run_bridge_internal`, creator/worker validation, SQL и owner loop. Новых SQL
разрешений, восстановления из DTO или обхода original peer/Job/pin checks нет.

Как и обычный executable, helper регистрирует собственную compiled build identity
до queries/runtime. Actual image-bound inspector сначала обнаружил отсутствие
этой инициализации и корректно отказал; после исправления три fixture CLI tests
и шесть обычных CLI tests прошли. Query/unknown arguments не читают config/SQL,
лишние аргументы и некорректные identities не раскрывают token. Оба профиля
updater-dev/full включают fixture CLI tests, требуя точный Cargo selector/exit0.
Linux35.63s/MSVC52.51s workspace Clippy и12 runner tests прошли.

## Следующий вертикальный сценарий

1. Получить настоящий Active worker/selected keeper SDK25 через прежний полный
   native activation путь; сохранить прежние Main33 ownership/production-refusal
   guards. Нужен отдельный exact selector этого fixture: он не заменяет Main33.
2. Из этого worker захватить OriginalUpdaterSession. В первом сценарии принять
   настоящий V1 authorization frame и удержать его без grant/ответа в отдельном
   validation-only методе. К этому моменту child уже создал abort receiver; abort
   гарантированно остаётся до SQL. Получить настоящую worker confirmation,
   прямой V1 keeper ACK и normal0, сохранив session и прежнего SQL25 owner5.
3. Переместить ту же session в V2 и выдать настоящий original-worker grant.
   Для воспроизводимого admission conflict использовать существующий другой
   request key с новым payload; ключ отличается от предыдущего V1 request.
   Получить настоящую migration25→26/claim5→7 и no-row failure без ручной записи
   owner/epoch или подмены SQL prefix. До abort дождаться окончания исходного SQL
   attempt; child diagnostics дают сигнал готовности, а разрешения cleanup
   всё равно проверяются по исходному writer/creator и реальной worker confirmation.
4. Получить typed opening receipt, собственную worker confirmation, прямой
   ClosingV2 ACK, закрытие того же writer/lease/creator pins и наблюдаемый normal0
   того же child. Удерживать original registration до полного отчёта/cleanup.
5. Отдельный обязательный вариант: V1 child26 действительно получает admission,
   делает abort до Handoff/Source, закрывает owner7, затем тот же V2 context делает
   claim7→8/no-admission failure. Это сохраняет проверку нового owner относительно
   последнего реального SQL closing; она не заменяется первым случаем.
6. Зафиксировать actual role/process/image/Job/SQL/guard evidence и границы proof:
   discovery stubbed, public install off, это не полный mixed U2–U4 workflow.
   Не повторять неизвестные Start/COMMIT/ACK и не переиспользовать слот без
   подтверждения cleanup исходного owned process/Job.

Native resident hook и exact integration selector этого сценария ещё нужно
подключить. После него остаются NoOwnerWrite/initial cleanup, committed V2
abort/Handoff, bounded current-owner succession, providers и mixed U2–U4.

## Windows CLI и parking primitive

Frozen main d835115809c93abe762403d9b019229490979f7f task
1cd256a2-f087-46e6-bf23-4fd6e989cfe7/run20261109-140755-ca3e70be завершился0.
Точные группы normal6 и fixture3 прошли; Cargo66.012s/9.779s (fixture body4.78s).
Отдельный reader дважды проверил3 файла, selector/имена тестов из архива,
source/manifest/schema26/clean image binding и managed query cleanup. Обычный
updater остаётся unsupported; fixture discovery явно stubbed. Report SHA
5ffbd6a7e38c1505b4c2db62a979cef1f66029ad3051ca6c4df9da4112defb2e.
Archive:
`/mnt/hgfs/shared/WinBridge/sources/bridge-fixture-204-2026-11-09/winbridge-20261109T140655Z-d835115-8475649e.zip`;
SHA277e3368577c2a6a29a0a4675a932eec3d3ffffb08899b123b97abcaf91adba4,
manifest SHA7a301e1e472b0b3073596acd6aae3f771954265b0614efb28a7511a3bbcb6e8e.
Context/auditor: `.winbridge/bridge-fixture-204-2026-11-09/native-20261109-140755-ca3e70be/`;
driver `.winbridge/bridge-fixture-204-2026-11-09/run-native.py`.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors null, no GUI/network;
оставить обычный worker/controller. Этот CLI proof не исполняет creator/SQL/session.

После frozen d835 добавлен `park_original_authorization_for_fixture` в main и SDK25.
Метод присутствует только в validation-сборке и не имеет wire/CLI/MCP маршрута.
Исходный accept attempt помечается до await; принятый stream/peer сохраняется на
том же listener до read/валидации, parsed request — до late checks. Проверяются
реальные context/created-child peer, полный request/creation/token и прежний
startup deadline. Ни grant reservation, ни ответ Authorized не выполняются.
Обычный accept authorization после capture attempt отказывает: неизвестный исход
не может превратиться в новый grant. Ошибка сохраняет тот же frame/context.

Это primitive для первого NoSql predecessor в плане выше. Native resident driver
ещё не вызывает его. Main MSVC Clippy30.46s/standard worker check39.83s и SDK25
MSVC Clippy41.77s/standard worker check18.46s прошли; это компиляция обеих feature
веток, не runtime parking proof. Следующее действие — подключить primitive и V2
client к resident validation owner, добавить отдельный exact full native selector
и выполнить первый живой сценарий. Main33 Single/Two guards/production refusal
сохранить; поле нового сценария должно отклоняться прежними selectors.
