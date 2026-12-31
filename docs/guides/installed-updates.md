# Команды установленного updater

## Два последовательных обновления

21 декабря 2026 года на TEST-205 и на рабочей установке .205 прошла цепочка
`411df1ce → 1524e889 → 46b64047`. После первого перехода установленная версия
сама выполнила второй. Между ними не потребовались ремонт, ручной запуск
или закрытие Desktop пользователем. Все четыре журнала дошли до
`committed`, ревизия 17. Проверены подключение нового worker, keeper,
возврат Desktop в трей, хеш форм, история с выводом и новая задача.
[Квитанции и команды проверки](../history/updater/handoff-205-2026-12-20-21.md#21-декабря-2026-этап-3-подтверждён).

### Что мешало завершить цепочку

В рабочей попытке `15222264` на `eff95598` из 300 секунд на Save/Exit
резервирование заняло 88,734 с. Desktop подтвердил сохранение на 227,850 с
и получил Exit на 234,184 с. Через 46,692 с запрос к supervisor завершился
ошибкой `Supervisor IPC timeout`. В журнале Desktop была запись
`native.updater.exit.received`, но не было `native.updater.exit.requested`.
Причину задержки внутри Desktop по этим данным установить нельзя.
У оператора оставалось 287 секунд. Увеличение только его таймаута
не продлило бы внутренний вызов. Повторно Exit не выдавали.

Сроки IPC согласовали со временем проверки журнала и ответа worker.
Для совместимых исходных worker и Desktop ввели окно Save/Exit 600 секунд.
Обновляемая версия сама обслуживает выход, поэтому новые сроки кандидата
не могли помочь уже запущенному старому Desktop. После подтверждённой
отмены исходной попытки рабочую установку отдельно восстановили до
`411df1ce`. С неё началась проверенная цепочка. На втором переходе
Save/Exit занял 361,307 с на TEST и 306,193 с в работе. Оба значения
превышают старый предел 300 с.

Отдельно в `1524e889` увеличили время наблюдения уже выданного Exit перед
отменой до 135 секунд. В `46b64047` добавили диагностику проверки worker
перед выходом. Выход из самой `46b64047` в эти четыре перехода не входил.
Лимит оператора остаётся 10 минут без прогресса.

**Предыдущий этап, 7 декабря.** Рабочий headless Standard на .204 завершён на
`024ffbeb`. Рабочий Save/Exit завершился штатной отменой до замены файлов
после таймаутов Reserve и Observe. На TEST-205 правка прошла Windows full
и штатный GUI-переход через launcher. После неизвестного ответа сохраняйте исходные ключ и квитанцию
и наблюдайте эту попытку через независимый launcher. [Текущая точка](../handoff.md).

4 декабря на .203 прошли нативный GUI ACK-loss с локальным IPC
и сетевой Standard Save/Exit `26db774d → 6f1d31aa`. После восстановления
согласованных исходников рабочий .203 прошёл headless Standard
`62c27d27 → 26db774d` через launcher с сохранением всей прежней истории.
Новый Debian controller на 1143 подтвердил тот же update ID через MCP.
Перед продолжением используйте [актуальный checkpoint](../handoff.md) и
[отчёт с оставшимся планом](../validation/updater-progress-204-2026-11-29.md).
Датированные успешные прогоны ниже относятся к прежним исходникам.

24 ноября рабочая .204 обновлена52323c42→ce59138b обычным Standard-путём:
новый worker/keeper, сохранение конфигурации и побайтная проверка истории,
новая fenced задача подтверждены. [Отчёт](../validation/production-update-204-2026-11-24.md).
Однократный начальный запуск вне Terminal Job выполнялся подготовленным ярлыком;
он не является универсальным recovery или командой для повторного запуска.

Два обычных обновления Standard в `runtime-test-204` прошли 17 ноября.
На .203 подтверждены отдельные обычные Windows-прогоны без Desktop и с
открытым Desktop. Save/Exit сохранил форму, закрыл исходное окно с кодом 0,
установил новую версию и сохранил историю задач. 20 ноября рабочий
экземпляр .203 переведён на `78474180`. Прежние пути EXE, конфигурация,
инкарнация журнала и подключение к controller сохранены.
[Нативный отчёт](../analysis/updater-desktop-save-exit-203-2026-11-18.md).

## Где лежат файлы прогона

В установке `K:\_proj-26\winbridge` файлы каждой операции складываются в
следующие подкаталоги.

- `.winbridge\updater\staging\<прогон>` хранит исходники, кандидата и
  квитанции ручной подготовки. Скрипт подготовки сам создаёт этот путь по
  `-InstallationRoot`. Папку можно убрать после успешной установки и сохранения
  нужных отчётов, когда её больше не использует сборка или восстановление.
- `.winbridge\updater\archives\<операция>` хранит прежний `src`,
  заменённые файлы runtime и архивы ручного восстановления. Архив с прежней
  историей задач хранится отдельно от временных файлов сборки.
- `runtime\update\<id>` хранит состояние штатного автообновления. Этот
  каталог может содержать работающий supervisor и данные для восстановления.
  Тестовые прогоны используют отдельные каталоги внутри workspaces.

Исторические `legacy-archive-first-7847418`, `legacy-src-first-7847418` и
`recovery-20261120-2dd912f7` лежат в корне рабочей установки .203.
Последний содержит прежнюю историю задач. Новые операции используют пути выше.

## Первый комплект в пустом каталоге

`scripts/initialize-windows-updater.ps1` готовит согласованный комплект и печатает
JSON с фактическим результатом `verify-runtime`. Нужны проверенные результаты
`build-windows-update.ps1`, исходники с тем же manifest SHA-256 и JSON конфигурации
worker с нужными проектами и путём state. Пути исходников, кэша и runtime задаются
отдельно. Каталог пакетов может быть на shared.

```powershell
.\scripts\initialize-windows-updater.ps1 `
  -RuntimeDirectory 'K:\_proj-26\winbridge\runtime-test' `
  -SourceDirectory $source -CandidateDirectory $candidate `
  -ManifestSha256 $manifestSha -CandidateReportSha256 $reportSha `
  -WorkerConfigTemplate $workerTemplate -SourcePackagesDirectory $packages `
  -CompilerCacheDirectory $cache -CargoExecutable (rustup which cargo)
```

`$reportSha` — проверенный SHA-256 файла `candidate-report.json` из сборки.
Если исходники для установки находятся в отдельной копии, передайте исходный
путь сборки через `-CandidateSourceDirectory`. Сценарий проверяет обе копии.
Он создаёт конфигурацию, журнал апдейтера и манифест и помещает worker на
постоянный путь только после манифеста. После ошибки сохраняет частичную
установку и отказывает повтору поверх неё. Bootstrap принимает пустой runtime.
Для существующей рабочей установки нужно отдельно подготовить перенос её state
и конфигурации.

Явное разрешение хранится в `winbridge-update.local.json` schema4 рядом с EXE:

```json
{
  "schemaVersion": 4,
  "sourceDirectory": "K:\\_proj-26\\winbridge\\updater-source",
  "runtimeDirectory": "K:\\_proj-26\\winbridge\\runtime-test-204",
  "workerConfigPath": "K:\\_proj-26\\winbridge\\runtime-test-204\\winbridge-worker.local.json",
  "sourcePackagesDirectory": "K:\\VMs\\shared\\WinBridge\\sources\\installed-updates",
  "build": {
    "powershellExecutable": "C:\\Program Files\\PowerShell\\7\\pwsh.exe",
    "timeoutMs": 1800000
  },
  "installation": {
    "schemaVersion": 1,
    "cargoExecutable": "C:\\Users\\USER\\.rustup\\toolchains\\stable-x86_64-pc-windows-msvc\\bin\\cargo.exe",
    "compilerCacheDirectory": "K:\\_proj-26\\winbridge\\cache\\installed-updates"
  }
}
```

Пути задаются установкой, подставляются под конкретный проверенный пакет и не
передаются в update request. Cache root должен существовать и быть отдельным от
source/runtime; пустой dedicated root получает compiler-only marker. Неизвестный
nonempty unmarked root сохраняется с ошибкой. Schema1–3 не включают management.
После изменения привязанных конфигов требуется обычный перезапуск worker.

Для Cargo используйте путь из `rustup which cargo`, затем проверьте `--version`.
`Get-Command cargo.exe` может вернуть rustup-прокси с несколькими hard links;
такой файл намеренно не проходит проверку локального executable. Указывайте
настоящий Cargo установленного toolchain, не ослабляйте проверку hard links.

### Значок Desktop после обновления

Для новой установки `-NotifyDesktopInTray` добавляет
`installation.notifyDesktopInTray: true` в `winbridge-update.local.json`.
Bootstrap проверяет поддержку фонового режима у проверенного комплекта
до записи runtime. Для уже установленной версии включите это поле только
после перехода на поддерживающий комплект и перезапустите worker штатным
способом. Отсутствующее поле оставляет автоматическое открытие отключённым.

После подтверждения нового worker и закрытия журнала keeper делает один
вызов `winbridge-desktop.exe --background` из этого же runtime, в той же
интерактивной Windows-сессии. Главное окно остаётся скрытым. Статус
обновления доступен в подсказке значка и в журнале Desktop. `post_update_desktop_launch`
в stderr supervisor содержит ID обновления, PID созданного процесса или
причину отказа. Создание процесса само по себе подтверждает только запуск
EXE, а готовность tray записывает Desktop событием `native.background.tray`.
Отказ фонового запуска оставляет установленную версию доступной. Desktop
можно открыть вручную.

Если обновление прервалось после остановки прежнего worker, исходный
supervisor сохраняет предупреждение. При включённом `notifyDesktopInTray`
он также показывает отдельный жёлтый значок Windows. Нажатие на значок
показывает причину, ключ запроса и команду чтения журнала с точным ID
обновления. Команда из сообщения работает из любого каталога PowerShell.
В сборках апдейтера с правкой `4982a829` кнопка «Копировать ошибку»
копирует причину, ID обновления и ключ. Кнопка «Копировать команду»
копирует только команду `journal status`. Для чтения журнала вставьте
её в PowerShell и выполните. В обоих полях можно выделить фрагмент
и нажать Ctrl+C. Копирование оставляет диалог открытым.
В старом окне с кнопкой OK можно попробовать Ctrl+C для всего сообщения.
Закрытие этого сообщения убирает значок. Если журнал уже
показывает новый результат, значок исчезает сам. Порядок диагностики при
закрытом Desktop описан в [разделе ниже](#диагностика-при-остановленном-worker).

## Переход с уже работающей установки

### Если перезапуск остановился на guard завершённого обновления

Если worker остановил запуск, консоль показывает причину и команду просмотра
журнала. Выполните её из каталога runtime. Для распознанного ID команда имеет вид
`.\winbridge-update.exe journal status UPDATE_ID`. Если ID прочитать не
удалось, команда без аргумента покажет состояние журнала и текущую операцию.
Для подтверждённого обновления новый worker при обычном запуске может сохранить
guard в `worker-update-guard.completed-UPDATE_ID.json`. Для этого он сверяет
обе базы, установленный набор, свободные замки worker/updater и пустой
activation Job прежнего worker. Старые PID после перезагрузки не запрашиваются: Windows
может передать их системным процессам.
Путь архива выводится в консоль. Если сведения расходятся, сохраните guard и
вывод команды для диагностики.

Для старого установленного worker используйте проверенный helper той же схемы
журналов. Перед запуском проверьте точный ID и что служба остановлена.

```powershell
& $helper --config $workerConfig reconcile-completed-restart $runtime $updateId
```

При успешной сверке команда выводит путь архива. Запустите установленный worker
обычной командой `serve`. Для запуска через Win+R можно указать
`conhost.exe cmd.exe /d /k` перед путём worker, чтобы при ошибке консоль осталась
открытой.

### Подготовка и публикация исходников

Если штатный `src` содержит другую ревизию, подготовьте новую копию заранее.
`prepare-windows-updater-source.ps1` принимает ZIP, его SHA-256, SHA-256
манифеста и точный commit. Сценарий проверяет копию ZIP и распакованное дерево,
затем пишет `prepared.json`. Используйте проверенный `winbridge-update.exe`
из Standard кандидата и заранее известный SHA-256 этого EXE.

```powershell
$installRoot = Split-Path -Parent $source
$common = @{
  VerifierExecutable = $verifier
  VerifierSha256 = $verifierSha
  ManifestSha256 = $manifestSha
  SourceCommit = $commit
}
$prepared = .\scripts\prepare-windows-updater-source.ps1 @common `
  -InstallationRoot $installRoot -SourceArchive $zip -ArchiveSha256 $zipSha |
  ConvertFrom-Json
$stage = $prepared.stageDirectory
$candidate = Join-Path $stage 'candidate'
```

Во время согласованного переключения дождитесь освобождения `src` сборками и
задачами. Получите SHA-256 манифеста прежнего дерева. `-Publish` переносит
прежний `src` в архив под `.winbridge\updater\archives` и помещает
подготовленное дерево на штатный путь. Если нужен особый путь, задайте
`-ArchiveDirectory` на том же локальном диске с существующим родителем.

```powershell
.\scripts\prepare-windows-updater-source.ps1 @common -Publish -StageDirectory $stage `
  -SourceDirectory $source `
  -PreviousManifestSha256 $previousManifestSha
```

При прерывании проверьте пути в `publication-intent.json`. Если путь `src`
свободен, а архив содержит исходный манифест с указанным SHA-256, переместите архив обратно
на прежний путь. Если `src` занят, сохраните оба дерева для проверки. Итоговый
`publication-result.json` появляется после сверки опубликованных файлов.

После публикации передайте штатный `$source` как `-SourceDirectory` и
`$candidate` как `-StagingDirectory` в `build-windows-update.ps1`.
Отдельная копия для сборки должна оставаться по прежнему пути до завершения
установки, чтобы скрипт мог проверить путь из отчёта кандидата.

### Проверка и установка runtime

Для первого перехода с legacy worker укажите `-LegacyWorkerSha256`.
Путь архива под `.winbridge\updater\archives` появится в плане. Другой путь
на том же диске можно задать через `-ArchiveDirectory`. Используйте JSON из
команды `serve` прежнего worker в `-WorkerConfigTemplate`. Для работающего
на .203 экземпляра это `winbridge-worker.multi-controller.json`. Пока старый
worker работает, выполните команду ниже с `-PlanOnly` вместо
`-LegacyConfigSha256 $configSha`. Она проверит кандидата, исходники и конфиг и
вернёт JSON со списком файлов для архива, запущенными процессами и
`legacyConfigSha256`. Сохраните этот SHA-256 в `$configSha` для установки.

Перед установкой дождитесь завершения задач, импортов и workflow, остановите
управляемые приложения и закройте старые worker и Desktop.

```powershell
.\scripts\initialize-windows-updater.ps1 `
  -RuntimeDirectory $runtime -SourceDirectory $source -CandidateDirectory $candidate `
  -ManifestSha256 $manifestSha -CandidateReportSha256 $reportSha `
  -WorkerConfigTemplate $previousWorkerConfig -SourcePackagesDirectory $packages `
  -CompilerCacheDirectory $cache -CargoExecutable (rustup which cargo) `
  -LegacyWorkerSha256 $previousWorkerSha `
  -LegacyConfigSha256 $configSha
```

При установке сценарий сверяет хеш конфига с планом, берёт блокировку
`stateDirectory\worker.lock` и проверяет завершение процессов. В архив
переносится только прежний набор заменяемых файлов. `stateDirectory`, проекты,
отчёты и формы сохраняются на своих путях,
в том числе при `stateDirectory = runtime\state`. Активный JSON переносится
в новый `winbridge-worker.local.json` с теми же байтами. Desktop получает новый
путь к этому JSON и сохраняет прежний `reportDirectory`. Сценарий печатает
результат `verify-runtime`. Проверку первого запуска и подключений выполняют
после отдельного запуска нового worker по прежнему пути EXE с новым JSON.

При сбое после создания `.winbridge-bootstrap.json` сохраните каталог установки
и новый архив. В архивном `legacy-runtime.json` перечислены исходные файлы и
их SHA-256. Для ручного восстановления до первого запуска нового worker сначала
проверьте оригиналы по этому плану и убедитесь, что все процессы из runtime
завершены. Переместите новые файлы bootstrap в отдельный каталог, затем верните
исходные файлы каждый на своё место без перезаписи. `stateDirectory` при этом
остаётся на месте. Если новый worker уже запускался, сначала проверьте состояние
журнала и сохраните его через согласованный процесс восстановления.

Проверка на Windows использует прежний опубликованный worker, локальный IPC и
отдельный тестовый журнал. В ней подтверждаются отказ при живом worker,
переход с `runtime\state`, сохранение конфигурации, форм, истории и новый запуск.
Переход рабочего экземпляра с его сетевой конфигурацией должен пройти свою
проверку подключений. [Сценарий проверки](../../scripts/test-windows-updater-legacy-bootstrap.ps1)

## Полный цикл рабочей установки

Входом служит полный опубликованный ZIP с UI после Windows full и проверки
этой версии на TEST с Desktop. Задайте `TARGET` и `BASELINE` как абсолютные
пути Debian к этому ZIP и архиву **текущей** рабочей версии. В проверенной
конфигурации .205 обе установки доступны, независимый launcher и клиент
работают, рабочий Desktop запущен в фоне. Проверьте отсутствие незавершённых
операций и свободное место. Предупредите пользователя перед переходом.
Рабочий Desktop сохранит формы и закроется. Команды после перезагрузки
Windows приведены в [README](../../README.md#после-перезагрузки-windows-на-205).

```bash
python3 scripts/update-installed.py update \
  --controller-config .winbridge/controller-test-205-20261207.local.json --project fixture \
  --runtime 'K:\_proj-26\winbridge\runtime' \
  --archive "$TARGET" --rollback-archive "$BASELINE" \
  --desktop save_and_exit --verify-history \
  --cycle-controller-config .winbridge/controller-snapshot.local.json
```

Здесь `--controller-config` указывает на независимый TEST-205 (1144).
Он выполняет подготовку, наблюдение и ротацию архивов. Параметр
`--cycle-controller-config` указывает на рабочий контроллер (1143).
Через него оператор проверяет исходного и нового воркера, выполняет
`fixture-success` в установленной рабочей версии и читает stdout и stderr.
Варианты `--recover-test-*` и регистрация у тестового launcher к рабочей
установке не применяются. Наличие точки отката не включает автоматический
рабочий откат.

До Start сверяются снимки обеих баз, процесс и хеш форм Desktop. После
перехода нужны committed, keeper, worker_confirmed, связь новой generation,
совпадение истории и форм. В последней строке успешного вызова проверить
`phase=succeeded`, `cycle.completed=true`, `cycle.stage=verified` и версии.
Путь из строки `State` относится к одной попытке. При обрыве сначала прочтите
`python3 scripts/update-installed.py report "$state"`. Для продолжения
наблюдения есть `resume`, для завершения оставшихся проверок после
подтверждения установки — `finish`. Описанные ниже правила работы
с принятыми задачами одинаковы для обеих установок.

## Полный цикл TEST-205

Начинать с проверенного опубликованного ZIP с UI. В примере `TARGET` и
`BASELINE` — абсолютные пути Debian к архивам кандидата и установленной
версии. `RUN` взять из текущего `status` лаунчера. Перед началом нужны
подключённые рабочий worker и TEST-205, независимый лаунчер, открытый
TEST Desktop и свободный слот без задач. Desktop сохранит формы и закроется.

```bash
python3 scripts/update-installed.py update \
  --controller-config .winbridge/controller-snapshot.local.json --project fixture \
  --runtime 'K:\_proj-26\winbridge\runtime-test-205' \
  --archive "$TARGET" --rollback-archive "$BASELINE" \
  --desktop save_and_exit --verify-history --recover-test-creation-failure "$RUN" \
  --cycle-controller-config .winbridge/controller-test-205-20261207.local.json
```

Рабочий контроллер выполняет команды подготовки и обслуживания архивов.
Параметр `--cycle-controller-config` указывает на контроллер **целевого**
TEST-воркера. До Start оператор сверяет исходный журнал, generation,
версию и рецепт `fixture-success` проекта `fixture`. Выбрать один режим
восстановления TEST при подготовке. В примере это отказ создания процесса.
Для частичной замены или истечения V6 использовать соответствующий флаг
вместо `--recover-test-creation-failure`. Для раздельных `prepare` и `start`
передать параметры цикла на этапе `prepare`.

После подтверждения установки, истории и хеша форм оператор регистрирует
преемника у прежнего лаунчера. Затем на целевой версии запускает
контрольную задачу и проверяет оба потока, включая текст UTF-8. Последним
шагом рабочий воркер выполняет [ротацию архивов](updater-archive-retention.md)
через проверенную копию `maintain-updater-archives.ps1 -Apply`.
После автоматического отката новый запуск уже принадлежит лаунчеру.
В этом случае регистрация преемника пропускается, исходное обновление
остаётся неуспешным даже при успешных проверках.

Сохранить путь из строки `State` как `state`. Поле `phase` относится
к установке, `cycle.completed` — ко всем дополнительным шагам.
В `cycle.checks` сохраняются ID задач, коды выхода, результат регистрации,
stdout и stderr контрольной задачи и списки сохранённых и удалённых архивов.

```bash
python3 scripts/update-installed.py report "$state"
```

`report` читает локальную квитанцию. При обрыве наблюдения во время
перехода использовать `resume "$state"`. После подтверждённого перехода
или отката незавершённые проверки можно продолжить явно.

```bash
python3 scripts/update-installed.py finish "$state"
```

`finish` запускает только ещё не выданные шаги. Для принятой задачи
оператор запрашивает исходный ID. Если подтверждение приёма потеряно
и ID неизвестен, он останавливается для диагностики. Повторного Start,
регистрации, контрольной задачи или ротации не будет.

## Отправка и наблюдение

### Подготовка запроса из опубликованного ZIP

Поместите чистый экспорт с собранным UI непосредственно в настроенный
`sourcePackagesDirectory`. `export-source.py --include-built-ui` выводит
в квитанции `archive`, `sha256`, `manifestSha256` и `sourceCommit` для аргументов ниже.
Укажите режим `headless`, если Desktop закрыт, или `save_and_exit`, если его
форму нужно сохранить перед выходом.

```powershell
.\scripts\prepare-windows-installed-update.ps1 `
  -RuntimeDirectory $runtime -ArchiveName $archiveName -ArchiveSha256 $archiveSha `
  -ManifestSha256 $manifestSha -SourceCommit $commit -Desktop headless `
  -Reason 'Обновить WinBridge до проверенной сборки' -RequestPath $requestPath
```

Сценарий сверяет ZIP, установленный набор, живой worker и дерево исходников.
При совпадении он создаёт новый `request.json` с уникальным ключом и выводит
текущий и целевой commit. Существующий файл сохраняется. Подготовка запроса
и запуск обновления выполняются отдельными командами. Сохраните этот запрос
до отправки. Если результат отправки неизвестен, используйте его ключ в
`update-status`.

### Запуск и проверка результата

Обычный запуск остаётся простой командой `winbridge-worker.exe --config PATH serve`.
При известном комплекте и явной policy он поднимает отдельный management endpoint.
После успешного bind worker пишет `WinBridge installed update management bound`
с адресом IPC, версией контракта и своим PID. Эта строка подтверждает только bind;
результат установки проверяется отдельно через статус операции и журнал.
Все команды ниже выполняются **Windows worker CLI**, подключаются к настоящему
настроенному процессу и выводят JSON. Desktop для headless проверки запускать
не требуется.

```powershell
$runtime = 'K:\_proj-26\winbridge\runtime-test-204'
$worker = Join-Path $runtime 'winbridge-worker.exe'
$config = Join-Path $runtime 'winbridge-worker.local.json'
& $worker --config $config update-info
& $worker --config $config update 'K:\path\request.json'
& $worker --config $config update-status 'my-update-key'
```

При принятии запроса CLI показывает «Запрос принят. Обновление ещё
выполняется» и ключ для `update-status`. Этот текст идёт в stderr,
JSON остаётся в stdout. Состояние `admitting` означает, что worker
принял запрос и ещё проверяет возможность обновления.

`request.json` содержит `request` (UpdateRequest contract1), `desktop` и `reason`.
`request.expected` берётся из `update-info.installation`; `request.source` — из
verified source publication: archiveName, archiveSha256, manifestSha256,
sourceCommit. Архив с этим именем должен находиться в sourcePackagesDirectory.
`request.idempotencyKey` сохраняется до отправки и используется во всех дальнейших
наблюдениях. Mode `headless` требует настоящей exclusive headless custody;
`save_and_exit` сохраняет форму и завершает original GUI. Force-kill режима нет.

В `update-status` поле `operation.phase` показывает текущий шаг запроса,
а `operation.update.phase` — сохранённое состояние обновления. При подготовке
Desktop прежний этап проверки кандидата очищается. Если сохранение или выход
Desktop не подтверждены, причина остаётся в `operation.error` и доступна
в истории. Когда журнал уже записал итоговое состояние обновления, его
причина имеет приоритет над прежней диагностикой.

Повтор с тем же key и payload наблюдает исходную операцию. Смена source, expected,
reason или Desktop mode под тем же key отвергается. Потеря ответа не разрешает
новый key или повтор процессов. После выхода старого worker старый IPC исчезает;
новый worker показывает сохранённый запрос как `historical`. Итог подтверждают вместе `update.phase = committed`, подтверждение
нового worker и его реальное соединение. Пока подтверждения нет, статус
содержит причину ожидания или неопределённого исхода.
Сохранённая история не даёт права восстановить original authority и возобновить
установку после crash.

Не удерживайте внутри обновляемого worker долгую accepted task, которая ждёт
завершения собственного обновления: drain должен дождаться её выхода. При вызове
через обычный runner отправьте короткий Start и завершите эту task; наблюдение
выполняется отдельными короткими readonly запросами.

### Проверка открытого Desktop в тестовом слоте

`scripts/test-windows-installed-update-desktop.ps1` один раз отправляет готовый
запрос `save_and_exit`, открывает окно `WinBridge - TEST: update Save/Exit` и
сохраняет отдельный отчёт. Передайте тестовый `-RuntimeDirectory`, независимый
`-ObserverWorkerExecutable`, подготовленный `-RequestPath`, новый
`-ReportDirectory`, а также `-ExpectedSetId`, `-ExpectedGeneration` и
`-ExpectedSourceCommit` исходного worker. Observer должен работать независимо
от обновляемого экземпляра, чтобы его ожидание не препятствовало drain.
Сценарий ждёт `desktop.prepare.ready` от PID открытого тестового окна перед
отправкой запроса. При `desktop.prepare.unavailable` он сохраняет событие
в `desktop-readiness.json` и завершает проверку. Причина регистрации
канала сохраняется в `logs/desktop.jsonl`.

Новый supervisor ждёт резервирования и ответа GUI до 180 секунд
на каждый запрос в пределах остатка исходного срока Save/Exit.
Новый Desktop ждёт проверки полномочий через worker до 120 секунд.
Уже запущенный Desktop предыдущей версии сохраняет прежние 45 секунд.
Истечение срока ожидания ответа не разрешает повтор Save или Exit.

При принятой команде Save работающий Desktop показывает короткое предупреждение
о сохранении форм. Оно не забирает фокус. В `runtime-test` заголовок помечен как
тестовый. Для проверки с поддерживающей версией исходного Desktop передайте
`-ExpectPreparationNotice`. Сценарий сверяет единственный
`native.updater.notice.shown` с PID исходного Desktop, ID обновления и сроком
Save, затем проверяет обычное завершение обновления. Подходящие записи из
текущего и ротированных логов сохраняются в `result.json.preparationNotice`.
Проверка также наблюдает видимое тестовое предупреждение через Win32 каждые
40 мс. В `result.json.noticeFocus` записано, сколько раз предупреждение было
видно и какое окно имело фокус. Для продолжения из уже запущенного тестового
трея укажите `-ExistingDesktopPid` и `-ExistingDesktopStartedAtMs`.
Сценарий сверит EXE и время запуска и откроет главное окно того же процесса
с тестовым заголовком. [Получение текущего окна с фокусом](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow)
Если предупреждение недоступно, Desktop записывает `native.updater.notice.unavailable`
и продолжает исходную обработку Save. В headless-режиме эта команда Desktop
не отправляется.

Успех подтверждают тот же update ID в `committed` и `worker_confirmed`,
выход исходного Desktop с кодом 0 и фактический `verify-runtime` кандидата.
При отказе отчёт запоминает, успел ли Desktop завершиться до выхода
наблюдателя. Повторное подключение к Debian и сохранность прежних задач
проверяются отдельно через controller.
Если IPC исходного worker уже закрыт, наблюдатель может зафиксировать
`coordinator_stopped` по записи об остановке и записи запуска в журнале.
В отчёте остаются ID и причина остановки исходной попытки.

Для проверки tray включите `notifyDesktopInTray` в тестовой установке и
передайте `-ExpectBackgroundTray`. Запрос `headless` начинает проверку при
закрытом Desktop. Запрос `save_and_exit` проверяет также прежнее окно.
Наблюдатель сверяет запуск от исходного supervisor и `native.background.tray`
от нового PID, ID обновления и скрытое главное окно. Результат в
`result.json.backgroundTray`. Новый значок тестового Desktop остаётся доступен
после проверки. Откройте его по завершении, если требуется проверить журнал.

## Ошибки и границы

### Первые действия при сбое

Возьмите ключ из сообщения Desktop, из подготовленного `request.json` или
из вывода команды `update`. При работающем worker выполните из каталога
`runtime` следующие команды, подставив ключ исходной попытки.

```powershell
$key = 'КЛЮЧ ИСХОДНОЙ ПОПЫТКИ'
.\winbridge-worker.exe --config .\winbridge-worker.local.json update-status $key
.\winbridge-update.exe journal status
```

Если worker недоступен, прочитайте [журнал напрямую](#диагностика-при-остановленном-worker).

- Если команда `update` не вернула ответ, проверьте `operation` по исходному
  ключу. При `operation: null` сохраните вывод команды и сверьте установку,
  которой отправляли запрос.
- Если статус сообщает «Нет подтверждения состояния Desktop от исходного
  supervisor», проверьте исходный ключ и `journal status`. Двухминутный предел
  относится к ожиданию worker. Срок Save/Exit и исходное владение сохраняются.
  При «Отмена ещё не отправлена» дождитесь завершения текущего обработчика
  и используйте тот же ключ.
- Если видите `indeterminate`, `Bootstrap Store busy` и `operation.update: null`,
  сохраните `attempt-result.json`. Убедитесь, что `journal status` показывает
  `info.activeUpdateId: null`, исходный worker жив, а каталог попытки содержит
  только `request.json`, `origin.json` и `attempt-result.json`. При этих
  условиях выполните `.\winbridge-worker.exe --config .\winbridge-worker.local.json update-abort $key`
  и дождитесь `aborted` в `update-status`. Для следующей попытки подготовьте
  новый запрос и отправьте из обычной PowerShell или через отдельный worker.
- Если прежний worker остановлен или исходная запись показывает
  `awaiting_controller` либо `manual_intervention`, сохраните отчёты по этому ID.
  Оставьте комплект, блокировку запуска и оба журнала на месте до разбора
  состояния замены и активации.
- Если тот же ID имеет `committed` и `worker_confirmed`, worker доступен, а
  значок Desktop отсутствует, проверьте `post_update_desktop_launch` и
  `native.background.tray`. При ошибке фонового запуска откройте Desktop
  по обычному пути.

Пока исходный worker хранит живую запись попытки, `elapsedMs` в
`update-status` показывает время с её принятия до наблюдения.
Для времени до фактического отказа используйте `elapsedMs` из сохранённого
`attempt-result.json`. Каталог попытки находится под
`runtime\update-state\management` и называется по SHA-256 ключа.
Ранняя отмена и обрыв после остановки worker проверены на Windows.
[Квитанции](../history/updater/handoff-main203-through-2026-11-21.md#диагностика-сбоя-после-остановки-прежнего-worker).

При ошибке до появления ID обновления Desktop показывает «Попытка обновления
требует проверки», причину и ключ принятого запроса. Передайте этот ключ в
команду `winbridge-worker.exe --config PATH update-status KEY`, чтобы прочитать
состояние исходной попытки. Если ID уже записан, Desktop показывает его
рядом с ключом и сообщает, когда итог обновления ещё не подтверждён.
Если Desktop был закрыт и включена настройка
`notifyDesktopInTray`, совместимая версия запускается свёрнутой в трей.

`update-status` показывает последний original stage/error и journal root. Логи
helper находятся под runtime/update-state/management/SHA256(key); candidate build
и supervisor сохраняют собственные output/journal records. Они не удаляются
автоматически при неудаче. Внутри proposal directory `tmp-fresh-updater` содержит
воспроизводимые helper source/build copies; удалять его можно после завершения
попытки и подтверждённого process/Job cleanup. Сам management directory, request/
origin/result receipts и journals не являются disposable cache.

После успешной передачи управления supervisor исходный воркер с поддержкой
замеров пишет в этот же каталог `bootstrap-handoff.json`. Сверяйте
`updateId` и `launchId` с журналом. В `diagnostics.phases` поле
`final.elapsedMs` отсчитывается от начала отдельной фазы. Счётчики
хеширования относятся ко всему процессу, включая параллельные проверки.
Файл создаётся один раз. Ошибка записи выводится в stderr и не меняет
исход запуска. Отсутствующий или неполный файл не даёт оснований повторять
Start. Итог обновления проверяйте по журналу и состоянию установленного воркера.

При остановке до переключения, неизвестном исходе или ручном восстановлении
Desktop показывает действие для этого состояния и команду чтения журнала с
конкретным ID.

Тестовый `scripts/test-windows-installed-update-cycle.ps1 -Mode full` по умолчанию
проверяет обновление с настоящими формами Desktop, Save/Exit и восстановлением
состояния. Флаг `-Headless` использует тот же цикл без запуска Desktop: проверяет
замену runtime, keeper, подключение, старую историю и новую задачу. В отчёте
`desktopMode=headless`, а признаки проверки форм — `false`. Этот режим подходит
для первоначальной установки согласованной пары worker/Desktop; затем GUI-путь
проверяют отдельным циклом без `-Headless`. Полный кандидат по-прежнему содержит
все компоненты; проверки Main33 выполняются отдельно.

### Диагностика при остановленном worker

Откройте PowerShell в каталоге установки `runtime`. Эти команды читают журнал
напрямую. Первая показывает текущий ID, если он уже записан. Подставьте его
во вторую и третью команды, чтобы сохранить итог и запись supervisor.

```powershell
.\winbridge-update.exe journal status
.\winbridge-update.exe journal status $updateId
.\winbridge-update.exe journal supervisor-status $updateId
```

Для диагностики сохраните вывод команд, исходный `request.json`, ключ и ID
попытки. Если ID ещё отсутствует, сохраните `attempt-result.json` и логи из
каталога `update-state\management` для этого ключа. При `manual_intervention`
или неизвестном исходе оставьте файлы runtime, guard и обе базы на месте до
сверки. Проверку завершённого обновления при следующем запуске описывает
[раздел про guard](#если-перезапуск-остановился-на-guard-завершённого-обновления).

Если supervisor получил ошибку после начала остановки прежнего worker, он
сохраняет предупреждение с ключом и ID той же попытки. Когда Desktop доступен,
это предупреждение видно в нём даже без соединения с worker. Команда в
предупреждении читает журнал напрямую. Если обновление ещё удерживает
блокировку запуска Desktop, прочитайте журнал в PowerShell и сохраните
`runtime\update\<id>\supervisor\stderr.log`.

Helper пишет `WinBridge helper preparation` с key, phase, elapsedMs и stepMs:
archive-staged, compiler-start-ready, compiler-resume-confirmed (или start-failed),
compiler-cleanup-observed, helper-image-copied и verified/rejected. Это измерение
реально достигнутых точек, не выдача startup grant или подтверждение установки.
`helper-cleanup.json.elapsedMs` по-прежнему измеряет compiler/cleanup; отдельное
`preparationElapsedMs` включает предшествующие archive/mirror/config операции.
После cleanup ещё выполняются source verification, independent copy и query:
их время видно в следующих checkpoints. Startup/RPC deadlines этим не меняются.

Если original attempt остановился до cutover и его acknowledged supervisor
сохранился, явный `update-abort KEY` использует existing pre-cutover driver и ждёт
actual original process exit. Если исходный Exit Desktop уже выдан, тот же
supervisor сначала подтверждает его по удерживаемому дескриптору процесса и
удерживает блокировку запуска Desktop. Это чтение исхода выданного Exit.
Если его подтвердить не удалось, исходная попытка остаётся для разбора.
При сообщении «Отмена ещё не отправлена» можно снова вызвать
`update-abort` с тем же ключом после устранения причины. Когда команда
отмены уже отправлена, используйте `update-status` с тем же ключом.
Если helper уже подготовлен, а исходный worker
ещё не отправлял запрос keeper, `update-abort KEY` завершает тот же `Requested`
в журнале и сохраняет подготовленные файлы для диагностики. Этот вариант
требует живого исходного worker, его исходного владельца журнала и отсутствия
записи supervisor или reservation. При неизвестном исходе запуска сохраняется
исходная попытка и её ресурсы для разбора.
После cutover этот abort не является rollback. Не удаляйте runtime/config/journal
или guards для обхода ошибки.

До замены бинарников сбой может оставить в sourceDirectory исходники кандидата.
Когда abort подтверждён и `activeUpdateId` отсутствует, сравните
`update-info.installation.baselineManifestSha256` с
`update-info.worker.build.sourceManifestSha256`. Если они различаются,
сохраните папку исходников кандидата и восстановите из проверенного архива
исходники запущенного worker. Проверьте восстановленный каталог командой
`winbridge-update.exe verify-source SOURCE_DIRECTORY EXPECTED_MANIFEST_SHA256`.
Отправляйте запрос с новым ключом только после совпадения этих SHA-256.

При отказе `Keeper already delegated update …` проверьте указанный update ID.
Standard keeper пока удерживает одну запись делегирования на время своей
жизни, в том числе после завершённого abort. Для нового старта требуется
разбор состояния и согласованный перезапуск без внешнего Job. Сохраните
worker и updater journals. Ранний отказ выдаётся до записи нового запроса
и запуска сборки. Обычные команды worker могут продолжать работу.

Cold worker внутри неизвестного внешнего Job не имеет права запускать updater
через breakaway. Native test harness поэтому не подтверждает обычный cold-start
простым запуском Standard EXE в своём Job. Для такого gate может потребоваться
один ручной запуск подготовленного тестового worker; точная команда сообщается
после подготовки пакета. Activated worker использует original keeper и свежий
managed updater, без этого обхода.

Windows Terminal также может помещать PowerShell и worker в Job. Поэтому новая
вкладка Terminal не гарантирует независимый cold start. В подтверждённом случае
на .204 worker15088, pwsh8512 и WindowsTerminal18476 все имели Job membership;
Start был отклонён до создания proposal. Новая source-версия worker заранее
выводит `self-update blocked for this cold start`, если видит этот случай; native
проверка этой диагностики ещё впереди.
Если независимый launcher недоступен, для резервного ручного тестового запуска
сначала подтвердите ownership и завершите только тестовый worker через
Ctrl+C. Через **Win+R**, вне вкладки Terminal, можно явно запустить классическую
консоль: `conhost.exe K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.local.json serve`.
После этого повторно подтвердите фактическую Job membership и соединение;
смена консоли сама по себе не является native доказательством или разрешением
повторить неизвестный исход. Не закрывайте весь Terminal с другими worker.

Текущий ordinary entry использует SameSchemaInstallV1. Future updater-schema
bridge, automatic GUI reopen и полная установка/миграция подтверждаются отдельными
этапами. [Реализация и состояние проверок](../analysis/updater-installed-management-204-2026-11-15.md).

Проверенный первый normal Standard97→7ea цикл и ошибка второго7ea→83 описаны в
[native checkpoint 2026-11-16](../analysis/updater-normal-recovery-204-2026-11-16.md).
Compiler hard links теперь копируются в независимый helper под cache lease;
execution guards сохраняются. Helper-only failure в устаревшей версии до acknowledged
supervisor может не иметь normal abort/recovery: смена key или удаление ledger
не является исправлением. Выполненный manual test reset с архивом не означает
поддержку автоматического восстановления рабочей установки.

В main реализован явный abort helper-only failure
в том же живом worker. Он требует retained original session/config pins,
подтверждённого исходным builder отсутствия compiler/Job и отсутствия updater
root/launch. Runtime, конфигурация и журнал задач не пересоздаются, файлы ошибки
сохраняются. Живой владелец удерживает handle файла `helper-start.json` с момента
его создания. После подтверждённой отмены он переносит именно этот файл в
`helper-start.aborted.json`, сохраняя содержимое. Это снимает блокировку новых
ключей и после замены процесса worker. Прежний ключ остаётся в истории и не
запускается повторно. Saved `helper-cleanup.json`/`abort-result.json` сами по себе
не снимают блокировку и не дают управления старыми процессами. Panic/unknown
spawn/probe остаются для разбора. Helper failure→abort→GUI update и возврат
версии подтверждены на отдельных TEST builds25 ноября; это не приёмка нового
Desktop Reserve fix. [Scope и квитанции](../validation/helper-build-recovery-204-2026-11-25.md).
Фактическую рабочую версию брать из handoff.

### Восстановление с архивом прежней установки

Если штатный abort недоступен, подготовить отдельный проверенный сценарий через
уже запущенный внешний launcher. Архивировать прежние runtime/source/configs и
оба журнала, SQLite — через consistent backup. Перед stop/replace подтвердить
точные процессы/Job, целевой пакет и возможность наблюдать ту же операцию.

Для Standard оператор принимает `--rollback-archive ZIP` на
этапе `prepare`. ZIP исходников текущей версии размещается под
`shared/WinBridge`. Апдейтер связывает его с согласованным снимком SQLite и
ключом нового запроса. Сборки Windows должны поддерживать
`journal prepare-rollback-checkpoint` и `rollback-interrupted-standard`.

Если установленный апдейтер ещё не поддерживает подготовку точки отката,
передайте путь к проверенному Standard EXE на локальном диске Windows через
`--checkpoint-updater PATH --checkpoint-updater-sha256 SHA256` вместе с
`--rollback-archive`. Оператор копирует EXE в staging, сверяет его SHA-256 и
вызывает только `journal prepare-rollback-checkpoint`. `Start` использует
установленный worker и сверяет исходную точку отката с текущим журналом.

Обновлённый локальный клиент ждёт ответа на `Start` до 240 секунд.
У установленного клиента `1236d7b7` предел остаётся 120 секунд.
Оператор отводит по 360 секунд на каждую задачу `Prepare` и `Start`,
включая запуск PowerShell и проверку файлов. На остальные задачи через
worker отводится по 120 секунд. При потере ответа наблюдайте исходную
попытку по тому же ключу.

Keeper и bridge при `Start` ждут ответ в пределах остатка срока исходного
билета. Подключение к занятому каналу входит в это время. Наблюдение
после истечения срока доступно отдельно, до 45 секунд на ответ.
Сроки запуска supervisor и разрешений на финализацию задаются отдельно.

В управляемом запуске новый worker выбирает 90 секунд только при наличии
маркера поддержки в обоих проверенных образах keeper и supervisor.
При смешанных версиях остаётся 20 секунд. Для сохранённых билетов действует
их исходный срок, а без явного срока — 10 секунд. Наблюдение Ready не
возобновляет билет. Срок bridge задаётся отдельно.

Окно запуска общее для всей активации. К моменту входа в рабочий
режим (V6) часть времени уже потрачена на подготовку и подключение.
Версия supervisor и поддержка в проверенном образе нового worker
определяют срок при создании попытки.

| Supervisor | Worker без маркера | Только первый маркер | Оба маркера |
|---|---:|---:|---:|
| С поддержкой второго маркера (`e9d11df3`) | 300 с | 600 с | 1200 с |
| Установленный `46b64047` | 300 с | 600 с | 600 с |
| Ранний с пределом 480 с | 300 с | 480 с | 480 с |

Новый worker сохраняет ответ `--activation-startup-support` для старых версий
и отдельно отвечает на `--activation-startup-support-v2`. При обновлении
supervisor проверяет байты уже открытого образа без запуска команды.
Чтение журнала и переход между этапами не продлевают срок попытки.
Оператор по-прежнему прекращает наблюдение через 600 секунд без прогресса.
Сохранение форм и выход Desktop имеют отдельный срок.

При активации составная проверка V7 с чтением графа до и после IPC
получает до 90 секунд. На отдельный ответ о состоянии активации
отводится до 45 секунд. Внутри транзакции финализации проверка V7
ограничена 45 секундами. Более ранние сроки вызывающей операции
и разрешения на финализацию остаются в силе. Эти окна не разрешают
повтор команды и не изменяют предел наблюдения без прогресса в 10 минут.

В `821d4b59` при повторных чтениях журнала апдейтера процесс запоминает
SHA-256 снимка SQLite, для которого уже подтверждено отсутствие
блокирующей финализации. Снимок сериализуется в транзакции чтения
с учётом WAL. При изменении снимка, недоступности сериализации, размере
более 64 МиБ или через соединение с правом записи прошлые решения
проверяются полностью. Ошибки и незавершённые решения не кэшируются.
Проверки текущей активации, владельца, процессов и сроков сохраняются.

После подтверждённого прерывания замены операция выполняется из исходного
файла состояния. Слот должен соответствовать действующему внешнему launcher.

```bash
python3 scripts/update-installed.py rollback /path/to/state.json --launcher-slot 203
python3 scripts/update-installed.py resume /path/to/state.json
```

Launcher проверяет целевой ID, комплект и исходный worker перед возвратом
runtime. Оператор подтверждает результат после запуска прежнего worker и
его подключения к контроллеру. После запуска скрипт до 600 секунд
наблюдает тот же процесс. При временной недоступности `update-info`
или `info` повторяется только чтение. Смена журнала задач прерывает
проверку. При потере ответа `resume` наблюдает исходный
operation ID, в том числе после смены сессии launcher. Приёмка обычного
операторского маршрута описана в [handoff](../handoff.md).

### Подтверждённый отказ создания процесса

Начиная с `4f8b9155` путь `rollback-interrupted-standard` допускает
также отказ создания нового worker после полной замены файлов. Для этого
журнал должен подтвердить терминальный `creation_failed` на исходной
ревизии `verifying_local`. Проверяются история активации, связь с заменой
и отсутствие последующих записей от writer до финализации. Сохраняются
проверки владельца, завершения supervisor, файлов и базы задач.

Отсутствие PID, потеря ответа или `indeterminate` такого допуска не дают.
Если процесс успел запуститься и завершился, это отдельный сценарий.
Оператор использует закреплённый при подготовке `observer-worker.exe`.
Для штатной проверки исправление должно быть в исходной установке
до подготовки перехода. Подменять наблюдатель в готовой попытке нельзя.

На TEST-205 26 декабря подтверждён отказ до CreateProcess при занятом
имени Job. В этом случае launcher recover требует отсутствующую запись
создания процесса. Возврат через закреплённый observer проверен отдельно
после освобождения исходных процессов и блокировок. [Квитанции](../handoff.md).
Флаг `--recover-test-build-failure` применяется к неопределённому исходу
сборки. При более позднем отказе CLI сохраняет исходную причину для разбора.

#### Восстановление TEST-205 при отказе создания worker

Параметр `--recover-test-creation-failure RUN` доступен для `prepare`
и `update`. Он относится только к TEST-205 с открытым фоновым Desktop,
подготовленной точкой отката и независимым рабочим воркером. Сначала
сверить текущий RUN через `status` лаунчера. После успешного перехода
подтвердить преемника через `track-successor`. У такого запуска поле
`run.pid` остаётся привязанным к первому процессу, а `trackedUpdates`
отражает цепочку. Оператор сопоставляет последний ID с Desktop, launcher
перед остановкой проверяет сохранённые дескрипторы.

В примере `RUN` — текущий номер запуска, `TARGET` и `BASELINE` — полные
пути на Debian к опубликованным архивам кандидата и установленной версии.

```bash
python3 scripts/update-installed.py update \
  --controller-config .winbridge/controller-snapshot.local.json --project fixture \
  --runtime 'K:\_proj-26\winbridge\runtime-test-205' \
  --archive "$TARGET" --rollback-archive "$BASELINE" \
  --desktop save_and_exit --verify-history --recover-test-creation-failure "$RUN"
```

При раздельных `prepare` и `start` режим сохраняется в параметрах подготовки.
Оператор повторно проверяет запуск, хеш лаунчера и формы перед Start.
Если исходный координатор остановился на `starting-worker` в
`verifying_local`, один пакет через лаунчер проверяет терминальную запись
`creation_failed`, исходный runtime, процессы и Job. При допуске пакет
создаёт архив с `.keep` в
`.winbridge/updater/archives/test-205-creation-failed-UPDATE_ID`,
освобождает запуск, выполняет штатный откат, возвращает worker на RUN+1
и открывает Desktop в фоне. Текущая база задач сохраняется.
Оператор сопоставляет историю до исходной границы и хеш форм.
Повторные наблюдения одной стадии не продлевают 600 секунд без прогресса.

После подтверждённого отката команды `update`, `start` и `resume` возвращают
ненулевой код, поскольку установить кандидата не удалось. В `report STATE`
проверить `phase=rolled-back`, `rollbackStage=verified`, фактически
возвращённую версию `restoredCommit`, причину `firstInspectionReason`,
`creationArchive`, `rollbackHandoff`, `verifiedHistory` и `rollbackDesktop`.
Если наблюдение прервалось, `resume STATE` запрашивает исходную операцию.
Если до отправки пакета остался подтверждённый отказ и сохранён
`needs-inspection`, для той же подготовки предусмотрен
`recover-test-creation STATE`. После записи `rollbackDispatch` эта команда
только читает исходную операцию. Её код 0 подтверждает успешный откат.
При неизвестном исходе остановки или
запуска сохранить квитанции и проверить тот же процесс.

#### Возврат TEST-205 под управление launcher

Для нового маршрута нужен запущенный **до начала попытки** launcher
с `creationFailureRecoveryVersion=1` и исходным дескриптором worker.
Оператор должен подготовить TEST-205 с `--verify-history` и
`--rollback-archive`, версия `rollbackHandoffVersion` в state.json равна 1.
Старые попытки остаются на прежнем маршруте. Перезапуск launcher после
сбоя теряет исходный дескриптор.

Сначала сверить исходный run, update ID и архив восстановления, сохранить
файлы, управляющие квитанции и согласованные снимки обоих журналов.
В PowerShell переменные ниже обозначают проверенный путь к launcher, его
PID, номер запуска TEST и исходный UUID обновления.

```powershell
& $launcher --slot 205 status $launcherPid $run
& $launcher --slot 205 inspect-recovery $updateId
```

Для отказа создания ожидаются `successorState=not_created`,
`successor=null`, `jobState=empty`, `quiescent=true` и исходные
worker и supervisor. Диагностика сама по себе не разрешает остановку.
После сверки вызвать один раз следующую команду.

```powershell
& $launcher --slot 205 recover-creation-failed $launcherPid $run $updateId
```

Launcher повторно проверяет журнал, владельца и Job, останавливает только
подтверждённый supervisor и проверяет освобождение блокировок. Для
продолжения необходимы `phase=recovered` и точный `recoveredUpdateId`.
При потере ответа читать `status` того же запуска. Обычный `recover`
по-прежнему требует запись о созданном процессе.

На Debian передать номер **освобождённого** запуска. Например, для запуска 8
следующим будет 9.

```bash
python3 scripts/update-installed.py rollback /path/to/state.json --launcher-slot 205 --recovered-run 8
```

После штатного отката тот же launcher запускает восстановленный worker.
Оператор сверяет PID и время создания, установку, подключение, поколение
и историю задач до исходной границы. В отчёте сохраняются
`rollbackHandoff` и `verifiedHistory`. При неясном результате использовать
`resume` с тем же state.json. Запасного самостоятельного запуска нет.
Возврат Desktop и проверка черновика выполняются отдельно.

При переходе через keeper компилятор может оставить `helper-start.json`.
После отката журнал апдейтера уже не содержит исходного обновления.
Сочетание этих признаков блокирует новый запрос. С 36f1baee после
подтверждённого отката с `--recovered-run` оператор проверяет исходный
запрос, завершение компилятора, Job, журнал и блокировки до старта worker.
Маркер переименовывается в `helper-start.rolled-back-UPDATE_ID.json`,
а `request.json` сохраняется для защиты от повтора. Если отдельной
сборки helper не было, поле `rollbackHelper` остаётся пустым.
При отсутствии доказательств завершения helper сохранять его файлы и
исходную попытку. Удалять каталог запроса нельзя.

### Проверка частичной замены до отката

Для Standard schema 4 в фазе `replacing` доступна автономная проверка
сборкой worker от `d33e4214`. Использовать проверенный EXE вне заменяемого
набора. В PowerShell `$observer` указывает на этот EXE, `$config` и
`$runtime` относятся к прерванной установке. Из исходной подготовки взять
UUID обновления, путь к каталогу `rollback-checkpoint` и сохранённый
`databaseSha256` снимка журнала апдейтера.

```powershell
& $observer --config $config inspect-partial-replacement $runtime $updateId (Join-Path $checkpoint 'updates.sqlite') $databaseSha256
```

Проверка требует свободных блокировок установки и worker, завершения
исходных worker и supervisor, пустых доменов исполнения и отсутствия
активации. Сверяет владельца, состояние файлов, журналы, текущие исходники
и прежний архив. Если проверка отказала, сохранить исходную попытку.
Истечение 600 с без прогресса не доказывает выход процессов.

В отчёте `partial_replacement_inspection` сверить `updateId`, `key`,
`journal`, обе ревизии, `replacementAttemptId` и процессы. Для каждого
файла `state` показывает последнюю запись журнала, `live` — фактическое
состояние в runtime. При `retire_issued` старый файл может ещё находиться
на месте или уже лежать в каталоге сохранённых файлов. Во втором случае
ожидаются `live=missing`, `originalRetained=true`, `returnOriginal=true`.
Поле `moveCount` относится только к файлам runtime.

Команда не создаёт каталог отката, не возвращает файлы и не запускает
процессы установки. Блокировки освобождаются при выходе. Отчёт не даёт
права на откат. Для самого отката сохранить комплект восстановления,
сверить принадлежность и завершение процессов и Job. Штатный откат
самостоятельно захватывает блокировки и заново проверяет состояние.

#### Освобождение запуска TEST-205 при частичной замене

Сборка лаунчера `8b046179` добавляет отдельную команду для фазы
`replacing` до активации. Команда доступна, если `status` исходного
лаунчера на слоте 205 показывает `partialReplacementRecoveryVersion=1`.
Нужен тот же процесс лаунчера, который запускал worker. При перезапуске
теряются дескрипторы исходного процесса и цепочки преемников. Подмена
клиентского EXE не добавляет возможность в уже работающий лаунчер.

Перед вызовом сверить PID лаунчера, номер запуска, `run.pid`,
`trackedUpdates` и UUID обновления с исходной подготовкой. Сохранить
квитанцию запуска, файлы, управляющие записи и согласованные снимки обеих
баз. Проверить результат `inspect-partial-replacement` для этого UUID.
При живом supervisor, незавершённом Job или неясном состоянии сохранить
текущую попытку. Самостоятельно эта команда процессы не останавливает.

```powershell
& $launcher --slot 205 recover-partial $launcherPid $run $updateId
```

Лаунчер сверяет последнего worker с данными supervisor и квитанцией
остановки, проверяет выход всех сохранённых worker и keeper, пустые Job
и отсутствие активации. Он удерживает блокировки worker и апдейтера до
сохранения квитанции запуска. При потере ответа прочитать её через
`status` с теми же PID и номером запуска. Продолжать только при
`run.phase=recovered`, `run.recoveredUpdateId`, совпадающем с UUID
обновления, и пустом `trackedUpdates`.

Освобождение запуска сохраняет ограничение на старт worker. Возврат
файлов, запуск и проверку подключения выполняет отдельный
[откат с передачей управления](#возврат-test-205-под-управление-launcher).

#### Восстановление через оператор TEST-205

В `prepare` или `update` указать
`--recover-test-partial-replacement RUN`, где RUN — номер текущего
запуска TEST-205 у лаунчера. Нужны независимый рабочий runner,
`--verify-history`, `--desktop save_and_exit`, запущенный TEST Desktop
и `--rollback-archive` с исходной версией. Флаг несовместим с
`--recover-test-creation-failure` и `--recover-test-expired-v6`. Подготовка и Start проверяют поддержку
`recover-partial` у запущенного лаунчера и `inspect-partial-replacement`
у сохранённой копии исходного worker.

При диагностике `indeterminate` от координатора и активной записи
`replacing` того же запроса команды `start` и `update` запускают проверку
восстановления. При аварийном выходе supervisor сообщение может отсутствовать.
Тогда при недоступном IPC оператор проверяет процесс по пути и вызывает
`inspect-partial-replacement`, если не видит работающего supervisor.
Само отсутствие процесса в списке ничего не разрешает. Нужна штатная
проверка выхода владельцев, точки отката и расположения файлов. Оператор
сверяет квитанцию с запросом, исходным worker и текущей ревизией журнала.
Перед освобождением запуска Windows повторно проверяет состояние.

После 600 с без прогресса оператор только фиксирует
остановившуюся ревизию. При сохранённом наблюдении журнала для этой
ревизии можно явно запросить проверку тем же файлом состояния.

```bash
python3 scripts/update-installed.py recover-test-partial "$state"
python3 scripts/update-installed.py report "$state"
```

После успешной автономной проверки оператор сохраняет оба журнала
через SQLite backup, сверяет историю, контрольные файлы и обе версии
пяти файлов по журналу замены. Каталог `archives/test-205-partial-UUID`
защищён `.keep`. Повторная проверка должна совпасть с первой. Затем
лаунчер проверяет завершение владельцев и освобождает запуск. Штатный
откат возвращает исходные файлы. Оператор проверяет подключение нового
worker под следующим номером запуска, историю и формы фонового Desktop.
При потере ответа использовать `resume` с тем же файлом состояния.
Поля `partialArchive`, `rollbackHandoff` и `rollbackDesktop` относятся
к подтверждённому возврату. Исходное обновление остаётся неуспешным.
На TEST-205 27 декабря [проверен возврат](../handoff.md) после 600 с
без прогресса и явного вызова `recover-test-partial`. В этом случае
`report` сохраняет причину остановки в `error` и последнюю фазу исходной
попытки в `rootPhase`. Успешное восстановление подтверждают
`phase=rolled-back` и `rollbackStage=verified`. Автоматический запуск по
диагностике координатора этим прогоном не проверен. В следующей проверке
на run 26 команда `update` сама запустила восстановление по квитанции
`partialInspection` без сообщения координатора. Лимит простоя не менялся.

### Проверка Release после неподтверждённого V8

В ветке `test/wal-readers-205` с `6782e4c6` есть отдельная команда
диагностики для Windows Standard. Используйте проверенную копию updater
из [прогона с сохранением EXE](updater-development.md), указав в
`$Config` путь к конфигурации updater проверяемой установки.

```powershell
& $Updater --config $Config journal inspect-released-recovery $UpdateId
```

Команда читает исходную цепочку активации, финальную резервную копию
воркера и текущую базу. Требуются committed, V8 в состоянии indeterminate
на ревизии 1, прежний владелец журнала и совпадение activeUpdateId журнала с ID этой попытки.
Допустимы изменения метаданных, подтверждённые квитанцией записи в журнал,
и ровно одна команда Release с исходным ключом V8. Проверяются также
прежние команды, задачи, события и байты вывода.

Успешный результат `released_standard_recovery_inspection` подтверждает
сравнение данных на момент чтения. Поле `activeConfirmed` остаётся false.
PID и имя Job взяты из истории. Перед любым действием заново проверяйте
владельцев и фактический состав Job. Команда не изменяет журналы,
не завершает процессы и не снимает запрет запуска. Не используйте результат
как разрешение на повтор Start, V8 или откат по сценарию V6.

### Неподтверждённый V6 до финализации

Если обновление осталось в `awaiting_controller`, сначала проверить
`journal inspect-unfinalized-recovery UPDATE_ID` через проверенный updater
с конфигурацией этой установки. В версии `e9d11df3` допускается также
запись V6 `indeterminate`, сделанная при истечении исходного срока или позже.
В этом случае требуется подтверждённый выход именно того процесса,
которому выдали команду. Текущее время должно быть не раньше времени
записи. Один лишь таймаут, запись `issued` и ранняя неопределённость
оснований для возврата не дают. Повтор V6 запрещён.

Проверка отклоняет попытку при наличии намерения, записи или истории
финализации. Сохраняются проверки исходной цепочки журнала, владельца,
прав записи worker и пользовательских данных. Чтение не запускает откат.
Перед `rollback-unfinalized-standard` сохранить файлы и согласованные
снимки обеих баз, подтвердить выход процессов и освобождение Job.
Откат повторно проверяет данные под блокировкой. Обычная команда
оператора `rollback` предназначена для прерывания замены на более ранней
фазе и не переключается автоматически на этот сценарий.

Для TEST-205 при `prepare` или `update` можно выбрать
`--recover-test-expired-v6 RUN` с номером текущего запуска лаунчера.
Нужны открытый TEST Desktop, `--desktop save_and_exit`, `--verify-history`
и `--rollback-archive` исходной версии. Выбрать можно только один режим
восстановления TEST. При `start` или `update` оператор начинает проверку
для того же активного ID при `awaiting_controller` и диагностике
`indeterminate` на шаге `entering-resident-lifetime`.

Если раньше прошли 600 с без прогресса, оператор останавливает наблюдение.
Продолжить его можно на исходном файле состояния. После получения
`needs-inspection` с указанной диагностикой отдельно запросить возврат.

```bash
python3 scripts/update-installed.py resume "$state"
python3 scripts/update-installed.py report "$state"
# Только после проверки фазы и причины
python3 scripts/update-installed.py recover-test-v6 "$state"
```

Windows сверяет исходный запуск, выход обоих воркеров, пустой Job,
отсутствие финализации и данные. В согласованном снимке журнала проверяет
истечение V6 и получателя. Для архива берёт прежние файлы из
`previous-runtime` после штатной проверки и сверяет хеши с журналом замены.
Файлы в `displaced-runtime` могут оставаться заблокированными.
После проверки архива и повторной сверки
лаунчер освобождает запуск. Штатный откат сохраняет текущую историю задач.
После выдачи команды `resume` наблюдает тот же откат. В отчёте
`rolled-back` и `v6Archive` подтверждают возврат исходной версии.
Обновление остаётся неуспешным.

На TEST-205 [проверен автоматический возврат](../handoff.md) с кандидатом
V1. Окно активации начинается раньше ожидания V6. Диагностика пришла за
183 с до остановки наблюдателя. Для V2 с окном 1200 с в предыдущей попытке
раньше истекли 600 с простоя, понадобилось продолжить наблюдение.
Команда `update` при успешном откате возвращает код 1, поскольку целевую
версию установить не удалось. Проверить исходную причину и результат
восстановления можно через `report` по тому же файлу.

### Сверка истории задач

Параметр `--verify-history` у `prepare` и `update` включает проверку при
обновлении через отдельный worker. Целевой worker должен быть свободен.
На Windows используется `C:\Python311\python.exe`. Сценарий открывает
`journal.sqlite` в режиме чтения и за одну транзакцию считает SHA-256
задач, включая записи событий, и всех частей вывода с номерами,
потоками и смещениями. Значения команд и вывода в отчёт не попадают.

Сочетание `--verify-history` и `--rollback-archive` сохраняет согласованный
снимок SQLite в `task-checkpoint/worker.sqlite` рядом с `rollback-checkpoint`
в локальном staging операции. Путь и SHA-256 записываются в
`prepared.taskCheckpoint`. Перед выдачей Start сверяются хеш снимка и
полная текущая история. Если история изменилась, переход останавливается.
Снимок нужен для проверки сохранности данных. Текущая база остаётся на месте.

Граница — максимальный SQLite rowid задачи при подготовке. Проверка
рассчитана на переходы с сохранением rowid. Новые задачи выше границы
не входят в сравнение. После подтверждения keeper оператор сверяет
счётчики и хеш в `prepared.history` и `lastProbe.history`. Расхождение
даёт `needs-inspection`. Не повторяйте Start и не восстанавливайте
архивную базу поверх текущей. Настройки и формы проверяются отдельно.

### Отчёт по сохранённой попытке

`python3 scripts/update-installed.py report "$STATE"` читает локальный
`state.json` даже во время наблюдения. Команда не обращается к Windows.
Поле `observedAt` показывает время последнего опроса в секундах Unix.
Отчёт повторно проверяет сохранённые квитанции, показывает исходную,
целевую и наблюдавшуюся версии, ID обновления и задач Start, этап журнала,
последнюю ошибку и подтверждённые счётчики истории. При нехватке данных
для подтверждения успеха поле `phase` получает значение `needs-inspection`.
Хеш форм после возврата Desktop требует сравнения с исходным хешем.
Код выхода команды показывает, удалось ли прочитать и сформировать отчёт.
Итог операции смотрите в `phase`. Поле `rootPhase` относится к записи
updater. Например, после таймаута Ready оператор может сохранить
`needs-inspection`, а журнал позднее подтвердить `failed_before_cutover`.
При следующем опросе той же попытки `firstInspectionReason` сохраняет
первоначальную причину, а `error` показывает последнюю диагностику.

### Наблюдение без работающего worker

Для уже выданного Start с подготовленной точкой отката, известным update ID
и свободным launcher используйте на Debian команду из корня репозитория.
Подставьте путь к исходному состоянию оператора, фактический слот и ID.

```bash
python3 scripts/update-installed.py launcher-probe /path/to/state.json \
  --launcher-slot 205 --update-id "$UPDATE_ID" --timeout 150
```

Проверка один раз читает журнал независимой копией updater и ищет сообщение
координатора об ошибке для того же ID. Windows-пакет завершается после чтения
и освобождает слот для диагностики. При таймауте Debian повтор той же команды
наблюдает сохранённую операцию. После получения терминальной квитанции
следующий вызов создаёт новую проверку. Команда не выдаёт Start или откат.
Для подтверждения установки после `committed` нужна также проверка подключённого
worker и keeper через `resume`. Если уже начат откат, наблюдайте его через `resume`.

Для последовательного наблюдения используйте `launcher-watch` с теми же
параметрами слота и ID. Каждая проверка — отдельное короткое чтение.
Между проверками launcher свободен.

```bash
python3 scripts/update-installed.py launcher-watch /path/to/state.json \
  --launcher-slot 205 --update-id "$UPDATE_ID" --idle-timeout 600
```

По умолчанию наблюдение останавливается после **10 минут без прогресса**.
Новая фаза или возросшая ревизия исходного обновления открывает следующие
10 минут. Повтор ответа, переподключение, ошибки связи и события других
обновлений таймер не продлевают. До первой записи время считается от запуска
наблюдения. При подтверждённой ошибке координатора оператор сообщает причину
сразу. Истечение срока даёт `indeterminate` и сохраняет ключ и ID. Windows
продолжает работу, повтор Start и автоматический откат не выдаются.
При повторяющейся ошибке связи update, start и resume печатают остаток
времени idleSecondsRemaining при первом опросе через минуту после отчёта.
Если запрос ещё выполняется, очередной обычный отчёт появится после его завершения.

Во время `awaiting_controller` основная ревизия может не меняться,
пока воркер подтверждает соединение и переходит под управление keeper.
Если закреплённый updater поддерживает `activationProgress`, оператор
показывает в `stage` последний подтверждённый журналом этап.

| Этап | Что зафиксировано |
| --- | --- |
| `controller-issued` | Команда подключения записана |
| `controller-confirmed` | Подтверждение подключения принято |
| `lifetime-issued` | Записана команда управления временем жизни воркера |
| `lifetime-confirmed` | Получено подтверждение этой команды |

Каждый шаг вперёд даёт следующие 600 с при стандартном лимите.
Пропущенные этапы, пришедшие позже, пропавшее поле и повторные ответы
не продлевают ожидание. Записи относятся к активному обновлению из того же
снимка SQLite. Они не подтверждают готовность установки и не разрешают
повтор команд. При подготовке оператор сохраняет исходный updater
как наблюдателя. На первой установке версии с этой возможностью старый
наблюдатель может передавать только основную ревизию.

В ветке `test/wal-readers-205` начиная с `b36bf6d4` новая задача Probe
получает 360 секунд. Оператор наблюдает её до завершения в пределах общего
срока и окна простоя. Это позволяет дождаться проверки большой истории
после committed. У ранее принятых задач остаётся исходный timeoutMs.

Для V8 в этой сборке исходный supervisor ждёт ответ до 120 секунд.
Если требуется отдельное наблюдение, после совпадающего Pending он может
повторить запрос чтения с новым ID в пределах общих 90 секунд наблюдения.
Команда финализации выдаётся один раз. При отсутствии подтверждения Active
сохраните попытку и владельца. Состояние released в журнале воркера само
по себе не подтверждает Active. Восстановление V6 до финализации здесь
неприменимо. См. [пример TEST-205](../validation/wal-readers-205-2026-12-30.md).

Новый Probe при переходе к committed выводит в stdout отдельную строку
`WINBRIDGE_OPERATOR_PROGRESS=` до проверки файлов, истории и трея.
Оператор сверяет задачу, ключ в составе исходного запроса, весь запрос,
известный ID и рост ревизии. При совпадении стадия `checking-installation`
открывает новое окно ожидания. Это статус `waiting`. Успех требует полной
конечной квитанции и прежних проверок. Повтор той же строки не продлевает
окно. На старой подготовленной попытке используется её закреплённый скрипт,
который может не передать промежуточную строку.

Для `launcher-watch`, `update`, `start` и `resume` наблюдение за обновлением
по умолчанию продолжается, пока есть прогресс. Общий предел в секундах можно
задать через `--timeout`. Он отсчитывается один раз, включая подготовку.
Без этого флага подготовка, наблюдение отката, `status` и `launcher-probe`
по-прежнему ограничены 1800 секундами. Сроки Windows, включая Save/Exit,
задаются отдельно.

Для новых подготовок с `save_and_exit` и включённым `notifyDesktopInTray`
оператор после подтверждения keeper ждёт возврата Desktop. Он сверяет
квитанцию запуска, процесс установленного EXE, событие трея с исходным
update ID, загрузку состояния и готовность Save/Exit в той же сессии.
Этап `waiting-for-desktop-tray` продлевает наблюдение один раз. При выходе
Desktop или отказе запуска оператор требует проверки исходной попытки.
Значения форм в отчёт не попадают.

При наблюдении через worker оператор показывает также этап координатора,
ревизию и остаток времени без прогресса. Например, проверка файлов может
начаться в той же ревизии, что и сборка. Каждый новый этап в этой ревизии
продлевает наблюдение один раз. Переход worker к следующей фазе, например
к подготовке Desktop, тоже учитывается без смены ревизии. Исторический ответ
и возврат к пройденной фазе время не добавляют. При неизменном ответе оператор повторяет
сводку примерно раз в минуту. Независимое чтение через launcher опирается
на ревизию журнала и не требует работающего worker.

При откате рабочей установки **сохранять актуальную task DB и весь output**.
Не возвращать старую task DB и не создавать пустую историю/новую инкарнацию
вместо действующих задач. Архив содержит диагностику и прежний updater cohort;
восстановление его управляющих файлов выполняется только подготовленным
согласованным сценарием, с сохранением более новой истории.
[Правила хранения](updater-archive-retention.md),
[подтверждённое восстановление и отмена](../validation/updater-progress-204-2026-11-29.md).

В сборках с командой `journal verify-previous-runtime` запускать её из
проверенной копии апдейтера через launcher. Передать исходный локальный
конфиг установки и ID обновления.

```powershell
winbridge-update.exe --config ABSOLUTE_CONFIG_PATH journal verify-previous-runtime UPDATE_ID
```

Команда сверяет manifest и четыре EXE архива с исходной квитанцией, включая
идентичность файлов и установку, к которой относится квитанция. Она выдаёт
наблюдение о целостности комплекта. Разрешение на откат требует отдельно
проверить владение, текущие журналы и состояние worker.

Штатный offline repair и возврат по его собственному плану останавливаются
при активной блокировке обновления в журнале worker, даже если файл guard
отсутствует.

Reset тестового runtime с новой историей — отдельная операция для разрешённых
runtime-test/runtime-test-204/runtime-test-205 после confirmed owned exit и
архивирования нужных квитанций. Её нельзя переносить на production как типовой
rollback. Inspection/recovery pair после восстановления повреждённого task journal
имеет свой [явный контракт](recovery-pair.md) и не является откатом EXE.

При частичном переносе/Access denied сохранять исходный intent и наблюдать тот же
план; не удалять guard/ledger и не повторять Start. Launcher предпочтителен для
продолжения, Win+R нужен только при отсутствии независимого владельца.

### Хронология Save/Exit

Перед записью намерения supervisor проверяет маркеры в закреплённых
образах исходных worker и Desktop. Новая версия выбирает 600 секунд
при наличии обоих маркеров 600, иначе 300 при наличии обоих маркеров
300. Без общей поддержки этих сроков действуют 120 секунд. Установленные
раньше версии supervisor сохраняют свои пределы. Поддержка только в
кандидате не расширяет срок. Окно включает проверку полномочий и выход.
Чтение статуса не продлевает срок и не возобновляет истёкший запрос.
После отмены до замены новая резервация может оставаться недоступной,
пока жив исходный Desktop. Перед новой попыткой проверьте подтверждение
отмены, выход supervisor и исходного Desktop, а также соответствие исходников.
Headless допустим только после подтверждённого штатного закрытия Desktop; сам
параметр его не закрывает и не гарантирует переход. Сначала проверить безопасный
путь Save/Exit исходного runtime, затем новую пару и её actual connection.
Текущие builds и незавершённые проверки находятся в [handoff](../handoff.md).
События `native.updater.save.received`, `.authorized` и `.frontend_ready`
в журнале Desktop позволяют отделить доставку, authority и ответ интерфейса.


В сборках с поддержкой `winbridge-update.exe journal desktop-timing UPDATE_ID`
команда читает журнал конкретной установки и показывает ключ обновления,
ревизию и фазу. В разделе `desktop.events` видны подготовка, запись Save,
полученная квитанция сохранения, запись Exit и исход наблюдения процесса.
`sincePreviousMs` и `remainingMs` показывают длительность между событиями
и запас исходного срока. Отрицательный запас означает запись события после
истечения окна. Для обновления без Desktop поле `desktop` пустое.

`exit_issued` подтверждает запись о выдаче Exit. Событие
`native.updater.exit.received` в `logs/desktop.jsonl` подтверждает доставку
команды в тот же сеанс Desktop. Событие `native.updater.exit.inspection`
фиксирует длительность проверки в `elapsedMs` и её результат. Ответ worker
даёт `worker_authorized` или `worker_refused`. При таймауте IPC брокера
записывается `inspection_timeout`, при другой ошибке проверки — `inspection_failed`.
Даже после `worker_authorized` Desktop проверяет привязку к процессам,
срок и сохранённый файл. Событие `native.updater.exit.requested` появляется
после проверки полномочий и перед вызовом завершения. Эти записи и лог
отправки supervisor связываются по `updateId` и `requestId`. Только
`processExitObservedAtMs` в событии `exited` подтверждает наблюдение выхода
исходного процесса. Хронология читается без повторной отправки команд.

#### Результат на рабочей установке .203

Windows full для `e4246415` прошёл 36 команд, 838 тестов и 44 ignored,
включая сборку Desktop. Задача `fc4f5009-a01c-48ac-aaf5-e6671baa61eb`.
Отчёт `WinBridge/updater-dev/20261121-234405-e4223fc1/result/report.json`,
SHA-256 `36685de4381caeb8898d74c07be376115d096ccf1ef94a191d947cfd9904fe1a`.

Отдельная задача `7013ec8d-54ac-4614-b93c-a8491147eb9d` прочитала
`02ff3f32-f5db-4eeb-ad5f-d7d1c55b8495` без замены рабочего runtime.
Копии первого запроса артефакта были очищены. При чтении отдельно сверены
хеш EXE в кэше, коммит и манифест из того же архива. Квитанция в
`.winbridge/installed-update-preflight-203/read-desktop-timing-e4246415-203-v3/result.json`.

| Запись | Время от подготовки | Запас до дедлайна |
| --- | ---: | ---: |
| Save выдан | 9 346 мс | 20 654 мс |
| Сохранение подтверждено | 24 965 мс | 5 035 мс |
| Exit выдан | 26 418 мс | 3 582 мс |
| Записан неизвестный исход Exit | 30 030 мс | −30 мс |

Рабочий root остаётся `candidate_verified` rev10. Подтверждение выхода
исходного процесса отсутствует. Новые коррелированные события Desktop
вошли в сборку `e4246415`. Их появление при новом Save/Exit проверяется
отдельным тестовым переходом.

Уточнение по исходному supervisor, задача
`614132bf-d781-4e62-8862-668f861d4d7a`. После подтверждения broker reservation
оставалось 20 847 мс, после записи Save 20 636 мс, при отправке Save 20 458 мс.
На ответ `waiting_frontend` ушло ещё 4 938 мс. При отправке Exit оставалось
3 404 мс. Выделены два участка для следующего измерения: подготовка до
подтверждения reservation и обработка Save между отправкой и ответом.
Для них нужно снять отдельное время проверки полномочий и IPC.

## Агентский MCP-вход

`winbridge_installed_update` использует тот же установленный manager, что и CLI.
Worker должен объявлять `winbridge.installed-update-management` версии1 и её
точную схему. Старый worker явно отклоняется; запуск shell в обход API не
выполняется. Inspect и Observe уже подтверждены для рабочей установки
`024ffbeb` с актуальным Debian controller. [Квитанции](../handoff.md).

Сначала получить `info`: сохранить `fencedRequests.context` и `generation`.
Проверка установленного updater:

```json
{
  "managementVersion": 1,
  "context": {"instanceId": "my-instance", "journalIncarnation": "from-info"},
  "expectedWorkerGeneration": "from-info",
  "command": {"kind": "inspect"}
}
```

Для Start указать `command.kind: "start"` и `command.update` с теми же
`request`, `desktop`, `reason`, которые принимает management CLI. `expected`
копируется из Inspect; источник — уже доставленный и закреплённый архив. Пути
runtime, EXE, local caller binding и новую installation policy запрос не задаёт.

После потери ответа или смены процесса использовать `command: {"kind":"observe",
"key":"исходный-idempotency-key"}` и исходный context. Не создавать новый ключ,
не заменять ожидаемое поколение в старом Start. Точный ранее принятый Start
возвращает наблюдение; непринятый Start после смены поколения отклоняется.

`outcome: "responded"` означает ответ менеджера. Успех установки устанавливается
по `operation` и подтверждению нового worker, а не по одному этому слову.
`unconfirmed`, `error` и `operation.error` видны как ошибка MCP вместе со
structuredContent. Для отключённого worker сохраняется независимый launcher
control: API через worker не заменяет восстановление через launcher.

Caller management budget45s, Debian IPC60s (Info8s +45s обмен +7s margin).
Это время ожидания ответа API; внутренние сроки startup/confirmation не меняются.
Обычные task RPC/IPC сохраняют прежние8s/10s.

Сквозной headless Windows TEST переход b5dcab4f → e1022a6c подтверждён
29 ноября: committed и окончательное подтверждение worker, сохранение всей
исходной истории/вывода, новая успешная команда, exact duplicate без повторной
попытки и отказ changed payload. [Доказательства и границы](../validation/updater-agent-entry-204-2026-11-28.md).
Рабочую установку нужно отдельно обновить до версии с этим контрактом.


## Незавершённая попытка до запуска supervisor

Если runtime ещё прежний, а попытка осталась только в `Requested`/revision0,
используется `journal retire-unstarted UPDATE_ID IDEMPOTENCY_KEY` с явным
`--config` установленного updater. Это завершение неудачной попытки в журнале,
не восстановление прежней базы задач и не повтор установки. Операция отказывает
при работающем worker, существующем supervisor/delegation и более поздней фазе.
Её выполняет внешний launcher после consistent backup обоих журналов и
подтверждённого завершения точного owned worker; затем он запускает одну копию
и проверяет соединение/сохранность данных. Ручные команды Windows не нужны.
Project workspace может быть недоступен — для этой операции он не используется.
[Scope и фактическая приёмка](../validation/updater-unstarted-recovery-204-2026-11-29.md).

## Отказ компилятора до Save/Exit на TEST-205

Только для отдельно занятого TEST-205 с исходниками в
`.winbridge\updater\staging\standard205-<UUID>\prepared\winbridge`.
Не запускать параллельно другие изменения этой установки.
Подготовьте новый запрос через независимый worker с `--verify-history`
и `--rollback-archive` установленной версии. Для отрицательной проверки
используйте изолированный снимок с заведомой ошибкой в winbridge-fixture.
Подготовленный запрос способен запустить полноценное обновление, если
компиляция всё же пройдёт. Для новой попытки используйте её путь State.

```bash
python3 scripts/update-installed.py start "$STATE" --recover-test-build-failure
python3 scripts/update-installed.py report "$STATE"
```

При отказе компилятора код возврата start остаётся ненулевым.
`build-failed-recovered` означает подтверждённую отмену и возврат исходников.
Проверяются исходная попытка, процесс, поколение, завершение компилятора
с ошибкой, пустой Job, подтверждение очистки и точка отката. Только после
штатного abort, остановки supervisor и освобождения активного корня
сценарий перемещает исходники кандидата в `test-failed-source` в staging
оператора и возвращает проверенные исходники прежней версии. В отчёте
`testBuildRecovery` содержит результат, `lastProbeVerdict` относится
к исходной ошибке. Журналы не заменяются.

При потере ответа уже принятой задачи восстановления используйте
`python3 scripts/update-installed.py resume "$STATE"`. Читается та же
задача. Если её ID неизвестен или она завершилась без квитанции, проверьте
исходный журнал и `test-abort-intent.json`. Не повторяйте Start или abort.
При отказе до выдачи задачи восстановления resume остаётся наблюдением.
После abort делегировавший keeper может потребовать отдельного перезапуска
TEST перед следующим обновлением. Проверка не меняет правила рабочего слота.
