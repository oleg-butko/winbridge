# Что занимает место в Windows workflow-validation

Сессия2026-10-26, работа в `perf/run-speed-2026-10-25`; updater не развивать.
Корень `K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation`
содержит **смешанные каталоги прогонов**, а не только временные файлы.
Удаление целого старого run может потерять повторно используемый cache и
эталонные executable/state, на которые ссылаются последующие проверенные отчёты.

## Фактическое измерение

Readonly inventory task `bd30afe7-3879-4492-9542-b2b6d92ad9e6`,
`.winbridge/storage-inventory/20261026-115118-c285f7e2/inventory.json`:
63 entries,118331 files, **37.6631GiB логических размеров**.
Ошибок чтения нет. Две ссылки в `update-stage-test` старых runs
`20261020-051354-bd565b6c` и `20261020-053153-bde36139` пропущены;
это не обход их targets. Hard links считаются на каждом пути, а не по уникальным
физическим блокам. Размеры могут изменяться после инвентаризации.
Первый inventory task684b90f1 завершился failed из-за суммирования PowerShell
dictionaries; он ничего не изменял и не является результатом измерения.

| Роль по структуре | GiB | Как обращаться |
| --- | ---: | --- |
| `test-build-cache` |15.1402|Повторно используется; очищать выбранный cache только без активной сборки/lease, следующая сборка станет холодной|
| `winbridge` source snapshots + SDK caches |10.8349|Внутри бывают `target` и desktop `target`; не считать весь каталог чистым source или tmp|
| `shutdown-main-cases` |7.9305|Retained updater fixtures: проверить зависимости от pinned reports, сохранять нужные эталоны|
| `test-temp` / `tmp-test-temp` на первом уровне runs |0.0529|Около54MiB; другие вложенные tmp могут входить в не классифицированные данные|
| Остальные файлы/каталоги |3.7046|Не классифицированы, автоматически сохранять; failed/старый run сам по себе не означает disposable|

**25.3395GiB находятся в одном run `20261017-061527-f4639971`:**
`test-build-cache`16256668312 bytes(15.1402GiB) и
`winbridge`10951384963 bytes(10.1991GiB).
Это действующий original compiler cache owner, который используют текущие
проверки и эксперименты. Внутри source directory лежат workspace
`target` и `apps/desktop/src-tauri/target` для SDK build.
Удаление только временных файлов не освободит основную часть38GiB.
Роли присваиваются непосредственным дочерним элементам каждого run; это не
полная рекурсивная классификация назначения всех файлов. Размер каждой такой
группы при этом измеряется рекурсивно, без перехода по reparse points.

## Новая маркировка

- Главный native workflow создаёт `tmp-test-temp` вместо `test-temp` и
  `README.storage.txt` в каталоге run. Legacy `test-temp` при diagnostic reuse
  сохраняется. Guide создаётся через CreateNew и не заменяет ручной текст.
- Новые `run-windows-perf-probe.py` work/helper каталоги:
  `tmp-build-matrix-<run>`, `tmp-desktop-release-<run>`,
  `tmp-worker-idle-<run>`, `tmp-build-profile-check-<run>`,
  `tmp-perf-script-<run>`. Work получает guide после возврата script;
  TEMP внутри новых build probes также `tmp-test-temp`.
- Существующие runs и эталонные пути не переименовываются. `test-build-cache`
  тоже остаётся на месте: cache provenance проверяет его точный путь.
- Старый profile-v1/profile-hotspots tooling сохраняет прежние имена. Не считать
  весь namespace уже переведённым на новую раскладку.

`tmp-` означает роль временных рабочих данных. Для удаления всё равно нужны
terminal результат task, отсутствие его процессов/leases и отсутствие ссылок
из сохраняемых reference reports. При неизвестном исходе сохранять.
README не является подтверждением terminal результата или полномочием cleanup.
Никакой автоматической очистки здесь нет. Windows каталоги в этой задаче
не удаляются; tiny fixture cleanup касается только новых собственных Temp files.

Для дальнейшей раскладки рекомендуются отдельные `cache/`, `references/`,
`reports/`, `tmp/`, но это отдельная миграция scripts и cache/proof contracts.
Переименование уже проверенных каталогов не заменяет такую миграцию.

## Инструменты

На Windows:

```powershell
pwsh -NoProfile -File scripts/inspect-windows-validation-storage.ps1 -Root 'K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation'
```

Из Debian через существующий controller:

```sh
python3 scripts/inspect-validation-storage-native.py --controller-config /home/user1/winbridge/.winbridge/controller-snapshot.local.json
```

Script только читает metadata, не открывает содержимое journal/config/credentials,
не следует junctions/reparse points и не удаляет файлы. Роли — подсказки по
структуре имён, не подтверждённый граф references. Сохраняет request до submit;
при неизвестном acceptance не пересылать заново. Для того же task использовать
`--observe <saved-submission.json>`. Raw inventory/output не коммитить.

`scripts/test-validation-storage.ps1` проверяет exact sizes, пропуск junctions,
сохранение неизвестных данных/ручного README, новый tmp и legacy path selection.
Native fixture taskfe02435c-c1ce-47e6-ab36-603daa888512 succeeded/0.
Linux cache provenance regressions:10 passed. Полный Rust/native gate не повторять
из-за одной маркировки: compiler/runtime logic здесь не меняется.

Новый prefix/guide проверен быстрым native build-profile-check, без Cargo/UI:
run20261026-115618-35aa3ac4/taske8103ef1-50d5-45da-9683-766bcefeab46,
succeeded/0, ready report проверен twice. Создан новый
`tmp-build-profile-check-20261026-115618-35aa3ac4`, README затем проверен
отдельным task. Также прошли3 desktop experiment verifier regressions,
Python syntax/scaffold286. Полный workflow с новым TEMP ещё не запускался;
его отдельный selector и совместимость legacy paths проверены Windows fixture.

В корне Windows workflow-validation созданы **только новые**
`README.storage.txt` и `STORAGE.inventory-20261026-115118-c285f7e2.json`.
Task533ff50c-ebe0-4103-bcae-8b2aad186042 succeeded/0, copied hashes verified;
существующие файлы не заменяются. README SHA256
`d91fa6311b086ec383e32f1d9282a4f3bc4bc9085e2c2656b41d46a348774892`,
inventory SHA256
`9ece769718a19270bbae7ba0dca4daa0d0bfaeb888fcccb082e3add4abbd59df`.
Delivery `.ready` и исходные тексты сохранены в WinBridge shared namespace
`storage-inventory/20261026-120056-9ff6cd82`;
native request/terminal/output — `.winbridge/storage-guide/20261026-120056-9ff6cd82`.

## Повторное измерение2026-11-03 после удаления пользователем tmp-*

Readonly tasks `25bcba3d-b401-4b10-a69c-572ef449898a` и
`454cd47a-b022-4ad3-9391-c23a84b24709` succeeded0. До нового Main33:
75 entries/131320 files, **52.9436GiB логических размеров**, свободно30.9251GiB.
Ошибок чтения0; две прежние junctions пропущены. Это metadata scan, не
сумма уникальных физических блоков и не разрешение удаления.

| Группа | GiB |
| --- | ---: |
| test-build-cache |23.4735|
| winbridge: source + SDK caches |17.6268|
| shutdown-main-cases: сохранённые updater fixtures |7.9511|
| Не классифицировано |3.8392|
| test-temp |0.0529|

**40.3487GiB из52.9436GiB — один reuse owner `20261017-061527-f4639971`.**
Внутри него:

| Путь относительно этого run | GiB |
| --- | ---: |
| test-build-cache/debug/deps |22.656|
| winbridge/apps/desktop/src-tauri/target/release/deps |10.674|
| winbridge/target/debug/deps |4.106|
| winbridge/apps/desktop/src-tauri/target/release/build |1.033|
| winbridge/target/debug: остальные прямые файлы |0.884|
| test-build-cache/debug/build |0.236|

Основной рост с измерения26октября37.6631GiB составляет15.2805GiB.
Compiler cache вырос15.1402→23.4735GiB; source/SDK группа10.8349→17.6268GiB.
Именно накопление Cargo artifacts, а не оставшийся `test-temp`, объясняет
основной объём после удаления tmp. Эти **каталоги** используются текущим Main33:
`scripts/test-update-health-actor.ps1` назначает test-build-cache как
CARGO_TARGET_DIR и требует оба SDK target. Старый timestamp имени owner не
означает, что его содержимое давно не используется: крупнейшие deps обновлялись
сегодня. Уже есть CARGO_INCREMENTAL=0; основной объём не incremental.

Cargo сохраняет разные hashed outputs/features/targets. Наличие старых сборочных
артефактов ожидаемо, но этот scan не устанавливает по каждому файлу, нужен ли он
следующей сборке. Не удалять `deps/*` по возрасту/маске во время прогона. После
завершения можно подготовить отдельную очистку воспроизводимых caches с проверкой
lease/process/reference scopes, сохранив reports/config/journals/reference EXE.
Она потребует разрешения на конкретные Windows paths и даст холодную пересборку.
Сами7.9511GiB updater fixtures нельзя объявить ненужными только по возрасту.
Никаких данных Windows при инвентаризации не удалено.

Удаление tmp-* также затронуло frozen local evidence/staging последней failed
попытки. После отдельного разрешения пользователя её10 сохранённых runtime entries
перенесены с проверкой исходного inventory в отдельный **manual-conservation-…**
каталог без tmp-prefix. См. [перенос](../analysis/updater-main33-conservation-70dcd425-2026-11-03.md).
Это выявило неверную маркировку смешанных Main fixtures как tmp. Новые запуски
Main25–33 теперь получают `retained-main…` и CreateNew README с назначением.
Существующие пути/run-info/identity не переименовываются; текущий уже принятый
Main33 остаётся в исходном tmp-пути до завершения и review retention.

Дополнительный readonly histogram после прогона, task
`de123c89-0065-4ce5-9e9e-639684053d19` succeeded0:

- Test debug deps:22.651GiB прямых файлов;18.562GiB старше начала3ноября.
  PDB10.776GiB, rlib9.568GiB. Worker47 hashes/6.37GiB, updater63 hashes/5.91GiB.
- SDK desktop release deps:10.942GiB;10.369GiB старше начала3ноября.
  Protocol154 hashes/7.38GiB, transport154/1.08GiB, core154/1.06GiB.
- SDK debug deps:4.111GiB;2.586GiB старше начала3ноября.
- В test deps также45 вложенных `.tmp…` каталогов, суммарно около20MiB;
  они измерены отдельно, ссылки не обходились. Первый histogramd095879a
  отказался при такой directory, ничего не меняя; второй явно учитывает их.

Это подтверждает накопление поколений **воспроизводимых build artifacts**.
Age/hash по отдельности не являются доказательством ненужности каждого файла.
В `crates/protocol/build.rs` весь source manifest (или tracked Git inputs) участвует
в rerun-if-changed, а WINBRIDGE_BUILD_ID получает текущее nanosecond time. Поэтому
изменение manifest/docs/профиля при новом build script execution затрагивает общую
protocol library и её dependents. Это видимая по коду причина cascade rebuilds;
точную долю каждой причины в154 variants данным scan не устанавливаем.

Перспективный отдельный эксперимент: вынести executable build/source identity
из общей DTO library в границу конкретного binary, сохранив verified manifest,
artifact descriptor/query и source provenance. Это архитектурное изменение,
сейчас не выполнено. Оно может одновременно уменьшить повторные сборки и рост
старых hashed deps. Текущий шаг — надёжность updater, затем конкретная согласованная
очистка build caches с замером холодного/повторного прогона и защитой references.


Финальный readonly scan после full Main33 и guard probe, task
`9e7f064d-e5d9-49d3-bf04-ea6248567812` succeeded0: **54.5488GiB**, ownerOct17
40.664GiB, Windows free28.440GiB;0 errors/2 skipped junctions. Рост относительно
первого scan1.6052GiB включает новые test artifacts, source/probe run и архив
согласованного переноса. Старые каталоги Windows не удалялись. Текущий
`tmp-main33-204-20261103-122619-c91db5eb` (0.941GiB) создан прежним runner и
содержит сохранённый runtime archive/доказательства; префикс не разрешает его
безусловное удаление. Future Main runs используют retained- и guide.


## Новый compiler cache (2026-11-03)

Для новых updater native runs compiler outputs вынесены в
`K:\_proj-26\winbridge\cache\validation-v1`. Внутри `targets/tests`,
`targets/runtime`, `targets/desktop` содержат пересоздаваемые результаты сборки.
`locks` содержит leases; `workspaces` — сохраняющие timestamps compiler source
mirrors с ownership marker. Они не являются установленным runtime или эталоном
состояния updater. Исторические validation directories не перемещаются.

Инвентаризация нового cache без удаления:

```powershell
& .\scripts\clear-validation-compiler-cache.ps1
```

Для освобождения места отдельный флаг `-Apply` очищает только три `targets`
после проверки locks, отсутствия компиляторов/cache EXE и reparse entries.
Это осознанное удаление воспроизводимых результатов: следующий прогон будет
холодным. Сам рефакторинг эту операцию не выполняет. Не удалять locks во время
работы и не применять очистку к runtime/state/reports. Старые смешанные каталоги
по-прежнему требуют отдельной инвентаризации и проверки retained references.

Раннеры `run-update-service-main-native.py` и `run-update-lifetime-spike-native.py`
без `--cache-run` выбирают новый cache; `--cache-root` задаёт другую явно
помеченную версию внутри `K:\_proj-26\winbridge\cache`. Явный legacy
`--cache-run` сохраняет исторический layout/provenance, не усыновляет новые targets.


Проверка нового layout2026-11-03: targets/tests3632414487 bytes,
targets/desktop1622625603 bytes, targets/runtime0 — всего4.8941GiB.
Настоящий cache только прочитан (applied=false). Очистка Apply проверена на
новой disposable fixture: занятый lease отказал, preview сохранил файлы,
Apply очистил только три target и сохранил locks/source buffers. Installed runtime
и старые validation directories не изменялись. Измерение — task579fe2f8.

## Очистка .203, 2026-11-19

Windows-инвентаризация `d08ac641-fa82-471d-8078-cf2f5cc2f5b3` измерила
65 169 672 225 байт (60,7 ГиБ) в подкаталогах `workflow-validation`.
Уточняющая задача `0084eb00-f415-471f-aae0-edd44cd86353` обнаружила
4,7 ГиБ в двух Cargo targets внутри
`retained-updater-bootstrap-203-20261118/compiler-cache` и около 1,4 ГиБ
в `test-temp` и `tmp-test-temp`. Большую часть остального объёма оставляют
сохранённые runtime, candidate, health и shutdown данные многих отдельных
прогонов. Например, несколько наборов Main33 и original-session занимают
по 1,1–1,2 ГиБ каждый. Само имя каталога не подтверждает, что его содержимое
можно восстановить или что от него не зависит следующая проверка.

Задача `956a22f9-2351-4853-a99a-31661ea1e2e7` очистила только
`compiler-cache/targets/runtime` и `compiler-cache/targets/desktop`.
Проверены маркер, три leases, отсутствие компиляторов, процессов из кэша
и reparse points. Удалено 5 053 394 635 байт логических данных
(4,7 ГиБ, 4 844 файла). Фактическое свободное место на K: выросло
с 6 896 902 144 до 12 345 634 816 байт (с 6,4 до 11,5 ГиБ).
Временные каталоги, исходники, runtime, журналы и отчёты сохранены.
Следующая сборка восполнит нужные файлы в тех же targets. Инвентаризация
и квитанция находятся в `.winbridge/review-2026-11-19/workflow-validation-*`.

### Повторная инвентаризация после сборки кандидата

Задача `875e081c-bb2f-4b9a-8d3a-8cf4b4db13b5` измерила 60,9 ГиБ
логических данных. Из них 22,2 ГиБ в 55 наборах `shutdown-main-cases`,
7,7 ГиБ в 31 наборе `support-main-cases`, 5,3 ГиБ в 81 наборе
`artifact-query` и 3,1 ГиБ в 55 наборах `shutdown-old-set`. Наборы
накапливаются, потому что новый прогон получает собственные копии
исполняемых файлов и состояния. Часть этих копий используют последующие
сценарии с проверкой точного пути и хеша. Новый прогон также восполнил
кэш до 4,2 ГиБ. При измерении семь reparse points пропущены.

Задача `7e34cdda-de2f-4856-8af3-9ff5e6109631` очистила 1 302 старых
папки Rust TempDir внутри 29 каталогов `test-temp` и `tmp-test-temp`.
Удалено 2 111 488 байт логических данных, главным образом пустые
файлы и шесть временных копий fixture EXE. Свободное место выросло
с 7 036 305 408 до 7 037 132 800 байт. Проверены отсутствие активных
тестовых процессов и компиляторов, имена и возраст каталогов и отсутствие
ссылок. Каталоги с журналами, конфигурацией, отчётами и данными
неизвестного назначения оставлены. Активный кэш сборки сохранён для
следующего Save/Exit. Для заметного уменьшения объёма дальше нужен
учёт ссылок на сохранённые наборы и раздельное хранение эталонов и
одноразовых копий. Массовое удаление старых прогонов отложено до
такого учёта.

## Одноразовые копии для проверки EXE

Новые запуски `test-compiler-cache-native.ps1` удаляют свой каталог
`artifact-query` после успешной проверки. Сценарий создаёт свежий каталог,
запоминает хеши каждой копии EXE и тестовых файлов Desktop, затем сверяет
весь список перед удалением. Отчёт сохраняет исходные хеши, доказательства
завершения процессов и итог очистки в `artifactQueryCopies`. Ошибка или
неизвестный файл останавливают очистку и отражаются в отчёте.

Если следующей проверке нужен точный EXE, запустите нативный сценарий с
`-KeepQueryCopies` и запишите путь и хеш в отчёт той проверки. Сценарии
с неуспешным итогом и старые каталоги `artifact-query` автоматически
не очищаются.

На Windows задача `1f0c0e84-c17f-450e-b380-8185eec80318` подтвердила
удаление известных копий и отказ при изменённом содержимом, неизвестном
файле или жёсткой ссылке. Проверены также прежние сценарии инвентаризации.
Фикстура не запускала сборку и не открывала Desktop. В обычном нативном
прогоне `d41d959e-bc05-43bd-a1de-6abd4097cabd` из `83e581e1` прошли
14 команд и 710 тестов (42 пропущены). После них сценарий удалил три
копии EXE, 60 425 216 байт логических данных. Отчёт с итогом очистки
сохранён в shared `WinBridge/updater-dev/20261120-092930-9b3c165f/result/report.json`,
SHA-256 `549708adc51ac85d41123dbdc95f2e620c68155316e290b6b5e35cf16b2f9034`.

Для двух более ранних прогонов .203 (`20261119-092833-63c72ba6` и
`20261119-201752-873958aa`) отдельно проверили terminal задачи, отчёты с
подтверждёнными хешами и отсутствие зависимостей от путей этих копий
в текущих сценариях. Задача `9bf28e81-e3cf-460c-b2c2-0e4b11568378`
удалила только два каталога `artifact-query` по точным именам и хешам
их файлов. Освободилось около 71 МиБ (135 МиБ логических данных).
Исходники, журналы, отчёты и файлы других прогонов сохранены.

## Общий отчёт для рабочей установки .203 — 2026-11-21

Запуск из Debian через подключённый worker:

```bash
python3 scripts/inspect-validation-storage-native.py \
  --controller-config .winbridge/controller-snapshot.local.json \
  --installation-root 'K:\_proj-26\winbridge' --include-update-status
```

`--installation-root` добавляет четыре области установки и время самой
свежей записи для каждого элемента. Для известных файлов lease отчёт
отличает наблюдаемую блокировку, доступный файл и отсутствие файла.
Это снимок в момент обхода. Очистка должна сама получить эксклюзивный lease
и проверить работающие процессы. `--include-update-status` вызывает
`journal status` у установленного апдейтера по явному пути. Результат
содержит активный update ID, фазу и ревизию из одной транзакции чтения.

Задача `0a094c17-255e-4215-b304-4e82fe1bce88` прошла примерно за 34 с.
На K: было свободно 21,97 ГиБ. Отчёт показал следующие логические размеры:

| Область | ГиБ |
| --- | ---: |
| Workflow validation, 331 элемент | 69,65 |
| Кэши в `cache` | 16,23 |
| Архивы восстановления | 1,89 |
| Файлы операций в `runtime/update` | 0,44 |
| Подготовленные операции | 0,27 |

В `cache` основную часть занимают `validation-v1` (10,83 ГиБ) и
`installed-updates` (5,40 ГиБ). Во время замера их runtime lease читались.
Активная рабочая операция `02ff3f32-f5db-4eeb-ad5f-d7d1c55b8495`
по-прежнему `candidate_verified`, ревизия 10. Сохранённые данные этого
обновления нужны для разбора Save/Exit. При обходе workflow-validation
пропущено семь ссылок, ошибок чтения нет. Квитанция и полный отчёт лежат
в `.winbridge/storage-inventory/20261121-233346-deed6720`.

Windows-фикстура `72c24d3f-12f5-4d5c-bd1a-89fab3a88e38` подтвердила
наблюдение занятого lease, отсутствие побочных lock-файлов, корректный
отчёт при недоступном журнале и пропуск junction. Проверены и прежние
сценарии точного удаления собственных копий EXE. Приоритет следующей
очистки — доказуемо воспроизводимые compiler targets и одноразовые копии
с квитанцией завершения. Сохранённые наборы сначала сверять со ссылками
в отчётах. Возраст файлов сам по себе определяет порядок просмотра.

### Очистка кэша завершённого companion-прогона

Прогон `20261121-102439-4a8321d9` завершился успешно, его квитанции
привязаны к задаче `198b125c-318e-4df4-8821-57589e6d6b9e`. В ссылках
на этот прогон используются отчёты и отдельный `companion-native-runtime`.
Перед очисткой повторно сверены оба SHA-256 отчёта и пути, получен
эксклюзивный lease компилятора, проверены отсутствие процессов прогона,
ссылок и файлов конфигурации либо состояния в удаляемой папке.

Задача `3d4b4d21-4ca8-44ed-8e60-571f6aa06a7f` удалила только
`test-build-cache/debug`. В нём было 4 139 файлов, 5 547 104 027 байт
логического объёма (5,17 ГиБ). На K: измерено 21,37 ГиБ свободного места до
и 27,78 ГиБ после. Lease, отчёты и отдельный runtime остались доступны.
Квитанция в `.winbridge/installed-update-preflight-203/clean-retired-companion-debug-203-20261121/result.json`.
