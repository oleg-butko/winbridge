# Обновление установленного runtime из Debian

Оператор `scripts/update-installed.py` использует существующий Standard updater:
проверяет полный source ZIP, сохраняет запрос, однократно отправляет Start и
наблюдает результат по тому же ключу. Windows-команды вручную вводить не нужно.
Контроллер и Windows worker, исполняющий короткие команды оператора, должны
работать. Целевой runtime может принадлежать этому worker или отдельному
тестовому worker. Установленный worker должен поддерживать обычное обновление;
оператор не обходит ограничения внешнего Windows Job или незавершённого обновления.
Если Start явно отказывает `Cold worker belongs to an unverified external Job`,
обновление ещё не принято. Для следующей подготовки нужен подтверждённый независимый Job context. Если
внешний launcher/control уже работает, использовать его штатный путь и
подготовленную операцию. Ручной запуск через Проводник/Win+R — резервный путь
при отсутствии независимого владельца; остановка требует exact ownership/exit proof.
Запуск из Far или Windows Terminal может снова поместить его во внешний Job.
Оператор показывает native причину отказа; Windows process/Job границы сохраняются.

[Первоначальная Windows проверка](../validation/installed-update-operator-204-2026-11-25.md)
подтвердила отдельный runner/target и resume после остановки observer.
На .203 нативный GUI Save/Exit прошёл в TEST `26db774d → 6f1d31aa`.
Для рабочего headless Standard `62c27d27 → 26db774d` независимый launcher
наблюдал исходный update ID во время отключения рабочего worker, затем подтвердил
keeper, подключение и историю задач. [Текущий результат и квитанции](../handoff.md).

## Одна команда

Из корня репозитория, с уже опубликованным полным source ZIP внутри
`delivery.root/WinBridge`:

```bash
python3 scripts/update-installed.py update \
  --controller-config .winbridge/controller-snapshot.local.json \
  --runtime 'K:\_proj-26\winbridge\runtime' \
  --archive /mnt/hgfs/shared/WinBridge/sources/RELEASE.zip
```

`RELEASE.zip` заменить настоящим именем опубликованного архива
`winbridge-YYYYMMDDTHHMMSSZ-COMMIT7-ID8.zip`. Пакет должен содержать built UI:
`updater-dev` archive для полной установки не подходит. Оператор проверяет ZIP
на Debian, затем штатные native проверки повторяются на Windows. Архив
копируется в настроенный `sourcePackagesDirectory`, если там его ещё нет;
существующие несовпадающие байты не перезаписываются.

По умолчанию `--desktop auto`: существующий Desktop этого runtime получает
обычный Save/Exit, при отсутствии Desktop используется headless. Оператор сам
не открывает GUI и не меняет настройки звука. Явный `--desktop headless`
требует отсутствия Desktop на старте. Он не отключает настроенную native policy
`installation.notifyDesktopInTray`: при результате обновления она может запустить
Desktop в фоне в tray, в том числе после ошибки. Для следующей попытки используйте
`auto`, чтобы штатно сохранить и закрыть такой Desktop. Native updater сохраняет
право отказать при несовместимом состоянии Desktop. Параметр `--project` выбирает зарегистрированный проект с
разрешёнными direct commands; default — `snapshot-fixture`.
Если в controller config нет `delivery.peerRoot`, указать отображение общего
каталога явно: `--peer-root 'K:\VMs\shared'`. Менять работающий controller config
для этого не требуется.

## Версия supervisor в отчёте

После завершения попытки прочитать сохранённый результат можно без связи с Windows.

```bash
python3 scripts/update-installed.py report .winbridge/installed-updates/UUID/state.json
```

Подставьте путь из строки `State:` своей попытки. Команда не отправляет
новый Probe и не меняет state.json. Поле `observedCommit` относится к worker
на момент наблюдения. После отката версию восстановленного worker показывает
`restoredCommit`. Для оценки работы драйвера замены смотрите `supervisorCommit`.
При холодном запуске supervisor может остаться на исходной версии даже
при успешной установке нового worker.

| supervisorBuildStatus | Значение |
| --- | --- |
| verified | В успешной попытке сохранена проверенная версия EXE. |
| unknown | Нет применимого наблюдения, например у старой попытки или после отката. |
| unavailable | Windows не смогла получить метаданные работающего keeper. |
| inconsistent | Данные не согласуются с идентичностью попытки, процесса или сборки. |

Только при verified поле `supervisorCommit` содержит ревизию, в остальных
случаях значение null. Если версия неизвестна, не приписывайте замер
целевой сборке. Результат проверки версии не меняет исход установки.

В новых попытках оператор получает эти сведения в Probe после commit.
[Наблюдатель](../../scripts/observe-installed-supervisor.ps1) сверяет путь
внутри конкретной попытки, PID, время запуска и SHA-256. Он удерживает EXE
от записи и удаления во время запроса `--build-info`. Отчёт повторно
сверяет данные с журналом и с одной из двух известных сборок.
[Проверка на Windows и двух сохранённых переходах](../validation/supervisor-report-205-2027-01-02.md).

## Продолжение после обрыва

В начале печатается путь `.winbridge/installed-updates/UUID/state.json`.
В нём сохраняются исходный контекст worker journal, точный пакет, запрос,
ключ обновления, task IDs и ответы. Сохранить этот каталог до завершения проверки.

```bash
python3 scripts/update-installed.py resume .winbridge/installed-updates/UUID/state.json
python3 scripts/update-installed.py status .winbridge/installed-updates/UUID/state.json
```

`resume` наблюдает завершение; `status` делает одно наблюдение. Если другой
наблюдатель уже работает с этим state, `status` читает его последний сохранённый
ответ с явными `cached: true` и возрастом `ageSeconds`, без дополнительной задачи
на Windows. Новые state дополнительно сохраняют независимую копию updater.
Если management IPC закрыт при передаче управления и root уже известен, Probe
читает тот же root из журнала. Проверяются исходный запрос, installation/scope
и отсутствие другого active root. Status показывает `observationSource: journal`,
свежий этап и `managementError`; commit в таком срезе остаётся ожиданием.
Из ограниченного хвоста журнала читается только redacted ошибка завершившегося
координатора того же root. Если продолжение уже indeterminate, а root ещё
не committed, наблюдатель завершает ожидание с needs-inspection и реальной
причиной. Это не отменяет native update и не разрешает повтор Start. Успех
по-прежнему требует нового подключённого worker и keeper. Старые state и их
закреплённые scripts продолжают прежнее поведение без новых аргументов. Второй `resume` одновременно не запускается. Ни одна команда
не отправляет Start. Даже если ответ на первоначальный Start потерян, его
намерение уже записано на Debian, а Windows использует create-only receipt.
Второй `start` для этого state отказывается. Не создавать новую операцию, пока
исход этой попытки неизвестен.

Оператор сохраняет ответ с подтверждённым taskId одной атомарной записью.
Перед этим он сверяет контекст и содержание отправленной задачи. Если ответ
потерян или не совпал, намерение остаётся без подтверждённого taskId.
Старые записи автоматически не исправляются.

На подготовку по умолчанию выделено 1800 секунд. Во время обычного наблюдения
resume ограничивает простой без прогресса 600 секундами. Общий предел можно
задать явно командой `resume STATE --timeout 3600`. Это время работы наблюдателя, а не продление
внутренних startup/Save/Exit deadlines апдейтера. Истечение бюджета даёт
`indeterminate`, не отменяет обновление и не запускает откат. Изменившийся
journal incarnation не принимается за восстановление прежнего worker.

Для отдельной проверки перед отправкой Start:

```bash
python3 scripts/update-installed.py prepare \
  --controller-config .winbridge/controller-snapshot.local.json \
  --runtime 'K:\_proj-26\winbridge\runtime-test-204' \
  --archive /mnt/hgfs/shared/WinBridge/sources/RELEASE.zip
python3 scripts/update-installed.py start .winbridge/installed-updates/UUID/state.json
```

`prepare` сохраняет проверенный запрос, но не обновляет runtime. После обрыва
подготовки повторять `prepare` с прежним Windows staging нельзя: `resume`
читает прежнюю принятую задачу/готовый receipt. Если подготовка определённо
завершилась ошибкой, исходный отчёт сохраняется; новая попытка получает новый UUID.

## Подготовленный откат Standard

Новая установленная версия поддерживает `prepare-rollback-checkpoint`.
Для неё `prepare --rollback-archive` заранее сохраняет проверенный ZIP
**установленной исходной версии** и согласованный снимок idle updater journal,
связанные с новым ключом запроса. Параметр `--archive` по-прежнему задаёт
целевую версию. Оба пути должны указывать на опубликованные полные ZIP с built UI
в `shared/WinBridge`, с исходным именем `winbridge-TIMESTAMP-COMMIT7-ID8.zip`.
Переменные ниже нужно задать этими проверенными путями:

```bash
python3 scripts/update-installed.py prepare \
  --controller-config .winbridge/controller-snapshot.local.json \
  --runtime 'K:\_proj-26\winbridge\runtime-test-204' \
  --archive "$target_archive" --rollback-archive "$installed_archive"
python3 scripts/update-installed.py start .winbridge/installed-updates/UUID/state.json
```

Start повторно сверяет checkpoint и исходный updater journal. Если история
изменилась после Prepare, Start отказывает до выдачи запроса. Старый source26
не имеет этого CLI: новый target сам по себе не добавляет возможность его
исходному observer. Для первого перехода нужен отдельно подготовленный и
проверенный recovery через уже работающий launcher; не подменять observer
в сохранённом операторском state вручную.

Если исходная попытка прервалась в `replacing` или `verifying_local`, её
supervisor завершён и activation ещё не допущена, подготовленный откат
вызывается один раз:

```bash
python3 scripts/update-installed.py rollback \
  .winbridge/installed-updates/UUID/state.json --launcher-slot 204
python3 scripts/update-installed.py resume .winbridge/installed-updates/UUID/state.json
```

Независимый control-клиент выбранного launcher должен работать. Оператор
передаёт закреплённый пакет в inbox `WinBridge/launcher-control-204`; worker
может быть offline. Native проверки связывают original update ID, запрос,
installation/scope, owner, snapshot и физическое состояние файлов. Новый
владелец, изменение истории или непустое execution domain блокируют возврат.
Сохраняются **текущая task DB и весь вывод**. Согласованный прежний updater
journal возвращается только после проверки исходной попытки; более новая
история сохраняется в локальном архиве. Оператор затем запускает прежний worker
и проверяет его image, baseline, инкарнацию журнала и фактическое подключение.

Повтор `rollback` и `resume` наблюдают ту же service operation; после смены
сессии launcher выполняется `inspect-package`, без повторного исполнения.
Истечение срока наблюдения не разрешает новый Start или безусловный rollback.
Этот маршрут не выполняет общий downgrade после подтверждённой новой activation.

## Что означает успех и что пока не реализовано

Успех требует совпадения исходного запроса и root ID, `committed` в журнале,
проекции `worker_confirmed`, нового generation при прежнем journal context,
точных source commit/manifest и config hash, native `verify-runtime`, реального
connected worker и завершённого перехода supervisor в keeper. Отдельный ACK,
появившийся EXE или одна запись `committed` успехом не считаются.

Возврат совместимой предыдущей версии выполняется такой же командой `update`
со старым проверенным полным архивом, используя текущую базу задач. Это не
универсальный downgrade схем; оператор не откатывает SQLite из старой копии,
не удаляет guard и не завершает процессы по сохранённым PID. Неподтверждённая
попытка требует наблюдения/диагностики, а не автоматического повторного обновления.

У самого Debian оператора нет отдельной UI оболочки, автоматического выбора
релиза и безусловного автоматического rollback/start выключенного production
worker. Это не ограничение отдельного уже запущенного launcher: он может
исполнять проверенные service packages вне доступности worker, включая подготовленное
восстановление. Такие операции имеют свой контракт, архив и наблюдение; они не
являются скрытым fallback этого CLI. Для тестового runtime
исходный launcher по-прежнему должен быть запущен вне внешнего Job; его
ownership/stop/track-successor проверки сохраняются отдельно от оператора.
Скрипты и receipt лежат в `.winbridge/updater/staging/operator-UUID`, доставка —
в shared `WinBridge/installed-updates/UUID`. Оператор не чистит эти отчёты.
