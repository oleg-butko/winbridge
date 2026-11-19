# Standard update с открытым Desktop на .203

Проверка использует тестовый runtime `K:\_proj-26\winbridge\runtime-test` и
controller Debian на 1144. Рабочий worker `48c834c` с controller на 1143
запускает наблюдатель. Благодаря этому наблюдатель не попадает в очередь
обновляемого worker и не препятствует её опустошению.

## Ревью

Коммит `328396c` ограничивает отправку Save и Exit исходным дедлайном
Desktop. Прежний обмен мог ждать ответа до 45 секунд при исходном окне
30 секунд. Дедлайн теперь проверяется и после проверки процесса, IPC и
закреплённых файлов. При истечении времени исходная попытка остаётся
доступной для наблюдения, право повторить Save или Exit не выдаётся.
Типизированные отказы рабочего процесса и GUI сохраняют текст причины.
Эти изменения важны для первого выпуска, поскольку различают истечение
разрешения и явный отказ и позволяют разобрать неизвестный исход без
повторной отправки команды.

Коммит `351e807` добавляет выбор кэша в
`scripts/clear-validation-compiler-cache.ps1`. На Windows проверены сохранение
контрольных файлов runtime и Desktop и отказ при захваченной блокировке
тестового кэша. С разрешения пользователя очищен только
`K:\_proj-26\winbridge\cache\validation-v1\targets\tests`. Task
`28f32f56-d17f-41d2-8796-a4cc44200836` сверил пустой каталог после удаления.
Свободное место выросло с 6 480 932 864 до 15 879 229 440 байт.

На Debian профиль `updater-dev` завершился успешно: 687 пройденных
проверок, 8 пропущенных native/helper-тестов, 0 ошибок. Прошли проверка
MSVC всех целей crate updater, форматирование Rust и `git diff --check`.
Сборка Desktop и поведение Windows подтверждаются собственными артефактами.

## Исходные данные Windows

- Source `3d62683df34f12bfce188af1674616b38d66cfb7`, worker PID 6088,
  generation `528b1fe6-63f9-46e0-909e-c8513424dc49`, keeper PID 1656.
- Candidate `328396c495d9f001a6b31add3ae231b95b419b53`,
  `WinBridge/sources/bootstrap-203-2026-11-18/winbridge-20261118T172011Z-328396c-f12c7eb2.zip`.
  Archive SHA-256 `9460d8a759b1e406628790453d7ceb127ad0305ce1bef12f131627cd7f9ae716`,
  manifest SHA-256 `2cf85007092f839b22dcf8f9b9a9073f57fa25774466c8703c4dadaf9354776d`.
- Observation task `41f59614-0785-41b2-8ffd-8e9df446a8d3`,
  key `ordinary-203-save-exit-3d62683-to-328396c`, update
  `71f9907d-e652-457c-b4d5-7d0de7524ef8`.
- Обозначенное тестовое окно `WinBridge - TEST: update Save/Exit` открыто
  у исходного Desktop PID 13456. Используется обычная команда management
  `update` с mode `save_and_exit`.
- Локальные материалы находятся в
  `.winbridge/review-2026-11-18/gui-save-exit-stage203{,.log,.ps1}`,
  `gui-save-deadline-updater-dev/` и `approved-test-cache-clean203/`.

## Результат первого прогона

Сборка Windows и проверки кандидата прошли. Апдейтер остановился на
`candidate_verified` примерно через 8 мин 37 с от запроса. Записи
`prepared → save_issued → save_uncertain` сохранены, `Saved` и `ExitIssued`
отсутствуют. Save был записан на 18 281 мс из исходных 30 000 мс. Последний
heartbeat Desktop показал обычное состояние, а результат команды Save не
дошёл до supervisor. Managed task завершилась с exit 1 и забрала свой тестовый
Desktop. Отсутствие процесса после этого не является подтверждением Exit.

Task `6a7fe298-3f72-485a-a81a-215b9ad70f68` завершил исходную попытку через
`update-abort`. Запись стала `failed_before_cutover`, PID supervisor 8356
прекратил работу, прежний тестовый worker 6088 остался запущен. Данные
диагностики находятся в `gui-save-exit-diagnostic203/`,
`gui-save-exit-outbox203/` и `gui-save-exit-abort203/`.

Ревью выявило гонку на управлении GUI. После подключения updater проверял
весь установленный комплект до и после записи команды. Desktop ограничивает
ожидание первого кадра тремя секундами с момента подключения. Теперь
проверки и запись команды завершены до открытия pipe, сам pipe аутентифицирует
тот же PID, а проверка живого процесса и исходного дедлайна предшествует
первому кадру. Сохранены полные проверки файлов и запрет повторной отправки.
В `bec8ed7` журнал показывает остаток времени в момент начала обмена.

## Повтор остановлен резервированием keeper

Task `e0efceed-481d-4ccd-8187-d4aebb0e1973` восстановил проверенный
`3d62683` в активном sourceDirectory из конфига. Предыдущая копия кандидата
сохранена. Затем task `c2163149-68df-409c-919b-501e3e089eab` открыла
Desktop PID 5320 и отправила `ordinary-203-save-exit-3d62683-to-bec8ed7`
один раз. Проверяемый архив
`winbridge-20261118T173716Z-bec8ed7-556cd151.zip`, SHA-256
`9a813b92f21376c429681dd142e76209d6aeacf76f7907cac8831624e3fa0bc0`, manifest
`bf5a616742ad15ed716fa46e0f5cdbf018cfb86ac52e514509b12bf5106b1eeb`.
Тот же helper с исправлением собрался. Запрос остановился с
`KeyConflict: Keeper already reserved for another bootstrap payload` до
команд Desktop. Тестовый Desktop завершился при выходе наблюдателя.

Readonly task `f76b2276-bfa8-4529-bb7b-db43685a1bbf` подтвердила:

- Предыдущий update `71f9907d-e652-457c-b4d5-7d0de7524ef8` в
  `failed_before_cutover`, его supervisor `stopped`. Его immutable
  reservation по прежнему keeper сохранена.
- Новый update `1ce32b1c-98cf-479c-8512-912e15b47370` активен в `requested`.
  Supervisor/reservation для нового update отсутствуют. Рабочий 9832 и
  тестовая пара 1656/6088 живы. Последний замер K: 13 322 420 224 байт.

Обычный Standard management теперь проверяет исходящий same-schema слот
того самого keeper перед новой сборкой и записью запроса. При занятом слоте
ответ содержит ID прежнего update. SQLite writer по-прежнему проверяет слот
в транзакции, а ответ и сохранённый keeper не дают права повторить запуск.
Прошли MSVC all-targets worker/updater и 16 тестов bootstrap на Debian.
Lookup проверен для пустого слота, исходящего reservation и launch ID
дочернего процесса. Логи `keeper-slot-msvc.log` и
`keeper-slot-tests-bootstrap.log` лежат в локальной папке ревью.

## Продолжение

Сохранить результаты `gui-save-exit-connect203/`,
`gui-save-exit-active-source203/` и `gui-save-exit-keeper-conflict203/`.
Не отправлять третий ключ для этого keeper. Подготовить новый cold тестовый
запуск вне внешнего Windows Job в том же разрешённом сетевом пути. До
переиспользования слота сверить точные процессы и Job, архивировать прежний
runtime и журнал штатным тестовым маршрутом. Обе версии и их исходники
должны быть pinned. Затем выполнить Save/Exit и проверить journal
`saved → exit_issued → exited`, фактический код выхода исходного GUI,
подключение новой версии, прежние задачи и новый fixture.

Автоматический повтор после abort требует согласованного перехода в SQL и
живом keeper с точным доказательством закрытия дочернего процесса. Это
отдельная возможность. До её готовности ранний отказ предотвращает лишний
build и зависший новый root. Автоматическое открытие нового Desktop и
измерение остаточного idle CPU идут после первого сквозного Save/Exit.

## Новый cold-слот

Task `8e9ec24d-b4a8-469f-8d44-29f265b50aa6` завершила точные тестовые
процессы 6088/1656 и подтвердила пустой Job. Task
`10952083-a5ee-4be7-98ab-5c72df737bad` сохранила 12 записей и сверила
8492 узла по identity и SHA-256. Архив расположен в
`workspaces/snapshot-fixture/workflow-validation/retained-updater-bootstrap-203-20261118/archived-runtime-test-1ce32b1c`.
Хеш архивного `update-state/updates.sqlite`
`b9d0e625f24f9d49e6f68a11fd2c1d7672683292cef1490f665fd086cec95b42`.
Прежний worker state оставлен в отдельном каталоге.

Task `f3621990-c4f7-4d55-8177-3b823c12563f` собрала и установила свежий
тестовый Standard `3d62683` в тот же стабильный путь. Candidate report
`21185caf5dcd5e682eeb4f554ac3df5108454a61fae2128a86664b529ab0a95d`.
Комплект `7a9378a3-55b4-4480-ae78-e42769477585` проверен через
`verify-runtime`. Пользователь один раз запустил worker через Win+R.
Подключение на 1144 подтверждено контрольной задачей
`57d21e62-43af-4ad4-b72a-aadb0577b39d` с 82 байтами stdout/stderr.
Новая инкарнация `10c810c2-ed12-4af8-93ec-9c33a25ea544`.
Перед обновлением подтверждён тестовый PID 1324 вне внешнего Job.

Task `bbfa5d31-e2f5-405f-9642-e22a6d627d68` открыла Desktop PID 11356
и приняла `ordinary-203-save-exit-cold-3d62683-to-179613f`. ID
`3b7a102e-487e-42b4-89c1-32d59ccdd4c5`. Этот путь запускает установленный
supervisor `3d62683`, поскольку cold worker ещё не получил keeper.
Он проверяет первый запуск и поведение исходного Save/Exit. Исправление
порядка IPC и ранний keeper guard находятся в собираемом кандидате
`179613f`. Их действие проверяется после загрузки новой версии.
Архив и SHA-256 кандидата сохранены в локальном `keeper-slot-pin.json`.
Наблюдение в `.winbridge/review-2026-11-18/gui-save-exit-cold203{,.log,.ps1}`.

### Итог cold-прогона

Установленный supervisor `3d62683` прошёл проверку кандидата. Save получил
ответ `waiting_frontend` с 24 092 мс остатка. В журнале появились
`saved` с фактическим 333-байтовым файлом формы и `exit_issued`. Затем
worker прежней версии запустил `ObserveExit` в момент, когда supervisor
исполнял исходный `RequestExit`. Supervisor вернул
`Coordinator busy; original observation retained`. Worker ошибочно завершил
операцию как `indeterminate`. Тестовый Job закрылся раньше отметки
`exited`, поэтому физический выход зафиксирован, а чистый exit 0 Desktop
этим прогоном не подтверждён. Новая версия не установилась.

Исправление использует `Observe` для чтения уже работающего actor.
`RequestExit` по-прежнему отправляется один раз. Оригинальный supervisor
сам ждёт физического выхода. До `Exited` с удержанным исходным custody
переход к drain по-прежнему закрыт. Диагностика и journal history прочитаны
tasks `91ad7aaf` и `7ee9c97a` в `gui-save-exit-cold-*`. Штатный abort
завершил supervisor 13052 и сохранил холодный worker 1324.

Отдельный Standard headless цикл на том же холодном worker может загрузить
исправленный management. После него нужен GUI цикл из уже обновлённой пары.
Так init path проверяется один раз и дальнейший GUI gate использует код
с исправленным наблюдением.

### Холодное обновление без Desktop прошло

`31c86b9` содержит исправление наблюдения Exit. После подтверждённого abort
`a4fce456` и восстановления исходников task `3b1691a1`, обычный
`3d62683 → 31c86b9` прошёл в `headless`. Task
`cd159939-3e28-40f9-800d-78a800137e31` завершилась exit 0. Key
`ordinary-203-headless-cold-3d62683-to-31c86b9`, update
`9cd32dd0-5655-4e88-9706-d932245b85f2`. Зафиксированы `committed`,
`worker_confirmed` и `verify-runtime`. Новый worker PID 9432, keeper PID
16092, generation `a9cb205a-d0f8-4fab-9fab-8cd632bdf684`, installed set
`cc9dd561-b672-46d7-a7d4-dad9d71d94ff`. Контроллер 1144 прочитал прежнюю
задачу `57d21e62` и все 82 байта вывода без отличий. Новая задача
`2781cd6a` выполнилась с exit 0 и сохранила 83 байта. Инкарнация прежняя.
Рабочий controller и worker на 1143 отвечали. SHA-256 полного результата
`adf84ad2599f20a01136e11c8f6716e6f95685261851a885c38878e57775a759`.

Повторяемая проверка `scripts/test-windows-installed-update-desktop.ps1`
в `3da9412` регистрирует код выхода Desktop до освобождения Job
наблюдателя. Парсер PowerShell и компиляция native window helper проверены
task `6f03dc51`. Принятый GUI прогон `9d0ee8b3-d567-4f8d-ab1e-1772458cb4b4`
использует исправленный worker `31c86b9` в качестве исходной версии.
Key `ordinary-203-save-exit-31c86b9-to-3da9412`. Целевой архив зафиксирован
в `ordinary-desktop-proof-pin.json`, лог `ordinary-desktop-proof203.log`.

### Save доставлен, первоначальный дедлайн истёк

Update `3f3e4584-1fac-4229-a50a-d116f8f0a91e` прошёл сборку и проверку
кандидата. Исправленный IPC отправил `PrepareSave` с остатком 18 153 мс
и получил `waiting_frontend` с остатком 8 366 мс. Записи `prepared` и
`save_issued` есть, `Saved` и `ExitIssued` отсутствуют. Новый тестовый
сценарий удержал Job ещё 30 секунд и не зафиксировал exit 0. До замены файлов
не дошло. Task `0dd3e92d-156e-4b27-bad7-fa8d53afa931` штатно завершила
supervisor 20800 и зафиксировала `failed_before_cutover`. Тестовые worker
9432 и keeper 16092 остались запущены. Тестовых окон нет.

Отдельная Windows task `d5412cbe-7d20-4078-85a9-adce90f64c58` подтвердила
ранний отказ занятого keeper. Он показал точный прежний update ID. Для нового
ключа отсутствуют операция и каталог proposal. Дополнительное намеренно
неверное предусловие worker build защищало от начала сборки при регрессии.

Следующая правка сохраняет полную проверку исходного комплекта и
аутентификацию точного GUI-процесса в каждой broker inspection. После чтения
журнала повторно проверяются текущий владелец, процесс supervisor и исходный
срок. Повторное хеширование всего комплекта после этого чтения снято.
При проверке имени GUI-процесса единственное чтение файла сверяет путь,
FileID, размер, SHA-256 и поддержку identity marker. Срок 30 секунд сохраняется.
MSVC all-targets worker/updater и 32 Desktop unit-теста прошли.

Для подтверждения нужен свежий тестовый baseline с новой версией worker и
updater. Подготовить его отдельно от работающего слота. При повторе собрать
данные `prepare_save`, `saved`, `exit_issued`, `exited` и сверить
`committed`, `worker_confirmed`, reconnect, сохранение stdout/stderr и
фактический exit 0 GUI. Успешный headless на той же установке уже подтверждён.

### Оптимизированный cold baseline установлен

Windows build task `7d101e7c-9379-43ad-a8a4-7191262dc519` проверила все четыре
EXE Standard `57263d8`. Candidate report SHA-256
`12c4a7f2f16b00cf9272da58d98c0c65a79b829d9d74563b273639c664cf814a`.
Task `e1f02221` завершила тестовые PID 9432 и 16092 после подтверждения
владельца и точного Job. Task `5bfcb7bb` сохранила 13 записей/5726 узлов
в `archived-runtime-test-3f3e4584` прежнего work root. SHA-256 архивного
updater journal
`fe6e51d93c0f2ec39a00b78066ad07133f8c83952c7ae51fff4ca8e8eb1bd092`.

Task `de3508ef-a4fd-4991-b854-c9e28511956c` установила новую сборку
в `K:\_proj-26\winbridge\runtime-test` и прочитала `verify-runtime`.
Installed set `b327bd28-25ca-4e58-a644-8d76bc4b1924`, SHA-256 его
манифеста `45564f5bba2ad5454ff2ea3a04cb1b4cf1d265a8bd253c600d1cd61533e6a5fa`.
Свободно 21 065 347 072 байта. Артефакты
`.winbridge/review-2026-11-18/optimized-gui-baseline-*`.
Ожидается запуск тестового worker через Win+R, с обычным `conhost.exe` вне
Job. Затем выполнить `optimized-gui-fixture-baseline203.py`, собрать
wrapper `optimized-gui-proof203.template.ps1` с точными set/generation/target
и наблюдать одну принятую задачу. Тестовых окон до запуска сценария нет.

### Канал Save/Exit проверяется отдельно от наличия окна

После холодного запуска `57263d8` worker PID 20660 вне внешнего Job
подключился на 1144. Fixture `85d2b28e` завершился успешно и сохранил 83 байта.
Task `31ad6086-2289-44ea-b3ad-f73a9276f7f6`, update
`f1832b1f-a48b-4638-a71e-8f6cd2e53097` готовили повторное применение
той же версии. Экспорт исключает изменение только в документации из
sourceCommit, поэтому исходный и целевой manifest совпали.

У Desktop PID 5788 были окно и read-only discovery. В раннем логе
зафиксировано `desktop.prepare.unavailable` без причины, control pipe
не появился. Save не получил соединения. Task `43e6f295` подтвердила abort
до замены и завершение supervisor 14712.

Внесены три связанных изменения. Desktop записывает причину
`desktop.prepare.unavailable`. Supervisor до записи исходного Save intent
проверяет доступность control pipe и точный PID, не посылая кадр.
Сценарий проверяет `desktop.prepare.ready` от своего PID до отправки
обычного запроса. MSVC all-targets updater прошёл. Потребуется нативная
сборка Desktop с новой диагностикой.

Повтор после штатного abort использует тот же холодный worker и тот же
source pin. В `.winbridge/review-2026-11-18/optimized-gui-ready-proof203*`
новый тестовый Desktop PID 19532 успешно прошёл readiness. Только после
этого отправлен key `ordinary-203-save-exit-optimized-ready-57263d8`.
Тест заново не запускать при потере связи, наблюдать принятый task.

### Отмена должна освобождать резервирование broker

Проверка готовности прошла на PID 19532. Task
`fec98ab7-2aa9-4117-8a88-54e497a1d590`, update
`199ed0ea-9f52-43ed-aa16-2d2c3db26722` проверили новый кандидат.
Вместо Save worker 20660 вернул `Desktop reservation busy`: тот же
live broker всё ещё удерживал прежний слот, хотя предыдущий abort завершил
supervisor 14712. Диагностика `1008cffa` показывает отказ с остатком
29 568 мс. Этот прогон не измеряет скорость оптимизированной проверки Save.
Штатная отмена второго запроса закрыла supervisor 8876 до замены файлов.

Перед новой командой Reserve broker может освободить этот слот после
аутентификации нового supervisor. Он требует `Completed` и проверенную
очистку от прежнего abort, совпадение прежнего владельца и точного
`Stopped` supervisor, фактический выход original supervisor и
удерживаемого GUI. Неопределённый исход, живой процесс или чужая запись
сохраняют блокировку. История и лимит попыток остаются в том же Book.
Это резервирование Desktop. Persistent keeper delegation остаётся
отдельным ограничением.

Чтобы подтвердить GUI на уже установленной версии, требуется холодный
перезапуск именно тестового worker. Это очищает старый in-memory broker.
Скрипт `optimized-gui-restart-baseline203.py` проверит смену generation
при той же инкарнации и сохранение прежней задачи. Новый код автоматического
retire требует отдельной Windows проверки.

### Нативный Save/Exit после подтверждения готовности

Task `8d8800f7-086c-434f-8f42-a4047726fc2e` завершила второй abort.
Пользователь перезапустил холодный test worker по тому же пути. Generation
`197bbc45-9ced-42b0-8c2a-cef062a1dcca`, PID 20476. Инкарнация журнала
`f2772ad9-421e-4495-ad50-ff8df736b4ad` сохранена. Прежняя задача
`85d2b28e` и 83 байта её вывода совпали. Новая задача `b2edc47c` успешна.

Task `fd7c1f6d-0006-43bf-9610-9fa61a95fc44`, key
`ordinary-203-save-exit-optimized-restarted-57263d8-to-8fe7ad1`,
update `43a0e19b-7a23-47fa-8732-6de401d05ac2` провели реальный
Standard `57263d8 → 8fe7ad1`. Исходный Desktop PID 10092 прошёл
readiness. Windows outbox task `adccae52-0315-42af-9cb5-94120e81b168`
зафиксировала одну запись `save_issued` на 3180 мс, `saved` на 6828 мс,
`exit_issued` на 8176 мс и `exited` на 10736 мс исходного 30-секундного
окна. Сохранённый файл 265 байт, SHA-256
`3acb59accd6eeae381a265e4431bad88473347f89c53218882a00c6dfc5828bd`.
К этому времени updater прошёл в drain, не исчерпывая исходный срок.

Source archive `winbridge-20261118T224249Z-8fe7ad1-aef699f9.zip`, SHA-256
`4d40aa5a21d0c600cc0dd66abac791a7bf4d67039f86e832ed5d8604075a7d46`, manifest
`4e027efafec74452a31810eb9fc1a57617a09db63217ecff36a61de796ea0b76`.
На точном `8fe7ad1` Debian `updater-dev` завершил 687 проверок, 8
native/helper-тестов помечены skipped, ошибок нет. Desktop с новой
диагностикой собран во время нативного прогона.

Прогон завершился exit 0. Исходный Desktop PID 10092 завершился с кодом 0
до выхода наблюдателя. Журнал показал `committed` и `worker_confirmed`,
`verify-runtime` подтвердил `8fe7ad1` и новый set
`dc01f726-61f2-49b7-bc33-6abc7f64cf63`. SHA-256 итогового result.json
`9b31b25fa4d1880620bc5ac2ebbfc5435e1f034bba42bc8cbffe48c13511a06d`.
Новый worker PID 4412, generation `f787ec0e-92df-4724-a5bd-a67cac5813e7`.
Подключение на 1144 подтверждено. Полные старые задачи `85d2b28e` и
`b2edc47c` плюс их 83/83 байта совпали. Новая задача `bb5f64e4`
успешна. Инкарнация журнала прежняя.

Post-audit task `c3eaec76-adee-409e-b9a4-b3c0872f2e6a` сверила записи
outbox до и после замены. Все 265 байт формы совпали с receipt Save.
Keeper 9500 в фазе `keeper`, физически жив, активного update нет. Старые
PID 20476 и 10092 отсутствуют. Тестовых окон нет. Пара 9500/4412
оставлена для следующего gate. Рабочий worker 9832 с commit `48c834c`
отвечает на 1143. На K: после прогона 18 544 312 320 байт.

## Нативная проверка освобождения слота после отмены

`81e03ae` сверяет точный launch ID и привязку worker. Журнал разрешает
искать supervisor и по update ID, поэтому успешный поиск сам по себе
не доказывает совпадение launch ID.

Windows `updater-dev` на `81e03ae` прошёл 709 проверок, 42 пропущены профилем.
Task `78704e97-b5f2-4e22-a210-9c0e91720d2e`. Отчёт в shared
`WinBridge/updater-dev/20261118-230420-dccfdaea/result/report.json`, SHA-256
`630906b22c19673c56509798872360eb34ad4975f7bd661ffcc22d0253e80a89`.
Исходный архив `winbridge-20261118T230406Z-81e03ae-07913ad2.zip`,
SHA-256 `ece2bf8568b2fd2745e60a0d7e13fa4167c6d680ada7400e1ac59451142f5f10`.
На K: 18 404 364 288 байт перед проверкой и 14 120 341 504 байта после неё.

`worker-desktop-broker.jsonl` подтверждает четыре теста, в том числе новую
проверку с живым оригинальным supervisor, его реальной IPC-отменой и
историей в SQLite. До выхода supervisor, без записи abort либо при чужом
владельце или launch ID слот остаётся занят. Совпадающая завершённая
отмена освобождает слот и сохраняет прежние ID, дедлайн, причину и запись
журнала. Тест подготавливает запись сбоя привязки внутри broker. Проверка
отмены после Save с реальным Desktop и повторного запуска через обычный
`update` остаётся открытой. В этом прогоне окон не было, тестовый runtime
с парой `4412`/`9500` сохранился.

Debian: три теста broker, 27 проверок профиля и MSVC all-target check.
`0d4d767` приводит проверку Python к новому селектору профиля.
Автоматическое открытие Desktop в tray и перенос рабочего legacy runtime
идут отдельными этапами. Команды переноса собраны в
[руководстве установки](../guides/installed-updates.md).
