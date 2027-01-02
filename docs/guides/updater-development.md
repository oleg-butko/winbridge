# Разработка апдейтера: updater-dev и full

[Предложение о коротких проверках в ветке и дополнительных проверках установки](../plans/validation-policy-205.md) пока не меняет действующие профили.

2026-11-03. Основной режим разработки апдейтера — **updater-dev**.
Он собирает worker, updater и `winbridge-fixture`, затем запускает проверки
апдейтера и его связи с worker. Общие Rust-библиотеки Cargo собирает по необходимости.
Desktop/Tauri, frontend и Windows controller в этом режиме не собираются.
Установленные worker, desktop, конфигурация и журналы не обновляются.

В локальных профилях `updater-dev` и `full` после сборки запускаются
`test-installed-update-operator.py` и `test-installed-cycle.py`. Эти проверки
работают с фикстурами Debian и не отправляют команды на Windows.

Для обоих профилей Windows оператор сверяет `requiredPasses` из закреплённого
профиля с исходным stdout группы `updater-unit-tests`. Передача разрешения
на backup, повторное открытие журнала и потеря ACK при передаче владения,
резервном копировании и drain должны дать
по одному `ok`. Пропуск, повтор или ignored отклоняют отчёт. В параллельном
режиме сохраняется сверка списка тестов с файлом сборки. Архивы до введения
`requiredPasses` проверяются по исходному профилю. Состав групп Rust,
таймауты и условия допуска Main33 не изменены.

## Ручная проверка замены файлов на Debian

Для отдельной итерации в доверенной рабочей копии выполните из корня

```bash
python3 scripts/check-updater.py --focus-group runtime-replacement --dry-run
python3 scripts/check-updater.py --focus-group runtime-replacement
```

Первая команда показывает план. Вторая запускает девять точных тестов
libtest из common [каталога](../../scripts/updater-focus-catalog.json)
с флагами сборки updater-unit-tests. Проверяются модель перемещений, подмена,
неопределённый исход, журнал и восстановление. Каждое имя должно дать
ровно один ok. Лог и report.json остаются в каталоге, напечатанном командой.
В отчёте selection=manual, mode=focus, releaseValidated=false.

Три теста windowsOnlyTests показаны для сведения. Физическая замена
на Windows, Job и передача владения требуют отдельной проверки. Эта команда
не вызывает check-plan и не читает его вывод. Она не заменяет updater-dev,
full или приёмку и не меняет установку. При первом запуске Cargo может
пересобрать зависимости. [Контракт для .203](../agents/205.md).

Для изменений цикла drive в driver.rs выбирайте runtime-replacement вручную.
[Три проверки драйвера](../validation/focus-driver-205-2027-01-01.md)
сверяют порядок записи и перемещения, остановку после ошибки и отсутствие
действий при неопределённом исходе. В них используются SQLite и имитация
файловых операций. Автоматический выбор по пути остаётся только у physical.rs.

## Потеря ответа abort

При изменении проверки остановленного преемника в supervisor.rs можно
вручную запустить один тест. Для Windows используйте чистый экспорт без UI.

```bash
python3 scripts/check-updater.py --focus-group supervisor-abort
python3 scripts/check-updater.py --focus-group supervisor-abort --platform windows --project fixture --source-archive "$ARCHIVE"
```

Тест проверяет принятие точного преемника и отказ при неверной ревизии,
эпохе владельца, процессе или launch_id. Таймауты и запуск из подготовленных
исходников он не проверяет. Группа есть только в groups каталога, без привязки
к areas. Планировщик не выбирает её по пути supervisor.rs. Полный список
required остаётся в силе. [Замеры](../validation/focus-abort-205-2027-01-01.md).

## Чтение снимка WAL

Для промежуточной проверки parallel.rs в verified_snapshot выберите
группу вручную. Для Windows нужен чистый экспорт без UI.

```bash
python3 scripts/check-updater.py --focus-group journal-wal
python3 scripts/check-updater.py --focus-group journal-wal --platform windows --project fixture --source-archive "$ARCHIVE"
```

Три теста на временной базе проверяют отказ при записи между захватами
снимков, порядок и полноту после записи за последним захватом, ожидание
всех потоков и отбрасывание результатов при ошибке или панике читателя.
Сравнение compare_wal_fallbacks требует отдельной копии журнала и исключено.
Автовыбор по пути отключён. Восстановление журнала требует отдельных проверок.
[Замеры на одном ZIP](../validation/focus-wal-205-2027-01-01.md).

## Приём плана focus v1

Из корня проекта после fetch. Для первой версии автоматического выбора
относительно базы должна меняться только
`apps/update/src/runtime_replacement/physical.rs`. Для Windows изменения
должны быть закоммичены. План хранить вне отслеживаемых входов.

```bash
mkdir -p .winbridge
plan=$(mktemp .winbridge/focus-plan-XXXXXXXX)
python3 scripts/wb.py check-plan > "$plan"
python3 scripts/check-updater.py --focus-plan "$plan" --dry-run
python3 scripts/check-updater.py --focus-plan "$plan"
```

Передайте одинаковую базу в `--base REF` у wb.py и `--focus-base REF` у
исполнителя, если нужна другая локальная ссылка вместо origin/main.
Нужен полный JSON без --compact. Исполнитель пересчитывает план, сверяет
его целиком, включая отпечаток каталога, и повторяет сверку перед запуском.
При блокировке либо изменении входов команда прекращается. Сформировать
новый план после разбора причины. needsReview и required остаются в
checkPlan. Никакие команды из JSON не выполняются.

Для Windows подготовить новый чистый архив без встроенного UI по разделу
проверки Windows, подставить его путь в ARCHIVE. Пример для .205 с проектом fixture

```bash
python3 scripts/check-updater.py --focus-plan "$plan" --platform windows --project fixture --source-archive "$ARCHIVE"
```

Для ручной диагностики заменить `--focus-plan "$plan"` на
`--focus-group runtime-replacement` без --focus-base. В обоих случаях
на Windows выполняются двенадцать тестов, без установки. --dry-run только
показывает выбор. Перед отправкой проверяются исходники и чистота
экспорта, состав манифеста, SHA архива и каталога. В accepted-run-info.json
сохраняются verifiedArchive и selection. Проверка результата использует
зафиксированный архив и фактический stdout. При прерывании наблюдать
тот же taskId через --observe. Пауза 600 с без прогресса не означает
отмену. Не повторять отправку для выяснения исхода.

[Покрытие, сравнение и ограничения пилота](../validation/focus-205-2027-01-01.md).

## Таймауты во время доведения рабочего цикла

Пользователь 5 декабря 2026 разрешил агенту самостоятельно увеличивать
таймауты, если нагрузка диска, IPC или другие задержки мешают корректной операции.
Сначала завершить рабочий цикл обновления; оптимизацию скорости выполнять после.
Сохранять конечный срок, проверки живого процесса/Job, owner/epoch и данных.
Увеличение срока в новой сборке не возобновляет уже завершившийся coordinator
и не означает повторного Start. Окно свежего capture финализации увеличено
с10 до120 секунд; исходная точка отсчёта остаётся прежней.

## Повседневный запуск

Из корня репозитория в Debian:

```bash
python3 scripts/check-updater.py
```

Режим по умолчанию можно указать явно: `--mode updater-dev`.
Просмотр выбранных команд без исполнения и создания каталогов:

```bash
python3 scripts/check-updater.py --dry-run
```

Профиль включает:

- сборку binaries пакетов `winbridge-worker` и `winbridge-update`, включая fixture;
- unit-тесты updater;
- `updater-agent-contract` и `updater-agent-wire`: строгий контракт нового agent
  management, memory-WebSocket framing и потеря Start ACK без автоматического
  replay. Memory transport не открывает TCP и не требует firewall разрешений;
  тесты не устанавливают runtime;
- `worker-normal-ipc`: большой сохранённый output по normal IPC (1 МиБ),
  отказ при чужом PID и превышении предела; supervisor сохраняет лимит64 КиБ;
- worker unit-тесты `update_control::tests` и `update::bridge_abort::tests`
  (собственный журнал worker, однократное освобождение lease и восстановление guard);
- `worker-desktop-exit-observation`: потеря ответа supervisor, сверка подтверждённого
  Exit и сохранение доступности отмены по тому же ключу. Группа использует тот же
  worker test executable, что и `worker-update-control`;
- `worker-opening-cleanup`: исходная no-admission confirmation, только чтение
  собственного worker journal/guard; отказ при активной lease или изменённом scope;
- integration-тест `update_runtime_startup` (отказ до открытия worker journal при
  неверных runtime/guard данных);
- validation-only `bridge_fixture_cli`: явный stub discovery для native fixture,
  image/process binding и отсутствие config/SQL effects; обычный updater остаётся unsupported;
- actual CLI/inspector `bootstrap_support_cli`: readonly query до config loading,
  marker/process/image binding и отказ лишним аргументам без state effects.

Результаты, команды, exit codes и время сохраняются в новом каталоге
`.winbridge/updater-dev/…`. Ноль выбранных тестов считается ошибкой.
Независимый reader Windows-отчёта сверяет точные Cargo selectors каждой группы,
их однократное присутствие и integer exit0; подмена на `--ignored`/другой фильтр
не подтверждает выбранный профиль.

Полный набор updater остаётся: этот режим убирает лишние компоненты, но не обещает
мгновенного исполнения SQL/filesystem/process тестов. Дополнительные проверки
выбирать по изменяемой функции: например, custody/keeper/Job требуют соответствующего
нативного lifetime-сценария, даже если обычный updater-dev прошёл.

## Общий target и разные SDK

Если внутри compiler target найдены `*.sqlite*`, `*.local.json` или `.env`,
Apply отказывает до очистки всех выбранных targets. Это могут быть сохранённые
failed fixtures с журналами: их нельзя удалять как обычные compiler artifacts.
Проверка самой защиты: `scripts/test-compiler-cache-cleanup.ps1` создаёт только
одноразовые фиктивные данные, реальные кэши не очищает.

В Windows `scripts/clear-validation-compiler-cache.ps1 -Target tests` показывает
только выходные файлы тестового компилятора. С `-Apply` очищается этот target
под блокировками кэша. Выбор `tests` сохраняет кэши сборки runtime и Desktop,
исходники, журналы и отчёты.

При последовательной локальной работе из SDK25/SDK26 с общим target runner задаёт
`WINBRIDGE_BUILD_WORKSPACE` текущим абсолютным корнем. Runtime build scripts
учитывают этот путь и внешние каталоги исходников apps. После сборки runner
проверяет фактическую schema из stateless `--bootstrap-support` до запуска тестов
и сохраняет ответ в `compiled-updater-support.json`. Build identity сама по себе
не подтверждает schema встроенного runtime. Для прямых Cargo команд также
задавать `WINBRIDGE_BUILD_WORKSPACE` абсолютным путём текущего checkout.
Не запускать Cargo SDK25 и SDK26 одновременно над одним target.
Source protocol также имеет explicit workspace/source watch: после перехода между
ветками Cargo иначе может выбрать старый DTO artifact по более новым timestamps.
Проверять не только schema, но и actual compiled sourceCommit/dirty; stale identity
после commit исправляется Git HEAD/index/refs watchers, а не metadata override.

[Воспроизведение проблемы и границы проверки](../plans/worker-self-update/runtime-shared-cache-2026-11-06.md).

## Проверка на Windows

Нужен только установленный подключённый worker. Desktop запускать не нужно.
Этот профиль не открывает UI, не создаёт сетевых test listeners и не меняет firewall.
Сборка и тесты идут на локальном диске Windows, кэши — в
`K:\_proj-26\winbridge\cache\validation-v1`. Leases и проверки исходников сохраняются.

Сначала экспортировать **чистый** снимок. Built UI для updater-dev не требуется:

```bash
python3 scripts/export-source.py --output-directory /mnt/hgfs/shared/WinBridge/updater-dev/sources
python3 scripts/check-updater.py --platform windows --source-archive /mnt/hgfs/shared/WinBridge/updater-dev/sources/ИМЯ_АРХИВА.zip
```

Для отдельного тестового worker укажите его `--controller-config` и
зарегистрированный проект, например `--project fixture`. По умолчанию
используется `snapshot-fixture`. Runner проверяет, что worker подключён,
вышел из режима чтения и разрешает прямые команды для выбранного проекта.

Экспорт помечает незакоммиченный код dirty; Windows runner откажет такому снимку.
Локальные проверки Debian работают и с незакоммиченными изменениями.
Source archive должен содержать текущие runner/profile files; старый снимок не
получает новые настройки молча. Во время работы показываются выбранный режим,
Cargo argv и этапы. Итоговый отчёт фиксирует mode, компоненты и фактически
выполненные команды; `endToEndUpdateValidated` остаётся false.

Windows-задача принимается один раз; её request/context/receipt сохраняются до
наблюдения результата. После разрыва сессии использовать напечатанный путь:

```bash
python3 scripts/check-updater.py --observe .winbridge/updater-dev/RUN/accepted-run-info.json
```

После 10 минут без нового вывода или перехода из очереди к исполнению
наблюдение завершается с `indeterminate`. Примерно раз в минуту оператор
показывает остаток времени. Задача на Windows сохраняет собственный срок.
Для проверки её исхода используйте тот же `--observe` без повторного запуска.

Если ACK неизвестен и `accepted-run-info.json` отсутствует, сначала согласовать
сохранённый request с журналом задач. Повторно отправлять запуск вслепую нельзя.
После terminal результата оставить обычный worker работать; окон закрывать не нужно.
Из одноразового `artifact-query` успешного нового прогона удаляются только
копии с подтверждёнными хешами. Для нативного запуска, который должен оставить
точный EXE в качестве эталона, используйте
`test-compiler-cache-native.ps1 -KeepQueryCopies`. Старые прогоны,
runtime, кэши и отчёты сохраняются.

Observer новых запусков сохраняет путь исходного архива и сверяет профиль
проверок из его закреплённых bytes. Изменение текущего checkout не меняет
требований к уже принятой задаче. Для старой metadata без `sourceArchivePath`
при изменившемся profile добавить к `--observe` её исходный `--source-archive`.
Подменённый archive/manifest отвергается; новый submit не выполняется.


## Ограничения updater-dev

Успех означает только прохождение перечисленных проверок на выбранной платформе.
Он **не подтверждает**:

- сборку/совместимость desktop, frontend и Windows controller;
- все workspace/integration tests и игнорируемые native-сценарии;
- TCP/firewall/reconnect и несколько реальных controller;
- полный пакет из четырёх EXE, его activation, rollback/recovery и два обновления
  подряд в Main33;
- установку новой версии в рабочий runtime.

Отсутствие обновления desktop здесь не означает поддержку частичного обновления
установленного комплекта. Полный updater по-прежнему требует worker, fixture,
desktop и updater одного снимка с проверенными hashes/identities. Подмешивать
старый desktop в новый комплект или ослаблять эту проверку не допускается.

## Когда выбирать full

Перейти на full и связанные интеграционные сценарии необходимо:

1. Перед выпуском/ручной установкой нового комплекта и заявлением о готовности
   сквозного обновления.
2. При изменении protocol/DTO, IPC/WebSocket, общих контрактов и совместимости версий.
3. При изменении состава/формата пакета, artifact identity, путей runtime,
   installation manifest, config/journal schema и правил миграции/recovery.
4. При изменении UI/desktop/controller либо их взаимодействия с worker.
5. На завершении вертикального этапа updater (передача Job/custody, Active,
   commit/release, следующее обновление), а не только в самом конце разработки.
6. Если дефект воспроизводится за пределами набора updater-dev.

Локальная расширенная проверка:

```bash
python3 scripts/check-updater.py --mode full
```

Она собирает workspace, запускает workspace-тесты и проверки UI/контрактов.
Для npm-команд нужны установленные зависимости и Node из принятой конфигурации.

На Windows требуется снимок с built UI:

```bash
npm run build:ui
python3 scripts/export-source.py --include-built-ui --output-directory /mnt/hgfs/shared/WinBridge/updater-dev/sources
python3 scripts/check-updater.py --mode full --platform windows --source-archive /mnt/hgfs/shared/WinBridge/updater-dev/sources/ИМЯ_АРХИВА.zip
```

На Windows worker ограничивает время задачи сборки и тестов 60 минутами
для updater-dev и 90 минутами для full. Оператор записывает выбранный лимит
в запрос и квитанцию при приёме задачи. Сроки запуска updater и IPC сохраняются.
Через 600 секунд без начала исполнения или нового вывода наблюдатель сообщает
`indeterminate` и прекращает опрос. Задача остаётся у worker. Для продолжения
наблюдения используйте `--observe` с той же квитанцией. При достижении общего
лимита worker прерывает задачу, и частичные результаты не подтверждают full.

Windows full собирает весь workspace и desktop, проверяет EXE identities,
запускает перечисленные backend-тесты и проверяет линковку worker harness.
Проверки installed management и наблюдения Exit идут перед длительной группой
updater unit-тестов, чтобы раньше обнаруживать регрессии управления обновлением.
Линковка `winbridge-worker --lib` уже входит в исполнение его unit-групп с
тем же feature-набором. Отдельная стадия линковки осталась у интеграционной
фикстуры `desktop_prepare_native`: она собирает другой тестовый бинарник.
Сохранённые отчёты проверяются по профилю из архива их исходников.

Если следующая проверка использует ровно тот EXE, который был проверен,
добавьте `--keep-query-copies` при запуске Windows-профиля. В квитанции
сохранится выбор, а в `artifacts[].query.image` появятся путь копии и её
SHA-256. Копии находятся в `artifact-query` своего прогона. Для следующей
проверки сверяйте хеш копии из отчёта. Путь Cargo в `artifacts[].image`
может получить другой бинарник при прогоне тестов или следующей сборке.

Разобрать длительность уже завершённого прогона можно на Debian командой
`python3 scripts/summarize-update-timings.py <каталог result>`. Она сверяет
байты отчёта и логов дважды, отдельно показывает длительность команд,
сборку по сообщениям Cargo и время выполнения тестов по сводкам libtest.
Для раздельных stdout/stderr порядок сборок относительно начала тестов
остаётся неизвестным. Для `e4246415` из 1 027 с суммарной длительности
команд libtest сообщил 716 с, Cargo — 297 с. Самые длительные группы
`updater-unit-tests` и `worker-update-control` вместе сообщили 621 с
выполнения тестов.
Новые Windows-отчёты отмечают время поступления результатов отдельных
тестов в этих двух последовательных группах. Читатель выводит 15 самых
длинных интервалов в каждой группе и сверяет имена и порядок с stdout.
Интервалы включают задержку вывода и планировщика, поэтому подходят для
поиска кандидатов на точечный замер. Неполный ряд помечается явно.
Во время этих двух групп вывод задачи показывает, сколько результатов
libtest уже получено, включая пропущенные тесты.
Наблюдатель на Debian опрашивает worker раз в 2–8 секунд. Новый вывод
возвращает короткий интервал, а пауза в выводе уменьшает частоту запросов.
При наличии измерений раздел `diskFreeSpace` показывает свободное место
до и после прогона и пять самых заметных уменьшений по командам. В этот
показатель входит параллельная активность на том же диске. Точный объём
папок и возможности очистки проверяются по
[инвентаризации](../validation/validation-storage.md).
При сбое `--observe` сохраняет статус исходной задачи и показывает причину
из отчёта после сверки его байтов. Например, при нехватке места сообщение
называет первую команду, которая не началась. Если отчёт недоступен, видны
причина из журнала worker и путь к квитанции.

Для замены runtime в штатном цикле используйте строку
`WinBridge runtime replacement timing` в stderr исходного supervisor. Путь
к его EXE возвращает `journal supervisor-status UPDATE_ID`, журнал
`stderr.log` расположен рядом. Сверьте `updateId` и `completed` со штатной
квитанцией запуска. `verifyProgressMs` измеряет проверки комплекта и прав
владения, `journalReadMs` и `journalWriteMs` — проверки журнала и транзакции
записи без времени вложенной физической проверки. `moveFilesMs` включает
файловые проверки внутри операции перемещения. Внутри `verifyProgressMs`
`verifyFileHashMs` включает чтение и хеширование удерживаемых файлов,
`verifyFileNameAndIdentityMs` — проверки пути, метаданных и идентичности их
дескрипторов. `verifyOtherMs` включает прочие проверки, в том числе
каталоги и ресурсы исходного процесса. Все значения относятся к
одной попытке, в миллисекундах по монотонным часам.

С ebfc852a поле `progressChecks` считает входы в проверку, включая
оборвавшуюся проверку. Внутри `verifyOtherMs` выделены накопленные интервалы:

- `verifyRecordMs` — валидация записи, сравнение с разрешением и состав комплекта.
- `verifyDesktopMs` — ресурсы Desktop или подтверждение режима без GUI.
- `verifyWorkerMs` — исходный процесс и удерживаемое состояние воркера.
- `verifyDirectoriesMs` — проверка AdmissionPins (каталоги, неподвижные файлы,
  конфигурация и резервная копия SQLite) и каталога прежних файлов.
- `verifyInventoryMs` — ожидаемые и фактические имена подготовленных и прежних файлов.

Не складывайте вложенные интервалы с родительским. Остаток включает
сопоставление файлов с записью и накладные расходы измерения. При ошибке
последующие проверки пропускаются. Отсутствующие поля старого журнала
означают отсутствие замера. Время этапа координатора дополнительно
включает работу до и после вызова драйвера.

Произвольные сетевые Cargo test binaries не запускаются: для таких сценариев
нужны объявленные стабильные EXE slots и подтверждённые соединения.

**Даже этот full build/check не запускает Main33 автоматически.** Сквозной
сценарий требует отдельных A/B/C snapshots, собственного runtime slot, controller
и проверки полного отчёта. Актуальные `run-update-*-main-native.py`, health actor
и support actor требуют явный `--mode full`; без него отказывают до запуска.
Например, к прежней команде Main33 нужно добавить `--mode full`, сохранив остальные
параметры и pins. Низкоуровневый `build-windows-update.ps1` остаётся сборщиком
полного пакета; использовать его вместо повседневного runner не следует.

Завершение full build/check и завершение полного интеграционного обновления —
разные результаты. Готовность установки подтверждается последним сценарием.


## Проверено 2026-11-03

Локальный updater-dev:413 тестов updater,32 update-control,4 runtime-startup —
passed. Clippy Linux/Windows all-targets, fmt и проверки выбора режимов прошли.
Windows task `3c244585-a34e-4a55-a08f-9d3bcb630c5c`, frozen source `76e0058`,
архив **без built UI**:418 updater tests (15 ignored),33 update-control
(7 ignored),4 runtime-startup — passed. Собраны/опрошены только worker/updater/
fixture; desktop/frontend/controller этапов нет. Обычный worker остался source48,
подключён, active tasks0; окон не открывалось.

| Windows этап | Время, включая Cargo |
| --- | ---: |
| Сборка компонентов |43.446s|
| Updater tests |290.532s|
| Worker update-control |216.397s|
| Runtime startup |22.269s|

Это первый прогон новой согласованной feature-комбинации; тестовые harnesses
компилировались. Значения не являются замером полностью прогретого cache или
обещанием ускорения самих SQL/FS/IPC тестов. Report/ready проверены дважды;
SHA отчёта `d48f3e95e9aa10dcfacc383db7799657247162ab8a76280c480a98551645a4dd`.
Ни Main33, ни новый full-комплект этим прогоном не подтверждены.
Изменения поведения окон/трея требуют отдельного native UI gate, а изменения
сети — сценария со стабильными EXE slots и подтверждёнными соединениями.

Отдельный validation helper не подтверждает полный bridge contract и не входит в
установочный runtime. [Область original-session fixture](../plans/worker-self-update/original-session-fixture-2026-11-09.md).

Для проверки позднего выхода Desktop используйте
`scripts/validate-desktop-prepare-native.py --late-exit` с тем же архивом
и квитанцией прошедшего Windows full. Автоматическое окно TEST
подтверждает штатный Exit и остаётся открытым до отказа первой проверки
отмены. После штатного выхода фикстура повторяет наблюдение исходного Exit
и проверяет освобождение worker lease. Отчёт связывает PID, исходный
дедлайн, запись Exit и допуск отмены. Рабочий worker используется для
запуска изолированной проверки.

## Наблюдение после прерывания сессии

Для принятого native Main25–Main33 с сохранёнными `run-info.json`,
`request.json` и `info-before.json` используйте отдельное readonly наблюдение:

```bash
python3 scripts/observe-updater-run-native.py \
  --run-info /absolute/path/to/run-info.json \
  --controller-config /absolute/path/to/controller.local.json \
  --report-directory /absolute/path/to/new-observation-directory
```

Для обычного Save/Exit или запуска, прерванного после сохранения ответа
worker, можно указать `--acceptance /absolute/path/to/acceptance.json`
вместо `--run-info`. Рядом должен лежать исходный `request.json`. Reader
сверяет контракт, исходный контекст, ID и полное содержимое задачи в ответе
и текущем журнале worker. Квитанция не содержит generation, поэтому исходная
generation и результат её сверки будут `null`. При отсутствующей квитанции
или неизвестном исходе принятия эта команда не подходит.

По умолчанию снимается один срез. `--follow --max-wait-seconds 60` наблюдает
до terminal состояния или окончания бюджета. Истечение бюджета и Ctrl+C
не отменяют задачу и не завершают controller/worker. Каталог отчёта должен
быть новым; исходные файлы run не изменяются. Partial output сохраняется при
ошибке или прерывании. Для нового наблюдения используйте новый каталог.

В режиме `--run-info` reader дополнительно сверяет сохранённый SHA-256
исходного запроса. В обоих режимах он вызывает только `info`, `get_task`
и `read_output`. Несовпадение generation/incarnation выводится явно: историю
допустимо читать после restart, но она не создаёт live authority или ownership.
Process ID в отчёте — записанное поле task, а не проверенный живой процесс.
`validationPassed=null` даже при succeeded0: проверка ready markers, source pins,
результатов сценария и cleanup выполняется отдельным verifier. Сам observer
не переиспользует runtime slot и не восстанавливает updater/keeper из истории.

## Launcher тестового worker на 1144

Launcher проверен на Windows в холодном цикле и после перехода Standard.
Для установки соберите `winbridge-test-launcher.exe` из пакета
`winbridge-worker` и поместите его в
`K:\_proj-26\winbridge\.winbridge\updater\test-launcher-204` для .204
(аналогично test-launcher-203 или test-launcher-205 для других слотов).
Каталог launcher находится вне runtime и остаётся на месте при его замене. В тестовом слоте установите
совместимую сборку worker с командой `serve-test-launcher` и подтвердите,
что прежний тестовый worker и его keeper завершились. Рабочий worker на 1143
может оставаться запущенным. Тестовый Desktop для этого прогона закрыт.

Для .204 используйте `runtime-test-204` и новую совместимую сборку worker.
Параметр `--slot 204` выбирает этот runtime, отдельные канал/receipt и
`ws://192.168.44.204:1144`. Слот205 аналогично использует runtime-test-205;
слот203 сохраняет runtime-test. Без параметра выбран203 для совместимости.
Смешанные instance/node/URL отвергаются до запуска процесса. Путь к EXE может
быть общим для нескольких слотов. `--slot` выбирает namespace независимо от
имени папки EXE. Перед командами сверяйте фактический путь запущенного launcher
и передавайте тот же `--slot` в клиенте. В сценариях PowerShell версионный путь
задаётся через `-LauncherExecutable`. Независимый Python control-клиент
`scripts/launcher-control.py --slot 203` использует shared inbox
`WinBridge/launcher-control-203` и принимает пакеты с `"slot": "203"`.
По умолчанию сохранён .204. Выбор слота применяется к локальному каналу,
Intent-файлам и чтению вывода. Проверка хэша и пути native launcher обязательна.
[Квитанция и состояние прежнего run](../history/updater/handoff-203-204-2026-12-04.md#сессия-203-от-34-декабря-2026).

Один раз за сеанс для .204 запустите через Win+R:

```text
conhost.exe cmd.exe /d /k K:\_proj-26\winbridge\.winbridge\updater\test-launcher-204\winbridge-test-launcher.exe --slot 204 serve
```

Оставьте окно открытым. Строка `WinBridge test launcher ready; PID …`
покажет PID для команд агента. Дальше существующий Windows runner может
вызвать тот же EXE с аргументами `--slot 204 start LAUNCHER_PID RUN`,
`--slot 204 status LAUNCHER_PID RUN` и `--slot 204 stop LAUNCHER_PID RUN [UPDATE_ID]`.
`RUN` — положительное число. После подтверждённой остановки следующий
прогон получает больший номер. Повтор `start` с прежним текущим номером
возвращает ту же квитанцию. `started` подтверждает наличие процесса.
Подключение к Debian и готовность выполнять задачи подтверждаются отдельно.

Для приёмки дважды пройдите цикл запуска и остановки из Debian. В первом
цикле повторите `start` и сверьте PID, дождитесь подключения на 1144,
выполните fixture и вызовите `stop` после завершения задач. Во втором
цикле подтвердите подключение и fixture, выполните тестовый Standard и
дождитесь `record.phase = keeper` в readonly команде
`winbridge-update.exe --config … journal supervisor-status UPDATE_ID` и затем
передайте UUID завершённого обновления в `stop`. `update.phase = committed`
может появиться раньше освобождения координатора и перехода supervisor в keeper;
оно само по себе ещё не означает готовность к этой остановке. Журнал здесь служит
условием ожидания: launcher всё равно проверяет свой original Child, реальные
PID/время создания, identity, Job и отсутствие работы. Сохраните квитанции
обоих циклов, результаты fixture и подтверждение освобождения слота.
Если ответ потерян, запросите `status` того же номера. При
`indeterminate` остановите прогон и сохраните квитанцию и PID для диагностики.

Первый холодный цикл в новом слоте можно выполнить из рабочего runner одной командой:

```powershell
.\scripts\test-windows-test-launcher.ps1 -Slot 204 -LauncherPid LAUNCHER_PID -RunNumber 1 -ReportDirectory 'K:\VMs\shared\WinBridge\launcher-204\cycle-1'
```

ReportDirectory должен быть новым; RunNumber — больше последнего stopped receipt
(для нового слота в примере1). Сценарий проверяет вне-Job процессы,
повтор start, фактическое подключение к выбранному controller, recipe fixture
и физический выход worker после stop. По умолчанию connection wait900s нужен
для первого разрешения firewall; это не меняет startup deadline updater.
С `-KeepRunningForUpdate` результат лишь `ready-for-standard`, `passed=false`:
тот же worker остаётся для второго цикла Standard. При отказе или неизвестном
исходе сценарий сохраняет исходный run/task, не повторяет мутацию и не чистит слот.

Текущая реализация рассчитана на `K:\_proj-26\winbridge`, разрешённые три
тестовых runtime и адреса .203/.204/.205 на1144. Тестовый конфиг использует
один controllerUrl; controllerTopology в этом режиме не принимается. Слот — выбор тестовой установки,
не ограничение числа controller производственного worker. Свежий state launcher
создаёт только как непосредственный подкаталог выбранного runtime; существующий
state в updater staging допустим после проверок scope. Перезапуск launcher не
присваивает ему процессы неизвестного предыдущего run. Автозапуск и tray отложены.
[Приёмка .204](../validation/test-launcher-204-2026-11-23.md).

Проверка последовательных обновлений без cold restart доступна через launcher
с `successorTrackingVersion: 1`. Он принимает
`track-successor LAUNCHER_PID RUN UPDATE_ID`: проверяет committed/keeper,
idle worker, installation/context, происхождение от ранее удержанного процесса
и сохраняет живые process handles worker/keeper. Команда не останавливает
процессы и не изменяет update journal. Повтор последнего подтверждения допустим;
устаревший переход отвергается. Перед следующим подтверждением предыдущие worker,
keeper и Job должны завершиться. Предел 64 перехода ограничивает удержание handles,
а не число controller. После перезапуска launcher цепочка не восстанавливает
полномочия из PID/журнала. `recoveryVersion` остаётся 2.

В `test-windows-installed-update-cycle.ps1` параметр `-KeepRunningForNextUpdate`
оставляет успешно обновлённый worker запущенным и закрепляет его в launcher.
Следующий вызов использует тот же RunNumber и `-PreviousUpdateId` из предыдущего
`cycle-result.json`; BeforeFixtureTaskId берётся из `afterFixtureTaskId`.
Без KeepRunning последний цикл останавливает successor/keeper/Job обычным путём.
Каждый переход имеет собственные request/report и ключ новой fixture.
Windows-приёмка двух последовательных ordinary GUI update в одном run прошла
24 ноября: [4da→ce→3c, история/формы и финальный stop всей цепочки](../validation/successive-installed-updates-204-2026-11-24.md).

`test-windows-installed-update-chain.ps1 -Mode full` объединяет от 2 до 64
таких переходов в одном RunNumber. Он принимает TargetsFile — JSON-массив
объектов с archiveName, archiveSha256, manifestSha256 и sourceCommit. Перед
первым обновлением проверяются структура всего списка, различие соседних
source identity и capability живого launcher. Исходная BeforeFixtureTaskId
проверяется после каждого перехода; новые fixture имеют отдельные ключи.
Промежуточные worker остаются запущенными до следующего обновления, финальный
цикл подтверждает stop keeper/worker/Job. Каталог каждого цикла, intent и
итог chain-result.json сохраняются отдельно. После ошибки/неизвестного исхода
нельзя повторно запускать цепочку: наблюдать сохранённый request/update/key.
Bootstrap и начальный cold start выполняются до цепочки. Скрипт не выполняет
bootstrap, восстановление или перезапуск worker между переходами.

### Какая версия coordinator выполняет переход

В текущем Standard-пути холодный worker без `local_activation` запускает копию
**установленного** updater. Поэтому обновление A→B из cold worker исполняет
coordinator A. Изменения coordinator B проверяются следующим переходом.

Уже работающий Active worker проходит forward bootstrap: свежий updater собирается
из **целевого** архива. В этом случае coordinator A→B принадлежит B. При проверке
исправления сверять источник исполняемого supervisor, а не только итогового worker.
Его путь/hash хранятся в `journal supervisor-status`; stateless `--build-info`
на проверенном образе показывает источник без запуска runtime или UI.

Для проверки Active-origin без изменения поведения допустим отдельный тестовый
canary с другой source identity. Например, Rust-комментарий создаёт новый чистый
manifest/build identity, сохраняя логику и frontend. Явно фиксировать точный diff,
источник унаследованных component-проверок и отдельно результат реального
`-Mode full` перехода. Canary не означает новый выпуск и не подтверждает Main33.


## Параллельные готовые тесты на Windows

Для обычной разработки updater на Windows рекомендуется явный `--parallel-tests`:

```bash
python3 scripts/check-updater.py --platform windows --parallel-tests --source-archive /mnt/hgfs/shared/WinBridge/updater-dev/sources/ИМЯ_АРХИВА.zip
```

Флаг работает только для нового Windows `updater-dev` прогона. Cargo по очереди
готовит две библиотеки через `--no-run`, затем группы `updater-unit-tests` и
`worker-update-control` запускаются одновременно. Внутри каждой остаётся
`--test-threads=1`; остальные группы, набор тестов, ignored и тайм-ауты не меняются.
`full`, Main33 и local сохраняют прежний порядок и не принимают этот флаг.
Для последовательной диагностики достаточно убрать флаг из нового запуска.
Не повторять задачу с неизвестным исходом; сначала наблюдать прежний task/Job.

Отчёт хранит настоящие compile commands, EXE/argv/SHA, полный `--list` и arrival
каждого теста. Verifier связывает Cargo artifact с запущенным EXE и проверяет
полный профиль. Для общего времени использовать `durationTotals.commandWindowMs`
или duration всей worker task: сумма command elapsed включает overlap.
Команда `--observe` берёт режим из сохранённого accepted meta, флаг ей не нужен.

Две Windows пары дали30.38%/31.47% для этих групп. Штатный updater-dev затем прошёл
792 tests/44 ignored,21 commands за13:52 всей задачи. Это не измерение ускорения
всего Standard update и не полный Main33. [Отчёт и точные этапы](../validation/prebuilt-test-pair-204-2026-11-28.md).
