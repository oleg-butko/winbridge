# WinBridge: журнал этапов updater до 21 ноября 2026

Здесь сохранены результаты и решения с 11 по 21 ноября, включая указания, действовавшие на момент каждого прогона.
Текущий статус и следующий шаг находятся в [handoff](../../handoff.md).

Подтверждённый обычный Standard updater включён в `main`. Доступны первая
установка с сохранением legacy state, обновление без Desktop и Save/Exit.
Результаты и команды собраны в [руководстве](../../guides/installed-updates.md),
[отчёте .203](../../analysis/updater-desktop-save-exit-203-2026-11-18.md) и
[отчёте .204](../../analysis/updater-normal-recovery-204-2026-11-16.md).

21 ноября. В режиме без ручных команд измерена нагрузка Windows и объём
каталогов апдейтера. Рабочий Active `67d33425` обслуживает 1143. По данным
журнала прежний update `02ff3f32-f5db-4eeb-ad5f-d7d1c55b8495`
остаётся `candidate_verified` rev10. Квитанции Save/Exit и продолжение
описаны [ниже](#рабочая-попытка-67d33425--796e09c2).
[Замеры CPU](../../analysis/updater-idle-cadence-203-2026-11-18.md#раздельный-замер-на-рабочей-windows--2026-11-21)
и [общий отчёт диска](../../validation/validation-storage.md#общий-отчёт-для-рабочей-установки-203--2026-11-21)
подтверждены на Windows. Следующее небольшое улучшение — хронология Save/Exit
по одному update ID, с отдельными фактами выдачи, приёма команды и выхода.

## 2026-11-20. Восстановление рабочей установки после перехода на `8188b25e`

### Восстановление с архивом прежней истории

Пользователь выбрал быстрый возврат исполнения с новым журналом и архивом
старой истории. 20 ноября пользователь разрешил перезапускать WinBridge
без отдельного согласования, пока он используется для разработки и тестов
апдейтера. При возвращении к обычной работе он отдельно сообщит, когда
согласование снова потребуется.
Рабочий `14a8f679` запущен из независимой консоли, подключён к 1143 и
выполняет задачи. Сохранность архива прежней истории проверена.
Следующий шаг — подготовленный автоматический переход в `runtime-test`.

В тестовом `runtime-test` переход `647f459 → 14a8f679` дошёл до `committed`
и `worker_confirmed`, update `7e779939-09ec-4961-840e-81c669478a59`.
Отчёт `9db26e2a-0b26-4df1-902c-116c16fcb03e` подтвердил set
`0f622cf5-b3b9-49f4-95b8-845b083bf67b`, tray PID 14916, сохранённый журнал
и новое подключение к 1144. Новая `fixture-success`
`2789fd56-853e-4bf6-84e3-ecc6039705e0` завершилась с кодом 0.
Первый пробный запрос smoke был отвергнут до приёма, поскольку в нём
отсутствовал обязательный `arguments: []`. Исправленный запрос прошёл.

Отдельная следующая попытка `14a8f679 → 6a82686b`, ключ
`standard-e3e51de9-e552-4847-a509-ecefb157ad81`, остановилась до создания
root update с `Bootstrap Store busy`. Тестовый `14a8f679` сохранил Active.
Исправленный координатор пока подтверждён нативной регрессией и установкой
комплекта. Сквозной следующий переход через него остаётся открытым.
Нативная квитанция `d9acdab6-22df-4dbc-9a1d-d5cf8e5ad736` показала
63 мс до отказа, только `request.json`, `origin.json` и
`attempt-result.json`, без staging helper и root update. Это локализует
отказ в захвате исходной Active-сессии перед сборкой helper. Исправление
использует там уже принятый для staging бюджет 250 мс на проверку при
`StoreBusy`. Захват вынесен в blocking pool. Ошибки владения, poisoned
Store и прочие отказы возвращаются сразу. Проверки в SQL callbacks
остаются неблокирующими. Шесть тестов Active bootstrap на Debian и MSVC
`cargo check -p winbridge-worker --all-targets` прошли. Для `b3936b65`
тестовый worker на 1144 выполнил нативный `updater-dev`, задача
`975f4935-ecd3-4dcb-83e2-791595aab8fc`: 716 passed, 42 ignored.
Отчёт `WinBridge/updater-dev/20261120-171010-27af4e56/result/report.json`,
SHA-256 `35282452186ff56cc43d573a5cd5ba708a069acadddf3634c50b0462cd1ed995`.
Новая регрессия отдельно прошла в том же нативном unit-образе, задача
`e6fe5cc3-9b55-4361-997c-c38b3d52eb14`: 1 passed. Сквозной переход с
исправлением пока не проверен. Задача `b01ecc82-1d13-4335-a54c-2781c12da532`
подтвердила штатный `update-abort` прежнего запроса по исходному ключу.
Сохранены исходная ошибка и запись `aborted`, root update отсутствует,
generation тестового worker осталась прежней. SHA-256 квитанции abort
`1674e8d84695ba8d7c9714cc6ce5697972fee3c8afe5af9b5cd7db94fb6fb2b2`.
Для восстановления рабочей установки эта тестовая попытка не используется.

### Полный профиль Windows и запрос следующего тестового перехода

Для `b3936b65` полный профиль `check-updater.py --mode full` на 1144
завершился успешно. Задача `d51e4016-586a-497c-b0f0-e46d0c88ade2`
выполнила 35 команд, 802 теста прошли, 43 помечены ignored. Место на K:
снизилось с 11,50 до 10,97 ГиБ. Отчёт
`WinBridge/updater-dev/20261120-205030-12c5aa5e/result/report.json`,
SHA-256 `fb0bd930bc1591f5fbe9aa6354273bbd1a18c3be09966db92687d3254ad276c0`.
Профиль подтвердил сборку компонентов и проверку их контрактов. Main33
и замена установленного комплекта в этой задаче не запускались.

Тот же ZIP с UI помещён в каталог пакетов тестового worker
`WinBridge/sources/activation-headroom-203-20261119/`.
Имя `winbridge-20261120T205012Z-b3936b6-78ba5b49.zip`,
SHA-256 `691656894d82ff79494c027d2a4600dfe140896a546f557a27b229221146a672`,
manifest SHA-256 `a32bd4d256a09094b34c1bf206d2803cd3654872688ecd761f33c9b7b0061a08`.
На Windows задача `3a6042e0-763e-4308-8c8e-5785e7f9f2c3` проверила пакет и
подготовила запрос `14a8f679 → b3936b65` с ключом
`standard-ab2f06ab-ef52-437f-baa7-c9ab1e0b8c0b` и SHA-256 файла запроса
`2d3c1c9508f83b40e024df1d057a0e12a358de74fdd6c4214cc108a7213a793f`.
Полный путь и исходная generation в квитанции
`.winbridge/installed-update-preflight-203/test-store-retry-prepared/result.json`.
Запрос отправлен задачей `92bb8217-2694-4e97-9c6c-b9659ba5214a` из
самого тестового worker и снова получил `Bootstrap Store busy` до
сборки helper. Задача `bf444ed3-3a1c-4f72-9ead-d6016bf06ad5` завершила
этот ключ через `update-abort` с подтверждённым `aborted`.

Вторая отправка с новым ключом
`standard-59c97bd9-2674-4c55-a4bf-d21c4afd1bf1` прошла через рабочий
worker на 1143, тестовый слот на 1144 имел 0 задач. Запрос
`a3be28e9-7ad1-48e3-95d1-22a4704957be` создал update
`8411b1b2-fb6f-4ddd-a470-cad69d9b3468`. Наблюдение
`7ccfdb56-07e4-4194-8ad3-db27abd9c5f0` подтвердило сборку и
`candidate_verified`. При Save/Exit ответ Desktop был
`waiting_frontend` с остатком 1258 мс. Переход остановился на исходном
дедлайне до замены runtime. У Desktop PID 14916 продолжались heartbeat,
тайминг ответа сохранён в задаче `d7cecf54-bc4d-4668-8df4-2d5049d564e6`.
Задача `54a7cdb9-2d5c-4327-965b-4a05f2650c12` штатно завершила
исходный supervisor и подтвердила `failed_before_cutover`, без активного
update и с прежней инкарнацией тестового журнала.

Задача `5848f619-ee9d-4a4a-a1dc-a4187e22b929` остановила только
проверенные тестовые worker/keeper/Desktop, сохранила исходники
`b3936b65` в `stage\headless-cold-b3936b65\previous-b3936b65` под
тем же тестовым workspace и восстановила в исходном каталоге
пин `14a8f679`. Тестовые бинарники, конфиги и журнал сохранены.
Set `0f622cf5-b3b9-49f4-95b8-845b083bf67b` проверен, guard отсутствует.
Точный отчёт в `.winbridge/installed-update-preflight-203/test-store-headless-cold-ready-v2/`.

Тестовый worker был запущен из Win+R этой командой:

```text
conhost.exe cmd.exe /d /k K:\_proj-26\winbridge\runtime-test\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test\winbridge-worker.local.json serve
```

После подключения к 1144 подтверждены прежняя инкарнация
`1353281a-b78b-431b-a3b2-0cf6a60bd9f0`, generation
`607ba0a8-cb97-49ca-85cf-6b428e362ab4` и `14a8f679`.
Старая задача `2789fd56-853e-4bf6-84e3-ecc6039705e0` и весь её вывод
совпали с исходным снимком. Нативная проверка `f9361359-5c8b-41ef-a20a-94770d0a6ebe`
через 1143 подтвердила исходный set, отсутствие активного обновления и
тестовых процессов, оба ZIP и четыре штатных скрипта. Скрипты сохранены
в `stage\headless-cold-b3936b65\standard-native-gate` рядом с исходниками,
вне дерева, которое будет заменено. На K: было 9,14 ГиБ свободно.
Квитанция в `.winbridge/installed-update-preflight-203/test-headless-stage-native/`.

Команда, которой отправлен исходный запрос:

```sh
python3 .winbridge/installed-update-preflight-203/run-prepared-headless.py
```

Он проверяет прежнюю историю и инкарнацию на 1144, факт запуска нового PID
вне Job, затем готовит один новый `headless` запрос на `b3936b65` и запускает
штатный тест из 1143. Проверки офлайн-отказа прошли на Debian и Windows,
нативная задача `8adc8e75-cc92-41d3-bd23-cf9f266d490e` отказала до записи
запроса или запуска gate. Исходник запуска в
`WinBridge/sources/update-preflight-203-20261120/run-prepared-headless.py`,
SHA-256 `4f8606751fd81a0f3ba8ef75c49fd33788d3f156c71ff9608b4e611aebb2892d`.

После запуска независимого рабочего worker на 1143 наблюдатель
`6632c733-a695-4bbd-9dbe-c9dbbe1c1554` один раз отправил
`standard-d163456f-6c58-46d4-8b04-192b41123455`. Update ID
`722908de-1364-4cf4-a47b-77b800bda66e`. Сохранены исходный приём и
терминальный результат в `test-headless-cold-standard{,-observed}/`
под `.winbridge/installed-update-preflight-203/`. Холодная ветка прошла
headless, остановку, замену runtime и вход в resident lifetime.
Новый `b3936b65` PID 12628 подключился к 1144 в режиме чтения, generation
`fe870584-243e-4c8f-bb13-560b565c52db`, session
`eef3ec15-6d29-481d-a589-bf5504af7fab`. Он остался под supervisor PID 20348.

Фаза root осталась `awaiting_controller`, revision 16. Нативное наблюдение
`3d8633a2-a9d6-4a36-b0a8-9f0cf0052903` зафиксировало terminal coordinator
`indeterminate` на `finalizing-update`. Трасса
`78dfd3cf-82d0-48aa-bfca-b6a974931743` показала остаток 5490 мс после
свежего V7. До отказа прошло 5530 мс, из них 3166 мс заняло хеширование
450638526 байт. Запись `committed` и разрешение выполнения отсутствуют.
Сохранить исходные процессы и журналы для восстановления. Повтор старого
запроса не является безопасным способом продолжения.

Исправление убирает повторное чтение и хеширование EXE, манифеста и
конфига worker из окна V7 и из коммита. Перед V7 проверяется привязка
уже удерживаемых дескрипторов к runtime. Дескрипторы Windows блокируют
запись и удаление файлов. Маркеры поддержки читаются из исходного
дескриптора worker до начала окна. V7 читает подтверждённый журнал и
текущее соединение напрямую, без повторного запроса V6 внутри worker.
В V8 и подтверждении Active worker использует те же загруженные образы
и конфиг, проверенные при входе в локальный сервис. При подготовке
нового управляющего IPC загружается отдельный конфиг апдейтера.
Проверки SQLite, владельца, исходного процесса и Job выполняются по
исходному дедлайну. Следующая сквозная проверка должна использовать
исправленный supervisor и исправленный candidate worker, подтвердить
`original_root_decision_committed`, `worker_confirmed` и выполнение новой
задачи после перехода. В трассе `finalization_prepare` ожидается
`processArtifactHashBytesDelta=0` между `fresh_v7_observed` и коммитом.
Отдельно нужен переход из Active baseline для проверки захвата Store.

Для `78c53043` прошли Debian `check-updater.py`, 31 отдельный тест
`local_service::lifetime`, `cargo fmt` и MSVC cross-check обоих пакетов.
Нативный `check-updater.py --mode full` выполнен через рабочий worker
на 1143. Задача `71b37a8e-e946-4299-8df4-eb5676b34f4b`, 35 команд,
802 теста прошли, 43 ignored. Место на K: снизилось с 9,00 до 8,62 ГиБ.
Отчёт `WinBridge/updater-dev/20261121-012233-5b0ee981/result/report.json`,
SHA-256 `09bfaf4cb2b708a2a98109aa819c27a6680106fa9829f2f0422d32e975a3986e`.
Исходный ZIP с UI `winbridge-20261121T012215Z-78c5304-720a304b.zip` в
`WinBridge/sources/activation-headroom-203-20261119/`, SHA-256
`47b27bd491a710a1374439d118d71f78e179b1e8940eb1c9fd70a15216344cec`,
manifest SHA-256 `7bfbd482b9fed4cea81a0c0699e4b4166d854e29110d65ca6d2a54608bfa9e45`.
Прогон собрал комплект без открытия окон и без замены runtime.

Для следующего сквозного прогона сохранить прежнюю тестовую попытку и
согласованные копии её журналов апдейтера и worker перед освобождением
`runtime-test`. Подготовить Standard baseline из `78c53043` и distinct
candidate с тем же исправлением. Запустить новый baseline на прежнем
пути через независимую консоль Win+R, подтвердить подключение к 1144 и
сохранить одну контрольную задачу. Подать один новый headless-запрос из
рабочего 1143. После перехода сверить инкарнацию, контрольную задачу,
вывод, новую задачу и трассу окна V7. Рабочий слот 1143 нужен для запуска
проверки и наблюдения, Desktop для этой ветки закрыт.

### 2026-11-20. Подготовлен тестовый слот для повторной финализации

Standard baseline `78c53043` собран задачей
`efca0f96-f0ef-4ff0-8a44-b901115e4d19`. SHA-256 `candidate-report.json`
`61bbdfa299fc87e5594c40a60890502f6702ef43420b202ee628e719c1e08b53`.
Задача `6b5a69cb-1835-49da-a514-d4fe43e2ab91` установила baseline в
`K:\_proj-26\winbridge\runtime-test`, set `493e2926-f727-46d6-b118-3ae4b15107fa`.
Она проверила конфигурацию кандидатом до остановки прежних процессов.
Предыдущая подготовка остановилась на чтении вложенного отчёта
`check-worker-config` до резервного копирования или остановки worker.

Журналы `722908de-1364-4cf4-a47b-77b800bda66e` сохранены через SQLite
Backup API и прошли `quick_check`. SHA-256 копии worker
`794b76b58df94ae00178726f4bbce76ca58bb28d262bd15ab4f9b8878082d991`, копии
апдейтера `c44d5400f891ed6292a6f24d8f8792545be72a7b593d254c220703792185c56b`.
Оригинальный runtime и квитанции лежат в `incident-722908de` под
`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\retained-v7-no-rehash-baseline-203-78c53043`.
Оригинальный каталог state лежит по пути из `moved.json` в этом архиве.
Остановлены только прежние тестовые PID 20348 и 12628. Новый комплект
установлен с отдельным пустым state и проектом, уведомление в трее включено.
Перед запуском нативная задача `a0ad4180-2ea2-4312-a851-a5bd611daf67`
подтвердила build, set, конфигурацию и стабильный путь `fixture-success`.
В тестовом слоте ещё отсутствовали запущенные процессы, журнал worker
и startup guard. Controller 1144 слушал и ожидал первую сессию нового worker.

На Windows нужен холодный запуск из Win+R этой командой. Она оставляет
окно консоли открытым при ошибке запуска.

```text
conhost.exe cmd.exe /d /k K:\_proj-26\winbridge\runtime-test\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test\winbridge-worker.local.json serve
```

Кандидат `5779e34a` добавляет существующие тесты V7/V8 в оба профиля.
`git diff 78c53043..5779e34a` меняет только документацию и запуск тестов.
Проверки выбора профиля прошли 29 тестов. На Debian `check-updater.py`
выполнил 14 команд, включая 31 тест `local_service::lifetime`. На Windows
те же проверки в бинарнике из полного профиля `78c53043` дали 33 passed,
задача `8498f1aa-a63b-4d97-b82d-bf7260a15977`. SHA-256 бинарника
`b71997ab6a292fd62537a01217e3574befd897cce044cb1c73261563ce095f9c`.
ZIP `winbridge-20261121T014437Z-5779e34-c3f223b0.zip` опубликован в том же
каталоге пакетов. SHA-256 ZIP
`c0c8319bc949bbf4474369366ebe328c78db6664b5dc37bfd85ee1839b196ef3`,
manifest SHA-256 `4ea713a20f0046f1cd0de8d170d7112b4ded3a2cafc41f7b88a3c59a888fb220`.
Когда 1144 покажет здоровый `78c53043`, сценарий
`.winbridge/installed-update-preflight-203/v7-smoke-and-gate.py run`
создаст контрольную задачу и один headless-запрос через 1143. При
прерывании наблюдения используется сохранённая квитанция в
`native-v7-headless-finalization-5779e34a/acceptance.json`. После успеха
вызвать тот же сценарий с `confirm` для сверки истории и новой задачи.

### 2026-11-21. Сквозное обновление с исправленной финализацией прошло

После перезапуска Debian подняты controller 1143 и 1144 из того же
`winbridge-controller-0.2.0`. Конфиг рабочего 1143 сохранён в
`.winbridge/controller-snapshot.local.json`. Конфиг 1144 восстановлен в
`.winbridge/installed-update-preflight-203/controller-1144.local.json`
и проверен через `validate`. После нового перезапуска создать его
`stateDirectory` `/tmp/wb203-update-tx8r6zif` с правами 0700 и запустить
тот же бинарник с `--config <путь> serve` для каждого контроллера.
Оба worker переподключились. Исходный тестовый `78c53043` после холодного
запуска выполнял задачи с generation `abef5ca7-95d4-4cad-9564-728628f21fcb`.

Сквозная Windows-задача `8b990634-0dea-48b7-96f8-1924683d2d1e`
однократно обновила `runtime-test` на `5779e34a`. Update ID
`efbd5709-daaa-4bc7-9f3c-0de6714580b5`, ключ
`standard-f562f591-a855-4bd3-ac2a-fc26691457d1`. Подтверждены
`committed` revision 17 и `worker_confirmed` finalization revision 1.
В трассе supervisor PID 9132 осталось 8933 мс после свежего V7 и 7423 мс
при коммите. Между отметками прошло 1510 мс, выполнено 0 операций
хеширования артефактов и прочитано 0 байт для этих операций.

Новый worker PID 14712 использует set `ce892312-8f3f-4197-a6b2-4457b588d24a`
и generation `240965ea-3d3e-43ec-ae0b-303cc8ce80ac`. На 1144 появилась
новая сессия `8078e7ef-1930-4468-b617-7ac35d6408dc`, инкарнация журнала
`596c945a-d244-42f8-b9f1-696204a0ee10` сохранилась. Запись и все 83 байта
вывода задачи `b4992763-5c87-4315-a091-e0b7f3919606` совпали до и после.
Новая задача `4ef79fb2-860b-4080-83f4-5f4007297878` завершилась с кодом 0.
Desktop PID 16888 подтвердил фоновый запуск со скрытым главным окном.
Рабочий `14a8f679` на 1143 остался подключённым.

Квитанция `.winbridge/installed-update-preflight-203/v7-gate-proved.json`,
SHA-256 `5fc782c9a3d3e48436f72223384c74ee9784fec0112bab6ae444932187e4d8d7`.
Полный ответ наблюдателя в `native-v7-headless-finalization-5779e34a/result.json`
под тем же каталогом, SHA-256 `f72b5b44146014cada3aafef339274dcd5e52244bae22e8772c6914573276c72`.
### 2026-11-21. Второе обновление из Active worker прошло

Нативная задача `4a4b06c6-5a2b-4aee-89c6-68382f4aa094` подтвердила того же
worker `5779e34a` PID 14712 под supervisor PID 9132 и закрытый тестовый Desktop.
Задача `a0fd1c46-e2ce-4d22-a4f7-c948f1bbf319` отправила один headless-запрос
из этого Active worker. Ключ `standard-46cca5fc-a2f6-4007-985a-a1387ac3915c`,
update `38be91b8-4f00-4139-bdff-51c154c996af`. Новый `67d33425` достиг
`committed` revision 17 и `worker_confirmed` finalization revision 1.
ZIP `winbridge-20261121T101144Z-67d3342-b0ce0c5a.zip` лежит в каталоге пакетов
`activation-headroom-203-20261119`. SHA-256 ZIP
`f5fe334828399483f68cb10966e908d8f4e11f2b848e99af5382dce70ed229b3`,
manifest SHA-256 `b909669e970f1d6110f6110fb38e8f6447a8260bf1b1921e130e5aefa2889281`.

Прежние worker и supervisor штатно завершились. `original_keeper_exit`
подтвердил готовность преемника, пустой Job и завершившееся чтение вывода.
Флаг `outputIncomplete` относится к ограниченному диагностическому хвосту.
Ошибки чтения не было, результаты пользовательских задач сверены отдельно.
Новые PID 15024 (worker) и 7524 (supervisor), set
`5b0d161a-7925-4759-b23a-6728df40d18e`, generation
`a7db3cc0-7e00-4abb-ba8b-4b71dc7cab7d`, session
`f522ec6d-f8c6-4e54-860a-c3f748840689`. Инкарнация `596c945a-d244-42f8-b9f1-696204a0ee10`
сохранилась. Задачи `b4992763-5c87-4315-a091-e0b7f3919606` и
`4ef79fb2-860b-4080-83f4-5f4007297878` совпали по записям и 83 байтам вывода
каждая. Новая `db34a671-b0aa-4ab6-a8d2-83c91f681e89` завершилась с кодом 0.
Desktop PID 18132 подтвердил фоновой запуск со скрытым главным окном.

Трасса `79b47110-f265-4360-a1e2-3960c0091a0e` зафиксировала 8391 мс после
V7, 1666 мс до завершения коммита и остаток 6725 мс. Между отметками ноль
операций хеширования. Ревью сверило захват Store до допуска, передачу
процессов и логи завершения прежнего Job. Дефектов, требующих изменения
кода на этом этапе, не выявлено.

Отчёт Windows в `.winbridge\updater\staging\active-followup-203-20261121\gate-report`.
На Debian доказательства в `.winbridge/installed-update-preflight-203/`.
SHA-256 `active-followup-proved.json`
`ddadea206fff76f6b67888583381f5e876abf513d154b6aa2ba0087fab6c2652`,
`native-active-followup-67d33425/result.json`
`b6de064e1f5d0ae17dc3adbb5f5227f11a912eb5e9fe5e5c3457f28c98074ef2`.
Следующий этап готовит переход рабочей установки `14a8f679`. Учесть, что
холодный запуск первой попытки использует supervisor из установленной версии.
Последовательные тестовые прогоны подтвердили более новый supervisor.

### Подготовка повтора с точным рабочим комплектом `14a8f679`

Нативная задача `02bcb564-0cb6-4711-96e9-7677ebea9a22` проверила рабочий
set `affd437f-fcc2-4e38-abe2-84352197c21b`, архив кандидата `67d33425` и
собрала Standard из точного исходного манифеста `14a8f679`. Все четыре
пересобранных EXE отличаются по SHA-256 от установленных. Сборка полезна
для проверки исходников. Для прогона на точных установленных EXE она не
подходит. Подготовка в
`.winbridge\updater\staging\working-origin-rehearsal-14a8f679`. Отчёт
`build-working-origin-rehearsal-14a8f679/result.json` под Debian
`.winbridge/installed-update-preflight-203/`, SHA-256
`b05dae29947f564f2688b838dfd871bc61d21f9f3383dbf1098ca6d2f71ecb66`.

Нативная задача `297f3781-c4c3-4fc0-b533-4abd13023d26` нашла четыре
архивных EXE с теми же SHA-256, что у рабочей установки. Они лежат под
`workspaces\snapshot-fixture\workflow-validation\retained-v7-no-rehash-baseline-203-78c53043\incident-722908de\runtime-test\update\7e779939-09ec-4961-840e-81c669478a59\candidate\payload`.
SHA-256 исходного `candidate-report.json`
`03cd99253ac05a14969e61524cfe73018e0412e767cc1cd05b6914b533ccd3f9`.
Отчёт `inspect-working-origin-archive-203-v2/result.json` там же на Debian,
SHA-256 `db7899b8ae4e7f09a0d0edc1c8c727538919b360c36224259c60759d76c30048`.

При подготовке изолированного прогона учитывать контракт
`inspect-candidate-files`: отчёт привязан к прежним путям исходников,
payload и идентификаторам файлов. Исходный путь этого отчёта сейчас
содержит манифест `b3936b65`. Нативная задача
`23702600-1d0f-4c87-ac12-3e4662d7da0d` сохранила исходный компиляторный отчёт
и подтвердила отказ при его проверке на новом пути. Затем она сверила
четыре независимые копии с архивом и рабочим комплектом по SHA-256,
получила свежие `artifact-query` для каждой копии и проверила новый отчёт
обычной `inspect-candidate-files`. Рабочий комплект, исходный компиляторный
отчёт и код проверок не менялись. Новый `exact-candidate/candidate-report.json`
под Windows staging имеет SHA-256
`584c55c9f84d4978edd8a8d26cc02929502f2936e75e29e6294d1299c7897b6a`.

Нативная задача `18af7e16-0802-4b8f-b5e0-16f1ef87f2c4` архивировала
прежний тестовый `67d33425` в
`.winbridge\updater\archives\active-67d33425-38be91b8-exact`. Две копии
SQLite сделаны через backup API и прошли `quick_check`. Закрыты только
принадлежавшие тесту worker, supervisor и скрытый Desktop. Первая попытка
остановилась до завершения процессов на сравнении CIM timestamp с точным
Windows FILETIME. Повтор сверил FILETIME через открытый handle и сохранил
прежнюю частичную квитанцию. Штатный initializer установил точный
`14a8f679` в `runtime-test`, set
`ab8a63cd-36ef-4f7d-a3c4-74c99ade785d`. Все четыре установленных файла
снова сверены с рабочим комплектом. Рабочий worker на 1143 остался в
прежнем поколении. Квитанция Windows `baseline-ready.json` лежит под
`.winbridge\updater\staging\working-origin-rehearsal-14a8f679`.
SHA-256 отчётов Debian `prepare-exact-working-origin-14a8f679/result.json`
`800a490b7750a0ee946e5b127fc9330d01732847f1e1508332e984abfc544460`,
`install-exact-working-origin-14a8f679-v2/result.json`
`eedfaf69cf0b4deda3c2dfbd41916bfd9b954d984c5a78a5eba3541f74462dad`.

### Холодный переход с точным `14a8f679` прошёл

После запуска пользователем тестовый worker подключился к 1144 в сессии
`30906b2a-fa62-4802-8d10-860586a915cc`. Наблюдатель сверил исполняемый
файл и время рождения процесса, проверил отсутствие Job и отправил одну
headless-попытку. Нативная задача `7391be24-5868-43d8-83ec-f882a728ff07`
заняла 500 секунд и прошла с кодом 0. Ключ
`standard-1ee1efda-d42a-4f6b-b0a3-461f0a233e7e`, update
`c48f25e1-62e2-49a9-a609-0a96390c6670`, итог `committed` revision 17
и `worker_confirmed` finalization revision 1.

Supervisor PID 7116 совпал по SHA-256 с исходным рабочим updater
`283b89be4990fd1cffb7e593d661f86f83274f0b690886162b618131cb210361`.
После свежего V7 оставалось 9070 мс, при коммите осталось 4449 мс.
Ревью трассы и обоих путей финализации подтвердило, что прежний supervisor
сделал 36 хеширований (450758690 байт за 3660 мс) между этими отметками.
Уже проверенные переходы с более новым supervisor не делают этих операций
в этом окне. Исходный дедлайн холодного перехода сохранился.

Worker `67d33425` PID 15212 подключился в сессии
`76351912-ed80-4755-9b42-7a284c60b473`, generation
`9217b2f5-169f-485d-9148-b881720b86ff`, set
`b6291fbc-f31f-4587-a50b-8402eec2efef`. Инкарнация
`0f4dec27-b9c0-4c24-a2e9-7e9dc289cbec` сохранилась. Запись задачи
`a458b866-a546-43d3-942c-e546b212ba21` и все 83 байта её вывода совпали
после перехода. Новая задача `d0454779-d5f9-47d6-a87d-3032b959623a`
завершилась с кодом 0. Тестовый Desktop PID 16224 показал состояние из
своего трея со скрытым главным окном. Его можно закрыть, тестовый worker
можно оставить для наблюдения. Рабочая установка осталась на `14a8f679`.

Сценарий Debian `run-exact-working-origin-14a8f679.py` под
`.winbridge/installed-update-preflight-203/`. SHA-256 сводки
`working-origin-rehearsal-proved.json`
`faa79af7d108418873273197c8a36311062c0c2447ada587cdd1baa8d00cf642`,
полного `native-working-origin-14a8f679-to-67d33425/result.json`
`9ac0f67fce3facf401f983802d054e8fd51c23dc6819fab3d756cde2f8bcf87b`.

### Рабочий экземпляр успешно обновился `14a8f679 → 67d33425`

Рабочий экземпляр на 1143 читает пакеты из
`K:\VMs\shared\WinBridge\sources`. Нативная проверка
`30d5605e-6368-4625-b40b-0eddbcbc519c` обнаружила, что целевой ZIP пока
есть только в подкаталоге тестовых пакетов. В рабочий каталог
опубликована точная копия проверенного ZIP с исходным SHA-256 и
`.ready.json`. Конфигурация установки не менялась.

Задача `64500bbb-d8aa-4409-b149-a8d83e755e97` создала рабочий **черновик**:
`.winbridge\updater\staging\working-request-14a8f679-to-67d33425\headless-request.json`,
SHA-256 `ac8dab31d404ed56d85a2dd5d010c2eb7511d5937ea990f7129028e0626696a8`,
ключ `standard-7f6b8e5f-56e7-4da9-ae14-da7ba3c6c19b`.
Сценарий сверил живой worker, установленный set, версии дерева и ZIP и
проверил, что ни этот запрос, ни другой update не активны. Файлы runtime
и поколение остались прежними. Отчёт
`preflight-working-14a8f679-to-67d33425-published/result.json` под Debian
`.winbridge/installed-update-preflight-203`, SHA-256
`c48c1d1882b3ab0a116d7b5fdcadf17fb0762197312fe5b78792eb333d55ebf5`.
Пользователь разрешил этот переход и дальнейшие рабочие обновления по
необходимости. Перед отправкой
`dispatch-working-14a8f679-to-67d33425.ps1` из того же Debian preflight
сверил состояние Desktop, установленный set, поколение и активные работы.
Задача `f19a0aa7-4f15-440e-8eac-1bbcc464bda2` получила принятие запроса и
завершилась, освободив свой слот для drain. Наблюдение
`37e6c25a-f741-4538-8fd9-ad5907ab4952` установило update ID
`15ee4c4f-d238-4c5b-8c7a-e19df78dc6e2` и переход к сборке.

Наблюдение `d7366397-27a3-4473-9cad-acf48323fb5e` подтвердило
`committed` root revision 17, `worker_confirmed` finalization revision 1
и отсутствие активного update. Рабочий PID 4744, set
`d20ca718-4913-45ba-936d-7753c50155e8`, generation
`b1d19f16-3d91-4b2f-9f11-eb86612fbbca`, session
`6a7860f6-6c47-4ee4-aff5-b076eaab2cff` на 1143. Инкарнация
`f4dd095a-91e8-4572-ae9c-3abd3aca307e` сохранена. Запись задачи
`4bb90ed9-bd8c-44db-875f-c63f9c64a334` и 83 байта её вывода совпали.
Новая задача `8d2ebace-a36c-431e-9e48-2aaa92a30b9e` прошла с кодом 0.
Наблюдение `4691b38e-a182-488b-9e6e-d2f03bc15198` подтвердило запуск
рабочего Desktop PID 18676 в трее со скрытым главным окном.

Тот же рабочий supervisor `14a8f679` PID 17256 зафиксировал 9004 мс после
V7 и 5008 мс на коммите. Между отметками он сделал 36 хеширований
(450753300 байт за 3130 мс). Отправка началась в 11:09:40 UTC,
связь нового worker наблюдалась с 11:18:35, готовность принимать работу
с 11:19:24. Прерывание связи с 1143 заняло около четырёх минут.

Файлы Debian под `.winbridge/installed-update-preflight-203/`.
SHA-256 `working-14a8f679-to-67d33425-proved.json`
`176b5b4f32665ca93e7e4094fe022741e3989d5279884d4a47c0ddad5f919077`.
В первой квитанции чтение произошло до запуска трея. SHA-256 последующего
`working-14a8f679-to-67d33425-tray-readback/result.json`
`7b63d5608c55b5d3298edc1b7af0400cdc2e697dc81f1becede1e9e4a037243b`.

### Диагностика сбоя после остановки прежнего worker

Ревью обнаружило, что ошибка от исходного supervisor после начала остановки
могла остаться только в логе. `c43cac08` публикует предупреждение для
текущей попытки с проверкой scope и записи исходного supervisor в одном
SQLite snapshot. Desktop при offline предлагает команду updater с точным
update ID. Публикация не меняет фазу обновления и не снимает блокировку
Desktop. Если запуск Desktop заблокирован, порядок ручной диагностики
описан в [руководстве](../../guides/installed-updates.md#диагностика-при-остановленном-worker).

Debian updater unit 610 passed, 5 ignored. Проверка updater под Windows
MSVC, TypeScript и сборка UI прошли. Пакет с UI
`WinBridge/sources/updater-interrupted-notice-203-20261121/winbridge-20261121T111734Z-c43cac0-0784b0b9.zip`,
SHA-256 `821d0993f65f35c7cd127378c4d586c612c147fed3419a57b78bc4de2949ed25`,
manifest `2a8621477a1a33af28013c8b55a62d91fc33c3aba75453cc1d1c67e8ae771d1e`.
Windows `updater-dev` для этого пакета завершился. Task
`5b085062-46b3-4935-80b1-6221b7a57a6f`, run `20261121-144124-6eac6b29`.
750 тестов прошли, 42 ignored, в том числе регрессия
`interrupted_coordinator_projects_only_its_current_cutover_attempt`.
SHA-256 `WinBridge/updater-dev/20261121-144124-6eac6b29/result/report.json`
`69cb7d62de5dd1fd524e863da12f1ffd49da5a12044158060a66621940ef9e92`.

Нативная задача `3cfd6172-c26e-4461-989a-e51fc90686ae` выполнила изолированную
попытку `f53c02f0-18e7-4b42-b343-79688e7867b4` из Active `67d33425`.
Ключ `standard-63455579-bfd0-4597-b363-7f22101296d3`. Active собирает
исходный supervisor из целевого пакета `c43cac08` ещё до cutover.
Поэтому отказ проверен на этой же попытке. После quiesce и
подтверждённого отключения прежнего worker сценарий
`interrupt-live-updater-test.py` остановил только controller 1144.
Новый тестовый worker PID 4724 дошёл до `connecting-controller`.
Исходный supervisor `c43cac08` сообщил `indeterminate`, причина
`Private activation read expired; no replay`. Сценарий рабочего worker
`f711358a-a201-4512-a6cc-0fb557ff0a63` прочитал офлайн-журнал и тот же
ключ в предупреждении. Root остался `awaiting_controller`, revision 16.
Предыдущая успешная квитанция осталась в `previousOutcome`. Предупреждение
`runtime-test\update-state\desktop-early-attempt.json` имеет SHA-256
`4dd199d0b88632f9bbf0e3f27d4712189619ad5dc8229a8e515df11b807fe7c6`.
После проверки controller 1144 восстановлен тем же бинарником и конфигом,
PID 22424. Тестовый worker остался offline. Сохранить `runtime-test`
как доказательство прерванной операции до архивирования обоих журналов.
Рабочий 1143 выполняет задачи.

Debian preflight `interrupted-active-controller-fault-203-readback/result.json`,
SHA-256 `499c8f389d3dcfce3d5a8467623cb128aa6b717af508bf9f899c8403bd84fda2`.
`native-install-interrupted-notice-c43cac08/result.json` фиксирует ожидаемое
завершение сценария через ветку ошибки. SHA-256
`912e98ab103c460158f80b88c7e7d2d3336d6265181d3587826de4941d45324f`.

В `50e8407d` существующая нативная offline-фикстура WebView проверяет
команду чтения журнала с точным ID и видимость ключа запроса. После
ревью независимый Python verifier требует новую квитанцию от архивов,
в которых есть этот шаг. Для проверки использовать `--companion-only`
с пакетом
`WinBridge/sources/updater-offline-webview-203-20261121/winbridge-20261121T145037Z-50e8407-97a5763a.zip`,
SHA-256 `7bdfb970820ef3f629d8724f23443b098a96f98476473ec4f1f45526d9fdf49d`.
Нативная задача `4981d26c-22fe-4ee1-9496-f71933676b8a` собрала все пять
групп и остановилась на `settings-ready-for-undo`. Отчёт в
`WinBridge/workflow-validation/20261121-100942-b0ef732f`. Тестовые процессы
завершились, ошибок очистки нет. Отдельная задача
`063dbe6e-7944-4bf4-bacb-7c11537ebe5e` запустила тот же Desktop с офлайн
фикстурой, показала точную команду чтения журнала и сохранила отчёт с
`interruptedAttemptJournalCommandRendered: true`, SHA-256
`21b17a0fc9d3b6a4d218b34dc2020d2c907d7a030135aaa57397588ab8ce6e72`.
Сценарий в целом завершился ошибкой `Native UI button unavailable:
companion-quit`. Его исходный отчёт прочитан задачей
`8163c825-675b-47a6-a350-f9fa7bb3af06`.

Причина обоих отказов: Desktop без доступного журнала подготовки возвращал
ошибку Tauri о незарегистрированном состоянии, а WebView сохранял начальную
блокировку редактирования и закрытия. `desktop_prepare_status` возвращает
пустое наблюдение до включения локального обработчика Save/Exit. Обработчик
регистрирует свой журнал в Tauri до приёма первого запроса. Если он включён,
ошибки чтения активной попытки передаются в WebView. Команды подтверждения
Save и отказа по-прежнему требуют живой журнал и исходный ключ. Следующая
Windows-проверка должна подтвердить и настройки, и чистый выход после
сценария офлайн-предупреждения.

Повторный `--companion-only` для `73751fff` прошёл. Task
`198b125c-318e-4df4-8821-57589e6d6b9e`, run `20261121-102439-4a8321d9`,
SHA-256 `report.json`
`e313e880586f58d732249c3556146f07a31468c428cd1c927e88f46792d2f111`.
Все пять групп сборки и тестов завершились с `exitCode: 0`.
`companion-initial.json` подтвердил редактирование настроек и возврат
исходных байтов, а `companion-updater-offline.json` подтвердил точную
команду чтения журнала в WebView без worker. SHA-256 офлайн-квитанции
`ee6ca283766a6e476ad7bbe97470b7deb85f980fad72551b7c164b70fa5f834d`.
Все тестовые Desktop завершились, `cleanupErrors` пуст. Верификатор
на Debian проверил опубликованные хеши и фактические наблюдения.

При действующей блокировке Desktop исходный supervisor может показать
отдельный значок прерванного обновления. Значок работает при opt-in
`notifyDesktopInTray` и только после записи коррелированного предупреждения.
Устанавливается на отдельном потоке с обычными правами Windows-сессии.
После нажатия открывает текст с ID и командой чтения журнала, после закрытия
или смены сохранённого результата снимается. Блокировка запуска Desktop,
права на обновление и сохранённый журнал не затрагиваются.
Изолированный нативный тест `interrupted_update_icon_accepts_mouse_and_keyboard_callbacks`
требует Explorer и запускается явно с `--ignored --exact`. Он проверяет
добавление значка и обработку обоих событий Windows. Тест прошёл на
`ad9fac5a`, Windows task `6e50fb8b-9316-4474-8d31-972411b151b8`.
Explorer принял значок, callback мыши и клавиатуры дошёл до очереди UI.
Квитанция `check-interrupted-tray-native-203/result.json` под Debian preflight,
SHA-256 `28d4236c689bc0695a0db08cf1beb67f732c045427f98e9270029387e64942c7`.
MSVC Clippy и локальный `updater-dev` (725 passed) прошли. Стандартный
Windows `updater-dev` взял тот же ZIP
`winbridge-20261121T153048Z-ad9fac5-54b61d5b.zip`, SHA-256
`49a44ac5c185187842209a58a21b578b28fad99932c00f5a7b2767ec3063fc9d`.
Run `20261121-153235-0fc2e33d`, task `e885630c-e723-4875-a27f-872133695d69`.
Прошли все 15 групп, 750 тестов passed, 43 ignored. Сводный `report.json`
SHA-256 `09a4208b93a838b1bc82751d271b5485289bf076864e69e32b73167a69ea67a1`.
Отдельный тест Explorer выше запускает один из этих ignored тестов явно.

Сценарий `stage-tray-rehearsal-origin-203-v2.ps1` через native task
`5b9e94fb-d5f3-400c-9d27-2c8a36900a72` создал обе резервные копии SQLite с
`quick_check`, завершил исходный тестовый supervisor PID 18228, дождался
выхода его `conhost` PID 19776 и архивировал целиком прежний `runtime-test`
в `.winbridge\updater\archives\interrupted-notice-f53c02f0-203`. В архиве
`preserved.json` с SHA-256 обеих баз и предупреждения. Исходная внешняя worker
state осталась под `working-origin-rehearsal-14a8f679\exact-state`.
Квитанция Debian `stage-tray-rehearsal-origin-203-v2/result.json`, SHA-256
`ba853874f0c63f710489b1119284332cbc917c1e15a2b54362119d471e6fab9f`.

В постоянный `runtime-test` штатно установлен точный рабочий комплект
`67d33425` из кандидата `15ee4c4f-d238-4c5b-8c7a-e19df78dc6e2` и новый
тестовый журнал. Set `9e26ea6f-0911-4544-a5e0-7d9ba002ad06`, каталог
`.winbridge\updater\staging\interrupted-tray-rehearsal-203-ad9fac5a`.
Пользователь холодно запустил этот worker из независимой консоли.
Подключение к 1144 подтверждено, generation
`1de0d2c3-a8e9-4fa4-9a84-e1a1b6001f5b`, тестовая задача
`1be43ada-1fc7-48e9-97bf-bfe0bf32fcbb` завершилась с exit 0.
Рабочий worker `67d33425` на 1143 остаётся доступен.

Полный профиль `ad9fac5a` прошёл. Task `727c00d2-a6b1-46da-9d2a-b3de054f0fd0`,
run `20261121-162826-cd420e58`, 36 команд, 836 тестов passed, 44 ignored.
Проверены все четыре EXE. SHA-256 `report.json`
`cbe0d3a0bfaaf88b1949dcc9d026cfc9adfd507db0cace69b4f6173a3cfff962`.
На K: измерено 26,23 ГиБ до и 24,47 ГиБ после.

После сверки профиля `follow-tray-full-then-cold-203.py` запустил один
`run-tray-cold-rehearsal-203.py`. Сценарий сверил прежнюю задачу и cold worker
без внешнего Job. Принята задача `6b0cf779-3ecb-452d-b806-8407ba2c8726`,
ключ `standard-45515ad7-de4f-4e1f-8f09-1caa2a8e7d0d`, update ID
`a03738c1-a093-4cf3-963d-fd128309ce6c`. Переход `67d33425 → ad9fac5a`
завершён с `committed` rev17 и `worker_confirmed` finalization rev1.
Новый set `8cc21141-69c3-4507-8301-8ac9dc8e2b86`, generation
`9dda2e46-d75f-432b-b37a-4bbe6961b708`, инкарнация
`01161f8f-53b7-448f-a7c3-fc17dcb4019c` сохранена. Desktop PID 12964
подтвердил `native.background.tray` и `mainVisible: false`.
`run-tray-cold-rehearsal-203/result.json` под Debian preflight имеет SHA-256
`efbde281d5bd9cd1b6de58e62af1bdb9a3af8eb22fef0405b4e15dfe5bb6a10d`.
Независимая проверка `interrupted-tray-cold-proved-203.json` подтвердила все
83 байта первой задачи `1be43ada-1fc7-48e9-97bf-bfe0bf32fcbb` и выход с
кодом 0 новой задачи `a6ca05fb-97d4-4d16-980c-0b2b5c0fdb12`.

Для следующей Active попытки подготовлен `b785a80b`. Значок показывает
абсолютную команду PowerShell с обычным путём локального диска и кавычками
для пробелов и апострофов.
Строгий MSVC Clippy прошёл. Архив в `WinBridge/sources/activation-headroom-203-20261119`
`winbridge-20261121T163817Z-b785a80-010e70f4.zip`, SHA-256
`bdfdbc8ccb40d10c418ea5d651f8aba508f948125b8b2bd303e89d8c24c135e4`,
manifest `91518547c21b70d67e2a7e481b389547b0e5dba4d27aeed3f54085b69474617b`.
Active строит исходный supervisor из кандидата. После холодного перехода
и полного профиля для `b785a80b` запустить `run-tray-fault-gate-203.py
<каталог full run> <текущий PID тестового controller 1144>` под Debian
preflight. Сценарий прерывает только 1144 после наблюдения cutover,
сверяет `interrupted_update_tray_ready` с исходным update ID, PID и
офлайн-журналом, проверяет отсутствие видимого окна и восстанавливает 1144.
Полный профиль `b785a80b` прошёл в задаче
`bf570108-bad3-4508-835a-749a26d724a4`.
Run `20261121-165538-9f3a38a6`, 36 команд, 837 тестов passed, 44 ignored.
Нативный тест `journal_command_uses_a_quoted_local_path_independent_of_working_directory`
прошёл. SHA-256 `report.json`
`3c311dda7e97d44d6b87bdb802d576c7b882526cc0cc8352a297d3f4c5d610c6`.
На K: измерено 23,01 ГиБ до и 22,59 ГиБ после.
Нативный preflight `80b3ade5-faf9-42df-a727-7fe659bd079d` сверил тестовый
keeper PID 13888 и worker PID 20476 и завершил только тестовый скрытый
Desktop. Тот же runner принял контролируемую попытку
`4066e159-50b8-489c-991c-6988d6665985`, ключ
`standard-7b2e49a9-3efd-40ff-a2cf-b0e31276c746`. До отключения 1144 сверить
фазу исходного update и фактический выход worker. Наблюдатель
`follow-cold-then-tray-fault-203.py` выполняет это для принятого task.
При потере сессии проверить `run-tray-active-fault-203/acceptance.json` и
`interrupted-tray-fault-injection-203.json` в Debian preflight.

Отказ и значок подтверждены на `b785a80b`. Для update
`bfe1b00f-4b38-4da1-bbca-8c06790e0ca7` после `quiesced` и фактического
отключения прежнего тестового worker остановлен только controller 1144.
Исходный supervisor PID 17620 зарегистрировал
`interrupted_update_tray_ready`, attempt `ddc6b214-1b58-4090-b0c1-a1ab32ecc7a7`.
Windows Shell принял значок, окно класса `Static` осталось скрытым. Видимых окон
supervisor при проверке было 0. Исходный исход в журнале `awaiting_controller`
rev16, причина `Private activation read expired; no replay`. Квитанция
предыдущего успеха оставалась в `previousOutcome`.
SHA-256 предупреждения
`62e525cc5fa504aee0ee4cfece78bfeb17a03747caa81d16c67b286a0bbcd324`.
Независимая задача `06ec2554-77d9-4fd6-ba27-11db8e8d58ef` сверила ID,
процесс и ключ с офлайн-журналом. SHA-256 `read-live-interrupted-tray-203/result.json`
`0b4e1a6f58fdc7de9d847caa5eca76f814633460e6bc22aa26078f93fc026741`.
Сценарий обрыва завершился ожидаемым exit 1, внешний тест с чтением
квитанции завершился exit 0. Controller 1144 восстановлен тем же бинарником
и конфигом, PID 30624. Рабочий 1143 обслуживал проверки.

Тестовая задача `a828a82a-2969-4364-a4ba-a226bea124ff` сохранила consistent
backup обеих баз, завершила supervisor PID 17620 и дождалась выхода его
`conhost` PID 10496. Прерванный `runtime-test` с guard и логами сохранён в
`.winbridge\updater\archives\interrupted-tray-bfe1b00f-203`. Внешняя worker
state оставлена в прежнем локальном каталоге. Задача
`c7c8be6a-b593-4134-8ebf-5acffd516901` убрала воспроизводимый `test-build-cache`
прежнего неудачного companion `20261121-100942-b0ef732f`, сохранив его
отчёт и отдельный нативный runtime. На K: стало 27,85 ГиБ свободно,
прибавилось 6,42 ГиБ.

Рабочая копия архива `b785a80b` с тем же SHA-256 опубликована в корне
`WinBridge/sources`. Сохранено состояние исторической рабочей задачи и её
83 байта до обновления в `working-before-b785a80b-history-203.json`.
Preflight `30a57c96-e186-4aa1-aef5-2f627219275a` проверил отсутствие рабочего
Desktop и сохранил черновик в `.winbridge\updater\staging\working-67d33425-to-b785a80b-203`.
SHA-256 запроса `1afc42c427f444f5a4c8e67f94dc9636f7d2421108eea41ec21f3bee95ded782`.
Task `c6bbbbbd-269f-47ba-86cd-e6715823e81d` отправил один рабочий переход
`67d33425 → b785a80b` в режиме `headless`. Запрос принят с ключом
`standard-f795714c-9a6d-4672-967b-11d8fe73d893`, исходный worker PID 4744.
Для проверки запущен локальный наблюдатель `watch-working-b785a80b-203.py`.
Сценарии и квитанции лежат под `.winbridge/installed-update-preflight-203`.

#### Рабочая попытка `67d33425 → 796e09c2`

Предыдущая попытка `67d33425 → b785a80b` остановилась в `indeterminate`
с `Bootstrap Store busy`.
Нативный readback `891b86bc-2090-4751-8fe7-3dd6968270c5` прочитал
`attempt-result.json` с 368 мс до отказа. `elapsedMs` у последующего
`update-status` измеряет возраст попытки. Есть только `request.json`,
`origin.json`, `attempt-result.json`. Helper, root update и cutover не начались.
Задача `534bcf93-bc66-4ce1-ad4d-02231af234ab` вызвала штатный
`update-abort` того же ключа. Подтверждены `aborted`, отсутствие активного
root и прежняя generation `b1d19f16-3d91-4b2f-9f11-eb86612fbbca` на 1143.
Рабочая версия остаётся `67d33425`. Переключение `b785a80b` не состоялось.
Локальный наблюдатель завершён. Контроллеры 1143 и 1144 слушают. Тестовый
`runtime-test` архивирован.

Это повтор известной ошибки при отправке апдейта из задачи обновляемого
worker. Первичный захват Active session в blocking pool теперь ждёт Store
до 2 секунд. Прежние 250 мс остаются для более поздней подготовки.
Сроки startup/IPC и проверки исходного владельца в callbacks сохранены.
Новая регрессия удерживает реальный mutex Store 500 мс, затем проверяет
владение той же Active-сессии. Точный держатель Store во время рабочего
отказа не наблюдался. Прежнее успешное повторение через другой worker
описано в начальном разделе handoff.

Для доставки исправления нужно отдельно проверить новый пакет на Windows.
Установленный `67d33425` выполняет первичный захват по прежнему бюджету.
Коммит `796e09c2`, семь целевых тестов и строгий MSVC Clippy прошли.
Пакет `WinBridge/sources/updater-store-capture-203-20261121/winbridge-20261121T174610Z-796e09c-ce8dcb4b.zip`,
SHA-256 `7cfcacf1253c3a27d00fb9db6f1809cf983a5b0b25067115f4f2dc00081f8d90`,
manifest `73af720e7b5225f7ccd0205d5a60851fe0fe7c50319ac392c11dedcafec577f3`.
Полный профиль Windows `082aef1b-03a0-4f24-b0ff-07e8ce851c58` прошёл.
Run `20261121-174626-fbed3e39`, 36 команд, 838 тестов passed, 44 ignored.
Нативная регрессия Store на 500 мс прошла. SHA-256 `report.json`
`596ca737a584da12809c919361af9ae43433ecfa769451787d9f72856f460cf5`.
После сверки отчёта `follow-store-fix-full-then-preflight-203.py` опубликовал
архив в корне `WinBridge/sources`. Preflight
`5740e130-e6d6-47ef-94c7-8a308f8d1b43` подготовил один запрос с ключом
`standard-fc83b107-0db3-4bad-a898-07f088b532a4` и SHA-256
`654d0f998feeee1d73688f82107f17b3f8b76608b45e71d18fe63c20b8184583`.
Подтверждён `save_and_exit` для рабочего Desktop PID 12292. Оставить его
и рабочий worker работающими до начала штатного Save/Exit.

Для первой доставки исправления пользователю передана команда из обычной
Windows PowerShell, вне очереди обновляемого worker:

```powershell
& 'K:\_proj-26\winbridge\runtime\winbridge-worker.exe' --config 'K:\_proj-26\winbridge\runtime\winbridge-worker.local.json' update 'K:\_proj-26\winbridge\.winbridge\updater\staging\working-67d33425-to-796e09c2-203\request.json'
```

Результат preflight в `stage-working-796e09c2-203/result.json`. После
подтверждения пользователя запустить `watch-working-796e09c2-203.py` из
Debian preflight. При неизвестном результате наблюдать тот же ключ.
В 18:07 UTC задача `08cb72c0-ac32-428a-942e-77c44db316c3` прочитала
`update-status` по подготовленному ключу. На тот момент `operation: null`,
рабочий `67d33425` подключён с исходным поколением. После подтверждения
принятия обновления наблюдатель можно возобновить с сохранённых квитанций.
Он сверяет исходный PowerShell-сценарий, продолжает уже принятую проверку
и использует тот же ID контрольной задачи. Если есть запрос без квитанции
принятия, требуется сверка с журналом задач. Локальная проверка с подменённым
транспортом подтвердила возобновление, однократную отправку контрольной
задачи и сверку прежнего результата.
Проверить стабильные пути, новое поколение, прежние 83 байта вывода и
фоновый Desktop. Затем отдельно подтвердить следующий self-submit из
исправленного рабочего worker. Сохранить старый aborted ключ как историю.
Повторное чтение `28027268-2fb2-474f-bcd7-e87b402e0d1a` подтвердило
`operation: null` и то же рабочее поколение. Сценарии диагностики раннего
отказа и обрыва после остановки описаны в
[руководстве оператора](../../guides/installed-updates.md#первые-действия-при-сбое).

Запрос принят из независимой PowerShell. Ключ тот же, update ID
`02ff3f32-f5db-4eeb-ad5f-d7d1c55b8495`. `admitting` в консоли был
подтверждением принятия. Позже попытка остановилась в `indeterminate`,
root `candidate_verified` rev10, до замены рабочего runtime. Наблюдение
`2d80d13f-7364-46f9-b948-c2e0e9edeba9` подтвердило `saved`, затем
`exit_issued` за 3582 мс до дедлайна и `exit_uncertain` после него.
Исходный Desktop PID 12292 с той же меткой создания продолжал работать.
Получение Exit самим Desktop не подтверждено. На момент проверки на 1143
работал исходный `67d33425`, а исходники `796e09c2` уже были применены.
Квитанции `read-working-796-save-exit-stop-203/result.json` и наблюдения
по тому же ключу лежат в `.winbridge/installed-update-preflight-203`.
Локальный наблюдатель остановлен. Перед новой попыткой сверить состояние
этой операции, поддерживаемое завершение до cutover и точный исходный
baseline `src`. Повторять `update` с прежним ключом нельзя.

При режиме без ручных команд на Windows выполнено отдельное улучшение
планировщика для обычного запуска worker. [Изменение и список улучшений](../../analysis/updater-idle-cadence-203-2026-11-18.md#обычный-запуск-worker--2026-11-21).

### Каталоги подготовки и архивов на Windows

Новые сценарии подготовки используют `.winbridge\updater\staging`, новые
архивы установки и ручного восстановления используют `.winbridge\updater\archives`.
`prepare-windows-updater-source.ps1 -Publish` и legacy-режим
`initialize-windows-updater.ps1` выбирают путь архива там по умолчанию.
Исторические `legacy-archive-first-7847418`, `legacy-src-first-7847418` и
`recovery-20261120-2dd912f7` в корне относятся к прежним операциям.
Рабочая и тестовые конфигурации в нативной задаче
`aa136c88-b543-40ec-914e-713b7fb89d72` на них не ссылались. Прежняя рабочая
история хранится в `recovery-20261120-2dd912f7`.

Нативная задача `bfaf29b6-da10-410d-a4ce-baf64bd70dac` опубликовала тестовый
`src` с архивом в новом подкаталоге и проверила, что неверный исходный хеш
оставляет исходники целыми. Изолированная установка `48c834c → 78474180`
подтвердила тот же каталог для архива runtime, чтение прежней задачи и
83 байт вывода, новую успешную задачу и отсутствие записи при `-PlanOnly`.
Список элементов в корне рабочей установки совпал до и после прогона.
Отчёт `.winbridge/installed-update-preflight-203/test-updater-path-layout-203/result.json`,
SHA-256 `9d842fb497171cdf844472b391aa3fbc69199f8638255347cbe5ace531972f97`.

Для подготовки исходников теперь достаточно `-InstallationRoot`.
`prepare-windows-updater-source.ps1` выделяет отдельный
`.winbridge\updater\staging\bootstrap-source-<id>` на каждую попытку и
возвращает `stageDirectory` в квитанции. `-Publish` получает этот путь
через `-StageDirectory`. Нативная задача
`e56646bc-835f-464f-b6cf-278d5d7885f3` подтвердила два разных каталога,
отказ для неверного SHA-256 ZIP без записи в тестовую установку, публикацию
с сохранением прежнего дерева в `archives` и неизменный список элементов
в корне рабочей установки. Отчёт
`.winbridge/installed-update-preflight-203/test-updater-managed-staging-203/result.json`,
SHA-256 `28d6f17c013e66e93d501a418a1bb52477b464c688225fb2e987a2238fd2fbb9`.

Трасса `bd23563d-cd8d-4330-93a1-53800385660a` показала 11060 мс до
дедлайна перед отправкой Save и 1258 мс при ответе `waiting_frontend`.
Проверки worker при reservation и авторизации Desktop повторно читали
весь установленный комплект. В этих точках и при чтении существующей GUI
сессии теперь сверяются имена и идентификаторы файлов по исходным Windows
дескрипторам, на которых запись и удаление запрещены. Манифест, конфиги,
идентичность процесса, SQL-авторизация и конечный дедлайн проверяются
по-прежнему. Полное хеширование выполняется при получении дескрипторов.
Добавлены `remainingAfterReservationMs` и `remainingAfterIssueMs`.
Для `7575f52e` полный профиль Windows через 1143 прошёл 802 теста,
43 ignored, 35 команд. Задача `b40d6db4-a282-45d7-b354-55e8452efeb8`.
В числе прошедших проверка
`held_image_revalidation_checks_the_original_windows_file_ids`.
Отчёт `WinBridge/updater-dev/20261120-222559-0136752f/result/report.json`,
SHA-256 `fd6dfe9bb0c21a619863ce4f482ac0eb51596de36bfd4ea4be3e6418fc0f7d60`.
Место на K: снизилось с 9,48 до 9,14 ГиБ. Нативный профиль собрал
проверяемый комплект. Сквозной Save/Exit с новым worker и сравнение
оставшегося времени по стадиям ещё предстоят.

После первого headless перехода на `b3936b65` использовать для следующего
перехода проверенный `7575f52e`. Он включает исправления Store и
bootstrap из `14cb73d9` и изменение Save/Exit. Архив с UI в каталоге
`WinBridge/sources/activation-headroom-203-20261119/`:
`winbridge-20261120T222536Z-7575f52-16bd00bf.zip`,
SHA-256 `ad31c84175c5b7b4d52d06574c573a7f73a57de7fc7b1cbcec0a780b275a235f`,
manifest SHA-256 `676e453d7638c398f7e0aece05ca9304e7d3b2a1dc965f54455bdb376f582c37`.

Предыдущий комплект `14cb73d9` включает повторы Store перед root admission
после сборки helper и исправление первоначальной проверки конфига.
Архив для следующего теста в том же каталоге пакетов:
`winbridge-20261120T215302Z-14cb73d-ccc500b9.zip`,
SHA-256 `8e7b362d0304a66f75221bd45e33a97410c38b98329d7a7d26475946dba5b56f`,
manifest SHA-256 `f898a015d30dc6640786b6d3c3c1d04869cd2ee3d3c4422b9df1e77d7ee4e3a0`.
Debian `updater-dev` прошёл 693 теста, 8 ignored, 13 команд.
Отчёт `.winbridge/updater-dev/local-postbuild-recovery-14cb73d9/report.json`.
Следующий переход использует более свежий проверенный пакет выше.

### Проверка и запуск восстановления рабочей установки

Репетиция `44b2de31-e8ba-496d-bd73-67a86f371538` повторно сверила четыре EXE
тестового `14a8f679` с исходным `candidate-report.json`, проверила рабочий
конфиг и подготовила отдельную копию исходников. Проверенный установщик
запустил локальный экземпляр без controller с пустым журналом. Он выполнил
`fixture-success` с кодом 0. Архивный маркер и рабочий `8188b25e` сохранены.
Нативная проверка сценария восстановления без `-Apply`
`788e1e72-1275-4d18-922e-cf9185d9f6f8` подтвердила исходные файлы и два
рабочих PID 16864/2504. Файл на Windows
`K:\_proj-26\winbridge\.winbridge\working-recovery-203-14a8f679\recover-working-203.ps1`,
SHA-256 `cf18ad6c6b5cc67a16ca684cf3f9b3e8d44f9f6ba720c1dbf177218b53e4c388`.
План `0f9eb76eff37867c9bd7f07ddc969d4f8a9b85c5324f8bdaa6c6730850fd1860`,
worker birth `134396616887198648`, архив `K:\_proj-26\winbridge\recovery-20261120-2dd912f7`.
Квитанции в `.winbridge/installed-update-preflight-203/working-recovery-{rehearsal,preflight}/`.
Повторная проверка `05f3dffa-8bf3-4036-b5b1-d7d7e946cf0f` подтвердила
тот же SHA-256 плана, исходные PID, прежнее время запуска worker и
11,6 ГиБ свободного места на K:. Квитанция в
`.winbridge/installed-update-preflight-203/working-recovery-revalidate/`.

Предстартовая проверка `90b25ca9-0802-4622-8e77-5eefd4c8778d` повторно
подтвердила план, исходные процессы и 11,0 ГиБ свободного места. Запуск через
тестовый worker создаст весь дочерний процесс внутри управляемого Job,
что не соответствует требованию холодного старта апдейтера.

Первый запуск из Win+R длинной командой остановился на сравнении
переданных SHA-256 плана и времени создания worker, до создания архива.
Проверка worker и повторный preflight подтвердили прежние значения.
Заменена передача двух длинных аргументов на короткий launcher, который
хранит те же проверенные значения и отказывает внутри Windows Job.
Задача `faf5bfaa-c5d0-4de3-ac18-569fd6132590` сверила его SHA-256
`79e5284b4430f2c6784d67e7868857b8de3239e4a88fa0b5739cd60ad89d2a56`
и выполнила read-only путь на Windows. Короткий launcher остановил
исходный worker, сохранил `runtime` и `src`, затем bootstrap отказал
при чтении обязательного каталога `runtime\project`. Каталог проекта
`fixture` был перемещён как часть runtime, а проверка конфигурации
ожидала его на прежнем месте. Задача `23decd86-d9c1-44b9-b90b-158ce82011a4`
подтвердила оба архивных журнала и исходные хеши backup, guard и конфигов.
Отказ воспроизведён на исходном и записанном конфиге с одинаковыми байтами.

Bootstrap теперь проверяет шаблон до записи runtime и копирует проверенные
байты без сериализации. Задача `67e463dc-fe8b-47bc-9030-204967463e0b`
подтвердила отказ без записи при отсутствующем проекте и собрала свежий
комплект на рабочем пути. Сценарий перенёс частичную установку в
`partial-runtime-missing-project` рядом с исходным архивом, проверил
копию проекта (один файл, 326 байт), вернул исходные три конфига и
подтвердил пустое состояние перед стартом. Set ID
`affd437f-fcc2-4e38-abe2-84352197c21b`. Квитанция в
`.winbridge/installed-update-preflight-203/working-recovery-resume-install-v2/`.
Проверенные скрипты в `WinBridge/sources/update-preflight-203-20261120/resume-missing-project-v2/`.

Текущая команда запуска из Win+R, если worker ещё не запущен:

```text
conhost.exe cmd.exe /d /k K:\_proj-26\winbridge\runtime\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime\winbridge-worker.local.json serve
```

После того как оператор увидит `WinBridge worker ready`, оставить обе
консоли worker открытыми, дождаться рабочего подключения к 1143 и выполнить
на Debian из корня репозитория:

```sh
python3 .winbridge/installed-update-preflight-203/confirm-working-recovery.py
```

Сценарий требует новый journal incarnation, связанный с проверенным
`14a8f679`. Независимый запрос через 1144 сверяет архив обоих журналов,
хеши backup, guard и трёх конфигов, комплект и штатный путь нового процесса.
Windows-проверка подтверждает, что процесс находится вне Job. Затем Debian
проверяет пустую историю через 1143 и отправляет одну `fixture-success`.
Квитанции хранятся в `working-recovery-final-{archive,smoke}/` под тем же
локальным `.winbridge/installed-update-preflight-203/`. При потере
наблюдения скрипт читает сохранённую квитанцию приёма и результат именно
этой задачи.

Сверены отказ Debian на текущем старом worker и отказ Windows при
отсутствующем архиве. Нативная задача `ea90479c-b545-43bd-938d-c8fe0814e5c0`
также проверила чтение принадлежности управляемого процесса к Job.
Исходники проверки продублированы в
`WinBridge/sources/update-preflight-203-20261120/confirm-working-recovery.{py,ps1}`.
SHA-256 Python `02b2fcb4c3cce7386ea5ecebe2863e5be1abcb8622ed16bd7c7d3e0624c228c4`,
PowerShell `83fba2d34985488d37a8850ce80a6295a22afd7adf397d09e1dd75b3b16a3809`.

Запуск из Win+R и оба этапа подтверждены. На 1143 worker PID 13164
вне Job, generation `e30fd6c8-cee1-42e9-a929-b24ab37b46ca`, session
`78a39529-5363-4ea3-8760-efcf911b1f72`, новый journal incarnation
`f4dd095a-91e8-4572-ae9c-3abd3aca307e`. Задача
`f4836858-c344-4f6f-accc-38b8bf5771b5` на 1144 сверила оба архива,
настройки и резервную копию. Пустая история подтверждена до
`fixture-success` `4bb90ed9-bd8c-44db-875f-c63f9c64a334`, exit 0.

До архивации локальный отчёт Windows получен в `15:41 UTC`. Журнал вернул
`awaiting_controller` (revision 16), Desktop-проекция — `in_progress`,
сборка завершилась с кодом 0 и пустым деревом компилятора. Исходный
supervisor PID 16864 и его новый worker PID 2504 тогда были живы. В хвосте лога
повторяются завершённые `lifetime_observation` по 5,8–6,7 с, включая
`same_command_fact_reconciled`, после исчерпания исходного срока входа.
Это указывает на разрыв между наблюдением и продолжением активации. Отчёт
`working-update-diagnostic-20261120T154114844Z.json`, SHA-256
`6fb455e050dcb8c3b5fac97beb9fa904b573e58c1e26166cbfba841f93d9f8ca`.

Второй отчёт `working-update-lifetime-20261120T155833094Z.json`, SHA-256
`a15e9669bdcb9617bdc269a6fc33bad86664ab270815dd9376f43dd56f965b48`,
зафиксировал успешную запись `lifetime_fact_confirmed` за 12 670 мс с
остатком 103 510 мс исходного окна. Последний принятый ответ v26 занял
65 108 байт из 65 536 (строка 347). Ответ v27 наследует эту накопленную
проекцию и добавляет две копии подтверждения lifetime. Прежний writer
отбрасывал кадр сверх лимита до вывода его размера, поэтому число байт
отброшенного кадра отсутствует в трассе. После строки 355 нет подтверждения
этапа `entering-resident-lifetime`, а следующий этап не начался.

Исправление оставляет для ответа самому координатору v26–29 только текущий
проверенный этап, root, состояние драйвера и используемые признаки владения.
Получатель определяется по PID аутентифицированного канала. Независимые
клиенты получают прежнюю подробную проекцию. Бюджет кадра и проверки
исходных журналов, команды и окна активации сохранены. Регрессия проверяет
для всех четырёх версий, что синтетический полный ответ выше 64 КиБ, а
проекция меньше 4 КиБ и сохраняет условия перехода. Это не измерение
отброшенного рабочего ответа.

В исходниках координатор завершает наблюдение после трёх подряд потерянных
ответов, пишет последний сбой и сохраняет исходную попытку. Обычный ответ
сбрасывает счётчик, поэтому работающий долгий компилятор сохраняет свои сроки.
Сервер пишет размер отвергнутого ответа в лог без содержимого кадра.
Сроки активации, допуск, лимиты кадров и правила владения прежние. Изменения
помогают диагностике следующей сборки. Для текущих процессов нужен отчёт.

Пользователь согласовал один переход `78474180 → 8188b25e`. Отправка Windows
задачей `4137466c-c460-4b6a-96d2-0e456a826d7c` завершилась с кодом 0 и
вернула `admitting`. В текущем журнале закреплён update ID
`2dd912f7-16b8-4eca-a21e-9a639d4f893f`, ключ
`standard-73d44efc-b132-479a-a192-c36221e1789a`. Перед отправкой повторно
проверены ZIP, прежний runtime, отсутствие активных работ и обе сохранённые
задачи с выводом. Квитанции в `.winbridge/installed-update-preflight-203/production-dispatch/`,
записи задач и вывод до смены в `working-before-automatic.json` рядом.

В `15:17:25 UTC` исчезло соединение старого worker. В `15:22:34 UTC`
controller увидел `8188b25e`, generation `64fdc3ce-5c8d-4fac-bc6f-8d05c50e6cc1`,
session `8aaaa5f5-3414-4bfb-93e4-3b4377a96fd7`. Контекст и инкарнация
`5a8eb173-4193-4332-b00f-67e3850b2c97` прежние. Две записи задачи и 3751/83
байта вывода совпали после подключения. Задача проверки с диска была
отклонена на входе с сообщением о режиме чтения. Отсюда следует только
подключение новой версии. `committed`, `worker_confirmed`, выполнение новой
задачи и tray ещё не подтверждены.

Первый снимок исходной попытки получен через сценарий
`K:\VMs\shared\WinBridge\sources\update-preflight-203-20261120\read-production-update.ps1`
с записью journal/supervisor/build и процессов в `working-update-diagnostic-*.json`
рядом с собой. SHA-256 сценария
`66b5701cbfd26c89af276a60a8623a2fbb24bf0d68a5459e2a78c9876425d58f`.
Рабочие процессы, guard и обе базы пока сохранить. Исправление в исходниках
не может заменить загруженный supervisor. Для следующего шага поднять
отдельный worker из `runtime-test` на 1144, сверить его инкарнацию и собрать
там исправленный кандидат. Затем повторить сценарий с увеличенным ответом на тестовом
слоте и подготовить отдельное согласование восстановления рабочего runtime.
Наблюдения controller сохранены в
`production-controller-timeline.jsonl` и `production-confirmation-timeline.jsonl`.

Чистый кандидат `14a8f679` опубликован как
`WinBridge/sources/activation-frame-fix-203-20261120/winbridge-20261120T160423Z-14a8f67-f1d827d8.zip`.
SHA-256 ZIP `b305337b2b0a682f8cb96b8d9352521f7a34faea4f25f737069bfeccade77bd0`,
манифеста `de4537823434e98efddec58a0feb4c9f5cb4f549afe26d6d85e0218957f48750`.
Прошли 10 тестов координатора на Debian и `cargo check` всех целей updater
для Windows MSVC. Для нативного прогона использовать `check-updater.py`
с `--controller-config /tmp/wb203-update-tx8r6zif/controller.json --project fixture`
и этим ZIP. В конфигурации ожидается `installed-update-test-203` на 1144.
Вызов проверен на рабочем 1143 в режиме чтения и отклонён до отправки задачи.

### Тестовая проверка исправления и материалы для восстановления

16:21 UTC. Пользователь запустил тестовый `647f459` на 1144, generation
`c65ed0ac-010a-420f-a73b-fe8086939d29`, инкарнация
`1353281a-b78b-431b-a3b2-0cf6a60bd9f0`. Runner проверяет именно
`maintenanceAvailable`. Строка `runtimeValidation` заполняется и при штатной
работе. Регрессия на это различие — в `6a82686b`.

Windows `updater-dev` для `14a8f679`, задача
`78e6a2cd-3db6-4085-a398-7da31d8b22db`, прошёл 14 команд и 716 тестов,
42 пропущены. Фактически выполнен `late_replies_fit_the_frame_and_keep_only_the_current_coordinator_predicate`.
Отчёт `WinBridge/updater-dev/20261120-162110-b5278502/result/report.json`,
SHA-256 `47428bdb9c6fb6b397d4d724cf01ad00487bedebb9be06fcf22f77cae342b4b0`.
Свободно 13 865 320 448 байт до проверок и 13 376 053 248 после,
три временные копии `artifact-query` очищены. Профиль проверил исходники,
сборку и тесты без замены runtime.

Через тестовый worker задача `9b8116e0-86b1-43f7-8e17-1958fef79a9f`
прочитала рабочий `8188b25e`. Исполнение по-прежнему заблокировано,
supervisor 16864 жив, guard сохранён. `stateDirectory` находится в
`K:\_proj-26\winbridge\runtime\state`. Согласованная резервная копия
`runtime\update\2dd912f7-16b8-4eca-a21e-9a639d4f893f\state-backup-ef2b3d23-23f6-4896-80da-832a137b9879.sqlite`
имеет 56 864 768 байт и SHA-256
`d4064a7036386652a3657c9b9ddcd9537e2c2cf9cdda5419de3a3975e3f2383d`.
Полная квитанция в `.winbridge/installed-update-preflight-203/read-recovery-inventory/result.json`.
Восстановление рабочего экземпляра требует отдельного согласования
способа сохранения истории и переключения. Не удалять действующую блокировку.

В тестовом `runtime-test` сохранён запрос `647f459 → 14a8f679`,
ключ `standard-cbb16a1b-d1f9-46b1-9f02-5b1574bf77c5`. Команда старта
`d20c2945-55ec-40da-9d86-aea573a79750` вернула сохранённый `admitting`,
код 0. После тайм-аута наблюдения прочитана та же задача через `--acceptance`.
Исходная история и квитанции под `.winbridge/installed-update-preflight-203/`,
префикс `test-frame-fix-`. Наблюдать один исходный запрос. На холодном
этот переход запускает supervisor `647f459`. Для сквозной проверки компактных
ответов самого исправленного supervisor выполнить ещё один переход от
здорового `14a8f679` с проверенным целевым пакетом.

## 2026-11-20. Квитанции подготовки отправленного запроса

`scripts/prepare-windows-installed-update.ps1` собирает `request.json` из
проверенного ZIP и текущей установки. Экспорт теперь включает
`manifestSha256` в квитанцию. Подготовка сохраняет новый запрос и ключ,
проверяет исходники запущенной версии и не вызывает команду `update`.
[Команды](../../guides/installed-updates.md#подготовка-запроса-из-опубликованного-zip).

Нативная задача `77bed20c-5dc6-43e6-bbf0-7f78d1fd11b2` прошла на PID 8684.
С подготовленным ZIP `647f459` проверены сохранение UTF-8 в запросе,
совпадение всех полей привязки установки, отказ при существующем файле,
неверном хеше ZIP, несовпадающем commit и уже установленном `78474180`.
Журнал без операции, worker PID и generation прежние. Локальная квитанция
в `.winbridge/installed-update-preflight-203/native/result.json`. Запрос на
`647f459` служит проверкой подготовки и не предназначен для отправки.

### Готовый пакет для первого автоматического перехода .203

| Проверка | Квитанция |
| --- | --- |
| Пакет | `WinBridge/sources/winbridge-20261120T105416Z-8188b25-95c99c52.zip`, commit `8188b25e4460b9f3477ce3d0d9fae7a33a6df928` |
| SHA-256 ZIP | `6dd10a259ac311b857d8bd5ab38c688bf98343897ca0ac8693a20450489e35ca` |
| SHA-256 манифеста | `fbc6951b755641a2f677351e557ac87823b2d7fdbea8f260c7e71f0843e9e56e` |
| Полный нативный профиль | Задача `3634fe8b-4b78-41f1-ba5d-81d074f673c8`, 35 команд завершились с кодом 0, 800 тестов прошли, 43 пропущены. Отчёт `WinBridge/updater-dev/20261120-105429-db7ebdb4/result/report.json`, SHA-256 `e8e1f9179cfce47e74c69da3bc7a2d08891d56e494f29439b946433b2d11ce0d`. |
| Место на Windows | 28 060 160 000 байт перед полной проверкой, 19 414 368 256 перед подготовкой запроса. Профиль очистил 7 одноразовых копий `artifact-query`. |
| Подготовка на рабочем worker | Задача `2ccc6dbc-8539-458c-899f-2543ce74f224`, код 0, штатный `runtime`, Desktop закрыт. Квитанция `.winbridge/installed-update-preflight-203/working-u4-plan/result.json`, SHA-256 `a41df0cd830a7836e5aa1084e74d10eda6ee1476b37391f5ff6708c0985b220f`. |
| Запрос | `K:\_proj-26\winbridge\.winbridge\installed-u4-203-8188b25\request.json`, режим `headless`, ключ `standard-73d44efc-b132-479a-a192-c36221e1789a`, SHA-256 `a424c43ee4c3467557ed0a4cdd6c487370fb046660822ee7d2a0306dd1835fbb`. |

Ревью подтвердило, что новый сценарий читает штатные `verify-runtime`,
`verify-archive`, `update-info` и `journal status`, а файл запроса создаётся
однократно по новому пути. Для первого перехода важны точные pins, явный режим
Desktop и сохранение ключа до отправки. Диагностика при недоступном worker
описана в [руководстве](../../guides/installed-updates.md#диагностика-при-остановленном-worker).
Windows-профиль проверил сборку и контракты, сквозной U4 переход ещё впереди.

Запрос из таблицы уже отправлен. Для продолжения использовать описание текущей
попытки в начале файла и сохранённые квитанции из
`.winbridge/installed-update-preflight-203/`. Повторная отправка может скрыть
первоначальную причину остановки.

## 2026-11-20. Standard updater на рабочей установке .203

С разрешения пользователя рабочий runtime переведён с `48c834c` на
`78474180`. Worker PID 8684 запущен из независимой консоли, подключён к
1143 и доступен для штатных задач. Windows подтвердила новый комплект,
установленный management IPC и отсутствие внешнего Job. Рабочий путь
EXE прежний, рабочий `src` содержит снимок `78474180`. Настройки worker
побайтово совпали со старым активным конфигом, инкарнация журнала прежняя.

Запись задачи `e9fc3020-25a2-450f-bddc-81019cc5f0f5` и 3751 байт вывода
совпали. Новая задача `f24b9b7b-87b8-448c-9743-944c8c855af1`
завершилась с кодом 0. Для следующего пакета путь на Windows
`K:\VMs\shared\WinBridge\sources`. Фоновый tray включён. Оставить
рабочую консоль открытой, тестовый runtime остановлен. [Квитанции](../../analysis/updater-legacy-bootstrap-203-2026-11-18.md#рабочая-установка-подтверждена)

## 2026-11-20. Подтверждённый Windows Save/Exit и последующий старт

Windows `runtime-test`: `d8c9011 → 647f459` завершился успешно, задача
`073394d3-b359-48cd-8d4b-b01f6ec501aa`, update
`f3a017f7-17c1-4bd5-a4ac-b5d33f568822`. Старый Desktop вышел с кодом 0,
popup не перехватил фокус в 93 замерах. Новый Desktop подтвердил tray
со скрытым окном. Worker вышел на 1144, сохранил исходную задачу и её
83 байта вывода и выполнил новую задачу.

Первый холодный `serve` архивировал guard и снова подключился к 1144.
Сравнение истории в его сценарии остановилось из-за кодировки PowerShell.
Повторное чтение с UTF-8 подтвердило точное совпадение записи и вывода,
целостность архива guard и неизменность журнала апдейтера. В сценарии
зафиксирована UTF-8, наблюдаемая запись теперь сохраняется до сравнения.
Оригинальная операция обновления выполнена один раз.
[Отчёт и квитанции](../../analysis/updater-activation-io-203-2026-11-19.md#windows-2026-11-20-saveexit-и-запуск-после-обновления)

`main` объединяет проверенный runtime, исправления тестов миграции и
сценарий холодного запуска. Отдельная ветка `test/updater-integrated-gate-203`
содержит одноразовую отправку конкретного теста. `runtime-test` остановлен,
журналы и архив guard сохранены. Рабочий legacy worker подключён на 1143.

Перед рабочим переходом комплект проверили штатным нативным профилем,
выполнили `-PlanOnly` по живой конфигурации и согласовали окно.
[Репетиция первой установки](../../analysis/updater-legacy-bootstrap-203-2026-11-18.md#2026-11-19-повтор-с-кандидатом-647f459)

Снимок исходников для следующего этапа уже опубликован:
`WinBridge/sources/standard-first-203-20261120/winbridge-20261120T100623Z-7847418-10779555.zip`.
Чистый `main` `78474180d42a57ec298c1d95b2cbb571d8291909`, SHA-256 архива
`22440ac3c8fa6884c95581818a089ab8db62a1c233fab6497466ac5fba92a631`,
манифеста `0d21b757a38a7476f4f3bf1cb856df590b5aa1d8e821aeb9299f578b71d92240`.
Четыре файла UI совпали побайтово со сборкой, прошедшей Save/Exit.
Нативный профиль прошёл 800 тестов, Standard EXE собраны, `PlanOnly`
подтвердил рабочий конфиг. Пользователь согласовал переход и запустил
установку из независимой консоли. Перед этим подтверждены простой worker
и сохранение исходной квитанции истории. [Проверенный комплект](../../analysis/updater-legacy-bootstrap-203-2026-11-18.md#рабочий-комплект-и-согласованный-запуск)

## 2026-11-20. Очистка после нативных проверок

Пользователь освободил место на K:. Перед следующим Save/Exit было
около 30 ГиБ, рабочий worker подключён к 1143. На момент подготовки
тестовый worker ещё не подключился к 1144.

Успешные новые compiler validation удаляют проверенные одноразовые копии
`artifact-query`; точные эталоны можно сохранить флагом `-KeepQueryCopies`.
Windows-фикстура проверила отказ при изменённых и чужих файлах или ссылках.
Отдельно очищены два завершённых прогона .203. [Доказательства и границы](../../validation/validation-storage.md#одноразовые-копии-для-проверки-exe)

## 2026-11-19. Проверенный кандидат для следующего Save/Exit

Следующий сквозной прогон — `d8c9011 → 647f459` на выделенном
`K:\_proj-26\winbridge\runtime-test`. Старый кандидат `0eec996` сохранён
для сравнения. Для нового прогона выбрать объединённую ветку
`test/updater-integrated-gate-203`. В её отчёте
`docs/analysis/updater-activation-io-203-2026-11-19.md` приведены параметры
запуска, квитанции и условия завершения.

На Debian прошли 691 тест в режиме `updater-dev` и ещё два теста
`management_status`. Windows-задача
`a2f22238-3d98-4ef1-9f52-a5ef1dd8a707` собрала и сверила четыре EXE.
Задача `80074387-e9ba-4af9-a9f3-40f2106f6638` проверила четыре отказа
обычного `serve` с точной командой чтения статуса и сохранением обеих баз,
непустого worker WAL и guard. Предварительная задача `836b092f` подтвердила
выключенный `d8c9011`, отсутствие незавершённого update и включённый tray.

Архив `WinBridge/sources/activation-headroom-203-20261119/winbridge-20261119T233257Z-647f459-776ebd96.zip`
имеет SHA-256 `dd452b2d6651d83404eaaed193eae5417332ca480621fe94c2a673e875a0d1b3`,
манифест — `67fcf2f9243952bd0f0d16afdb46a16892b479d7d548c18505734a6c6d23bde6`.
В shared `save-exit-gate-647f459` рядом с ZIP лежат `dispatch-template.ps1`
и `test-windows-completed-cold-start.ps1`. Сохранённые идентичности исходного
слота и хеши helpers указаны в отчёте ветки.

Рабочий worker на 1143 оставить запущенным. Desktop и тестовый worker
выключены. Когда пользователь вернётся, потребуется один ручной запуск
тестового worker вне managed Job. После подключения на 1144 и сверки
свежеоткрытого журнала отправить один Save/Exit с ключом
`ordinary-203-save-exit-d8c9011-to-647f459`. Он проверяет уведомление,
выход исходного окна, committed и новый tray. После успеха проверить
холодный запуск и историю через рабочий runner. Здесь сквозной запрос
ещё не отправлялся.

Для сквозного прогона сохранить fenced `request.json` до отправки и
`acceptance.json` сразу после получения ответа. После обрыва передать квитанцию
в `scripts/observe-updater-run-native.py --acceptance` с конфигом рабочего
controller и новым каталогом отчёта. Наблюдатель восстановил вывод прежних
Windows-задач `48ae4232` (Save/Exit, failed/1) и `ebb247d8` (rehearsal,
succeeded/0) через работающий 1143. Он проверяет точное совпадение запроса,
квитанции и задачи. Порядок запуска и ограничения описаны в
[руководстве](../../guides/updater-development.md#наблюдение-после-прерывания-сессии).

Подготовка первой рабочей установки с тем же `647f459` проверена отдельно.
Задача `ebb247d8` распаковала проверенный stage, подтвердила совместимость
актуального конфига работающего legacy worker и провела установку на локальной
копии. В копии сохранены инкарнация журнала, прежняя задача и 83 байта вывода.
Рабочий PID 9832 и штатный `src` сохранены. Квитанции и порядок согласованного
переключения в [отчёте первой установки](../../analysis/updater-legacy-bootstrap-203-2026-11-18.md#2026-11-19-повтор-с-кандидатом-647f459).

Очистка Windows оставила действующий кэш следующей сборки и сохранённые
наборы проверки. Размеры и очистка описаны в
[отчёте о хранилище](../../validation/validation-storage.md#повторная-инвентаризация-после-сборки-кандидата).

## 2026-11-19. Этап Desktop и диагностика исторической операции

В отчёте Windows по `06fbd147` одновременно были
`candidate_verified`, старый этап `checking-production-support` и ошибка
`Original GUI exit unconfirmed`. Код исторического запроса выбирал причину
`candidate_verified` раньше сохранённого отказа. Проверены исходные
отчёты `headroom-save-exit-dispatch203` и `headroom-save-exit-evidence203`.

Worker очищает прогресс предыдущего этапа при переходе к следующему и добавляет
контекст Save/Exit или headless к сохранённой ошибке. Для ещё открытой операции
при историческом чтении используется сохранённая ошибка, если она доступна.
Итоговые состояния по-прежнему показывают причину из журнала, а
`committed` проходит прежнюю проверку подтверждения нового worker.
Контракт management, захват и выполнение команд прежние.
Два теста статуса прошли на Debian, Windows-код проверен компиляцией MSVC.
Подготовленный `d8c9011 → 0eec996` на Windows сохраняет ранее сверенные хеши.

## 2026-11-19. Проверка холодного запуска через рабочий runner

Ветка `test/updater-completed-cold-start-203`, коммит `3dfd672`, содержит
`scripts/test-windows-completed-cold-start.ps1`. После успешного Save/Exit
и остановки точной тестовой когорты он запустит обычный `serve` в
`runtime-test` как управляемую Windows-задачу. Он сверит PID и время
создания, новую сессию на 1144, прежнюю задачу с выводом, прежнюю базу
апдейтера, непустой WAL и байты guard. Затем он завершит только созданный им процесс.
Для этой проверки не потребуется отдельный ручной запуск. Такой запуск
под управляемым Job проверяет холодный старт, а для последующего
самообновления по-прежнему нужен независимый worker.

Windows-задача `c464beee-ced7-4e09-923a-62988cad7d8b` подтвердила сценарий
на локальной EXE-фикстуре, включая отказы и завершение созданных процессов.
Сценарий принимает появление пустого WAL и отклоняет изменение непустого.
Готовый слот `d8c9011` без guard проверен только на отказ до запуска.
Настоящее архивирование в `serve` предстоит проверить после
`d8c9011 → 0eec996`. Данные для вызова и порядок запуска в отчёте
`docs/analysis/updater-activation-io-203-2026-11-19.md` ветки.
Проверенный скрипт с SHA-256
`2da9d73ef25ae6524dbb32b328fff9e8ee3ee13e7a4f5ca76d8698da50b592f9`
опубликован под `WinBridge/sources/activation-headroom-203-20261119/completed-cold-start-harness-proof203-v4`.

## 2026-11-19. Диагностика отказа холодного запуска

Коммиты `4e2bf50` и `e7a88bc` в ветке `fix/updater-restart-guard-diagnostics-203` выводят
причину отказа, известный ID и отдельную команду
`.\winbridge-update.exe journal status UPDATE_ID`. Для повреждённого guard
команда доступна без ID. Ошибка открытия указывает конкретный `owner.lock`.
Когда блокировка осталась только в SQLite worker, сообщение содержит фазу
и команду с ID. Сверка владения журналами, активной операции, файлов и
процессов сохранена. Прошли тесты Debian и MSVC all-targets для worker и
апдейтера. Ветка основана на
`0eec996`. В установленном `d8c9011` из прогона ниже изменение отсутствует.

Задача Windows `3eac227f-97ce-4a02-917f-acfb1dd0a46c` проверила пять
архивов. В трёх guard уже отсутствует. Два оставшихся относятся к
незавершённым `804510df` и `06fbd147`. Вывод находится в
`.winbridge/review-2026-11-19/cold-restart-fixture-inventory203/result.json`.
Для сквозной проверки успешного холодного старта сначала закончить
подготовленный ниже `d8c9011 → 0eec996`, затем проверить запуск от
завершённого обновления с исходным guard. Тестовый worker и Desktop выключены,
рабочий worker остаётся подключён. Пользователь пока недоступен для Win+R.

Задача `01d60fa8-9931-4df8-bdb5-7c0eedbdbce9` в отдельной установке
`d8c9011` с синтетическими guard подтверждает четыре реальных отказа
`serve`. Во всех случаях совпали guard, обе SQLite базы и непустой
worker WAL. При чтении появился пустой updater WAL. Результат находится
в `.winbridge/review-2026-11-19/cold-serve-unconfirmed-guard-native203-v3/result.json`.
Задача `24ed94d5` убрала 8 воспроизводимых EXE двух предыдущих пробных копий,
сохранив журналы и отчёты. Подготовленный `runtime-test` остаётся выключенным.

## 2026-11-19. Сквозной прогон .203 с tray прошёл

Задача `bdc828ff` завершила тестовые PID 22628/14100 после проверки
исходного `indeterminate`, birth stamps и состава Job. Job пуст. Прежний
`runtime-test` сохранён по тому же File ID в `retained-updater-headroom-203-20261119-ac98710/retired-runtime-804510df`
под Windows `workspaces/snapshot-fixture/workflow-validation`. Обе базы, WAL
и внешний test worker state сверены. Прежний guard сохранён. Результат в
`.winbridge/review-2026-11-19/headroom-slot-retire203/result.json`.

Сборка `080db1c7` подготовила и сверила четыре EXE `ac98710`. Задача
`105ab229` установила комплект в `runtime-test` с новым журналом,
`notifyDesktopInTray` и `verify-runtime`. Set ID
`32a7966a-e84a-472d-a163-cc6301f1377a`, manifest SHA-256
`89a2c3cd6b8ea2b42795a0a74b41089ee42f7eeba2e14465e52ddac4c8c97665`.
Запуск через Win+R подтвердил соединение 1144, generation `435b2263`,
новый journal incarnation `9874625f` и `fixture-success` `45bac277`, exit 0.

Предварительная задача `7423161d` остановилась до отправки обновления.
Проверка `9f41612e` подтвердила пустой журнал, отсутствие запроса и разные
хеши `baselineManifestSha256` исходников и `verify-runtime` установленного
набора. Оба хеша закреплены в `headroom-tray-dispatch203-v2.ps1`.
Нативный `ac98710 → d96150e`, task `5e3f2e29-1446-4164-b719-d9cb80499b81`,
завершился с кодом 0. Update ID `d8e678ef-cbf9-440c-86f4-6946bcd931a6`,
ключ `ordinary-203-tray-opted-in-ac98710-to-d96150e`. Наблюдатель подтвердил
`committed`, `worker_confirmed`, фактический `verify-runtime` и один tray
PID 24988 со скрытым главным окном. Keeper PID 20040 и worker PID 5348 живы.
На 1144 совпала старая задача `45bac277` и её 83 байта вывода. Новая задача
`839f61a5` завершилась с кодом 0. Измерения и путь к результатам собраны в
[отчёте об активации](../../analysis/updater-activation-io-203-2026-11-19.md).

Нативный Save/Exit `d96150e → 9c36e29` остановился до замены файлов, задача
`48ae4232-2f8c-46b0-8369-2a293a19b17d`, ключ `ordinary-203-save-exit-d96150e-to-9c36e29`.
Update ID `06fbd147-cb8c-4172-9e22-9766bff03e15`, состояние
`candidate_verified`, Desktop PID 24988 жив. Предупреждение показано,
Save подтверждён. `exit_issued` записан за 308 мс до дедлайна,
`exit_uncertain` зафиксирован после него. Отметки отправки Exit нет.
Штатная отмена `152871a9-a018-4243-b0f5-19542cb73880` вернула
`InstallationBusy`. Root не изменился. Worker 5348 подключён к 1144 с прежним
поколением, прежние две задачи и их вывод сверены. Оба supervisor 20040 и
10956 остались живы. Команды, журналы и проверки сохранены в
`.winbridge/review-2026-11-19/headroom-save-exit-{dispatch,evidence,journal,abort}203/`.

В ветке `test/updater-activation-headroom-203` коммит `d8c9011` заменяет
повторное чтение всех четырёх EXE в Save/Exit на сверку исходных Windows
handles и текущих File ID, сохраняет 30 секунд и пишет исходную ошибку Exit.
Прошли fmt, MSVC all-targets check и 13 тестов журнала Desktop на Debian.
Проверен архив `WinBridge/sources/activation-headroom-203-20261119/winbridge-20261119T212138Z-d8c9011-c6f735a6.zip`,
SHA-256 `5bc3ea69ae9ab39f866b6e642b3d07271308ef7e9d09add7000697ce8ff8b52c`,
manifest `70d3c031c8f215c76408b838663c28992b725a54be40277ec13e19b6d0462b79`.
Повтор привязать к новому тестовому контексту после проверки и архивирования
текущего слота. При новом прогоне подтвердить Exit исходного PID, видимость
предупреждения и сохранение фокуса, сохранность истории, актуальное соединение
1144 и новый Desktop в трее. Холодный запуск с автоматическим архивированием
завершённого guard остаётся отдельной нативной проверкой.

Очистка Windows `956a22f9` удалила два Cargo targets в старом
`workflow-validation` compiler-cache. Свободно стало 12 345 634 816 байт
вместо 6 896 902 144. Сохранённые эталоны и временные данные других прогонов
оставлены. [Замеры](../../validation/validation-storage.md#очистка-203-2026-11-19)

Задача `b14bdc3f-ff99-4681-907c-75711dd6c05d` собрала `d8c9011` на
Windows в `retained-updater-exit-headroom-203-20261119-d8c9011/candidate`.
Старт с 12 329 603 072 свободных байт, после сборки 8 071 020 544.
Сверены четыре артефакта, SHA-256 отчёта
`d2eeae93e24e57e541acdc08f54c39e9b6b9c61a4a1fa2f4c3e832a6a36a1c43`
и файла проверки `0718da48460a29a4e429daeb1b8c7d13856501c62384dc2c8adc3243d6a0c4c6`.
Следующий целевой архив `winbridge-20261119T224456Z-0eec996-2002d15a.zip`
в том же каталоге shared, SHA-256
`1a57392ab32ef1a64ebd6fe456b666b3941b0972e6a5019bf6826ef797c90386`,
manifest `064ae9e8c052427acf324ba32022670e8c2219356488b3734ec29425ff2644db`.
Коммит `0eec996` сохраняет данные предупреждения даже при сбое, проверено
задачей `4a9f6be5` с подставными измерениями, без UI.

Задачи `5f5cc400` и `6534b4d8` сверили исходные четыре PID, Job,
неизменный guard и отсутствие записей shutdown/replacement для `06fbd147`.
Только тестовые процессы завершены. Windows вернула Access is denied
при переносе остановленного каталога, в том числе в отдельной попытке
`c2a9ff67`. Проверка `c4129332` подтвердила пустой слот по процессам
и доступный worker lock. Дополнительная проверка `0c5dcbf5` не нашла
конфликтов открытия на 3 738 файлах и 570 каталогах. Задача
`f56d9cac-6954-4c81-84d4-bf91ba620583` успешно перенесла тот же каталог по
сохранённой квитанции `retirement-06fbd147-stopped.json` без открытия EXE
и БД под исходным путём непосредственно перед переносом. Совпали File ID
`2765797879:2686976:1034584`, обе базы и WAL. Guard сохранён в прежнем
внешнем `state`. Архив `retired-runtime-06fbd147` рядом с квитанцией в
`retained-updater-headroom-203-20261119-ac98710`. Точная причина двух
отказов переноса не установлена.

Задача `82895700-5b2c-466e-ad13-6856333b1455` установила `d8c9011` в
`K:\_proj-26\winbridge\runtime-test`. Set ID
`2604b083-c1e9-41de-9cec-15bb09e02373`, SHA-256 установленного
манифеста `eb62d51853681d7b073be4e0d12bf15c4936f7d50bd72e85e9893a81801dc492`.
Это fresh baseline с отдельным состоянием в
`retained-updater-exit-headroom-203-20261119-d8c9011/state` и opt-in tray.
`verify-runtime` прошёл, `workerStarted=false`. На K: осталось
7 943 294 976 байт. Отчёт в
`.winbridge/review-2026-11-19/desktop-exit-fix-install203/result.json`.
Задача `f45096fc-3b3c-4d8d-a7cd-4d150b9c2e07` проверила конфиг, отсутствие
процессов, guard и активного update ID, opt-in tray и синтаксис шаблона
PowerShell. Сценарий Save/Exit пока не отправлен.
Локальный `updater-dev` для `0eec996` завершился успешно, 12 тестовых групп,
690 выполнений тестов и 8 пометок ignored. Набор updater unit tests отдельно
дал 616 passed. Отчёт
`.winbridge/review-2026-11-19/desktop-exit-fix-local-updater-dev/report.json`
указывает `endToEndUpdateValidated=false`. Windows Save/Exit остаётся
проверить в следующей нативной задаче.
Рабочий worker всё ещё подключён к 1143. Контроллер тестового слота слушает
1144. Пользователь временно недоступен для Win+R. До его возвращения
оставить тестовые worker и Desktop закрытыми.

Когда пользователь запустит тестовый worker через Win+R, проверить
фактическое подключение к 1144 и Set ID, получить новые generation и
journal incarnation. Запустить одну новую `fixture-success` и сохранить
полный get/output для проверки после обновления. Шаблон
`.winbridge/review-2026-11-19/desktop-exit-fixed-dispatch-template203.ps1`
уже содержит хеши пакета `0eec996`, установленного набора и сценария
Save/Exit. Подставить подтверждённые `__BASELINE_GENERATION__` и
`__BASELINE_INCARNATION__`, затем выполнить один запуск с ключом
`ordinary-203-save-exit-d8c9011-to-0eec996`. Desktop сценарий откроет сам.
Отдельно сверить видимость предупреждения и фокус, Exit исходного PID,
возврат в tray, прежний output и новую задачу на 1144. Для дальнейшего
холодного старта продолжить отдельной проверкой автоматического
reconciliation завершённого guard. Рабочий runtime и `src` не подменять
до согласования первой реальной поставки.

## 2026-11-19. Итог сквозного прогона .203

Установленный тестовый worker `6802878` отказал при холодном запуске из-за
guard уже подтверждённого обновления `2ffc4e06-b7f4-4096-bd2e-b3cfe0ec7468`.
Задача `56bcb626` сверила обе базы и архивировала точный guard. После запуска
через Win+R worker подключился на 1144 с поколением `8797eb6d`. Сверены полные
записи и вывод четырёх прежних задач. Новая `fixture-success` `8bc9789e` прошла
с кодом 0. Результат находится в
`.winbridge/review-2026-11-19/completed-restart-post-fixture203/result.json`.

Затем одна попытка `6802878 → b0082f1` в `runtime-test`, внешняя задача
`d7f8ec1f-5500-4fdd-87df-59ce665c36f8`, приняла команду
`ordinary-203-tray-opted-in-6802878-to-b0082f1`. Update ID
`804510df-e4e0-4fce-8487-1b2965945639`, launch ID
`776417bb-2d67-45bb-9ca7-322baaf323c4`. Кандидат собран и проверен, исходный
worker завершён, финальная копия состояния сохранена, runtime заменён.
Worker `22628` с `b0082f1` и поколением `ad897238` установил локальную службу
и подключился к 1144. Тот же supervisor `14100` сообщил `indeterminate` на
`confirming-resident-connection` с `automaticReplay=false`. В журнале
корень `awaiting_controller`, Desktop projection `in_progress`, supervisor
`active` и жив, запусков tray нет. Отменена только внешняя задача-наблюдатель
после подтверждения конца попытки. Оба worker остались подключены.

Read-only доказательство `9a378bc5-4f9d-4acf-8a14-961dcce4beb2` в
`.winbridge/review-2026-11-19/tray-gate-recovery-evidence203-v2/result.json`.
При входе в `lifetime_entry` оставалось 17 018 мс, его длительность 18 631 мс.
Следующему чтению оставалось 0 мс. Bind files прочитал на хеш-проверках
около 3,59 ГБ за 23,79 с. Исследовать повторные чтения того же установленного
набора под непрерывно удерживаемыми Windows pins и сохранить исходный
startup deadline. Перед повтором отдельно подтвердить состояние исходных
процессов, guard и тестового слота. Сохранить текущие журналы и контекст.
Эта попытка подтверждает штатный запуск `6802878` после архивирования guard.
Автоматическое снятие guard в холодном `serve` на `b0082f1`, commit обновления
и показ tray ещё не подтверждены. Подробности об исходном guard и хешах
пакета находятся в ветке `fix/updater-confirmed-restart-203`.

Кандидат `2c2a6bb` в `test/updater-desktop-notifications-203` добавляет
`-ExpectPreparationNotice`. Проверены чтение события в Windows и локальный
`--mode full`. Точный архив с UI, SHA и порядок поставки записаны в
`docs/analysis/updater-background-tray-203-2026-11-19.md` этой ветки, коммит
`c526d03`. Его Save/Exit проверяется после установки поддерживающего Desktop
и восстановления проверенного тестового слота.

Оптимизация повторных проверок Windows pins находится в `de89383`, ветка
`perf/updater-held-images-203`, worktree `/home/user1/winbridge-updater-held-images-203`.
Прошли 710 нативных тестов, включая отказ при одинаковых байтах с чужим File ID.
После освобождения кэшей на K: 13 380 149 248 свободных байт. Объединённый
исходный кандидат с UI `ac98710` находится в `test/updater-activation-headroom-203`
и прошёл MSVC check. Его архив, хеши, итог Windows и требования к следующему
сквозному прогону собраны в `docs/analysis/updater-activation-io-203-2026-11-19.md`
ветки `perf/updater-held-images-203`.

## 2026-11-19. План рабочей установки доступен до остановки worker

`initialize-windows-updater.ps1 -PlanOnly` проверил текущий
`winbridge-worker.multi-controller.json` работающего PID 9832 с кандидатом
`6802878`. При установке `-LegacyConfigSha256` привязывает операцию к проверенным
настройкам. Изолированная Windows-проба подтвердила сохранение истории и отказ
при подмене конфига до записи файлов. Рабочее переключение ждёт согласования.
На штатном Windows `src` сейчас manifest `d052c6c`. Перед реальной поставкой
подготовить проверенный архив через `prepare-windows-updater-source.ps1`.
Во время согласованного переключения `-Publish` сохраняет прежний `src`
целиком и ставит подготовленное дерево на тот же путь. Windows-проба
подтвердила публикацию, сохранение локальных файлов и восстановление после
отказа второго перемещения. Запуск штатного bootstrap следует после неё.
[Команды](../../guides/installed-updates.md) и [нативные результаты](../../analysis/updater-legacy-bootstrap-203-2026-11-18.md).

## 2026-11-19. Автоматический запуск Desktop в tray после обновления

Код в `feat/updater-tray-launch-203`, worktree
`/home/user1/winbridge-updater-tray-launch-203`. `261e0c4` добавляет локальный
opt-in `installation.notifyDesktopInTray`, запуск после закрытия writer и
проверку поддержки до первой записи bootstrap. `583461c` проверяет актуальный
`worker_confirmed` перед запуском. `6802878` проверяет маркер в собранном
Windows Desktop, `8096dbd` добавляет проверку точного нового PID, update ID и
скрытого окна к обычному Windows-сценарию. Проверки MSVC updater/worker и
локальные тесты policy, readonly CLI и профиля прошли.

Windows `--mode full` на `6802878` завершил 35 команд, 796 тестов и 43 ignored.
Task `52cc3557-a58f-48a6-918c-3e317bc215a6`. Готовый отчёт подтверждает
`desktopBackgroundSupport: true` у собранного Desktop. Замороженный архив
`WinBridge/updater-dev/sources/winbridge-20261119T092807Z-6802878-14367e46.zip`.
Отчёт в shared `WinBridge/updater-dev/20261119-092833-63c72ba6/result`.
Точный `8096dbd` прошёл разбор обоих скриптов в Windows PowerShell,
task `6ea1239b-a155-4698-9657-71655a455e5f`. Эти проверки не открывали окон.

Task `d5769006-b138-442c-8e40-740b88161de8` после full очистил только
`cache/validation-v1/targets/tests`. На K: стало 17 459 396 608 байт свободно.
Переход `8fe7ad1 → 6802878` в `runtime-test` через текущий keeper завершён.
Task `ac412f89-8a8b-4b22-8c1f-7b90f8aba5ce`, update
`2ffc4e06-b7f4-4096-bd2e-b3cfe0ec7468`, `committed`, `worker_confirmed`,
`verify-runtime`, фактическое соединение 1144. Совпали три старые задачи
и по 83 байта вывода каждой, новая `8dd6f2f0` завершилась успешно.
Результаты в `.winbridge/review-2026-11-19/prepare-tray-baseline203/` и
`tray-baseline-post-fixture203/`.

Task `9f2f1364-f5c3-444b-8987-d4440b9241e1` завершил только исходную
тестовую пару `25548`/`23256`, подтвердил пустой Job, включил tray в
сгенерированном тестовом updater config и проверил исходный set
`e8b89470-8251-4403-91b3-48854d6732d8`. Резервная копия конфига в
`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\retained-updater-bootstrap-203-20261118\tray-cold-config-203-20261119\winbridge-update.before-tray.json`.
Ожидается запуск Windows через Win+R за пределами внешнего Job:
`conhost.exe K:\_proj-26\winbridge\runtime-test\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test\winbridge-worker.local.json serve`.
Рабочий worker на 1143 оставить запущенным. Desktop закрыт и для начальной
части headless проверки не нужен.

После реального подключения нового test worker на 1144 запустить обычный
`headless` update с явно включённым tray и кандидатом `8096dbd`.
`scripts/test-windows-installed-update-desktop.ps1 -ExpectBackgroundTray`
сохраняет доказательства в `result.json`. Готовая обвязка
`.winbridge/review-2026-11-19/tray-enabled203.ps1` отправляет key
`ordinary-203-tray-opted-in-6802878-to-8096dbd` один раз. Кандидат опубликован
в `WinBridge/sources/bootstrap-203-2026-11-19` как
`winbridge-20261119T093518Z-8096dbd-0668d415.zip`. SHA-256 архива
`137a804e0014642365bade8d75fca5b99f557a42ae3dabcdebbb963ce14e8e26`,
манифеста `55360a20d47c8b3a14d3fa98bdd50f6c1a9eb74bb073eb3d09299788501464b0`.
Установленный legacy worker этим сценарием не заменять. Уведомление при неудаче
с закрытым Desktop остаётся отдельной задачей. Успешный spawn отличать от
готового tray.

## 2026-11-19. Предупреждение в уже открытом Desktop

Отдельная ветка `feat/updater-prepare-popup-203` в
`/home/user1/winbridge-updater-prepare-popup-203`. `c2ef66b` после подтверждённой
команды Save показывает короткое предупреждение без захвата фокуса. Сохранение
и Exit продолжаются независимо от предупреждения. Повторное наблюдение
исходной команды окно заново не создаёт. Локально прошли typecheck, тесты
подготовки Desktop, сборка UI и проверка размера содержимого в Chromium.

Windows full на `c2ef66b` завершил 35 команд, 795 тестов и 43 ignored.
Task `27d68e71-e6f5-4aa7-8d38-daad2ba4b7de`, отчёт
`WinBridge/updater-dev/20261119-102347-0894dfc4/result/report.json` с SHA-256
`1e790937291965c40480c6b36bd88395a61ef458ce835e0c58b05639971a44ce`.
Итоговый Desktop собран и сверена идентичность. Видимых окон не было.
Task `b87ea834-4730-4a53-a9ea-6e8dc39a43e3` убрал воспроизводимый
`cache/validation-v1/targets/tests`, подняв запас K: до 14 862 766 080 байт.

`d18e642` добавил действия в карточку трёх ошибочных состояний. Проверены
сборка UI и отрисовка всех семи состояний. Подсказки используют точный ID
обновления и команду чтения журнала.

Для результата UX нужен отдельный обычный Save/Exit с этим кодом в исходном
Desktop. Проверить событие
`native.updater.notice.shown` от его PID, отсутствие захвата фокуса, сохранение
формы и выход в исходный срок. Сквозной tray-прогон остаётся на `6802878 → 8096dbd`.

## 2026-11-19. Проверка отмены Desktop reservation на Windows

`81e03ae` подтвердил освобождение слота после сбоя привязки Desktop с
настоящими supervisor, IPC abort и SQLite. Слот сохраняется при живом
supervisor, отсутствующем abort, несовпадающем владельце и подстановке
update ID вместо launch ID. Итог прогона `78704e97-b5f2-4e22-a210-9c0e91720d2e`
в shared `WinBridge/updater-dev/20261118-230420-dccfdaea/result`. Прошли 709
проверок, 42 пропущены. Отмена после Save с реальным Desktop и повторный
вызов обычного update остаются следующей сквозной проверкой.
[Подробности](../../analysis/updater-desktop-save-exit-203-2026-11-18.md).
Рабочий и тестовый worker можно оставить запущенными. Окон этого прогона нет.

## 2026-11-18. Обычный Windows Standard Save/Exit прошёл

`57263d8 → 8fe7ad1` в `K:\_proj-26\winbridge\runtime-test` завершился
`committed`, `worker_confirmed` и успешным `verify-runtime`.
Task `fd7c1f6d-0006-43bf-9610-9fa61a95fc44`, update
`43a0e19b-7a23-47fa-8732-6de401d05ac2`, key
`ordinary-203-save-exit-optimized-restarted-57263d8-to-8fe7ad1`.
Окно PID 10092 сохранило форму и завершилось с кодом 0, до выхода
наблюдателя. Durable `saved` через 6 828 мс и `exited` через 10 736 мс
из исходных 30 секунд. Сверены все 265 байт формы и outbox до и после
замены. Обе старые задачи и 83/83 байта вывода совпали.
Новая задача `bb5f64e4` прошла на 1144.

Тестовый worker 4412, keeper 9500, generation
`f787ec0e-92df-4724-a5bd-a67cac5813e7`. Keeper удерживает Job нового
worker. Состояние `committed`, `activeUpdateId` пуст. Пару сохранить
для следующего прогона. Тестовых окон нет. Рабочий 9832 отвечает на 1143.
Debian updater-dev на `8fe7ad1` прошёл 687 проверок и 8 ignored.
Подробности в `docs/analysis/updater-desktop-save-exit-203-2026-11-18.md`
ветки `feat/updater-desktop-save-deadline-203`. Локальные материалы
`.winbridge/review-2026-11-18/optimized-gui-restarted-proof203*`,
`optimized-gui-restarted-post-*` и `final-desktop-updater-dev/`.

Отдельно проверить native readiness и автоматический retire после известного
abort на уже загруженном новом worker. Обычный успешный Save/Exit использовал
`57263d8` как исходный writer, затем загрузил `8fe7ad1`.
Автоматический запуск Desktop в tray и переход рабочего legacy runtime
не входят в подтверждённые сценарии. На K: 18 544 312 320 байт.

## 2026-11-18. Готовность канала и освобождение Desktop reservation

`57263d8` запустился в тестовом слоте вне внешнего Job. Первая попытка
`f1832b1f-a48b-4638-a71e-8f6cd2e53097` обнаружила окно с
`desktop.prepare.unavailable`, но GUI control pipe отсутствовал. Abort
`43e6f295` завершил исходный supervisor. `bcda8cd` добавляет причину в
desktop log, проверку точного control pipe до выдачи Save intent и ожидание
readiness в нативном сценарии до отправки запроса.

Повтор `199ed0ea-9f52-43ed-aa16-2d2c3db26722` подтвердил readiness, затем
получил `Desktop reservation busy` от прежнего in-memory broker. Abort
`8d8800f7` прошёл до cutover. `8fe7ad1` разрешает retire старого слота
после подтверждённого abort и выхода исходных supervisor/GUI. Windows
поведение retire ещё требует отдельной проверки. MSVC worker/updater
all-targets и 11 Desktop unit-тестов прошли.

После согласованного перезапуска test worker PID 20476 вне Job,
generation `197bbc45-9ced-42b0-8c2a-cef062a1dcca`, прежняя инкарнация
`f2772ad9-421e-4495-ad50-ff8df736b4ad`. Задача `85d2b28e` и 83 байта
вывода совпали, новая `b2edc47c` успешна. Принятая Windows
task `fd7c1f6d-0006-43bf-9610-9fa61a95fc44`, key
`ordinary-203-save-exit-optimized-restarted-57263d8-to-8fe7ad1`.
Тестовое окно PID 10092 прошло readiness. Текущие лог и receipts в
`.winbridge/review-2026-11-18/optimized-gui-restarted-proof203*`.
Target `8fe7ad1` с pin `retired-slot-final-target-pin.json`
проверен на том же 1144. Рабочий worker на 1143.

## 2026-11-18. Original Save доставлен, подготовка более быстрой проверки

GUI task `9d0ee8b3-d567-4f8d-ab1e-1772458cb4b4`, update
`3f3e4584-1fac-4229-a50a-d116f8f0a91e`, проверила кандидат и доставила
`PrepareSave`. В момент отправки оставалось 18 153 мс, при ответе
`waiting_frontend` осталось 8 366 мс. Первоначальный срок истёк до
`Saved`. Сценарий сохранил результат без подтверждения exit 0. Штатный
abort `0dd3e92d` закрыл исходный supervisor 20800 до cutover.
На том же worker `31c86b9` task `d5412cbe` подтвердила раннее сообщение
занятого keeper с ID предыдущего update и отсутствие новой операции и
proposal. Тестовая пара 9432/16092 после этого остановлена и сохранена в
архиве `archived-runtime-test-3f3e4584` через task `5bfcb7bb`. Job пуст.
Рабочий 9832 отвечает на 1143. Окон нет.

`57263d8` в `feat/updater-desktop-save-deadline-203` убирает повторное
хеширование внутри одной broker inspection. Сохраняются исходная проверка
комплекта и точного GUI, проверка authority после SQL и окно 30 секунд.
Прошли MSVC worker/updater all-targets и 32 Desktop unit-теста. Windows
build-only task `7d101e7c-9379-43ad-a8a4-7191262dc519` прошла. Task
`de3508ef-a4fd-4991-b854-c9e28511956c` установила `57263d8` в стабильный
тестовый runtime и подтвердила `verify-runtime`. Installed set
`b327bd28-25ca-4e58-a644-8d76bc4b1924`. Ожидается cold запуск пользователем
через Win+R, проверка на 1144 и автоматический Save/Exit. До запуска
desktop не нужен. Артефакты `.winbridge/review-2026-11-18/optimized-gui-*`,
точный source pin `desktop-control-inspect-pin.json`. Проход headless MVP
уже доказан.

## 2026-11-18. Холодный Standard обновился, проверен путь Save до истечения срока

Прогон `3b7a102e-487e-42b4-89c1-32d59ccdd4c5` показал настоящее
сохранение 333-байтовой формы Desktop и запись `exit_issued`. Старый worker
вызвал `ObserveExit`, пока supervisor исполнял исходный `RequestExit`, и
завершил management с `Coordinator busy`. Физический выход зафиксирован
после завершения тестовой задачи, код 0 Desktop не подтверждён. Abort
`a4fce456` завершил supervisor без cutover. Task `3b1691a1` восстановила
исходный source. В `31c86b9` worker читает обычный `Observe` до подтверждения
выхода и удержания custody. `RequestExit` отправляется один раз.

Обычный холодный `3d62683 → 31c86b9` без Desktop прошёл с exit 0.
Task `cd159939-3e28-40f9-800d-78a800137e31`, update
`9cd32dd0-5655-4e88-9706-d932245b85f2`. `committed`, `worker_confirmed`,
`verify-runtime` и реальное подключение на 1144 подтверждены.
Тестовые worker 9432 и keeper 16092 живы. Сохранена задача `57d21e62`
и все 82 байта её вывода. Новая задача `2781cd6a` успешна.

Локальный GUI task `9d0ee8b3-d567-4f8d-ab1e-1772458cb4b4`,
key `ordinary-203-save-exit-31c86b9-to-3da9412`, сохранён в
`.winbridge/review-2026-11-18/ordinary-desktop-proof203{,.log,.ps1}`.
Тестовый Desktop PID 11972 помечен `WinBridge - TEST: update Save/Exit`.
Сценарий `test-windows-installed-update-desktop.ps1` из `3da9412` требует
exit 0 исходного Desktop, `committed`, `worker_confirmed` и
`verify-runtime`. После него проверить прежние задачи и новый fixture на
1144. Рабочий worker для наблюдателя остаётся на 1143. Код и подробный отчёт
в `feat/updater-desktop-save-deadline-203`.

## 2026-11-18. Save/Exit на .203 после ревью срока и порядка IPC

Только кэш тестового компилятора очищен с разрешения пользователя. На K:
свободное место выросло с 6 480 932 864 до 15 879 229 440 байт. Для отдельной
очистки существует `-Target tests` в `351e807`. Подробности и аргументы
проверок в `feat/updater-desktop-save-deadline-203`, worktree
`/home/user1/winbridge-desktop-save-deadline-203`.

Первый обычный Standard Save/Exit `3d62683 → 328396c`, task
`41f59614-0785-41b2-8ffd-8e9df446a8d3`, дошёл до `save_issued` и исчерпал
исходные 30 секунд. Ни `Saved`, ни `ExitIssued` в журнале нет. В сборке
Windows и проверке кандидата ошибок не было. Штатный abort task
`6a7fe298-3f72-485a-a81a-215b9ad70f68` закрыл тот же supervisor 8356 и
зафиксировал `failed_before_cutover`. Рабочий worker 9832, тестовый 6088
и его прежний keeper 1656 остались запущены. Task `e0efceed` восстановил
source `3d62683` в активном тестовом sourceDirectory и сохранил кандидата.

`bec8ed7` открывает аутентифицированный GUI pipe после полных проверок
и записи команды, чтобы проверка файлов не расходовала трёхсекундный таймер
чтения кадра. Повтор `ordinary-203-save-exit-3d62683-to-bec8ed7`,
task `c2163149-68df-409c-919b-501e3e089eab`, остановился до Save с
`KeyConflict: Keeper already reserved for another bootstrap payload`.
Read-only task `f76b2276` подтвердила retained reservation после аборта.
Повторная запись `1ce32b1c-98cf-479c-8512-912e15b47370` в `requested`,
без supervisor/reservation для нового ключа. Тестовых окон нет.

Коммит `179613f` проверяет занятый same-schema слот перед записью нового
запроса и сборкой. MSVC all-targets worker/updater и 16 тестов bootstrap
прошли. Подробности в `docs/analysis/updater-desktop-save-exit-203-2026-11-18.md`
ветки. Локальные receipts в `.winbridge/review-2026-11-18/gui-save-exit-*`.
Тестовые процессы 1656/6088 завершены. Task `10952083` сохранила runtime,
сверила 8492 узла и пустой Job. Архив `archived-runtime-test-1ce32b1c`
находится под прежним work root. Прежний worker state остался отдельно.
Свежий Standard `3d62683` установлен на тот же стабильный путь и проверен
task `f3621990`. После запуска пользователем через Win+R подтверждены
порт 1144, 82 байта fixture `57d21e62` и отсутствие внешнего Job
у нового worker PID 1324.

Задача `bbfa5d31-e2f5-405f-9642-e22a6d627d68` открыла тестовый
Desktop PID 11356. Key `ordinary-203-save-exit-cold-3d62683-to-179613f`,
update `3b7a102e-487e-42b4-89c1-32d59ccdd4c5`. Исходные данные
в `.winbridge/review-2026-11-18/gui-save-exit-cold203{,.log}`.
Первый cold запуск использует установленный supervisor `3d62683`.
Исправление порядка IPC находится в candidate `179613f` и требует
отдельной проверки после его загрузки. Рабочий controller на 1143,
тестовый на 1144.

Пользователь разрешил при необходимости освобождать место в
`K:\_proj-26\winbridge\cache`, очищать устаревшие записи в
`K:\_proj-26\winbridge\workspaces` и `K:\VMs\shared\WinBridge` без запроса.
Активные ресурсы, журналы и свежие доказательства прогонов сохраняются.

## 2026-11-18. Первая установка поверх legacy worker проверена на копии

В `feat/updater-legacy-bootstrap-203` (`babd47d`, worktree
`/home/user1/winbridge-legacy-bootstrap-203`) bootstrap принимает существующий
legacy runtime по точному хешу прежнего worker, после его выхода и с новой
папкой для архива. Старые заменяемые файлы сохраняются в архиве. Прежний
SQLite не перемещается, рабочий `stateDirectory` и конфигурация сохраняются.
Проверка живого `48c834c` показала, что у пользователя journal находится в
`runtime\state`, выбран `winbridge-worker.multi-controller.json` и настроено
несколько контроллеров. Рабочий runtime оставался запущенным.

На Windows `48c834c → 3d62683` прошёл в новой IPC-only копии, с настоящим
WinBridge journal внутри её runtime. Task `abcc9186-aa7c-40ed-9907-d84cd2da4075`
завершился succeeded0. Отказ с живым экземпляром, неверным хешем, защитным
маркером и вызовом fresh режима на занятом runtime подтверждён. Исходная
задача и 82 байта обоих потоков совпали. Инкарнация журнала та же, новая
задача успешна, management IPC отвечает, оба временных worker завершены.
Дополнительные проверки границ путей прошли task `a970a6c8`. Сетевой режим с
рабочим config и открытый Desktop в этом rehearsal не проверялись.

Скрипт, инструкция и pinned receipts описаны в
`docs/analysis/updater-legacy-bootstrap-203-2026-11-18.md` feature-ветки.
Локальные результаты `.winbridge/review-2026-11-18/legacy-bootstrap-*`.
Обновление реальной установки, обычный Save/Exit и проверка отказа staged
abort остаются открыты. Свободно 6521622528 байт на K: (6.07 GiB), а прошлый
полный цикл потребовал больше этого запаса над порогом 6 GiB. Перед следующим
Windows build нужно проверить и запланировать место. Для следующего gate
сохранить живой тестовый `3d62683` с keeper и рабочий worker. Окон нет.

## 2026-11-18. Два последовательных обновления в восстановленном слоте .203

После `aed8eb0 → d4a0919` обычный Standard `d4a0919 → 3d62683` прошёл через
прежний keeper на том же `K:\_proj-26\winbridge\runtime-test`. Key
`ordinary-203-d4a0919-to-wakeup-3d62683`, task
`bbd3dd52-da01-4c40-b3a9-b2b04b2720b4`, update `1b3eea41-63e0-4765-a3c2-35232fb3d751`.
Результат succeeded0, `committed/17`, `worker_confirmed/1`, actual
`verify-runtime` прошёл. Новый worker6088, keeper1656, generation
`528b1fe6-63f9-46e0-909e-c8513424dc49`, тестовая сессия
`74e7150f-9e99-4618-ae70-92f051ede00d` на1144. Прежние PID13052 и2192
отсутствуют. Runtime и keeper оставить для будущего прогона. Рабочий PID9832
продолжает отвечать на1143. Тестовых окон нет.

Сохранены две полные задачи и все83/82 байта вывода. Новая задача85187030
успешна. Долгая задача3ba533ba стартовала через153ms после приёма и отменилась.
`3d62683` будит пустую очередь после принятия работы и проверяет её раз в
секунду при отсутствии сигналов. Замеры idle20.52%/21.40% одного ядра вместо
29.71–30.06% у `d4a0919` и87.21% у `1ae8349`. Остаточная нагрузка заметна.
Поток3100 использовал2703ms за15s. Выполняемый в нём цикл требует отдельного
замера, причина ещё не подтверждена. MSVC all-targets, Linux worker182/3
ignored и Debian updater-dev687/8 ignored, schema27, прошли.

Архив `winbridge-20261118T163805Z-3d62683-fc7f4c11.zip` в shared
`WinBridge/sources/bootstrap-203-2026-11-18`, archive SHA-256
`b0a9907631de9b463b9c6057d8228bd6b5b18a38bab79a72daf269730562a263`, manifest
`3ece05668e112d952020015d608648ce5aa8c43e26c33b7f1013fae5257b1685`.
Результаты в `.winbridge/review-2026-11-18/idle-wakeup-*` и
`idle-watchdog-observation203`. `3d62683` проверен в экспериментальной ветке
`experiment/updater-idle-cadence-203`, Standard updater остаётся вне main.

Дальше приоритетны переход реальной legacy-конфигурации на проверенный комплект
в изолированном сценарии и штатный Save/Exit. Есть доказательство двух обычных
последовательных headless обновлений. Тест ошибки staged abort нужно выполнить
отдельно. Перед новой тяжёлой сборкой повторить замер K:, последнее измерение
6910164992 bytes (6.44 GiB). Отчёты, state и текущий keeper сохранить.

## 2026-11-18. Повторное обычное обновление на .203

Тестовые worker PID2960 и keeper PID18984 завершены, их Job пуст. После
отказа переноса каталога целиком task `ec31f974-38d3-4e3d-8f9f-9ab0e26506ca`
архивировал 12 записей и проверил FileID/SHA-256 для 5663 узлов дерева.
Архив `archived-runtime-test-40177111` лежит в прежнем work root
`workspaces\snapshot-fixture\workflow-validation\retained-updater-bootstrap-203-20261118`.
Журнал `40177111`, внешний state и исходники сохранены. SHA-256 сохранённой
SQLite `f93aee11eb6b5914d7c4141b1e10b30e6a4afd0e0b99d5e2ca6767d15531b8f2`.

Bootstrap `65bb567a-061d-4ac6-9e92-ef61fc2b0fbb` установил `aed8eb0` в пустой
`runtime-test`, actual `verify-runtime` прошёл. Worker подключился к1144,
generation `f9ce2319-e6fc-4d97-bf9c-b3e2ff2100ab`, journal incarnation
`728445d4-159d-4462-a544-fbc89e81618c`. Контрольная задача
`150dd38e-c3db-4d80-9ef7-fcfb261b2da5` сохранила 83 байта output и exit0.
Запрос `ordinary-203-aed8eb0-to-d4a0919` принят, task
`7f6d7523-d62e-4848-a948-e1f93a8aef7d`, update
`82b3a44c-43f4-46ca-a21a-d1165003773d`. Task завершился succeeded0.
Зафиксированы committed17 и worker_confirmed1, настоящий `verify-runtime`
прошёл. 683.314s от принятия root до подтверждения нового worker. Сейчас
`d4a0919` PID13052, keeper PID2192, generation
`3a569348-5e9d-448c-8b59-1a625a0a986d`, сессия на1144
`04107278-49ee-4505-8e52-8a78467c5923`. Инкарнация прежняя, сверены полная
исходная задача и все 83 байта вывода. Новая задача `ae06d838` успешна.
Readonly idle task `7b782ba3` за два интервала около 15s измерил 30.06% и
29.71% одного ядра (прежде 87.21%). Эксперимент снизил нагрузку, 30% в
простое оставалось проблемой. Следующее обновление через keeper и новый замер
описаны в верхнем разделе. Рабочий `48c834c` подключён к1143.

Код нового `update-abort` для `Requested/0` после staging до keeper probe
в `feat/updater-first-release-203` на `57f419a`. Сохраняет прежний worker и
его исходные дескрипторы, проверяет отсутствие supervisor/reservation.
MSVC all-targets и Debian updater-dev 687/8 ignored прошли. Этот код
ещё не исполнен на Windows. Native receipts `idle-cadence-cutover203`,
`idle-cadence-cpu203` и `idle-cadence-post-fixture203` в local review.

## 2026-11-18. Первый Standard комплект на .203

Controller .203 снова запущен, рабочий worker 48c834c подключён к1143.
`git pull --ff-only` обновил main до06dc802. Ветка .204
`origin/fix/updater-helper-diagnostics-204` на1ae8349 содержит обычный management
driver. Два Standard обновления 706575a→7814125→1ae8349 прошли в
`runtime-test-204`. Оба root committed, новый worker и CLI проверены,
второй цикл прошёл через keeper. .203 независимо сверил дважды 21 и29 файлов
из ready receipts в shared `WinBridge/installed-management-204`.
Нижние записи со статусом pending относятся к старым сценариям.

Продолжение в `feat/updater-first-release-203`, checkout
`/home/user1/winbridge-first-release-203`. Проверенный bootstrap `c4037c7`
подготовил Standard706575a в `K:\_proj-26\winbridge\runtime-test`.
Task d87467a2 прошёл `verify-runtime`, повтор2bc2fefb отказался писать
в заполненный runtime и сохранил manifest SHA. Рабочий runtime не заменялся.
Команда первоначального холодного запуска через Win+R. Статус актуального
тестового worker приведён в верхнем разделе.

```text
conhost.exe K:\_proj-26\winbridge\runtime-test\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test\winbridge-worker.local.json serve
```

Первое обновление .203 прошло в runtime-test. Test controller PID4498
слушает .203:1144. Start task64a0422b, key
`ordinary-203-706575a-to-1ae8349`, update ID
`4b0209b6-c4c6-4fbf-b010-ee61ea05fd2b`. Observer task0ebf2d1a завершился
succeeded0. Сверены committed revision17, worker_confirmed revision1 и
actual verify-runtime нового Standard1ae8349. Новый worker PID2960,
generatione801ec21, переоткрыл соединение в sessionc2942aca. Исходная задача
10a0292d и83 байта вывода совпали. Новая задача655f7631 завершилась 0.
Все receipts в `.winbridge/review-2026-11-18`. Не повторять этот Start.

Обычный GUI Save/Exit остаётся открытым. Первая попытка `b8db5921` истекла
после выдачи Save, до замены файлов. Штатный abort сохранил worker1ae8349.
Следующий запрос встретил сдвинутый source manifest. В тестовой папке
сохранена копия кандидата и восстановлен исходный manifest1ae8349, task1380c8e8.
Commit572013d отказывает при таком несовпадении до запуска helper и описывает
восстановление. Commit0b5864b требует durable worker confirmation в истории.

Последняя попытка `11d74725-8af8-4628-8526-0dff4e17d1a7` завершилась failed1.
Ключ `ordinary-203-save-exit-restored-1ae8349-to-2b6af07`, update
`40177111-9bd9-4ae4-bc34-aa78caea6de8`. Helper собран, Job пуст и процесс вышел.
Журнал показывает `Requested/0`, подготовка получила `Bootstrap Store
busy/poisoned`. Папка нового supervisor создана, stdout/stderr пусты,
Desktop PID17000 отсутствовал. На момент наблюдения отвечал 1ae8349, keeper18984
был жив. Установленный рабочий worker PID9832 на 1143 сохранён. Слот удерживал
исходную попытку: в этой версии `update-abort` требовал acknowledged supervisor.
Использовать сохранённые `save-exit-runtime-retry-v3` и
`bootstrap-contention-observation` из `.winbridge/review-2026-11-18`.
Не начинать новый Start поверх текущего root и не править журнал вручную.

В `feat/updater-first-release-203` на `aed8eb0` подготовительная проверка
кратко ждёт временно занятый Store до keeper probe. Повторяется только чтение
текущего состояния. Callback внутри SQL с прежними неблокирующими проверками.
Пять Linux bootstrap-тестов и Windows MSVC all-targets check прошли.
Финальный Debian updater-dev для `aed8eb0` прошёл 687 тестов, 8 ignored,
schema 27. Отчёт `final-updater-dev/report.json` в local review.
Первая Windows-сборка `67b400d1` собрала все EXE, её внешний проверяющий
скрипт ожидал статус `verified` вместо `built`. Readonly task `433e3aa7`
перечитал отчёт и проверил все четыре файла без пересборки, exit0.
Готовый комплект Windows находится под
`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\retained-updater-bootstrap-203-aed8eb0`.
Использовать `baseline\winbridge` и `candidate` для пустого runtime после
архивирования старого тестового слота. SHA-256 `candidate-report.json`
`c9b73cde00a487679f41077c4751695ef14e2ebf21a9ab5d2363d7058afe796f`.
`next-baseline-pin.json` и `verify-next-baseline/result.json` в local review.
Windows build и чтение артефактов не запускали новый worker и Desktop.

До первой рабочей поставки нужны проверенный переход существующей установки
с её state, понятная остановка до замены и проверка CPU после активации.
На `runtime-test` воспроизведено 87.21% одного ядра в простое. Гипотеза и
ограниченный эксперимент на `experiment/updater-idle-cadence-203` на `d4a0919`,
без Windows подтверждения. Кандидат отличается от `aed8eb0` только изменением
idle и его описанием. Оба исходника в `WinBridge/sources/bootstrap-203-2026-11-18`,
пины в `next-baseline-pin.json` и `idle-candidate-pin.json`. На следующем
headless update можно измерить idle, запуск и отмену задачи, затем повторить
обновление через keeper. Если первый релиз ограничен закрытым Desktop, это
должно быть явным условием. Автооткрытие Desktop и будущие схемы отложены.
Старый тестовый слот сохранён, следующий update описан в верхнем разделе.
Для отдельного GUI gate проверить Save/Exit на новом baseline.
Подробности в `docs/analysis/updater-first-release-203-2026-11-18.md` ветки
`feat/updater-first-release-203`.

2026-11-15/.204: headless native cutover source d93c055 ПРОВЕРЕН.
Task9bc1ff5f-f08b-4840-91e2-5c6d0b994488 SUCCEEDED/0, raw report passed=true,
SHAa77b1df3,151 files twice,384 native test executions/71 commands. Оба update
цикла, actual connections, queue single effect, original4 Jobs retirement,
2 blocked GUI Jobs и автоматический archive12 прошли. Runtime-test-204 свободен;
рабочий worker48/gen3d78c949 и controller4117 оставить, тестовых окон нет.
Первый outer Python audit завершился ошибкой устаревшего resident-os-peer count;
исходные stderr/report сохранены. SDK27 reader теперь требует2 named peer tests
и1 exact ignored child helper; frozen older defaults неизменны. Readonly повтор
по НЕИЗМЕНЁННОМУ raw dataset прошёл:102+15+10+7 negative audits, fullMain33=true.
Final receipt: main .winbridge/review-204-2026-11-14/headless-second-reviewed-audit-final.json.

Следующий этап — normal parent/management entry и genuine Standard production
positive. Его automatic continuation сохранён отдельно в
feat/updater-production-coordinator-204 (worktree /home/user1/winbridge-production-coordinator-204):
676 updater-dev и1398 full Linux tests, Rust/UI и Standard Linux/MSVC Clippy passed,
но новый control на Windows НЕ исполнялся; public install и advertised execution
contracts остаются off/None. Не выдавать isolated-v13 gate выше за production v19.
[Точный результат и timings](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204: второй clean full headless Main33 d93c055 RUNNING.
Task9bc1ff5f-f08b-4840-91e2-5c6d0b994488, run20261115-200554-2c264f4c,
aux controller84536/.204:1144; run-info в .winbridge/update-preparation/
main33-204-20261115-200554-2c264f4c/ headless worktree. Наблюдать эту же попытку,
не запускать повторно. Архив source c11b0859/manifest2dc51a13, genuine B/C прежние.
Result pending. Обычный worker48 и controller4117 остаются работать.

2026-11-15/.204: первый full headless Main33 task8d207c36 завершён FAILED/1,
не возобновлять. Raw report12f137f5,88 файлов проверены дважды; установка/замена
не началась. Причина — fixture принимала доставленный reply с error за разрешение
GUI Save. Исправлены чтение application error и сохранение первичной причины;
reader теперь требует полный отказ и неизменность исходного headless reply.
Clippy Linux/MSVC all-target и3 headless/16 graph/3 wiring Python tests passed.
Архив исходного слота taskb438df79 SUCCEEDED/0:12 записей/282486897 bytes,
все FileIDs/bytes сохранены,0 удалений; slot готов для новой обычной reservation.
Следом новый clean full Main33; прежний task не повторять.
WIP автоматического continuation отдельно в /home/user1/winbridge-production-coordinator-204,
feat/updater-production-coordinator-204: НЕ проверен, в main не переносить.

2026-11-15/.204: full headless Main33 source ba8fa53 ЗАПУЩЕН, результат pending.
Original task8d207c36-30b5-4b17-b54c-eaa38f3365bd, run20261115-161111-557e7aee;
не отправлять повторно. Run-info в .winbridge/update-preparation/main33-204-
20261115-161111-557e7aee/ текущего headless worktree; aux controller76777/.204:1144.
Первые native actor6+SQL1 прошли; original physical cutover ещё не подтверждён.
Тот же A archive84d97841, genuine B30f3657/C8ce9dc4, fixed runtime-test-204;
обычный controller4117/.1143 и worker48/gen3d78c949 остаются прежними.

2026-11-15/.204 latest WIP: подготовлен worker19-updater27-headless Main33:
real original-parent PrepareHeadless→blocked actual GUI launches→native replacement,
separate headless archive/reader. MSVC/Linux Clippy,3 new reader/16 graph/3 wiring
и23 actual Windows archive checks passed. Full headless пока НЕ запускался;
public install/Standard positive pending. Source worktree
/home/user1/winbridge-headless-disposition-204, branch feat/updater-headless-disposition-204.
[Scope/proof](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 latest WIP: headless actor c120dc7 прошёл672 Linux tests,
strict Linux/MSVC Clippy и5 actual Windows actor/SQL checks (report02b7501d).
Follow-up добавляет private PrepareHeadless с exact-request dedup, без GUI Save/Exit,
передачу original guard в v13/v19; Clippy Linux/MSVC и contracts passed. Новый7-test
subset и actual headless cutover пока pending; full/standard production не доказаны.
Main6207252 остаётся проверенным GUI isolated execution, public install off.
[Evidence и следующий native шаг](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 WIP в feat/updater-headless-disposition-204: headless original
custody подключена к production admission→drain→replacement, пустая/переданная
custody не даёт legacy fallback или GUI Start. Linux/MSVC all-target Clippy passed;
native5 actor/SQL и настоящий headless/standard-production gate ещё pending.
Public install и advertised driver capabilities сохранены. Main6207252 ниже
подтверждает GUI isolated execution, не готовность этого нового headless пути.
[Текущая граница](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204: original Desktop read cohort→replacement→activation→keeper
проверен реальным Windows-сценарием source969ca77. Оба последовательных workflow,
Save/Exit скрытого GUI в первом цикле,5/5 native moves в каждом, новые реальные
controller sessions, finalization, keeper/bootstrap и сохранность очереди прошли.
377 native tests/69 commands дали exit0. Независимый execution reader подтвердил
102 corruption refusals,15 original-session и10 marker audits; worker17→19
проверен отдельно как cold migration. Linux updater-dev671 tests/8ignored passed.

ВАЖНО: внешний full Main33 report НЕ passed: после исполнения архиватор ошибочно
сравнил K:\... и Rust \\?\K:\... как разные пути. Raw report881e7a47 сохранён
неизменным,141 файлов проверены дважды; original task6ae861d0/run20261115-104327-eb51a503
завершён failed/1. Отдельно исправлены нормализация/20 Windows archive checks и
явный schema27 support reader. Original execution proof восстановлен readonly,
не запуском workflow. Execution audit прошёл; он не меняет failed full report.
Разрешённый архив task8f13cd8f сохранил13 записей/643890222 bytes, все FileID/hash;
исходные4 Jobs и GUI Job пусты, fixed runtime-test-204 содержит только два ownership
файла и свободен для НОВОЙ reservation. Журналы/пути внутри архива не переписаны.

Обычный worker48/gen3d78c949 здоров, idle0, controller4117/.204:1143 работает.
Aux controller60387 завершён, тестовых окон/процессов не осталось. Рабочий worker
оставить запущенным. User permission на все3 test runtime folders сохраняется.

Следующий обязательный шаг — production compatible-drain и явный headless
admission. WIP отдельно в feat/updater-headless-disposition-204 (feecfae/bd7ed68):
original headless gate/config/process/image custody и replacement factory есть,
MSVC Clippy/SQL regression passed; headless actor routing/native proof ещё pending.
GUI automatic reopen отложен: после успешного commit Desktop пока открывают вручную.
Public install остаётся off; isolated v13 proof не означает production v19 readiness.
[Точные evidence, ошибки и время](../../analysis/updater-desktop-cohort-204-2026-11-14.md).
Следующие датированные записи исторические; не повторять их завершённые tasks.

2026-11-15/.204: GUI Main33 source3b3625e FAILED в test observer после
реальной замены5/5 файлов, до activation. Taska54386d1-d4e3-4bf0-a747-a82d73270361,
run20261115-094035-ef4235d4 terminal;86 verified files, reportSHAab6aef1bd3e11896d37d3b08ef559772e140ebc86cd58aa167655f555373cfab.
GUI Save/Exit, drain, old-worker exit, backup и FilesMoved22 прошли. Observer
ошибочно открывал Desktop DATA под намеренным write/image exclusion и получил32.
Исправление WIP: metadata-only до retirement, actual hashes только после original
finalization verificationPinsRetired; проверены scope/time/command correlation.
Production owner sharing не менять. MSVC Clippy и16 reader tests passed;
следующий короткий native gate --ObserverOnly (2 tests, no GUI/network), затем
полный GUI Main33 заново. Не считать runtime-test-204 свободным: сначала original
Jobs/processes и разрешённый поэлементный архив текущей неудачной попытки.
[Подробности](../../analysis/updater-desktop-cohort-204-2026-11-14.md).

Исправлен неправильный уровень Desktop gate: реальный lease лежит в update-state,
а EXE и saved state — в runtime. Native6 primitive tests +18 archive checks passed,
report0aef67e1. Public install off; core WIP в feat/updater-desktop-cohort-204.
User2026-11-15 разрешил без повторного согласования перенос/очистку runtime-test,
runtime-test-204 и runtime-test-205; записано в AGENTS.md/main dfde372.
Проверки leases/ownership/actual Job exit остаются обязательными.

Failed runtime предыдущего taskc13bdfb1 перенесён поэлементно, task
bbd0b686-a4fa-410c-8125-2b3d9351b3e2 succeeded0:13 entries/281724776 total bytes,
исходные FileIDs/bytes/hash сохранены. Архив в retained-main33-204-
20261115-041008-c2c74886/runtime-failed-0d973cf9-410f-4e07-a18d-2dee05f6063f;
два постоянных ownership файла оставлены для новой обычной reservation.
Raw archiveSHAeb5c98778d7ce30c98336b0d9e5a2840e36d0610ce26ae6202509826fbb1a7bb.
Working worker48/gen3d78c949 и controller4117 не менялись.
[Подробности, proof и ограничения](../../analysis/updater-desktop-cohort-204-2026-11-14.md).

2026-11-14/.204: SDK27 Desktop-изменения .205 интегрированы с актуальным main.
Объединённый код:1391 Rust tests/19ignored/143groups, contracts/TS/UI,
Linux+MSVC all-target Clippy и fmt прошли. Исправлен риск несохранённых правок:
ошибка initial Desktop status IPC больше не открывает редактирование после reload;
ошибка видна, подтверждённый Released снимает блокировку, команды не повторяются.
Regression падает на прежнем hook и проходит на новом; включён в full local.
Сохранены main fixes для directory sharing, build identity и save queue.
Native Windows30f3657 full тоже passed: task30d51b23/run20261114-233900-3b721644,
71 verified files; updater604, worker-control36, runtime_files14. Worker48 после
прогона здоров/idle0, generation3d78c949. Public installation не включена.
Следующий шаг — полный Desktop read-cohort→replacement→activation/launch handoff,
WIP отдельно в feat/updater-desktop-cohort-204. Дополнительные fault permutations,
широкий рефакторинг и косметика отложены. Рабочий worker48 не менялся;
контроллер .204 PID4117 запущен. Использовать runtime-test-204, не205.
[Ревью, приоритеты и точные проверки](../../analysis/updater-review-204-2026-11-14.md).

2026-11-14/.204: review выявил нехватку места между стадиями локального
full runner. Начальных13,622,063,104 bytes хватило для build, но после compile/tests
осталось2,085,097,472;14 preimage/preparation tests корректно отказали ниже6GiB.
Runner теперь проверяет резерв перед КАЖДОЙ следующей стадией, сохраняет
before/after bytes и blockedBefore вместо запуска нового тяжёлого этапа.
Regression suite16/16 passed. Удалены165 старых воспроизводимых Debian test
executables, контроллер/runtime/журналы/отчёты сохранены; свободно22GiB.
SDK27 review и Desktop read-cohort разрабатываются в отдельных ветках;
полная установка updater по-прежнему не заявлена.

2026-11-13/.205: mapping fix882def1 **Windows full passed** (71 files twice,
14 runtime_files tests); исходные mapped-view bytes подтверждают corrected
owner error32 и original cleanup. Два Linux full reports failed на fixtures,
не объявлены passed. Follow-up8ce9dc4 (test/desktop-drain-lost-ack-205) исправляет
только fixture inputs и добавляет потерю ACK-body; сейчас выполняются новые
full gates, native original task04023915. GUI fault пока не исполнен.
[Текущие метаданные и дальнейшие шаги](../../plans/worker-self-update/desktop-continuation-205-2026-11-13.md).

2026-11-13/.205: после main hotfix продолжается SDK27 в отдельных ветках.
**Actual GUI Save/Exit→drain→abort→reopen прошёл** для963990d:42 files twice,
full component71 files twice; original custody пережила Quiesced, новые GUI
отказали, duplicate drain no-op. Затем isolated SEC_IMAGE experiment выявил,
что старый READ+DELETE owner не исключал уже существующий image mapping.
Исправление882def1 проходит новые full gates; native original task03512fa6
ещё pending, не повторять. Main code остаётся SDK26, GUI replacement/keeper
не объявлены готовыми. Обычные worker48 и controller3896 оставлены работать.
[Точные ветки, proof и текущая попытка](../../plans/worker-self-update/desktop-continuation-205-2026-11-13.md).

2026-11-13/.205: **исправление Windows directory sharing завершено и проверено**.
Metadata-only handles не блокировали rename/delete. Общий Rust directory pin и
оба C# helper теперь используют FILE_LIST_DIRECTORY|FILE_READ_ATTRIBUTES с
запретом DELETE sharing. Исправлены ancestor/runtime/state/backup pins, архиватор
тестового runtime и compiler source mirror. Результат подтверждён реальными
Windows rename/DELETE проверками; child writes/listing остаются доступны.

SDK26 source5a5c6e4: full Linux1333/18ignored/140groups + contracts/TS/UI,
MSVC all-target Clippy; full Windows31 files twice, report8bb0114b.
Archive935c963: native15 checks passed; compiler87468cd: native3 checks passed.
Combined87468cd: fresh Windows full31 files twice, report228ff995; same709 Rust
inputs as the Linux-validated source. Public install remains disabled.

**Main33 SDK26 passed**: task7d33f6c4-7f05-43ff-bc2b-469fb31b6dcf,
run20261113-202021-691f3af0, fixed runtime-test-205, A87468cd/B935c963/C5a5c6e4.
Both real5/5 replacements, Ready/StateOwned, actual controller connections,
lifetime/finalization/keeper, second-generation bootstrap and queue conservation
passed.144 report files verified twice;102 graph,15 original-session,10 marker
and7 desktop-publication negative audits passed. ReportSHA
0d52c82f47c4a1de7ff6f1d7599983dca5148ba2894adcb13fa4010c2547c113.
Four original Jobs retired;10-entry runtime archive retained, planSHA6b3a7094.
Windows24572514304→17353924608 bytes; Debian7414202368→7408316416.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged. Aux281877
stopped cleanly; ordinary controller3896/.205:1143 stays running. No test windows.
Old204 contexts untouched; no Windows validation directory cleanup or system /
firewall change. Genuine SDK25/26 guards unchanged, no source metadata override.

This closes the directory-sharing review fix, not the entire updater. Production
admission remains false. SDK27 GUI/desktop image exclusion/keeper/launcher work
stays on its separate branches; mandatory headless disposition and original typed
custody handoff still need implementation and genuine compatibility coverage.
[Полный отчёт](../../plans/worker-self-update/directory-sharing-review-proof-205-2026-11-13.md).

2026-11-13/.205: review fix WIP отдельно от GUI/SDK27:
fix/windows-directory-pin-main-205. Metadata-only Windows directory handles
не обеспечивали заявленный no-delete/rename sharing. Общий directory pin теперь
использует FILE_LIST_DIRECTORY; добавлены реальные Windows регрессии и full
selectors для source_files/runtime_files. Собственный полный прогон этого main-
снимка ещё нужен; ранние результаты SDK27 не подменяют его. Public install off.
[План](../../plans/worker-self-update/directory-pin-main-205-2026-11-13.md).

2026-11-13/.205: independent renderer save race fix: close синхронно запрещает
новые queue admissions до await всех scopes. Late callback больше не создаёт
запись после snapshot pending saves. Failed scope сохраняется до явной новой
записи той же scope; timeout не отменяет/не повторяет исходную запись.
Это только UI queue fix: IPC companion_close/backend и SDK26 сохранены.
npm run test:desktop-save-queue, TypeScript и build:ui прошли; проверены late
admission, failed scopes, stale release и unknown write без повторного dispatch. GUI receiver/SQL27 эксперименты остаются вне main.

2026-11-13/.205: WIP **Desktop drain ACK-body loss** в отдельной ветке
test/desktop-drain-lost-ack-205. Private actual GUI fixture посылает один original
frame, читает только bounded response header и закрывает body, затем наблюдает
ту же попытку до Quiesced без повторной отправки. Reader связывает byte counts
и exact original parent/server с root/outbox/3 receipts.2 data-only tests и38
negative cases passed; new MSVC/full/native fault validation pending.
Base882def1 mapping fix gates отдельно pending; ничего не объявлено production-ready.
[Scope и исходная попытка](../../plans/worker-self-update/desktop-drain-lost-ack-205-2026-11-13.md).

2026-11-13/.205: **review found preexisting image-mapping gap**, isolated
native experiment0f0c9ca/taskb152dc6f succeeded0,10 files twice. Existing actual
OwnedDesktopImage READ+DELETE opened while SEC_IMAGE view remained mapped with
file handles closed. WRITE_DATA refused native32; after original Unmap owner
acquired and denied loader. Fix WIP in fix/desktop-mapped-image-custody-205 adds
WRITE_DATA only to typed Desktop exclusion; no byte writes, generic move unchanged.
New regression compares legacy control and actual corrected type. New full gates
pending; no replacement/keeper/install permission enabled.
[Experiment and evidence](../../plans/worker-self-update/desktop-write-owner-experiment-205-2026-11-13.md).

2026-11-13/.205: **Desktop Exit → drain → abort → reopen native proof passed**
для963990d, отдельная feat/updater-desktop-quiescence-205. Native full task
2162c96a/run20261113-214352-a35cd1a3 succeeded0,71 files twice,
report40ed3cd5e33ad3caf89997a168925120b43acee9d461b82b5e6735fddf27cb67.
Actual GUI task7ad7e605/run20261114-001829-ba69acf8 succeeded0,42 files twice,
report21c78fa0a60ba32208f9b9aa0e7bdbb4d49501925466413c7ee6b9fba7fd30c2.
Оба early drain отказали до SQL/worker mutation; original GUI kernel Exited,
resident process/state/launch/image custody пережила root10→12/Quiesced,
3 original receipts и duplicate no-op проверены. Gate отказал foreground/background;
original abort из Quiesced подтвердил Released/Stopped; reopen восстановил формы.
Local1391/19ignored/143groups+contracts/TS/UI, strict MSVC Clippy passed.
Все owned GUI/worker Jobs retired, обычный worker48/gen24c3972c active0 здоров,
controller3896 продолжает работать. Windows GUI16979894272→16261308416 bytes.
ReplaceRuntime/keeper для Desktop всё ещё закрыты, headless/launcher/SDK
compatibility/public install не завершены. Эксперимент существующего SEC_IMAGE
mapping сохранён отдельно в experiment/desktop-write-owner-205, native ещё pending.
[Proof и ограничения](../../plans/worker-self-update/desktop-quiescence-205-2026-11-13.md).

2026-11-13/.205: **Desktop Exit → drain custody WIP**, отдельная ветка
feat/updater-desktop-quiescence-205. Ранний drain блокируется до SQL/worker
mutation; исходный driver после физического Exit потребляется в resident
quiescence, сохраняющий process/state/launch/image handles при смене root.
Compatible drain с Desktop пока закрыт. ReplaceRuntime/keeper по-прежнему закрыты.
MSVC strict all-target Clippy и reader regressions passed; full/native GUI pending.
Main ad093c3 имеет завершённый SDK26 directory-sharing hotfix и Main33 proof.
[План и ограничения](../../plans/worker-self-update/desktop-quiescence-205-2026-11-13.md).

2026-11-13/.205: **b86d6a6 directory pin full gate passed**.
Native task89c55689-b3e4-457c-bc93-692f00be87b1/run20261113-193302-d6d40f8d
succeeded0;71 files verified twice, reportSHA16169a3864cd59f69ba99e790f9b1573e2d79ed10c6aac056e834c0c0f8ae663.
Windows directory5 and runtime move13 tests passed, updater604, publication20,
worker-control36 and every selected component/GUI-link/build check passed.
Metadata-only control allowed rename, corrected pins denied actual DELETE and
rename at each tested ancestor. No GUI/network/install. Ordinary worker48/
gen24c3972c active0 healthy connected unchanged. Windows26066313216→25541279744.
Local1391/19ignored/143groups+contracts/TS/UI passed;
Debian7462670336→7263432704. MSVC all-target platform/updater/worker Clippy passed.
Independent main-baseline core fix5a5c6e4 now has own full task4b8dc8e9/
run20261113-194905-45f6d02f pending. Related C# archive PinDirectory metadata-only
bug fixed separately935c963, native policy/Main33 proof still pending. Main remains
23eb932; no desktop/keeper/launcher handoff or public installation claim.

2026-11-13/.205: review found metadata-only directory handles did not enforce
claimed no-delete/rename sharing. fix/windows-directory-pin-sharing-205 requests
FILE_LIST_DIRECTORY for actual sharing participation in common ancestor/runtime,
shutdown and backup-parent pins. Native regressions and full selector added;
new validation pending, no old proof credited to this fix. Rejected metadata-only
read-transfer prototype remains only on experiment/desktop-metadata-transfer-205.
[Plan](../../plans/worker-self-update/directory-pin-sharing-205-2026-11-13.md).

2026-11-13/.205: new file-custody primitive WIP in
feat/updater-desktop-move-exclusion-205: OwnedDesktopImage excludes new data/loader
opens and performs the one original-handle rename, with same-handle hashing and
attributes-only name/ID revalidation. Generic read handoff refuses to drop that
exclusion. New real loader/move/rebind tests added to full profile; final checks
pending. Replacement/keeper still blocked; no new runtime/GUI/install claim.
[Plan](../../plans/worker-self-update/desktop-move-exclusion-205-2026-11-13.md).


2026-11-13/.205: **actual GUI Save/Exit/reopen gate passed for ffdae15**.
Task391a7787-f0f1-47ef-9aa1-cfe1a9b5a92f/run20261113-184502-47aec425
succeeded0.39 public report files verified twice, independent original-chain
verifier passed; reportSHA62710f1811588d8177139284eef765556e60df619e267ae3044526cadda34f06.
Correct-nonce wrong OS parent refused before SQL; actual Unicode command,
delivery, named/raw workflow and preferences queued behind held first save ACK;
visible WaitingFrontend/closed admission and visible actual Saved confirmed.
Separate original-parent Exit reached original kernel Exited +held exclusive
launch gate. Foreground/background launches refused while gate held. Original
abort confirmed Released worker lease and supervisor exit; reopened actual DOM
and scoped state restored; normal quit left worker generation/task count intact.
Original GUI/worker Jobs empty confirmed. Windows27453235200→26747748352 bytes.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged; no test windows
remain. No network/installation/genuine SDK25/26 compatibility claim. Public
install and prepareExitContract remain disabled/null. GUI reload/lost-ACK faults,
mandatory headless disposition, continuous old/new image exclusions through
cutover and typed keeper/launcher custody handoff remain unfinished.


2026-11-13/.205: **ffdae15 full component gate passed**. Native task
494445c0/run20261113-182935-9b22e3b7 succeeded0;67 files verified twice,
reportSHAe61b73c5d023061d47ae454380dbac8573ed4e68e410f161477b7b117516e169.
Frozen archive/profile, role provenance and query effects passed; all selected
tests/builds passed, no GUI/network/install. Local1391/19ignored/143groups plus
contracts/TS/UI passed. Debian7843053568→7842201600; Windows27683356672→27546112000.
Ordinary gen24c3972c active0 healthy unchanged after full. Browser regression
executes the exact included native selection JS and passed separately.
Fresh GUI task391a7787/run20261113-184502-47aec425 is RUNNING; only its future
terminal/native report may establish actual Save/Exit/reopen. Product source
stays exact ffdae15; independently hashed PS harness77ea2a55 is retained in
original request metadata. No component result substitutes for this GUI gate.


2026-11-13/.205: actual GUI f41e58d attempt9768ae93/run20261113-180409-8743ffaa
reached real queues/admission closure/visible backend Saved, then refused exact
form validation: deliveryDrafts was empty. GUI exited1; original abort/Released
worker lease/supervisor Stopped and whole owned root Job cleanup confirmed.
25 failed-report files verified twice, reportSHA058329e55554b720ed1edb879e4e394af5ca69b96f4f03919c15ef3b1dcb4367.
No updater Exit/install/network claim; ordinary worker/controller unchanged.
Read-only byte/Base64 diagnostics confirmed Unicode intact; native state log
showed command/workflow/preferences writes but no delivery handler invocation.
Browser reproduction with full UI and a held save ACK selected a hidden foreign
Mantine option. Scrolling +visible aria-controls-owned list fixed it and produced
the real delivery write. Native test helper now uses the same checked expression
and verifies actual controlled input value before admitting updater Save.
Corrected source in fix/updater-desktop-select-probe-205 still needs full/native
and a fresh GUI scenario. No persistence/root/lease/ownership guard is weakened.


2026-11-13/.205: **f41e58d full component gate passed**: native task
4e695da6/run20261113-174305-1619b70f succeeded0;67 files twice, report
1ad998714db22d780b4ca86ea634ee92ea8445787c82746befcb2c5fc2aa769c.
Local1391/19ignored/143groups+contracts/TS/UI passed. Debian8062955520→8058363904;
Windows30923132928→30452080640. Ordinary gen24c3972c active0 healthy unchanged.
Actual GUI attemptb1b05f15/run20261113-175910-d4a7ec04 failed BEFORE copied
worker/GUI start: mutable Cargo cache image changed after full-gate queries.
Its one failed report verified twice, SHAf87c6c75; no owned GUI/worker launched.
Follow-up fix/updater-desktop-harness-copy-205 copies the stable original full-
gate query images instead. Product baseline/candidate remain exact f41e58d;
independent harness/library delivery is separated from unchanged source inputs,
with executed PS bytes SHA256 recorded in original task metadata and report.
No root/lease/ownership/profile guard is relaxed. New actual GUI proof pending.


2026-11-13/.205: **0cb5082 full component gate passed**, actual GUI not run.
Native9db5ae4e/run20261113-172453-0a2b8d4c succeeded0;67 report files verified
twice, reportSHAf97f723d7d474ab036ec28a8c33e307b501132b45b0830143a5349d60a533b30.
All frozen-profile selections/provenance/query effects passed, including native
GUI fixture link and Tauri builds; no GUI/network/install. Local1391/19ignored/
143groups plus contracts/TS/UI passed. Debian8242884608→8059654144 bytes;
Windows31634829312→31021916160. Ordinary gen24c3972c active0 healthy unchanged.
Pre-GUI review found missing Executable selector and invalid fixture Stop with
outstanding source lease. Follow-up in fix/updater-desktop-native-proof-205 adds
actual selector/readiness, original abort+Released lease teardown, and stricter
independent report lineage checks. This corrected source still needs full/native
and actual GUI execution. Main23eb932 remains unchanged.


2026-11-13/.205: actual GUI save/exit fixture source WIP in separate
feat/updater-desktop-native-205. Real DOM queues/held ACK/wrong parent,
Save→visible Saved→separate Exit→held gate→reopen. Uses real clean candidate
build/helpers without installation/network. New full and actual GUI execution
still pending; previous47c6934 component proof does not cover this source.
[Plan](../../plans/worker-self-update/desktop-native-205-2026-11-13.md).


2026-11-13/.205: **47c6934 full component gate passed**. Native task
1f5325db-eede-4296-b862-75534d85f2d8/run20261113-113106-74795770 succeeded0;
65 файлов проверены дважды, report SHA256
0b2d9821b3e5e0557841e767fbae2362cf986f1f0c16d6c6c1f90188b24e9868.
Frozen archive/profile, all role provenance and query effects independently checked.
Updater602, worker-control36, desktop core12/file7/coupled3, parent protocol1,
Tauri session2 and all selected tests/builds passed. GUI/network/install false;
prepareExitContract=null. Ordinary worker gen24c3972c active0 unchanged.
Actual GUI scenario is separate WIP in feat/updater-desktop-native-205; this
component proof does not cover its new hooks or real Save/Exit/reopen behavior.


2026-11-13/.205: feat/updater-desktop-driver-205 добавляет original supervisor
Save/Exit driver +physical Exited writer через borrowed kernel/file/gate guard,
отдельный authenticated parent mailbox. No replay/renewal/cold grant; opted-in
ReplaceRuntime/keeper retirement пока блокируются до typed custody transfer.
Protocol1, Linux/MSVC all-target Clippy, TS/UI passed; новый native full и actual
GUI workflow ещё нужны. GUI receiver basea0d40e9 full63 закрыт отдельно; main23eb932
не содержит driver/schema27. [План](../../plans/worker-self-update/desktop-driver-205-2026-11-13.md).


2026-11-13/.205: **a0d40e9 full Windows component gate passed**:
5946ecc4/run20261113-104327-5ac94e40 succeeded0,63 файлов дважды,
report0e1f6770; updater602/control36/origin8, GUI build и все selectors passed.
Local747eb70 full1390/19ignored/142groups+contracts/TS/UI passed; две последующие
правки Windows-only проверены native. Query prepareExitContract=null,
GUI/network/install false. Ordinary worker48c834c/gen24c3972c active0 healthy.
Далее feat/updater-desktop-driver-205: original kernel/file/gate driver и parent
mailbox source WIP, ещё без native/actual GUI proof. Эти изменения НЕ входят в
validated a0d40e9; main23eb932 содержит только независимый renderer queue fix.


2026-11-13/.205: native9b60caf/21184576 (run20261113-103416-1d30e3fd) прошёл
workspace/Tauri compile +session/protocol/control tests, затем updater lib-test
compile failed: Windows-only native_revalidation потерял parent Serialize import
после DTO move. В тесте добавлен явный импорт, selectors/guards сохранены.
Новый full ещё нужен; предыдущие failures сохранены. Source fix остаётся вне main.


2026-11-13/.205: fix в отдельной `fix/updater-desktop-worker-binding-205`, checkout
`/home/user1/winbridge-desktop-binding-205`, основа747eb70. Его native full
2b9fd94c/run20261113-102752-f237710f failed при initial workspace compile:
E0063, независимый ConfiguredWorkerObservation не заполнил update-control endpoint.
3 failed-report файла дважды проверены, report b5d2b1b1; GUI/install не запускались.
Endpoint теперь выводится из pinned physical worker config/stateDirectory и actual
normal server generation; caller endpoint не принимается. Normal endpoint/instance
сверяются с тем же config. Новый native full ещё не запускался; исправление не
объявлять проверенным по старому51e6c0a. Linux full747eb70 продолжает original run.


2026-11-13/.205: продолжение в `feat/updater-desktop-prepare-auth-205`, checkout
`/home/user1/winbridge-desktop-prepare-auth-205`, основа51e6c0a. Предыдущий full
97ecc0bc закрыт:61 файлов дважды/report c7152356, local1387. Новая ветка добавляет
broker v2 committed-intent inspection, GUI receiver + frontend drainage/status,
независимый startup configured-worker handle и manifest/image pins. Это WIP:
parent route/physical exit writer/cutover/launcher не подключены; support=null.
Protocol1/wire3/origin8 tests после shared DTO переноса прошли; Linux
all-target updater/worker Clippy после переноса passed. Локальные focused проверки завершены;
Windows компиляция нового receiver/GUI и actual GUI workflow ещё не подтверждены.
[План](../../plans/worker-self-update/desktop-prepare-auth-205-2026-11-13.md).


2026-11-13/.205: новый эксперимент `feat/updater-desktop-prepare-205`, checkout
`/home/user1/winbridge-desktop-prepare-205`, продолжает clean SDK27 `1e9b7c4`.
Предыдущий SDK27 full Windows gate **закрыт**: task616d5d30/run20261113-090838-e19e5043,
57 файлов дважды, updater600/control36; query prepareExitContract=null,
без GUI/network/install. Это не доказательство новых изменений этой ветки.
Новые изменения: recovery/abort до ExitIssued под тем же SQLite writer lock,
оригинальный read handle формы, materialize/flush/deny-write/delete file pin,
общий владелец file pin + store freeze и синхронная renderer save queue.
Обычный quit использует новый объект; updater receiver/auth ещё не подключён.
Linux platform7/core12/renderer queue, TypeScript/build UI и platform/core MSVC
Clippy и coupled custody3 прошли. Desktop MSVC остановлен отсутствующим
Debian llvm-rc до компиляции приложения; дальше нужен actual Windows full.
[Актуальный план и границы](../../plans/worker-self-update/desktop-prepare-205-2026-11-13.md).


Дата: 2026-11-13, .205. Полная цель — автоматическое обновление worker/desktop
на постоянных путях с понятными уведомлениями, проверками, восстановлением и
ручными действиями только после ошибки. Она **не завершена**, public install off.
[Полный план U0–U4](../../plans/worker-self-update/README.md),
[архитектурные требования](../../architecture.md), [UX](../../ux.md).

## Возобновление .205, 2026-11-12

2026-11-13 latest: SDK27 prototype1e9b7c4 full Windows task616d5d30/
run20261113-090838-e19e5043 PASSED0,57 files twice/frozen profile/effects/provenance.
600 updater/36control/7origin/3book/2Tauri server/allCLI/desktop builds passed.
ReportSHA8d72af92fc185decf2ed95b1a685abd8d65a3e7b796ef9a6b3385d058b75dd6e.
No GUI/network/install; prepareExitContract=null. Ordinary worker48/gen24c… idle0,
errors=null; worker/controller3896 оставить. Frozen context/audit в exit checkout
.winbridge/updater-dev/20261113-090838-e19e5043/accepted-run-info.json и
.winbridge/desktop-exit-205-20261112/schema27-full-native-audit.json.
Local full7d1374/19ignored/141 groups+contracts/TS/UI и Linux/MSVC Clippy passed.
Earlier2cb6c637 failed20min task timeout: cleanup/source48 ProcessTreeEmpty и
readonly9c414250 cache leases/processes=[] подтверждены;46 partial logs verified
separately. Full budget fix main6479cab даёт30min, daily20/startup deadlines прежние.
SDK27/outbox в main не переносился; следующая feat/updater-desktop-prepare-205
от1e9b7c4 содержит UNVALIDATED recovery/freeze-handle WIP дляactual GUI save,
не подтверждённый этим gate. Parent route/save/physical exit/gates/launcher и
настоящая SDK compatibility впереди. Старые ACTIVE ниже — история, не replay.


Common cache fix также в main db26a09: protocol теперь watches workspace env/src.
Это устраняет выбор старого DTO artifact после переключения веток с общим target.
Actual SAME-target main db26a09/schema26/dirty=false →experimental7d3368f/schema27/
dirty=false/compile0 подтверждены; source schema27/outbox в main НЕ переносился.
Prototype current official local full-7d3368f running. FULL Windows task
2cb6c637-2abe-4c91-8f39-671b75bafe42/run20261112-231911-49ad582e RUNNING,
original context в /home/user1/winbridge-desktop-exit-205/.winbridge/updater-dev/
20261112-231911-49ad582e/accepted-run-info.json, observer64035. Не повторять.
Clean source7d3368f, archive WinBridge/sources/desktop-exit-ledger-205-2026-11-12/
winbridge-20261112T231828Z-7d3368f-2177854d.zip,
SHA06fa7fb8befb70ea6e8fd4c802faf09bf7586ad83a0482926f7dc3c74a75f9fb,
manifest4631e7f428d5e001c1dc0c1c53d74c918c49f29840743bf58f822d69a69a8742.
Debian before submit7,554,359,296bytes, fresh Windows6GiB guard/measurement у runner.
No GUI/network/install; worker/controller нужны, desktop не требуется. Обычные
окна можно использовать. Actual GUI/physical exit/launcher/compatibility впереди.


Main8bb16cb: исправлен cached BuildIdentity после Git commit без изменения
рабочих bytes. Script теперь следит за own HEAD/index и shared refs/packed-refs
worktree, не наследует Git parent импортированного generation. Actual Cargo
regression воспроизвёл stale old commit/dirty=true на baseline00c73e1 и подтвердил
new commit/dirty=false на fix; docs-only и pack-refs сохраняют code identity.
Unit/build-script tests, Clippy-Dwarnings и fmt passed. Собранный main query
подтвердил schema26/source8bb16cbd1aeaeef017db605252351b55abbe551d/dirty=false,
standard flavor/public support null. [Ревью и тест](../../analysis/build-identity-git-watch-205-2026-11-12.md).
Actual controller3896 остаётся на immutable rescue image; installed worker48
не менялся. Дополнительная разрешённая очистка6 unused старых ELF test caches
при отсутствии Cargo освободила1,113,021,192 bytes; free7,832,580,096.
Manifest/completion .winbridge/git-identity-205-20261112/unused-debian-cache-6*.json;
runtime/config/journal/reports/Windows directories не очищались.
SDK27 outbox00c73e1+c3a56e9+d3ce932 остаётся в feat/updater-desktop-exit-205.
Local lib586/5ignored и source transaction47/3ignored passed; первый full остановлен
на6 старых migration fixtures (исправлены), второй full local запущен. Новый
native27/compatibility/GUI exit/launcher ещё не подтверждены; Main33 guards26
не расширялись. Эти experiment commits не слиты в main.



2026-11-13 latest: local full-7d3368f-reserve PASSED1374/19ignored/141 groups,
compiled27/source7d/dirty=false, contracts/typecheck/UI0. Linux all-target
updater+worker Clippy-Dwarnings passed. Native2cb6c637 FAILED20min timeout:
600 updater/control36 passed, full final CLI/desktop incomplete.46 partial files
verified twice. Original task cleanup +readonly9c414250 confirmed cache leases,
no owned processes; можно новый RUN после script fix. Full task budget теперь30min,
daily20min/startup deadlines unchanged. Новый native full ещё не принят.
[Контекст и next](../../plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).

Local full-7d3368f дошёл до schema27/source7d/dirty=false, но test linker исчерпал
Debian disk (Available0/Bus error). Safe cleanup67 unused old ELF tests freed
9.75GB; no runtime/config/journal/reports/Windows cleanup. Retry SAME code:
local-full-7d3368f-after-cache RUNNING, observer76334, jobs2/testThreads2.
Windows original task2cb6c637 RUNNING, initial/warm build0; не replay.


Latest frozen code7d3368f: SAME-target main26→prototype27 compile/query verified,
оба sourceCommit/dirty=false корректны. Local full-7d3368f running tests/npm.
Official FULL Windows task2cb6c637/run20261112-231911-49ad582e RUNNING,
original accepted context .winbridge/updater-dev/20261112-231911-49ad582e/
accepted-run-info.json в этом checkout, observer64035. Наблюдать SAME task;
не replay и не запускать ещё один Windows Cargo. No GUI/network/install;
worker/controller оставить, desktop не нужен. [Все pins/результаты](../../plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).


Текущий checkout — feat/updater-desktop-exit-205, отдельный schema27 WIP вне main.
Есть durable GUI outbox/data permits/strict replay и additive SQL migration;
original-opening exact-history projection25→26→27/26→27/27→27 сохранена.
9 новых outbox/data cases +1 history case passed; actual compiled schema27.
Полный updater lib на Debian:586 passed/5 ignored. Full workspace/native/compatibility пока не подтверждены. Дальнейшие старые
schema26 pins ниже относятся к предыдущим component gates, не к этому WIP.
Parent route/actual GUI save+freeze+receipt/physical exit/gates/cutover/launcher
не подключены; prepareExitContract=null. Ledger absence всё ещё legacy flow,
обязательный headless/live-GUI disposition перед BeginDrain впереди.
[Текущий код, проверки, ограничения и следующий шаг](../../plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).
Broker fix17c4e79 full task56e04042 succeeded0/57 files twice отдельно; reportSHA
790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Ни он, ни прежний Main33 не подтверждают SDK27 или сквозное GUI-обновление.


Experimental `feat/updater-desktop-control-205`: session23a597e full Windows
dffe8fe1/run20261112-212611-d4e9c729 succeeded0,51 files twice; actual Tauri test
server2/contract1/wire1 и baseline groups прошли. Original admission84823af daily
9c47995a тоже passed21 files/6 origin cases. Эти проверки не доказывают positive
installed admission/save/exit. Review нашёл source-only bug: source manifest hash
ошибочно сравнивался с runtime manifest hash. Current исправление использует
validated RuntimeBaseline +original loaded runtime pins; новый тест допускает
разные source/runtime hashes и отклоняет8 mutations.
Новый broker actor подключён только при attached runtime guard, держит original
reservation/handles до explicit Retire, lost ACK Observe не создаёт попытку,
configured normal worker/actual broker peer проверяются. Counter включает callbacks
и live scopes до освобождения Worker/file handles. Parent forwarding/GUI exit и
новый durable intent/receipt ещё не подключены; prepareExitContract=null.
10 Linux origin/book tests, Linux+MSVC all-target worker Clippy, protocol/wire
checks и24 Python checks passed. Native daily b6bcdf47 failed1: обе новые cases
дошли до cleanup и вызвали Fixture::stop с supervisor=None. Локальный cleanup
исправлен без удаления assertions; нужен новый full. Failed11 files twice,
report1b2696d2. Отдельный data-model WIP4385608 в feat/updater-desktop-exit-205
ещё unvalidated/schema26; migration27 и wiring не реализованы. [Точные pins/план](../../plans/worker-self-update/desktop-control-205-2026-11-12.md).

Main обновлён через `git pull --ff-only` до a304b7b. Старый WIP5141622 сохранён
в `feat/keeper-discovery-205`; дальнейшие fencing/closing уже вошли в main.
Controller.205 запущен PID3896 на192.168.44.205:1143 из сохранённого immutable
`.winbridge/controller-rescue-205-20261106-8403/winbridge-controller`, SHA256
2e45d77175b12d04ed192bb6ba73cd876a476aa0c5903094fa62a5c1325543b4,
с прежним `.winbridge/controller-snapshot.local.json`. Конфигурация не менялась.
Worker PID3600/source48c834c/generation24c3972c-a544-488d-96a0-f5c52e94f1d0
connected to.205/idle0/errors=null. Пользователь перезапустил worker.

Последний task96b97604-f3d6-4a97-8bd4-8d491681341b теперь **interrupted**:
Worker stopping; managed process tree terminated. Exit code неизвестен, итогового
report.ready/полного proof нет. Output завершился в replacement второго поколения,
на MovingFiles4/5. Это НЕ успешная проверка automatic publication. Не повторять
старый task и не реконструировать live custody из его SQLite.
Readonly Windows inspection29436c80 succeeded0: только обычный worker, Cargo/
updater/desktop/fixture процессов нет,46GB свободно. В runtime-test-204 остались
partial runtime, update/update-state/config/activation marker; lease доступна.
Каталог НЕ очищен/не архивирован и НЕ считается готовым к reuse. Ни отсутствие
процессов, ни закрытие outer Job не заменяет прежний normal closing proof.

U3 прошёл ревью в review/updater-desktop-205-20261112/worktree
`/home/user1/winbridge-u3-review-205`: current main объединён с origin/
feat/updater-desktop-background-203. Ревью подтвердило
регрессию: пустой восстановленный journal возвращал None, оставляя в desktop
старый WorkerConfirmed. Фикс очищает только generated presentation под publisher
lock, с отказом links/directories. Runtime fix `7ffa1bf`: full local1332,
Linux/MSVC all-target Clippy и full Windows task9e48b15c/run20261112-103653-0b382405
passed (20 journal cases,27 files twice). Native UI taskf4bc4874/
run20261112-060016-fad41693 passed;24 files twice, cleanupErrors=[], worker survives.
Дополнительный тест подтвердил существующий future/foreign-schema refusal:
проверка выполняется внутри installation_info, исправление схемы не требовалось.
Новый independent Main33 task0f63baba-6260-4977-b910-59eb3c40b641,
run20261112-111915-a970e29c, observer99493, auxiliary controller24596/.205:1144
**закрыт успешно**. A11fb2cd/Bd01b6d6/C7ffa1bf, explicit full schema26,
отдельный `--network-slot debian-205`, fixed runtime-test-205. Old204 сохранён.
Original run-info в review `.winbridge/update-preparation/`
`main33-204-20261112-111915-a970e29c/run-info.json`: legacy namespace204 не меняет
declared/actual path205. Не повторять argv. Windows task succeeded0; первый host
observer вышел1 только на legacy .204 constant в finalization reader. Исправление
d07f661 передаёт explicit declaration через оба графа; default .204 не изменён,
другие mode/schema/host/path отклоняются. Readonly audit-v2 прошёл без Windows
replay:144 files twice,102 Main33 mutations,15 original-session,10 marker и7
desktop publication mutations. C root7cfd72e2/finalization2 совпал с actual
archived desktop-status, SHAaa5a8727….4 Jobs retired, архив10 entries; ordinary
worker source48/gen24c… не изменён. Report SHA
f0738e88799044661337fc9921eaedd31a4f3ddda7999ac812713769f9cf7605.
Windows available39,808,675,840→31,880,974,336 bytes. Auxiliary24596 остановлен,
observer99493 закрыт. Controller3896/worker обычного runtime оставить работать.
Исторический interrupted .203 run и его old204 partial runtime НЕ изменялись.
Проверенная часть: background UI, bounded projection и original-owner publication.
Actual save/exit/launch integration, notification delivery и public install ещё впереди.

`scripts/observe-updater-run-native.py` позволяет читать ту же accepted task после
обрыва сессии: request SHA/context + exact submission binding, только info/task/
output. Generation mismatch отображается явно, authority не приобретается,
validationPassed=null. Не завершает auxiliary controller и не заменяет verifier.
[Ревью, все source pins и контексты](../../analysis/updater-u3-review-205-2026-11-12.md).

Следующая разработка изолирована в `feat/updater-desktop-gate-205`, checkout
`/home/user1/winbridge-desktop-gate-205`. Presence/exclusive lease sourcece295a6
прошёл full Windows6bbc51b9/run20261112-121902-b8dfb1ce,5 native cases/29 files twice.
Выявлена отдельная граница: cooperative lease не мешает загрузке EXE до main.
Native owned suspended-process probe0108ec1e доказал READ exclusion с разрешённым
rename: CreateProcess true/false/false/true, errors0/32/32/0; оба original Jobs retired.
Rust Windows adapter source204c607 затем прошёл full taskf79a1b65/
run20261112-164623-d3da334a:586 updater,20 journal,5 leases,3 image exclusion,
34 control и остальные selected groups.31 files twice, reportSHA
13b118ac90cdf8a98d51b73147a7b802e2ac335d5c08d08800dc3cbdbc0c86a0.
Windows available31,326,683,136→30,967,726,080 bytes, no UI/network/install.
[Доказательства и ограничения](../../analysis/desktop-image-exclusion-205-2026-11-12.md).

Prototype89e5965 подключает early desktop registration до config/state/WebView и
in-process freeze после frontend save, удерживаемый до actual process exit.
Deadline native handler проверяется после blocking save/flush, explicit close
without saving остаётся отдельным user recovery.11 core tests/4 desktop tests,
Linux desktop/core и MSVC core Clippy, UI/typecheck/scaffold431 прошли.
MSVC desktop cross-check ограничен отсутствием llvm-rc; actual Windows build/UI
подтверждены затем на c3b0336 ниже.
Frozen89 full02889d73/run20261112-170211-74739bff **failed1** на image guard
acquisition code32 после baseline PID6132/Job retirement.13 files twice, SHA
63ac921b183a977361af0c21317e2a13f47769e18546fe9d98be129edd5cddfe;
новые desktop state/startup группы ещё не выполнялись, native UI не отправлялся.
Readonly inspection4b5df213 подтвердил saved original exit/empty Job и исчезновение
sharing conflict того же image/hash; только ordinary worker3600. Причина чужого
read handle/section teardown не установлена. Original context/retained files
сохранены, baseline не перезапускался.

Test fixc3b0336 до10s наблюдает same image identity/hash на code32 и сохраняет
trace каждого результата; production acquire не меняется и занятому файлу
отказывает. Новый четвёртый Windows test удерживает read handle до sharing failure.
Full3a5e31b7/run20261112-171816-3dbd7f14, sourcec3b0336, **закрыт succeeded0**.
35 files twice/exact frozen profile;4 image/5 lease/11 state/3 desktop startup,
586 updater/20 journal/34 control и остальные selected groups passed.
ReportSHAf562ff1b0fe820e7094ce4e958636cdf722fe05a2f9ee08c380289953c5dd443;
Windows available30,617,653,248→27,334,123,520 bytes. Observer55729 closed0.
Native UI SAME c3b archivefb6b07c4… task2fab1a7b-751f-4384-a855-e44c6951bf2c,
run20261112-123756-e4c21968, **succeeded0**, observer67018 closed0.24 files twice,
reader verify; reportSHA352c6f9ddb79b541500ac1172024e64444cd97cc8159d793bf1a175d20782659.
Initial/restart, timeout/late-save recovery, titlebar hide, normal save/quit,
duplicate/background actual native windows и offline corruption/recovery прошли.
Все5 captured processes retired; cleanupErrors=[], independent worker survives.
Ordinary source48/gen24c… healthy connected/idle0 после завершения; controller3896
остаётся. Test windows закрыты; old204 и old failed89 contexts сохранены.
Это подтверждает hook ранней регистрации и обычный frontend save/quit с freeze,
ещё не external updater control или replacement. Коды остаются в prototype.

Readonly DesktopLifecycleSupport query теперь source551b648 в отдельной
feat/updater-desktop-support-205, `/home/user1/winbridge-desktop-support-205`.
3 lib +2 CLI Linux tests, actual copied/debug-stripped desktop stateless query
с invalid config/state traps и exact image/original probe process прошли.
Linux/MSVC updater lib Clippy, generated Rust→TS/typecheck/UI и20 Python tests
passed. Windows parser/snapshot6a7d5df4 прошёл на7 inert files и отверг созданный
update-state/lease. Это ещё не actual Windows query. prepareExitContract=null;
старому desktop без marker новый flag не посылается. ArtifactQuery1 не менялся.
Query551b648 full e04471ca/run20261112-175258-b5912126 **закрыт succeeded0**,
observer69408 closed0.39 files twice,589 updater +2 new CLI и прежние full groups;
actual Windows support/descriptor/original probe PID10516 и7 unchanged query
files/3 invalid config traps проверены. ReportSHA
4b3aedd5c69a2d75713741c253f3c15f1b97221268e3f0136fe83ed9f170c04f.
Windows26,813,018,112→26,293,956,608 bytes. Legacy actual c3b PE probebf7af7e3
тоже passed: marker absent/null/empty process trace, old directory unchanged,
helper frozen551 и legacy frozen c3b copies SHA сверены; Cargo cache не источник.
Windows latest26,297,638,912. Никаких новых GUI/network/install effects.

Разработка изолирована в feat/updater-desktop-control-205,
`/home/user1/winbridge-desktop-control-205`. Sourcecf877d8 full Windows
b5df7c0b/run20261112-183613-15b46a93 **succeeded0**:43 files verified twice;
2 distinct-process pipe tests +1 original process-handle name test passed.
Full589 updater/20 journal/5 lease/4 image/11 state/3 startup/34 control/
8 abort/3 opening/4 runtime startup/6 bootstrap/3 fixture/2 query CLI passed;
35+7 deliberate ignored. ReportSHA
ce37b43fbe4d76df4fbe14033137462caabf984593d0531b6530be845585fbff.
Query PID3988/birth134389831493875369, launchLease1/prepareExit=null;
7 image/config trap entries unchanged. Windows26,204,057,600→25,846,960,128 bytes.
Full original accepted context и independent audit сохранены в control checkout;
observer73987 завершён. No GUI/network/install, ordinary worker/controller работают.

Следующий code84823af: original updater admission, trusted Rust only. Actual
local stream → original supervisor handle/current registration/loaded runtime/
config pins/exact active root+revision, max30s wall+monotonic deadline; первая
ошибка необратимо отзывает объект, concurrent checks serialized. Это ещё НЕ
broker endpoint/desktop grant/UUID dedup registry/intent/receipt.6 Linux tests,
MSVC all-target worker Clippy-Dwarnings,22 Python profile/reader checks passed.
Original admission84823af daily Windows task9c47995a/run20261112-210809-
4b494230 **succeeded0**.21 files twice/frozen profile, reportSHA
577d82440276ef032477bef294991b57350e690420d7ef23aaea8614da07dd28;
589 updater/34 control/6 origin/8 abort/3 opening/4 startup/6 bootstrap/3 fixture/
2 query CLI passed,35+7 ignored. Windows26,048,466,944→25,666,473,984 bytes.
No GUI/network/install, ordinary worker/controller оставлены работать.

Новый code23a597e в той же experimental ветке: dedicated readonly primary Tauri
session endpoint по actual runtime identity, compiled descriptor/current process
и random challenge. Stateless query не открывает endpoint. Original updater
admission связывается с actual OS pipe server/PinnedProcess и known desktop file
pins. Missing endpoint не считается exit. Broker/dedup/exit ledger ещё нет.
Linux protocol1/wire2/binding1, MSVC all-target worker/updater/transport Clippy,
23 Python tests, Rust→TS/typecheck/build UI/scaffold433 passed. Desktop MSVC
cross-check здесь остановился до Rust на отсутствующем llvm-rc; resources не
обходились. Native full должен проверить Tauri модуль настоящим Windows compiler.

Session23a597e **full Windows** taskdffe8fe1/run20261112-212611-d4e9c729
закрыт succeeded0.51 files twice/frozen profile, reportSHA
5d0b8272f582dfeaba450ec0d5a986315df82ee78208e7370cffdfd7bb31bef1;
actual Tauri test server2/contract1/wire1, updater590, origin6 и baseline groups
passed. Windows25,573,400,576→24,371,412,992 bytes; queryPID20292,7 entries
unchanged, prepareExitContract=null. No GUI/network/install. Tauri module реально
собран/исполнен на Windows; локальный llvm-rc больше не оставляет compile gap для
этого frozen source. Audit в control `.winbridge/desktop-control-205-20261112/`
`live-session-native-audit.json`. Ordinary worker/controller оставлены работать.

Review новой admission обнаружил важный source-only bug: loaded runtime manifest
SHA сравнивался с request.expected.baselineManifestSha256, который относится к
SOURCE snapshot. Верный installed runtime мог отказать. Current290f9bc использует
validated RuntimeBaseline receipt, exact owner/launch/request/config и original
physical runtime/worker pins; source и runtime hashes разделены. Новый metadata
regression допускает различающиеся hashes и отвергает8 mutations. Старые шесть
origin cases не доказывали positive installed admission. Main runtime bug не
вносился: весь этот prototype остаётся в feat/updater-desktop-control-205.

Code290f9bc: отдельный reservation broker ONLY for attached runtime guard,
immutable request/deadline, original requester/desktop handles, busy/lost ACK
Observe (не создаёт), configured normal worker Info/OS peer +broker same original
process; counter учитывает callback и live scope до фактического release ссылок.
Explicit Retire не отправляет GUI-команды и не воскрешает старый ID. Parent
forwarding/PrepareExit handler/durable ledger ещё отсутствуют; metadata не право
выхода.10 Linux origin+book, Linux/MSVC all-target Clippy/protocol/wire/24 Python/
TS/UI/scaffold433 passed.2 new Windows refusal/close cases пока compiled.

Daily b6bcdf47/run20261112-220123-545130ae failed1: обе новые native cases
дошли до cleanup fixtures без supervisor и вызвали None.unwrap. Failed11 files
проверены дважды; assertions не удалены, общий launched-fixture cleanup сохранён.
Fix17c4e79 прошёл новый **full Windows** task56e04042-3545-4cfb-91e5-51ece580a48d,
run20261112-222600-2aeefe86 succeeded0. Independent57 files twice/exact frozen
profile/provenance/query effects passed; reportSHA
790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Updater590/35ignored,control36/7ignored,origin7,broker-book3,оба contract/wire по1,
actual Tauri session2 и прежние groups passed. Clean source17c4e797bf302945f2566df1b38920e0933c63e1,
archive WinBridge/sources/desktop-broker-cleanup-205-2026-11-12/
winbridge-20261112T222510Z-17c4e79-2be09327.zip,
SHA38a62319084e80b5f4f3a715bf8d300d637c7496e699a1b3353d0032f2162697,
manifest50fe5e156187e5d58440554e813a15aca9cd31484493c55f7c0589931e18c349.
Original context/audit в control checkout: .winbridge/updater-dev/
20261112-222600-2aeefe86/accepted-run-info.json и
.winbridge/desktop-control-205-20261112/broker-fixed-native-audit.json.
Windows23,522,115,584→23,248,748,544 bytes; Debian before7,431,528,448.
No GUI/network/install; queryPID18272/birth134389969706021270,imageSHA
73b8c4985770b2c29e87e91d7c10525476d93125f8592640c6f8b3ad74f6c38b,
prepareExitContract=null,7 traps unchanged. Ordinary worker48/gen24c… active0,
connected to.205/errors=null; worker/controller оставить работать. Test окон нет.
Новая feat/updater-desktop-exit-205/checkout winbridge-desktop-exit-205 содержит
UNVALIDATED schema27/model/SQL WIP; этот native gate её не подтверждает. Main
runtime/schema не менялись; prototype code не слит.
Следующее: actual supervisor route +durable intent/receipt с отдельной schema/
migration, затем UI save/exit/physical gate/launcher. SDK25 no-SQL foundation не
менять на SQL fallback. Полный план в control branch
`docs/plans/worker-self-update/desktop-control-205-2026-11-12.md`.

Это ещё не authenticated updater→desktop request, saved receipt/actual original
process-exit proof и old/new image exclusions в replacement. Public install off;
prototype не сливать как готовый U3. План только в экспериментальной ветке:
`docs/plans/worker-self-update/desktop-quiescence-plan-205-2026-11-12.md`.
Debian после desktop test опустился ниже6GiB; после остановки Rust builds очищены
33 старых unused test executables, сохранены latest/today/hardlinks/active inodes.
Свободно8,627,400,704 bytes; exact cleanup manifest/completion в prototype
`.winbridge/desktop-image-gate-205-20261112/`. Runtime/reports/Windows не удалялись.

## Рабочие деревья и граница SQL

После native Main33 выявлен тихий участок second workflow: от lifetime до keeper
не было отдельных progress markers. Семь стадий теперь показывают start/complete,
public update ID и monotonic elapsedMs; panic не печатает complete. Изменение
только test harness, source frozen успешного Main33 не подменяется. Explicit
MSVC Clippy `--test update_shutdown`/validation и fmt passed; новое логирование
ещё не исполнялось на Windows. Исходная ветка `fix/main33-stage-visibility-205`.


| Назначение | Ветка / каталог | Состояние |
| --- | --- | --- |
| Main27 | main, /home/user1/winbridge | источник runtime SQL27; Desktop Save/Exit/drain интегрированы, replacement/launcher ещё закрыты |
| Pre-SQL producer/client | feat/update-pre-sql-cleanup-203, /home/user1/winbridge-pre-sql-203 | f137467 query3 закреплён в Windows run. 7d5df66 удерживает попытку Attest |
| SDK25 no-SQL/admitted proof | feat/original-session-admitted-203, /home/user1/winbridge-admitted-203 | docs8e02810, code dfc214f, обе старые native проверки пройдены |
| SDK25 pre-SQL gate | feat/original-session-pre-sql-203, /home/user1/winbridge-presql-sdk25-203 | owner5 пройден на 8b07ddc. owner7 пройден на ef64661 и атомарных маркерах из d4342c6 |

**Не сливать SQL25 foundation в main26.** SDK25 проверяет future DB только raw
read-only проекцией после actual owned exit; не создаёт SDK26 journal/owner.
Нельзя восстанавливать live custody из архивного prefix/SQLite, менять5→7 на2→4,
подменять build/source pins или считать успешную компиляцию native исполнением.

## Что действительно проверено

| Сценарий | Авторитетное подтверждение |
| --- | --- |
| genuine A→B→C/keeper5, V1 no-SQL → SAME V2 schema25→26/claim5→7 | taskb2d3b220/run20261110-151654-f05d5db7:193 files twice,13+25 mutations |
| V1 реальный root/owner7/abort before Source → SAME V2 claim7→8/no admission | taskc803794e/run20261110-182414-6cb2d99f:194 files twice,28+25 mutations,346 prerequisites+native |
| Четыре actual Jobs/архив/старые roots/tasks/output | оба случая passed; no new activation permit/cold grant; installed unchanged |
| Новый helper f137467, genuine owner5: V1 no-SQL → V2 abort до SQL в той же session | task d1f2c778 / run 20261110-234845-05e91198: exit 0, schema25/owner5, 196 files twice, 20+25 mutations, 4 Jobs retired |
| Opening regression f137467: V1 no-SQL → SAME V2 opening/claim | task d225d884 / run 20261111-043951-446115f4: exit0, schema26/owner7, 193 files twice, 13+25 mutations, 4 Jobs retired |
| Новый helper f137467, admitted owner7: V1 admitted → V2 abort до SQL | task 554c600d / run 20261111-004257-b61505b2: exit 0, schema26/owner7, 197 files twice, 35+25 mutations, 4 Jobs retired |

[Доказательство5→7](../../plans/worker-self-update/original-parent5-verified-203-2026-11-10.md),
[доказательство7→8 и точные pins](../../plans/worker-self-update/original-admitted-verified-203-2026-11-10.md).
Первые два сценария использовали immutable release helper26 f81/SHAacd45952… .
Новые сценарии использовали helper f137467. Owner5 сохранил SQL25, owner7 сохранил SQL26.
Завершённые task не повторять при ошибке локального reader.

## Ревью изменений .204 и .205

`git pull --ff-only` подтвердил актуальность main. Консоль .204 от 2026-11-09
заканчивается подготовкой resident hook. В main helper `d835115` по-прежнему
требует validation flavor и SDK26. Захват authorization frame `887f25f`
удерживает исходный stream без grant и блокирует обычную авторизацию этого
запуска. `f81b045` ограничивает чтение V1 оставшимся временем startup и
проверяет actual peer до чтения. SDK25 backport `9925667` из .204 оставлен
проверочной ветке.

Проверены изменения .205 в связке `799b877`, `27b5495` и `8d566c2`.
Worker confirmation остаётся отдельным фактом. SQL cleanup сверяет
исходную запись и допустимый терминальный переход, а keeper closing
подтверждает физическое завершение. Ветка .205 с промежуточным `5141622`
не нужна для продолжения main: дальнейшие fencing и closing уже вошли
в main. В тестовом `handoff_sql_fixture_for_epoch` найдено использование новой
SQLite connection после VACUUM без включения foreign keys. Debian системная
SQLite по умолчанию отключает их, поэтому тест внедрённого сбоя COMMIT
ошибочно проходил запись. Fixture теперь явно задаёт foreign_keys и
synchronous как production writer и проверяет включение FK. Это не изменение
схемы или рабочего подключения. После исправления прошли все 34 Handoff/abort
модели, включая отказ COMMIT и сохранение той же попытки после сбоя.
Подтверждение готовности ограничено описанными здесь Windows сценариями.

## Новый pre-SQL источник: готовность и ограничения

[Подробный source review и поэтапные проверки](../../plans/worker-self-update/pre-sql-cleanup-203-2026-11-10.md).
Реализованы отдельные строгие DTO, producer/client FSM с первым nonce/result,
early actual receiver, zero-SQL guard, opaque actual-worker grant, readonly own
journal confirmation без active lease и keeper observer после child exit/lost ACK.
Общие physical/Active checks выделены независимо от cleanup families. Исправлена
потеря attested creator при поздней entry-pin ошибке.15 worker bridge +10 updater
models и Windows-target Clippy passed. Native owner5 подтверждён на f137467.

Новый stateless --pre-sql-cleanup-support/query3 имеет отдельные DTO/marker/inspect,
связан с pinned image/descriptor/actual probe process. Старые query1/query2 и
fixture-scope неизменны. Normal updater всегда возвращает unsupported(None),
explicit validation fixture —Some(2). Положительный ответ требует validation и
schema>=26; SDK20/25 может честно вернуть None. Наличие query/marker не authority.
Проверены12 models,11 actual Linux CLI/fixture checks, затем final2 compatibility
checks, MSVC updater/worker Clippy, generated TS/schema. Windows discovery нового
image прошёл. Сквозные owner5 и owner7 прошли.

## Текущий Windows прогон и продолжение

[Точные inputs, SHA и пути проверки](../../plans/worker-self-update/pre-sql-native-preparation-203-2026-11-10.md).
SDK25 consumer/driver/parent и PS/Python runner/reader проверены на Debian и
MSVC Clippy. 81 защищённый файл SDK25 сохранился. Прежние native отчёты прошли
повторный аудит. Windows собрала helper f137467 и подтвердила query3/contract2.
Owner5 task `d1f2c778-b7d0-4dc5-87d7-5aa23c2d5d19`, run
`20261110-234845-05e91198` завершён с кодом 0. Независимый аудит
подтвердил SQL25/owner5, два прежних root, 4 Jobs, архив и сохранность
истории. V2 закрылась без авторизации и открытия SQL. Не повторять.

`d4342c6` устраняет гонку между созданием маркера и записью его содержимого.
`7d5df66` удерживает исходный запрос Attest, физические дескрипторы и первый
ответ keeper. Истёкший startup допускает наблюдение и отмену по прежнему scope.
Прошли 48 Linux reentry checks и MSVC Clippy. Native проверка `7d5df66`
потребует другого helper. Текущий owner7 проверяет атомарные маркеры.

Owner7 task `554c600d-e5e4-4287-bc1b-8dba8057fc33`, run
`20261111-004257-b61505b2` завершился 0. Независимый аудит подтвердил
SQL26/owner7, прежние roots/tasks/output и один V1 failed root. Четыре Jobs
освобождены, архив содержит 11 записей. Runner72703/aux72705 завершены.
Рабочий worker healthy/idle0, build/generation прежние.

1. Opening regression f137467 завершён: task
   `d225d884-4377-44a5-867f-09d70a47f2b2`, run
   `20261111-043951-446115f4`. SQL26/owner7, два прежних root и четыре
   задачи/output сохранены. 193 файла сверены дважды, 13+25 mutations,
   четыре Jobs освобождены, archive11. Runner74560/aux74562 завершены.
   Не повторять этот завершённый сценарий.
2. Для lost Attest/expiry собрать helper из `7d5df66`.
3. Проверить lost ACK, expiry, partial endpoints, late entry-pin и sibling/config
   faults. Далее initial pre-attestation retention, SQL-attempted no-owner-write,
   committed V2 abort/Handoff, succession, providers и полный U2–U4 с уведомлениями.

## U3: desktop и автоматическая публикация результата

Ветка `feat/updater-desktop-background-203`, каталог
`/home/user1/winbridge-desktop-background-203`, source `ccf1141`, native package `11fb2cd`.
Эксперимент пока не слит в main. Коммиты72ad147/6d642d6/a1041d2 добавляют
`--background`, readonly journal query и фиксированный bounded
`runtime/update-state/desktop-status.json`. Desktop читает исторический
результат без подключения worker, показывает панель и tray tooltip.
`10d1980` публикует терминальный результат **из той же connection исходного
journal owner**, перед его закрытием. При ошибке сохраняется тот же retirement
object, counters/authority не меняются. 17 abort/reentry моделей,17 journal/CLI
тестов и MSVC Clippy прошли. Actual automatic callback пока не проверен.

Native UI harness `d01b6d6` сохраняет старые modes и проверяет offline
React DOM, ошибку/очистку/восстановление файла. Первый run `9b3116e0`,
`20261111-002419-e394eb6f`, остановился до окон: fixture не был собран
перед platform tests. `b873959` исправил порядок пяти групп и добавил
проверенное reuse compiler cache с новым source/state/report.

Повтор `ec8916ed`, run `20261111-003818-9ebbc48e`, прошёл все пять Cargo
групп и обе initial/restart UI phases, но остановился на ложном условии
`MainWindowHandle == 0`: Windows возвращает служебное single-instance окно.
Native диагностика142bf4a7 и ceb24bcd подтвердила скрытое Tauri окно и две
framework helper области0×0. Все owned процессы завершены; рабочий worker
не изменён. `11fb2cd` сохраняет actual Win32 windows двух наблюдений того же
PID и проверяет скрытое Tauri, пустые helper области, build/source и отсутствие
focus/popup. Independent Python proof4 tests с подменами и cache12 passed.
Exact PowerShell helper выполнен на Windows без новой сборки.

**UI gate завершён успешно**, task `b0c8915b-de2e-490c-885e-8e1c24cb61d6`,
run `20261111-005205-9c4a4e64`, exit0. Пять Cargo групп и initial/restart,
cold background, offline React DOM/error/recovery/quit прошли. Все пять owned
процессов завершены. Reader `ccf1141` исправил только сравнение завершающих
нулей в дробях UTC process timestamps после PowerShell JSON roundtrip.
Независимо24 файла сверены дважды, совпали PID/build/window samples/cache
receipt; installed worker тот же healthy/idle. Нового Windows запуска для
этого reader fix не было. Report SHA
`718c538f5cfea7f5c25926b7927bbea0599a65a2fe5fe2a6c776698c9f7f2ef4`.
Main audit `.winbridge/review-2026-11-09/desktop-window-retry-independent-audit-203.json`.
UI task не повторять. Тестовые окна можно закрыть, рабочий worker оставить.
Это presentation fixture, не завершённый updater и не actual auto publication.

Clean ZIP `WinBridge/sources/desktop-background-203/winbridge-20261111T055118Z-11fb2cd-871f3abc.zip`:
SHA `cb8fa16dca05f28bc3a3c60148c1e1494699b5216f3b0bfe926c227f3f6f5849`,
manifest `ed0affe3d5191f3a23d49c7605edd127e69eb455f8aa66fdecf439a2b210a3bb`.
1128 файлов сверены с raw ZIP. Reuse chain проверена до compiler owner
`20261111-002419-e394eb6f`; Windows проверяет exclusive lease. Test pass
из прежнего run не наследуется. Подробности в U3 документе
`docs/plans/worker-self-update/desktop-native-window-review-203-2026-11-11.md`.

## Следующий этап: real original-owner publication

`de9ae4f` в U3 вводит **явный** Main33 `worker19-updater26`. Legacy25
остался прежним,81 protected SDK25 files не меняются. Profile/schema каждого
из трёх ZIP сверяются до build; model counts не подменяются skipped tests.
Проверены39 Python tests, полный synthetic25/26 graph и MSVC Clippy.
Native execution source stage этим не подтверждён.

UI terminal/retirement подтверждены. Fresh preflight `ccdeb3b9` проверил
8741113856 bytes Windows free, только installed15084, свободный stable слот,
три pinned source ZIP и retained worker17. Debian43GiB free.
Запущен real A→B→C:
A текущий11fb2cd harness, B d01b6d6 baseline, C10d1980 automatic publication.
Git chronology не задаёт порядок исполнения. Все ZIP должны реально различаться,
иметь worker19/updater26 и clean manifest с UI. B/C уже экспортированы:

| Источник | Shared WinBridge/sources/desktop-background-203 | ZIP SHA256 | Manifest SHA256 |
| --- | --- | --- | --- |
| B d01b6d6 | winbridge-20261111T044938Z-d01b6d6-8f1e083c.zip | b57c5f3fa05e5e519f7a723e8398ec55e18e6a1567763ce9fa8e8fecb41da13b | 824213312802b493337f3174842b7c925ea995ae220a102ec1fe5b7e77f2bacb |
| C10d1980 | winbridge-20261111T054031Z-10d1980-fea685c4.zip | 8670d4cbc89185f7d695dcea511a8f296e4a5afc307bdf4d630fb6233ab0fbf2 | a006f39b9bd846eccfdde862151187e99e49fa3f3a3ed316c5c3911d42c1e151 |

Использовать U3 `scripts/run-update-two-generations-main-native.py --mode full`
с тремя archive args, `--profile worker19-updater26`, stable runtime-test-204,
основным controller config, immutable controller binary и
`--cache-root K:/_proj-26/winbridge/cache/validation-v1`.
Readonly retained worker17 reference указан в предыдущих exact Main33 argv:
release20261026-182213-6cd81f3e, SHA536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.
Не запускать одновременно с UI Cargo. Новый auxiliary controller использует1144.
Reader проверит copied `main33-desktop-status.json` против final second-generation
root/finalization и SHA/size archive snapshot, включая7 semantic mutations.

**Исторический, теперь interrupted Main33 task `96b97604-f3d6-4a97-8bd4-8d491681341b`, run
`20261111-055951-6705aab3`.** Runner79668, aux controller79672:1144.
Точный argv main `.winbridge/review-2026-11-09/desktop-publication-main33-command-203.json`,
log `desktop-publication-main33-native-203.log`. U3 run-info
`.winbridge/update-preparation/main33-204-20261111-055951-6705aab3/run-info.json`.
Наблюдать тот же task и custody до terminal/readers/archive/retirement.
Не повторять Start по таймауту наблюдения. Public install off, installed
runtime не меняется. Desktop не нужен, тестовых окон нет. Остальные сборки
Windows сейчас не запускать. При ошибке reader сначала читать сохранённый
run, а не повторять side effects. После этого native stage сделать review,
зафиксировать результат/границы и следующий этап в коммите.

Следом остаются запуск нового desktop в фоне, предупреждение открытого desktop,
подтверждённое сохранение/выход перед заменой EXE, ошибки и восстановление.
Публичное обновление U2–U4 пока выключено и не завершено.

Main commit `088869e` исправляет старый no-RPC тест retained-worker guard:
после добавления explicit full mode тест останавливался раньше нужной проверки.
Он теперь передаёт `--mode full`, все6 проверок прошли. Это только тест,
current native ZIP им не подменяется. Перед merge U3 учесть main fix.

## Внешнее состояние и правила продолжения

- Controller .203 PID13783:192.168.44.203:1143, immutable binary
  .winbridge/controller-runtime-updates/20261028T071841Z-203/winbridge-controller-0.2.0,
  config .winbridge/controller-snapshot.local.json. Socket
  .winbridge/controller-session/controller-local-development.sock.
- Installed worker PID15084/source48c834c/version0.2.0/generation47d2d8e3 unchanged,
  последний info healthy/idle0/errors null. Работать с actual info, не памятью о PID.
- Opening aux1144/runner завершены. Слот runtime-test-204 освобождён,
  fresh preflight388f05f1 подтвердил base markers и только installed PID15084.
  Сейчас Main33 task выше использует stable slot и свой instance/state; worker оставить.
  Перед новым запуском подтвердить освобождение;
  config/state/instance/report всегда новые.
- Fresh preflight перед opening подтвердил 8741113856 bytes Windows free, Debian 43 GiB. Перед новой тяжёлой сборкой
  измерить оба диска снова; меньше6GiB — остановить новые builds. Не удалять
  Windows validation dirs; CARGO_INCREMENTAL=0/один Cargo/shared target на Debian.
- Actual goal/worker неожиданно нездоров — остановить зависящие Windows действия.
  Обычные test-script fixes/recommended reruns разрешены без нового подтверждения.
  Unknown task/Job не повторять: наблюдать SAME handle до известного retirement.
- Main .winbridge/review-2026-11-09 содержит логи, exact argv и проверки; runtime/
  secrets/базы/вывод не коммитить. Есть final admitted report в shared
  WinBridge/workflow-validation/20261110-182414-6cb2d99f.

## История

[Архив прежнего main handoff](handoff-main203-through-2026-11-10.md)
сохраняет прежние этапы и ошибки. Его ACTIVE/PID записи исторические; не читать их
как текущие разрешения или как повод повторять Windows действия. Таблица выше и
actual процессы/IPC имеют приоритет.
