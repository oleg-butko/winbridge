# WinBridge: текущая точка продолжения

Актуально25 ноября2026, .204. Апдейтер: проверены сбой helper → отмена →
успешное GUI обновление → возврат предыдущей версии с сохранением новых данных.
Простое исправление cold restart также прошло Windows-проверку.
[Результаты и времена](validation/helper-build-recovery-204-2026-11-25.md).

## Текущая работа: восстановление и normal IPC

**Production восстановлен offline rollback, actual1143 connected.**
Возвращён прежний worker/source `ce59138b`, generation
`ad6c572f-444d-42ea-ba11-4778a58f9f39`, incarnation48f843d5 прежняя.
Текущие374 tasks/4576 output rows сохранены; контрольный task54e6e45a после
старта вернул прежние786 bytes/SHA21bd6cb3... Через восстановленный worker также
прошла новая задача21741aba (остановка recovery runner/возврат policy).

Неудачная попытка `e964b28d-4995-4361-9cdd-7dad77143718` не объявлена committed.
Архив текущих данных/файлов/source, guard и management attempt:
`K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-e964-204-20261125T184049370732Z`.
Возвращён **только updater control** snapshot restart-204-20261125: schema27,
два committed root; текущий worker journal19 и authority8 до нового старта
сохранены, matching lease e964 quiesced4→released5. Нельзя восстанавливать старый
worker DB. Пользователь отдельно разрешил rollback и временный recovery runner.
Initial apply остановился из-за незакрытого Python SQLite connection; отдельное
продолжение подтвердило закрытие файлов на Windows и завершило тот же откат.

Recovery завершён. Launcher6084/run10 штатно stopped, trackedUpdates=[], locks
освобождены; generated fixture config восстановлен **байт в байт**, SHA79737a8a...
`allowDirectCommands=false`. Test worker9244 остановлен; launcher6084 оставить
ready для будущего run11. Bootstrap завершил однократный старт CE вне Job;
его окно можно закрыть, рабочую консоль worker оставить открытой.
Production Start e05 НЕ повторять; рядом со state сохранён `external-recovery.json`:
`.winbridge/installed-updates/e05dade5-665b-4ef8-9e7e-110e6b735399/`.
Исходный state/ошибка сохранены как история, не возобновлять старую операцию.

**Причина e964 и исправление.** На starting-local-service normal IPC response189083
bytes прочитан supervisor client с64KiB limit вместо штатного1MiB. Новый writer
уже открыл DB, но до controller/Active не дошёл. Supervisor12652 остановлен по
проверенному original handle/birth/image; activation Job был пуст.
Ветка `fix/activation-normal-ipc-204`, commitd1024cc4: normal pinned client с прежними
PID/same-user проверками и deadlines; private supervisor framing не изменён.
После ревью переведён и V8 delivery в runtime_replacement/activation_finalization.
[Доказательства и пределы проверки](validation/activation-normal-ipc-204-2026-11-25.md).

- Локально740 Rust executions updater-dev прежнего17-command profile,
  15 transport tests,38 profile runner tests; fmt/scaffold484 и MSVC Clippy прошли.
- Новый profile добавляет3 regression tests worker-normal-ipc (18 commands).
- На Windows actual3 tests passed: большой output192KiB raw без усечения,
  wrong PID до отправки, >1MiB reply без retry. Build77,137s, tests0,14s.
  Source d1024cc4, native task19b17650; report
  `WinBridge/recovery-e964-204/normal-ipc-native-report.json`.
- Первая native сборка остановилась на rustup network check; повтор использовал
  установленный direct toolchain rustc1.97.1, без firewall/global config изменений.
- V8 follow-up проверен компиляцией Windows MSVC, не новым native full update.
  Исправленные worker/updater **ещё не установлены**. Main33 не повторялся.

Далее: подготовить полный clean source package с исправлением, проверить actual
обновление в тестовом runtime до новой production попытки. Учесть, что cold CE
запускает установленный CE updater, а не автоматически incoming helper; нельзя
считать первую cold migration исправленной одним лишь новым ZIP. Не удалять
историю/вывод ради прохождения проверки. Рабочий runtime пока оставить CE.

## Bootstrap выполнен: идёт fixed native update run12

**Пользователь запустил пакет; повторно Execute не вызывать.**
Shared `activation-normal-ipc-204-20261125/reset-cycle11-completed.json`:
старый run11 целиком архивирован, launcher2948/run12 запустил fresh D1024 worker17464;
actual .204:1144 connected, новый incarnation7032e8c9-3d22-4319-954d-159b65e2b754.
Рабочий CE runtime не менялся. Launcher и bootstrap18624 оставить работающими.
Bootstrap ждёт проверенную поставку production; production-start-ready.json
**ещё не публиковать**, установка исправления ещё не выполнена.

Run12 D1024→2de запущен **один раз**, root40542a83-461f-40e7-8e11-53031e65ed64.
Operator state `.winbridge/installed-updates/8601dfdd-4750-498a-afaf-dd7584618a6e/state.json`;
наблюдать ту же попытку, Start не повторять. До Start создан fixture-flood task
49539eaf-388d-4cc8-a4f7-01baa751948a:2,097,181 bytes, SHA256
1e5da44b00557c8c6fb879cadd42b4547ae7c0412e2adf5cda7a9e3e3a05b3ef.
После обновления обязательно сверить весь TaskRecord и output, затем track-successor.
Сборка/проверка candidate прошла; окончательный результат пока не подтверждён.

Ревью normal client обнаружило оставшийся скрытый3s connect budget busy pipe;
исправлено наследование полного caller budget без повторения запроса. Launcher
idle-query тоже переведён на normal client (private control framing прежний).
Linux4 normal IPC tests и Windows MSVC Clippy прошли; новый Windows busy-pipe
regression ещё требует native выполнения. Running launcher7da не заменялся.

Локальный план/script:
`.winbridge/updater/staging/reset-cycle11-fixed-launcher-204-20261125` на Windows.
Plan SHAb9e8f84d59c915a95fd25d586e448d8d45e489afaba5ca1500dc15f0945dd4c0,
script SHAaca3f1c6b1f0f6b2ccbde16751ccb4d3c04645733f0dd61a807903793e5e5d9a.
**После доставки пользователю эти файлы не изменять/не повторять Execute.**
Default inspect и PowerShell parser прошли (taskaa528f3e); actual Job empty,
quiescent, exact owner/launcher stamps/images и candidate verified. Script извне
Job сохранит весь run11 runtime/неизменённую старую квитанцию, остановив только
owner11636 и launcher6084 по retained exact handles. Обычный Root commit/recovered
не подделывается. Затем fresh D1024 baseline и новый launcher/run12. Старый
launcher не умеет VerifyingLocal, поэтому требуется один новый запуск вне Job.

Новый launcher **собран и проверен** из7da12a3f:
image `K:\_proj-26\winbridge\.winbridge\updater\staging\early-recovery-launcher-7da12-204-20261125\winbridge-test-launcher.exe`,
SHAd6a7b846bf7696fe0f74fa5aa1accec845271122494bf139dea36078f800ca41.
Actual Windows10 launcher tests +4 transport tests passed; slow normal reply4s
новый client принимает, старый3s отказывает. Legacy capability refusal до send
подтверждён; receipt старого server не изменился. Новый server запущен; actual ранний Recover ещё не подтверждён. Обычный stop/ownership guards не ослаблены.
Новый optional recoveryRootPhases исключает отправку неподдерживаемого Recover.

Квитанцию user запуска читать в shared
`WinBridge/activation-normal-ipc-204-20261125/reset-cycle11-completed.json`, затем
проверять actual1144/PID/sourceD1024. **Fresh journal context будет новым**: helper
normal-ipc-fixture.py пока ожидает1d8424f8 старой базы — обновить его явную scope
проверку из подтверждённого нового bootstrap/Info до новых submit. Старые task
proofs лежат в архиве, не считать их частью новой базы.
Bootstrap окно остаётся ждать production-start-ready.json до8h; не закрывать его
и новый TEST launcher. Это одноразовый starter **только** фиксированного production
source2de5d672/manifestbc026b1c после отдельной проверенной legacy установки;
сам bootstrap production files/DB не меняет. Пока этот signal **не создавать**:
сначала actual fixed-baseline update с большим output, ревью и проверенная
подготовка first production migration с сохранением нынешней worker DB/identity,
всех прежних roots и config. Source2de полный архив уже подготовлен ниже.

## Native run11: отказ старого actor, восстановление требуется

Launcher6084/run11 indeterminate; original worker15500 exited. Test update
C21→d1024 остановился на starting-local-service: **Supervisor IPC timeout**.
Old C21 actor использует supervisor3s для normal IPC; small fixture устраняет
большой output, но не timeout. Worker нового поколения завершён, supervisor11636
жив и сохраняет root. Production CE/1143 не затронут и работает.

State `.winbridge/installed-updates/e5b9ca5f-48f7-48d7-99ba-8c54e4182956/state.json`,
key standard-16df4b26-5667-4919-bab3-431da6305015,
root982614f0-f963-494c-b879-db69ac355022/verifying_local, revision15.
Start5244ba46 issued ONCE. Debian observerPID28870 остановлен SIGTERM после
подтверждённого coordinator indeterminate; Windows update не отменялась.
Не повторять Start и не возобновлять этот observer для нового обновления.
История теста остаётся в runtime; tiny taskd6c6e6ae succeeded/82bytes/SHA47612d7f.
Configc00c690e... содержит только добавленный recipe fixture-flood, direct=false;
исходный config797... сохранён в recovery-e964-runner-204/config-backup.json.

Подготовлен fresh fixed baseline d1024 ВНЕ runtime, с cache reuse Rust0,86s /
desktop1,83s. Bootstrap plan:
`K:\_proj-26\winbridge\.winbridge\updater\staging\fixed-cycle12-baseline-204-20261125\bootstrap-plan.json`.
Candidate report SHAd20dde7aa106ce87c2f2414a799097a1e99e98ab511ba71c4404e866a4b01b4e.
Original compiler/Job completed/succeeded/cleanupVerified/empty подтверждены.
Но `recover-windows-test-runtime` (task02f4c259) получил отказ command004:
**Standard update is not the eligible successor**. Старый launcher разрешает
recover только AwaitingController, а текущий root VerifyingLocal. Файлы и журналы
не переносились, recover оставил original run11 indeterminate. Не менять root
на AwaitingController/committed ради обхода. Нужны честный offline archive после
physical exit proof и обновлённый launcher для будущих таких сбоев. Новый launcher
потребует один запуск из Explorer вне Job; подготовить всё до запроса пользователю.

В `feat/operator-journal-observation-204` и `feat/operator-journal-failure-204`
добавлен readonly journal fallback для новых state.16 Python tests passed; actual Windows copy Probe прочла тот же root
при отсутствующем IPC, Python проверил request/install/scope и оставил waiting.
Journal commit не подтверждает успех; старые staged scripts не получают новых args.
Latched coordinator failure также читается из bounded redacted log того же root;
actual Windows task3696d61f вернул needs-inspection/точную Supervisor IPC timeout,
а не ожидание отсутствующего pipe (report journal-observer-failure-native-cycle11.txt).
Нативный тестtask6f71e87f, report
`WinBridge/activation-normal-ipc-204-20261125/journal-observer-native-cycle11.txt`.

Два clean full-UI ZIP в `WinBridge/activation-normal-ipc-204-20261125/sources`:
- stage1 winbridge-20261125T185323Z-d1024cc-80f1f478.zip,
  SHA5189cfc79220e0093079075298a4ab67694626ee7b2590186f0ec04806996e1f,
  manifest45f4aef7892070d2b469b69edcf413a9916e3848ee9fa1912a83b236247b309a.
- stage2 winbridge-20261125T185326Z-2de5d67-8d1256b9.zip,
  SHA1b751dff4636125d3eace9f57c1223934c0fe89e029b095054e95d64325b8dc0,
  manifestbc026b1cae6c21ae743a203c07680bf948d371214a15d6b90045e2ff4967f0b8.
После fresh fixed startup проверить actual update с fixture-flood2MiB. Legacy
production не обновлять старым cold actor вслепую:3s timeout не исправить incoming
ZIP. Нужен разовый проверенный manual bootstrap с сохранением текущей базы,
затем обычный updater будет выполнять уже исправленная версия.

## Оператор Debian: подтверждённая база

Ветка `feat/installed-update-operator-204` (родитель fix): resumable оператор
`scripts/update-installed.py` prepare/update/start/resume/status.
[Команды и ограничения](guides/installed-update-operator.md).
Отдельный runner→test target прошёл d5→c21: root6400b0c8,
state `.winbridge/installed-updates/67a601f0-05ab-47c9-be2d-c1a62e0ccb02/state.json`.
Prepare15,131s; Start→worker-confirmed/keeper1012,398s. SIGTERM/resume и бюджет45s
не повторили Start; прежняя история и новая fixturee0dcad67 прошли. Run9 stopped.
[Native результат](validation/installed-update-operator-204-2026-11-25.md).
Полное production self-hosted обновление не прошло (e964 выше); не заявлять успех.
До e964 ключce4f5933 получил определённый отказ external Job до создания root;
тот Start также не повторять. Контроллеры1143/1144 живы, не перезапускать без нужды.

## Рабочая установка

- Windows: `K:\_proj-26\winbridge\runtime`, worker0.2.0/sourcece59138b.
- Generationad6c572f-444d-42ea-ba11-4778a58f9f39 после offline rollback;
  journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94.
- Actual connection `.204:1143`, Debian controllerPID4086; конфиг
  `.winbridge/controller-snapshot.local.json`. EXE/controller-runtime-updates
  20261027T211517.857967Z не подменять во время работы.
- Production worker восстановлен к прежнему SHA1bc8a534...; config не менялся, SHAdf72ab306....
  Эти проверки новую версию в production не устанавливали.
- После reboot прежний keeper PID2624 оказался svchost; разовое восстановление
  выполнено без замены EXE/config и без сброса баз. Offline копии DB+WAL+SHM и
  прежний guard: `.winbridge/updater/archives/restart-204-20261125` на Windows.
  Shared отчёты `WinBridge/restore-worker-204-result.json` и
  `WinBridge/restored-production-204-inspection.json` подтверждают результат.

## Проверенная новая функциональность

- Compiler failure до запуска helper: abort разрешён после подтверждения
  завершения исходного compiler/Job/readers. Исходная история сохранена;
  собственный helper-start.json архивируется как helper-start.aborted.json.
  Новые попытки работают после замены процесса; старый key не replay.
- Новые Save/Exit intents получают120s; прежние30/60s не продлеваются.
  Диагностика native Save показала68ms записи и≈14,4s проверок полномочий.
- Cold restart завершённого обновления использует свободные original worker/
  updater locks, matching committed journals/runtime и пустой activation Job.
  Исторические PID не запрашиваются. Native busy-lock отказы и холодный запуск
  проверены на Windows; большой process-snapshot эксперимент отложен.
- Test cycle поддерживает явный `-Headless` с отключённым tray notification,
  соблюдая Rust defaultfalse при отсутствующем поле. Проверки GUI-форм
  выполняются без этого флага. Source/candidate ownership guards сохранены.

## Состояние тестового слота

До текущего operator run9: `runtime-test-204` содержалd5c058ef;
run8 **stopped**, trackedUpdates=[]; worker21232 exited, оба locks свободны.
Debian test controller1144/PID6261 работает. Текущее состояние run9 описано выше;
не повторять run7/run8/run9 Start или их мутации.

Run7:4da→d5 (root94c428cd), helper failure/abort, GUI d5→c21 (rootce8a64be),
headless c21→d5 (root82d85363). Задачаeb4448b5, созданная после GUI update,
сохранилась после rollback и cold restart; новые задачиf5841c7a/708fafcd прошли.
Context test:incarnation1d8424f8-1705-4be2-84a7-80529fa67bb0; configSHA79737a8a...

Cold fix проверялся helper из commit5a101e53 в отдельном staging. Первый
сценарий после успешного переноса guard остановился на PowerShell wildcard
обработке `\\?\` path. Продолжение подтвердило SHA архива и запустило/остановило
run8 **без повторного reconcile**. Исходный failed report сохранён.

Shared evidence: `WinBridge/helper-recovery-204-20261125/` — activation-run7-retry,
failure-run7, valid-retry-run7, rollback-run7, cold-restart-run8,
cold-restart-resume-run8, post-run8.json. Local task contexts/scripts:
`.winbridge/review-204-2026-11-23/`. Все перечисленные задачи завершены.

## Продолжение

1. `updater-dev-helper-recovery-fixed-20261125` завершён:740 test executions,
   17 commands,248,224s, passed=true. Первый run с прежним тестовым лимитом60s
   сохранён как failed; тест границы исправлен (без изменения runtime поведения).
   Windows Clippy, native12+14/desktop check и реальные installed/recovery/rollback/
   cold сценарии пройдены. Main33/workspace целиком заново не запускались.
2. Ветка `feat/updater-helper-recovery-204` слита fast-forward и опубликована
   в main (d53cc959); последняя code revision482cbfee. Рабочая установка остаётсяce.
   Experimental native snapshot не перенесён. Следующие промежуточные изменения
   оператора выполнять в отдельной feature ветке.
3. Следующая задача — один переиспользуемый оператор обновления из Debian:
   подготовка → короткий Start → наблюдение того же key → проверка нового worker;
   сохранять контекст для resume, без повторного Start при неизвестном исходе.
   Возврат версии для совместимых схем выполняется тем же механизмом из старого
   архива, с текущей базой задач. Универсальный downgrade схем не обещан.
4. Скорость улучшать по замерам после рабочего сценария. Общий native process
   observer, cold/lost-owner framework и новые службы/системные настройки
   не добавлять. Default checks — updater-dev; full/GUI только при необходимости.

[История и прежние checkpoints](handoff-history-204-2026-11-25.md).
