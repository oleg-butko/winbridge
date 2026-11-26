# Launcher тестового worker на Windows

Статус: первый выпуск проверен на .204 23 ноября 2026.
[Три реальных цикла, ревью и границы проверки](../../validation/test-launcher-204-2026-11-23.md).

Цель первой версии — один ручной запуск launcher за сеанс Windows. Дальше
агент запускает и останавливает тестовый worker на 1144 без повторного Win+R.
Первый выпуск закрывает холодный старт, нужный для проверки апдейтера.

## Реализация

1. **Запуск в сеансе пользователя.** Небольшой Windows-бинарник держит один
   локальный именованный канал с доступом для текущего пользователя. При старте
   он проверяет, что сам находится вне Windows Job. Рабочий worker или его
   проверочный сценарий обращается к каналу через существующий Windows runner.
2. **Один тестовый экземпляр.** Команды `start`, `status`, `stop` принимают ID
   прогона. Launcher использует один явно выбранный тестовый слот, его проверенный конфиг
   и фиксированную команду `winbridge-worker.exe … serve`. Повтор того же ID
   возвращает прежнее состояние. Пока исход предыдущего запуска неизвестен,
   каталог остаётся занят. Хранить текущую квитанцию и номер последнего
   принятого прогона в одном локальном файле. Запросы с устаревшим номером
   отклонять до запуска.
3. **Холодный старт и остановка.** Launcher запускает worker вне Job, держит
   дескриптор ребёнка и сверяет PID, время создания и путь EXE. Локальную
   готовность и подключение к 1144 проверяет существующий сценарий WinBridge.
   Перед остановкой он проверяет, что обновление завершено и тестовый worker
   свободен. Затем запрашивает штатное завершение своего процесса и ждёт его
   выхода. Если обновление уже передало управление новому keeper, закрытие
   исходного PID само по себе не освобождает каталог. Сценарий переиспользует
   проверенный порядок остановки именно тестового keeper и проверяет выход
   его worker и освобождение Job. При утрате подтверждения
   показывать `indeterminate` с ID прогона и оставлять каталог занятым.

## Когда первая версия готова

На Windows один раз запустить launcher, затем выполнить с Debian два цикла
`start → подключение на 1144 → fixture → stop` в одном тестовом каталоге.
Во втором цикле перед `stop` выполнить существующий сценарий Standard,
чтобы проверить очистку после передачи управления keeper.
У обоих worker подтвердить запуск вне Job, а перед повторным использованием
каталога подтвердить завершение принадлежащих тесту процессов. Один повтор
`start` с исходным ID должен вернуть тот же PID. Сохранить ID и итог каждого
цикла в отчёте и добавить в руководство одну команду первого запуска.

На потом оставить автозапуск при входе в Windows, tray, несколько тестовых
каталогов и дополнительный режим запуска всего прогона в отдельном Job.
Для первого выпуска достаточно локального канала и существующего runner.

Ревью .204, 23 ноября: spawn удерживает Child и сохраняет PID в indeterminate
до проверок. Добавляется `--slot 203|204|205`: runtime-test, runtime-test-204,
runtime-test-205 соответственно; namespace и receipt разделены тем же slot.
Без параметра сохраняется прежний203. Новая строка ready явно показывает
адрес и каталог. Все команды одного цикла обязаны указывать одинаковый slot.
Поддержка трёх разрешённых тестовых каталогов не означает многослотовый
scheduler: каждый launcher по-прежнему владеет ровно одним runtime.
Приёмка .204 выполнена: cold/repeat/fixture/stop, Standard→stop keeper и
повторный cold cycle обновлённой версии на одном launcher18968. Прежний run4 пользователь
завершил вручную; его старый receipt не объявляется успешной остановкой.

## Восстановление незавершённого теста (проверено 24 ноября)

Самый простой путь — прекратить неудавшийся тест и начать с чистого runtime,
сохранив исходные журналы. Возобновление упавшей транзакции, автоматический
rollback и восстановление потерянного владельца launcher отложены.

Первый launcher объявлял `recoveryVersion=1`; для текущей команды требуется
`recoveryVersion=2`. Protocol1 не поддерживает missing successor после startup failure. Команда
`--slot 204 recover LAUNCHER_PID RUN UPDATE_ID` принимает только свой исходный
child и его доказанного successor: root `awaiting_controller`, supervisor
`active`, соответствующая активная lease, отсутствие accepted work/owners.
Проверяются PID/birth/image, installation/context, именованный Job. После
остановки owner требуется подтверждение выхода worker и **всего** Job, затем
проверка освобождения locks и неизменности scope. Неизвестная остановка
не повторяется; успешный повтор возвращает `recovered` с тем же UUID.
Это физическая остановка, а не `committed`; lease и журналы не изменяются.
Старый launcher отвергается по capability до отправки recovery.

`scripts/recover-windows-test-runtime.ps1` принимает Slot, LauncherPid,
RunNumber, UpdateId, BootstrapPlan и свежий ReportDirectory. BootstrapPlan — JSON
с параметрами существующего initializer: SourceDirectory, CandidateDirectory,
ManifestSha256, CandidateReportSha256, SourcePackagesDirectory,
CompilerCacheDirectory, CargoExecutable; опционально CandidateSourceDirectory.
Runtime и config template задаются самим сценарием, production выбрать нельзя.
После проверки candidate сценарий записывает intent, вызывает recover, переносит
весь закрытый runtime в `.winbridge/updater/archives/<slot>-unconfirmed-<UUID>`,
инициализирует новый и запускает run+1 через тот же launcher. Он не заявляет
подключение/успех Standard — это проверяется обычным отдельным прогоном.
При ошибке сохраняет текущую фазу и прекращает действия; существующая попытка
не воспроизводится автоматически. Сам launcher остаётся вне Job и не обновляется
этой командой. Для уже запущенного старого launcher нужен один ручной перезапуск.

Native Windows:6 launcher tests +3 store tests прошли, новый EXE собран;
capability guard отказал старому launcher до эффекта. Сам run8 восстановлен
одноразовым pinned reset из-за старой версии launcher: физический Job exit,
освобождение locks/DB, Move всего runtime, fresh initializer, замена EXE.
Это была проверка миграции старой версии, без приёмки новой команды.
Позже отдельные protocol2 recover и полный GUI update прошли; ссылки на
подтверждения приведены ниже и в roadmap.

## Recovery protocol2 — завершившийся successor

Проверка отключением test controller1144 дала настоящий startup timeout:
run6/update63d8736c-0fae-4d87-9590-31435df790e8, original supervisor18504
остался Active, новый worker завершился. Protocol1 ошибочно требовал live
successor. Protocol2 допускает известный missing/exited process только в recover,
при фактически пустом именованном Job, свободном worker lock и отсутствии
accepted work/чужой lease. Missing supervisor дополнительно требует удержать
owner lock до записи recovered. Access denied/неверная identity/занятый или
неизвестный Job не считаются завершением. Обычный stop не ослабляется.
Readonly inspect-recovery показывает только фиксированные публичные process/
job/scope поля без control/bootstrap secrets и не даёт authority.

Native сборка/проверки и сквозной run2→recover→run3 прошли24 ноября.
[Приёмка и времена](../../validation/test-launcher-recovery-204-2026-11-24.md).
Protocol1 заменён наprotocol2 одним запуском нового launcher вне Job; последующий
сбой и восстановление выполнены из Debian без ручных Windows команд.
Его память не обновляется заменой EXE. Продолжение неизвестного update не добавляется.

## Ранний сбой local service — подготовлено 25 ноября

Run11 обнаружил пробел: recoveryVersion2 поддерживал только awaiting_controller.
При startup timeout на starting-local-service root остаётся verifying_local;
старый launcher отвергает его до остановки процессов. Подготовлено расширение
только на verifying_local: runtime files уже заменены, созданный successor
обязателен; все original handle/image/installation/context/Job/idle/lock checks
сохранены. Normal stop по-прежнему требует committed/keeper.

Reply дополнительно объявляет recoveryRootPhases. Новый client проверяет фазу
до отправки Recover; legacy reply без списка означает только awaiting_controller.
Это backward-compatible расширение protocol2, не восстановление потерянных
дескрипторов. В памяти старого launcher код не меняется заменой EXE. Текущий
run11 требует честного offline archive с физическим proof и нового launcher,
без подмены root phase или квитанции recovered. Native acceptance ещё не пройдена.

## Служебные пакеты вне TEST Job — 26 ноября: native и actual service package приёмка пройдены

Команды `run-package LAUNCHER_PID OPERATION_UUID MANIFEST_PATH SHA256` и
`package-status LAUNCHER_PID OPERATION_UUID` доступны с `--slot 203|204|205`.
Capability `servicePackageVersion=1` проверяется клиентом до отправки операции;
старый launcher требует одного ручного перезапуска. Эти команды не меняют
семантику start/stop/recover тестового runtime.

Пакет — проверенный локальный PowerShell-сценарий с JSON-манифестом внутри
`K:\_proj-26\winbridge\.winbridge\updater\staging\<операция>`:

```json
{
  "schemaVersion": 1,
  "slot": "204",
  "script": "run.ps1",
  "files": [{"path": "run.ps1", "sha256": "<64 lowercase hex>"}],
  "arguments": ["-ExampleParameter", "value with spaces"]
}
```

SHA256 самого манифеста передаётся отдельным аргументом. Все используемые скрипты
и helper EXE должны быть перечислены с SHA256; launcher держит read handles без
write/delete sharing до подтверждённого выхода своего процесса. Relative paths,
slot, entrypoint, duplicate/case aliases проверяются до запуска. SHA — проверка
целостности подготовленного агентом пакета, не подпись и не sandbox для скрипта.
Локальный IPC остаётся same-user; пакет имеет обычные права пользователя и сам
обязан соблюдать backup/ownership/idle проверки своей операции.

Запускается фиксированный `K:\_portable\_utils\ps765\pwsh.exe` с `-NoProfile
-NonInteractive -File`, без shell, execution-policy bypass, Job breakaway или
system changes. Launcher и child проверяются вне Job. Прямые file handles для
stdout/stderr не зависят от worker, отправившего запрос. Новых GUI окон нет.

Квитанции и stdout/stderr находятся в `.winbridge/updater/test-launcher-<slot>/
operations/<UUID>`. Намерение сохраняется до spawn; тот же UUID/path/SHA возвращает
ту же попытку, а другой payload отвергается. Одновременно допускается одна
служебная операция; неизвестная предыдущая блокирует новую. После перезапуска
launcher потерянный live handle означает indeterminate, без PID adoption/replay.
После потери ACK нужно вызывать package-status, а не придумывать новый UUID.
`exited`/exitCode сообщает выход PowerShell, не обещает успех обновления: необходимо
прочитать штатный итоговый отчёт пакета и проверить рабочий worker/историю.

Из Debian вызов выполняется обычной WinBridge task через уже подключённый worker,
используя Windows launcher EXE как CLI client с указанными аргументами. Task только
доставляет запрос: служебный процесс принадлежит вне-Job launcher и продолжает
работу после отключения отправившего worker. Для наблюдения при остановке рабочего
worker сохраняется независимый TEST worker/controller. Перед перезапуском самого
launcher сначала штатно завершить принадлежащий ему TEST run, сохранив actual
process/Job exit proofs; закрытие окна не заменяет эту проверку.


Windows taskd8f2c3d9:15 tests passed/0 ignored, test build59,91s, EXE build8,43s;
MSVC Clippy passed. Новый CLI проверил capability старого launcher2948 и отказал
до отправки service request. Native file-sharing и persisted unknown-outcome
проверены. Это ещё не actual outside-Job run-package приёмка: она выполняется
после ручного первого запуска обновлённого процесса.
[Поставка и точная точка продолжения](../../validation/launcher-service-packages-204-2026-11-26.md).


Actual service package приёмка5cbf6b3f пройдена после запуска launcher27368:
outside Job, Unicode/space args, оба UTF-8 file outputs, duplicate same PID до и
после exit, conflict refused. Восстановление9038 запущено из Debian без нового
manual CMD; semantic completion выполнен после отдельно разобранного helper EOF
wait (см. validation). TEST run15 остаётся observer. Старые startup CMD не нужны.
Для читателя live logs использовать FileShare.ReadWrite, для PowerShell logs —
`[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)` внутри пакета.
