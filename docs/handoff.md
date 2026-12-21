# WinBridge: текущая точка продолжения

## 20 декабря, рабочий переход остановлен до замены файлов

**Сначала сверить исходную попытку.** Оператор b04ea7b0-92ca-40c6-809a-ac2fb2cda8d2,
ключ `standard-4dae084b-720e-498d-83de-f3c8b5a9d2ad`, Start task
38118855-b1d2-457b-8d15-fab6d2ce53fc, update
`15222264-2bac-4e08-a960-a49231dcd229`, candidate_verified rev 10,
indeterminate, exit_uncertain. Не повторять Start, Save или Exit.
Рабочий eff95598 на 1143, PID 20696, generation
17bc14b0-75bd-4f8b-820c-ba5baeb072fe, keeper 7884, supervisor 1308.
Desktop 14040 birth 134422297985272970 остался в трее, хеш форм совпал.
Старые сроки установленного GUI действуют до замены. Из 300 с на Save/Exit
резервирование заняло 88,734 с. Saved на 227,850 с, Exit выдан на 234,184 с.
Есть native.updater.exit.received, нет native.updater.exit.requested.
Ответ об ошибке Supervisor IPC timeout через 46,692 с. На счётчике
оператора оставалось 287 с. Увеличение его срока эту ошибку не исправит.

Пакет 94aad773, архив под корнем установки
`.winbridge/updater/archives/working-exit-uncertain-15222264` с .keep.
Пакет 1fc44158 проверил хеши и quick_check обеих копий SQLite.
История 3514 задач, 14057 событий, 32009 частей, 51 543 205 байт
совпала с исходной. Build Job отсутствовал, Domain пуст,
Activation содержал 20696 и его conhost 14540. Повторно проверить перед
восстановлением. Исходники уже 411df1ce, бинарники eff95598.
Abort и rollback не выдавались. Не менять исходники до подтверждения abort.
Для abort нужен подтверждённый исходным supervisor выход Desktop.
Сохранить supervisor и его дескриптор. Проверить возможность штатного выхода
без повтора Exit. Далее [порядок восстановления](guides/installed-updates.md).
Keeper уже делегировал попытку. До нового Start проверить необходимость
офлайн-перехода на совместимый GUI и заново подтвердить рабочую цепочку.

### Проверки 411df1ce перед рабочей попыткой

TEST восстановлен на 1a382259, план 9a0b5df7, применение 4beacbcc,
run 12 launcher 2036, задача 2dfba5ad, ротация 0affe93a.
Перед full Debian 35 GiB, Windows 64 699 908 096 байт.
Windows full 20261220-222618-0820ff0f прошёл, 43 команды,
917 passed, 45 ignored, четыре образа. Ротация 9ebbb57e. Main33 не запускался.
TEST-205 Standard 1a382259 → 411df1ce
`2cfda574-f885-4593-861b-fc3ade5eaa13` committed rev 17,
Save/Exit 301,620 с из 600. Подтверждены 432 задачи, 5 964 794 байта,
формы и трей PID 22320, keeper 20484, 1144 generation
117cccec-5066-4403-8ec7-b80001fcfdad, track-successor f5ff0004,
задача 090abfd8, ротация bbf7603e. Перед TEST 64 391 270 400 байт,
перед рабочим переходом 63 939 964 928 байт.

## TEST-205, V5 20 декабря

1a382259 прошёл Windows full 20261220-201320-c0b5bca1,
43 команды, 917 passed, 45 ignored, четыре образа. Ротация 21f44e97.
Перед сборкой 28f27484 Windows 67 422 609 408 байт, Debian 35 GiB.
TEST подготовлен офлайн по плану 760c4fd1. Run 11, контрольная задача
be62f22e, ротация 4660a77e. В TEST 1a382259 → 14b28764
`460a01fc-4624-4763-b70b-0dca8da00b8a` committed rev 17, Save/Exit
264,098 с из 600, V6 entry 73,280 с с остатком 80,903 с,
V7 20,342 с из 90. Подтверждены история 430 задач, трей, черновик,
launcher 8ffbd0e9, задача f91b43cd, ротация c3b8e46c.

Следующий переход через keeper 14b28764 → 1a382259, оператор
25ee779f, `b9d902e3-b059-4811-9f2c-1ee83a128e11`. На билете 90 с
владение получено за 10,620 с. После Save/Exit и замены V5 indeterminate
при оставшихся 182 с. Private activation channel read failed. В Debian
наблюдался SYN-RECV на 1144. Причина выхода receiver не доказана.
Устранён отдельный предел 10 с локального запроса V5. При потере
ответа supervisor различает доступные признаки локального сбоя IPC
без публикации вывода worker. Локальный full local-20261220-171123-b3ee1d85,
1495 passed, 19 ignored. Windows target прошёл. Main33 не запускался.

Старый launcher отказался читать новый билет 90 с. Отдельный launcher
из чистого 14b28764 подтвердил пустой Job и отсутствие receiver 15232.
После архива с обоими журналами и проверки процесса остановлен только
TEST supervisor 11548. Для этого TEST использован отдельный helper
из staging/standard205-3121346d-77d4-4fca-9de8-10303d302d3d.
Проверены конкретные ID, scope, epoch, хеши V5 и предшествующих записей,
отсутствие V6 и финализации, выход процессов, Job и пользовательские данные.
Пакет 4d881d10 восстановил 14b28764, 431 задачу, 5 964 711 байт вывода.
Архив с .keep `.winbridge/updater/archives/test-205-unfinalized-b9d902e3`.
Run 11 и helper-start сохранены после cleanup. Ротация d0c01e9d.
Launcher 2036 из указанного staging в target/debug, клиент 4840
сессии 514ad6e5-1665-4f8f-a381-07624a563750. Клиент вызывает прежний
закреплённый CLI с явным PID нового сервера. Не очищать этот staging.
Перед следующей сборкой Debian 35 GiB, Windows 65 012 576 256 байт.

## TEST-205, истечение срока V6 20 декабря

14b28764 прошёл Windows full 20261220-185331-1c42dbe6, 43 команды,
917 passed, 45 ignored, четыре образа. Ротация d3ed96b4.
Run 10, оператор 83e481e1, попытка `aef9ea3e-41c5-4c0c-a528-10a1f9ef253d`
из 636352d0. Save получил ответ за 46,04 с, Exit подтверждён.
V6 issued за 48,947 с до конца 480 с, затем indeterminate rev 1,
receiver 14948 завершился, Job пуст. Нет решения финализации.
Повтор запрещён. Штатный rollback-unfinalized-standard требует
подтверждённого V6 и к такому состоянию неприменим.

Только для этого TEST собран отдельный helper в staging/standard205-f74aa97e-1348-4c21-af3e-cee41278daa2.
Он проверял истёкший indeterminate V6, конкретный ID, scope, epoch,
выход receiver и хеши пяти записей, сохранив проверки графа, Job,
данных и отсутствия финализации. В поставку он не включён.
Архив с .keep `.winbridge/updater/archives/test-205-unfinalized-aef9ea3e`.
Launcher 12316 подтвердил recovered run 10. Пакет ac4ec6d3 вернул
636352d0, оба процесса завершились, проверка 06126844 подтвердила
sequence 253, epoch 32, 429 задач и 5 964 545 байт вывода.
Ротация fed77d77. Перед сборкой Debian 35 GiB, Windows 67 392 253 952 байта.
Локальный full local-20261220-150405-947ad988 прошёл, 1494 passed,
19 ignored. Windows target и пять проверок wiring прошли. Main33 не запускался.

## TEST-205, Save/Exit 20 декабря

После ротации 54fcaa2d в run 9 supervisor 14028 версии 512b93f6
использовал старые сроки GUI. Оператор baac5a32, попытка
`ffaf2a40-d1da-418f-a992-b5c69c88a93b`. Резервирование 90,080 с,
чтение той же резервации 38,938 с, ACK Save неизвестен через 45,053 с.
Без повтора. Пакет ba740c63 подтвердил abort, failed_before_cutover
rev 12, восстановил исходники 512b93f6. Сверены все 428 задач,
5 964 463 байта вывода. Кандидат сохранён в
`.winbridge/updater/archives/test-205-aborted-ffaf2a40/candidate`.
Ротация fec2c50e. Сборка 157b7da5, Debian 35 GiB,
Windows 68 202 352 640 байт. После проверки форм и подтверждения
отмены остановлен TEST Desktop 11340. Launcher подтвердил stopped run 9.

План 17999956 применён пакетом 7d0b9004 только к TEST. Оба журнала
сохранены. Архивы recovery и history с меткой 20261220T184451465114Z.
Run 10, worker 16544 из 636352d0, подключён на 1144, контрольная задача
e11346b1 прошла, Desktop 10200 восстановил черновик. Ротация 805c8746.
Локальный full local-20261220-134218-771a56cb, 1494 passed, 19 ignored.
Проверка Windows target прошла. Перед Windows full Debian 35 GiB,
Windows 69 131 198 464 байта.

## TEST-205, подготовка перехода с новым supervisor 20 декабря

636352d0 прошёл Windows full 20261220-164711-ba757b9a,
43 команды, 917 passed, 45 ignored, четыре образа. Без Main33.
Ротация 61eb6137. В run 8 попытка 0375c9d7 (оператор 3fa93412,
Start b8999579) остановлена до Save. После завершённого abort
резервация Desktop сохраняется до выхода исходного GUI. Новый abort
подтверждён, пакет 6636f224 восстановил исходники df45b816,
кандидат в `.winbridge/updater/archives/test-205-aborted-0375c9d7`.
После сверки форм остановлен только TEST Desktop 12472, новый
9792 восстановил тот же черновик. Ротация cc499ac3.

Run 8, оператор b2e9559e, попытка `912600a4-8537-44ef-8e61-6aaf7f883c0e`
из df45b816 прошла GUI Save/Exit. На ревизии 16 V7 занял 20,962 с.
Фактический supervisor 11204 имел версию df45b816 с лимитом 20 с.
ZIP назначения не меняет этот процесс. Повтор Start запрещён.
Архив `.winbridge/updater/archives/test-205-unfinalized-912600a4`
с .keep, обоими журналами и управляющими файлами. После сверки
Job (304, conhost 11184) launcher подтвердил recovered, затем Job пуст.
Пакет c9e57101 завершил rollback-unfinalized-standard. Сверены
427 задач и 5 964 380 байт вывода.

Для проверки нового supervisor при остановленном TEST выполнена
отдельная установка 512b93f6. Сборка c799db58 из чистого ZIP,
Debian 35 GiB, Windows 68 658 085 888 байт. План 5d0540c6, пакет
47072a25, оба журнала сохранены, архивы recovery и history с меткой
20261220T181810761770Z. Это подготовка слота, не переход Standard.
Launcher 12316, run 9, PID 16204, generation 16991290-9fe6-4446-a0ed-e8ebf2f98413
на 1144, новая задача c8a2fa2b прошла, Desktop 11340 восстановил
формы. Далее проверить Standard с GUI на 636352d0.

## TEST-205, ожидание GUI 20 декабря

512b93f6 прошёл Windows full 20261220-154751-30683b8d,
43 команды, 916 passed, 45 ignored, четыре образа. Ротация fe0763e4.
Run 8, оператор 5231bc13, Start c341da8c, попытка
`196dd52d-b97f-4dbf-8562-5bf752cc1541` дошла до candidate_verified.
Резервирование заняло 84,103 с из 90. Desktop 12472 получил Save,
подтверждения авторизации и выхода нет. GUI ACK unknown через 45,030 с
при остатке 170,693 с. Не повторять команду.

Штатный update-abort по исходному ключу подтверждён, failed_before_cutover
rev 12, supervisor вышел. Сверены все 427 задач и 5 964 380 байт вывода.
Пакет 6733994a восстановил исходники df45b816 из rollback-checkpoint,
проверил оба манифеста. Исходники кандидата в
`.winbridge/updater/archives/test-205-aborted-196dd52d/candidate`.
Worker 15716 и Desktop 12472 остались исходными, черновик совпал.
Ротация ad9782f0. Рабочая установка eff95598 без изменений.
Перед следующей сборкой Debian 35 GiB, Windows 69 992 718 336 байт.
Локальный full local-20261220-113758-bfd22d65, 1494 passed, 19 ignored.
Проверка Windows target прошла. Main33 не запускался.

## TEST-205, восстановление после V7 20 декабря

Локальный full local-20261220-103711-e9c5a9d1 прошёл, 1493 passed,
19 ignored. Проверка Windows target прошла. Main33 не запускался.
Перед сборкой Debian 35 GiB, Windows 68 406 935 552 байт.

Run 7, холодный переход eff95598 → df45b816 с GUI завершён,
`20de7c79-450c-4b4f-a827-69786f5f8c6e` committed rev 17.
Desktop 9688 вышел за 244,413 с. Подтверждены launcher, история
425 задач и новая задача e18036f2. Ротация 7835f395.

7ec19329 прошёл Windows full 20261220-141957-0023709e,
43 команды, 915 passed, 45 ignored, четыре образа. До сборки Debian
35 GiB, Windows 70 976 385 024 байт. Ротация b884fdbc.
Управляемый переход df45b816 → 7ec19329, оператор cbaec781,
Start 1040564b, `819f2962-4872-492a-b325-4f5699bc2271` прошёл Ready
со смешанным билетом 20 с (Spawned 1,335 с, owner 10,197 с).
Rev 16 indeterminate в V7. Проверки графа и IPC заняли
7,075 + 7,377 + 6,966 с при лимите 20 с. Не повторять Start.

Архив с .keep и обоими журналами в
`.winbridge/updater/archives/test-205-unfinalized-819f2962`.
Run 7 recovered, выход процессов и пустой Job подтверждены.
Пакет 6c1f1abb завершил rollback-unfinalized-standard.
Сверены df45b816 и текущие 426 задач, 1704 события, 1683 блока,
5 964 297 байт вывода. После проверки cleanup и Job исходный
helper-start сохранён в архиве. Launcher 12316 run 8, worker 15716
на 1144, generation e9af1854-aa6a-4572-a018-c5909110143c,
задача a6203ea8 succeeded, ротация 8dcd02c0.
Desktop 12472 восстановил черновик. Далее проверить кандидата
с увеличенными сроками наблюдения. Рабочая установка остаётся eff95598.

## TEST-205, восстановление до Ready 20 декабря

Кандидат df45b816 согласовал ожидание V8 с 30 с в worker.
Локальный full local-20261220-025920-78eccf30, Windows full
20261220-084548-04af09c1, 43 команды, 914 passed, 45 ignored,
4 образа. Main33 не запускался. Перед сборкой Debian 35 GiB,
Windows 73 601 241 088 байт. Ротация f2d3c555.

TEST run 6, оператор 7347fd7a, Start af4222f0, попытка
`5047039f-580f-4351-8502-b6ac5021fe58` осталась requested rev 0,
supervisor 17104 spawned rev 1, затем процесс вышел до Ready.
Наблюдение Spawned на 10,423 с после входа, исходники на 12,452 с,
owner на 18,001 с при остатке билета около 15,6 с на входе.
Нет lease worker или применения исходников. Не повторять.
Архив с .keep в `.winbridge/updater/archives/test-205-run6-ready-5047039f`.
Сверены процессы, оба журнала и Job с TEST worker и conhost,
подтверждён выход Desktop, keeper, worker и освобождение Job.
После выхода сохранена заблокированная квитанция helper.
Пакет fe1eb34a восстановил только журнал updater до sequence 162
и штатно согласовал guard eb4c2b4e. Сохранены текущие 425 задач и вывод.
Launcher 12316, клиент 15488, run 7, worker 10172 подключён на 1144,
Desktop 16548 с исходным черновиком. Ротация 9107fe42.

Ветка fix/managed-ready-205 сокращает предварительное чтение до проверки
конкретной резервации, запуска и активного запроса. Проверка полной
истории остаётся в транзакции получения владения до Ready. Локальный full
local-20261220-042349-f0c5e5bc, 1492 passed, 19 ignored. Windows target
прошёл cargo check. Нужны Windows full и управляемый переход TEST.

## Рабочая пара, первый переход 20 декабря 2026

После ротации 5a6d1c2f открыли Desktop 22400 в фоне. Свободно
74 453 422 080 байт Windows. Оператор b6ce7981 через TEST-205,
один Start 8b27d315, обновление `9ad8e5cf-6402-4a2f-8fe0-316cafa1d982`
из 5f4ab8c7 до eff95598. Сохранение за 195,360 с, Exit за 246,887 с
от допуска. Подтверждены committed rev 17, keeper 7884,
generation 17bc14b0-75bd-4f8b-820c-ba5baeb072fe на 1143,
Desktop 14040 в трее, исходный хеш форм 47675397… совпал.
Сверены 2309 задач, 9237 событий, 26978 частей вывода (37161210 байт).
Новая задача 4756dfc9 успешна, ротация 045eac6d. Следующий рабочий
переход через keeper после Windows full и TEST кандидата V8.

Для новых задач проверки Windows лимиты worker составляют 60 минут
updater-dev и 90 минут full. Опрос останавливается при простое 600 с.
42 теста test-updater-dev.py, включая проверку запроса и обеих квитанций.

## Рабочая .205, 20 декабря 2026

Оператор 53198e1e через TEST, единственный Start ce6e9f55,
`b3ac04d4-ff9c-42c6-9dff-4805d32ac755`, GUI 1236d7b7 → 5f4ab8c7.
Рабочий Desktop и worker вышли. Supervisor 17124 из 1236d7b7
трижды потерял наблюдение при подключении к IPC примерно через 3 с
при внешнем ожидании 45 с. Root replacing rev 14, shutdown exited.
Исходники уже изменились, файлы runtime совпали с previous-runtime.
Нет intent резервирования состояния и записи замены, обязательной
для rollback-interrupted-standard. Оператор остаётся needs-inspection.
Не повторять Start или rollback для этой попытки.

Архив с .keep в `K:\_proj-26\winbridge\.winbridge\updater\archives\working-before-rollback-205-b3ac04d4`.
Пакет e10cde36 сохранил файлы, управление и согласованные копии обеих БД.
Разовая утилита 9fb5acc1 из исходного ZIP после исправления сравнения
JSON-фазы прошла проверку на копиях (f8797c06). Пакет 1b516f73
после проверки точного процесса, Job и доменов принудительно завершил
зависший supervisor, подтвердил выход и взял обе блокировки.
Восстановлены исходники и только журнал updater из checkpoint sequence 288.
Штатная release_offline_rollback освободила lease в текущей базе worker.
Все таблицы updater сверены, guard архивирован. Это ручная процедура
через launcher, автоматическое восстановление до замены остаётся открытым.

Чтобы исключить прежний лимит IPC при холодном старте, через launcher
собран комплект 5f4ab8c7 (bfa1e1c8, 35 GiB Debian, Windows 75 101 102 080 байт).
План 2e0e03ce, применение 181bf076, оба журнала сохранены.
Рабочий worker 12900, generation 9be44269-41f7-4c5f-9318-41d72b14f235,
подключение 1143. Сверены 2308 задач, 9233 события и 26974 части
вывода (37158673 байта). Этот ремонт не засчитывается в рабочую пару.

## TEST-205 через keeper 5f4ab8c7 → eff95598, 19 декабря 2026

Локальный full local-20261219-173057-f8c14c29. Windows full
20261219-230052-925e250b, задача 643e835a-4d68-42e9-8882-7955923d14e7,
43 команды, 914 passed, 45 ignored. Проверены 4 образа и исходники,
проверка Ready после прежних 12 с с отказом чужому родителю, остановка
без Handoff и корректное время capture. До сборки 35 GiB Debian,
79 091 822 592 байта Windows. Ротация 98b7428b. Main33 не запускался.

До TEST 78 724 988 928 байт Windows. Run 6, оператор
`.winbridge/installed-updates/18b92712-3d48-456c-a02d-469579a05761/state.json`.
Один Start 978f435c-f317-4c01-97f2-2386e6955948,
ключ standard-fba9fbb4-28d7-4564-ba83-13c74eeb8b96,
ID eb4c2b4e-da65-4d36-993f-f357182e47ec. Keeper 12776 создал supervisor
9108. При финализации потерян ответ V8 через 10 секунд, были переподключения
1144. Независимое наблюдение подтвердило Active без повтора команды.
Committed rev 17, generation bc77ea5d-dba1-429e-8334-427cb1f35d10,
Desktop 12172 в трее. Сверены 191 задача, 764 события и 749 частей вывода.
Пакет 78805127 подтвердил обе записи цепочки и Exit за 205,057 с.
Задача 577672c8 успешна, ротация 91480e16.

Оператор c7de1c22 прошёл 39 тестов и наблюдал этот переход более 30 минут
без ручного resume, сохранив предел 600 с без прогресса. Ревью eff95598
подтвердило отдельный срок Handoff, исходное окно запуска и проверку
полномочий. Рассмотреть согласование ожидания ответа V8 с 30 с в worker.
Следующий этап — рабочая пара из тех же архивов с GUI.

## TEST-205 после перезагрузки, 19 декабря 2026

Launcher 8372, клиент 9448, статус run 4 indeterminate. Попытка
`0ed3d32f-c28a-4815-ac7b-38a8f5134d89` осталась requested rev 0,
supervisor intent без PID, есть bootstrap reservation. Не повторять.
Проверены предыдущая загрузка, оба lock, отсутствие активных работ,
процессов и leases. Пакеты 833bf38c и bd9dc98d сохранили журналы,
runtime и управление в `.winbridge/updater/archives/test-205-run4-reboot-20261219`
с .keep. Через SQLite backup вернули только журнал updater к проверенной
точке rollback-checkpoint оператора 56f61920 (sequence 126).
Сверены все таблицы и история задач, штатно согласован guard c9e46985.
После перезапуска launcher 458209e6 run 5 отклонил ключ
standard-55fd3c1d-99db-498a-85d5-a347c03719a2 до регистрации запроса
из-за прежнего helper-start. После проверки архива, boot, Job, завершения
исходной сборки и остановки run 5 пакет 04219346 перенёс эту квитанцию
в run4-original-helper-start.json в том же архиве. Исходный request
оставлен для запрета повтора. Текущая task DB сохранена.

Run 6, launcher 8048, клиент 13816, session 79228aa9-ea88-4258-ac1c-9c87d187b603.
Перепроверить перед использованием. Холодный Standard с GUI из 1236d7b7
в 5f4ab8c7, 35 GiB Debian, 81 229 242 368 байт Windows.
`.winbridge/installed-updates/6fabbdd7-0a6a-4c06-bbf2-c95439a8cac3/state.json`.
Ключ standard-4afa8245-f1e2-4ea7-9692-58a871c97ed5, одна задача Start
1e955da6-fe6a-432d-9444-afcbbefaf43a, ID b9d09198-9a85-418a-9b16-3ed4aebe4b10.
После committed rev 17 общий срок наблюдения 1800 с истёк. Resume
подтвердил keeper, generation d54fddda-a7c2-4655-9f82-719704b85cb4,
190 задач, 760 событий и 746 частей вывода. Desktop 9104 вернулся в трей
с тем же черновиком. Пакет 4f96b3ad подтвердил цепочку и Exit за 179,564 с.
Новая задача 3e6c3372 успешна, ротация b716cc69 завершена.

Ревью 5f4ab8c7 подтвердило ограничение Start остатком билета,
проверки PID и отсутствие повторной отправки. Здесь запускал старый
холодный worker. Новый клиент Start проверять на следующем переходе
из 5f4ab8c7 через keeper. Для следующего кандидата проверить ожидание
Handoff после Ready и диагностику времени capture. Рабочий 1236d7b7
не обновлялся.

## После перезагрузки .205 и проверка ожидания IPC, 19 декабря 2026

На ветке `fix/keeper-start-reply-budget` кандидат `5f4ab8c7`.
Локально прошли updater-dev `local-20261219-164824-487c3596` и full
`local-20261219-165728-e6745b31` (до сборок 46 GiB), 36 тестов оператора.
Windows full, задача `1b913ad8-4b3f-422b-bced-ddc015ba713c`, до сборки
86 363 508 736 байт. Отчёт в
`/mnt/hgfs/shared/WinBridge/updater-dev/20261219-215126-68f705ba/result/report.json`.
43 команды, 914 passed, 45 ignored. Проверены занятый канал дольше 3 с,
медленный ответ, остаток времени Start и наблюдение после истечения срока.
Остановка наблюдения после 600 с без прогресса сохранена. Ротация
`e31c7ab4-72eb-4d03-8d5d-d09a5881948c` успешна. Main33 и переходы не запускались.

Рабочий worker `1236d7b7` подключился к 1143, generation
`7c2cb35b-0928-4033-9c15-755cddf08d49`. Кандидат не установлен.
Перед продолжением проверить живые identities, восстановить независимое
наблюдение через launcher 205 и сверить исходную попытку TEST
`0ed3d32f-c28a-4815-ac7b-38a8f5134d89` по журналу. В
`.winbridge/installed-updates/56f61920-58a2-4d45-ae45-6fdb2ba6c0e6/state.json`
сохранён needs-inspection после таймаута Keeper Start, последняя известная
фаза requested. Не повторять Start. Срок ожидания задаёт вызывающий клиент,
поэтому сборка кандидата сама по себе не исправит старый worker.
Затем проверить TEST с GUI и два последовательных рабочих перехода.

## Рабочая .205 после восстановления, 16 декабря 2026

Рабочая попытка d0278cdc-2ade-4bce-b9dd-9eb6f8839047, ключ
standard-787334b0-3c4d-4139-afa7-af241d5aec09, задача 23be26f5-69d3-42df-911d-6c3669e94ff2,
`.winbridge/installed-updates/97cc27f1-f161-4a2b-90b7-27f47a729a45/state.json`.
После indeterminate подтверждено failed_before_cutover rev 1, supervisor
11320 остановлен, Handoff не получен. При получении владения оставалось
457 мс из 20 с. Не повторять Start. В 1236d7b7 холодный Ready получил 90 с.

Перед сборкой 46 GiB Debian и 79 902 982 144 байта Windows.
Сборка dd4e89b6, план f52837c3, операция 1b650642-4326-434b-b308-f487c080ff28.
ZIP восстановления перепакован, сверены манифест, состав и хеши файлов.
Save/Exit 0ed0810b, штатная остановка 0e899f05, применение a6bcf76c.
Квитанция в `.winbridge/updater/staging/offline-repair-working-205-standby-1236d7b7/working-ready.json`.
В `.winbridge/updater/archives` снимок до остановки working-before-repair-205-d0278cdc,
история history-20261216T144301842408Z. Совпали 2021 задача, 25555 записей
вывода (34040295 байт) и журнал updater.

Рабочий 1236d7b7 на 1143 PID 24204 birth 134419058252707892,
generation d1a4fb5b-d040-4cbc-a724-914fef99e6ca. Desktop 20404
вернулся в трей, формы и настройки совпали. Задача 05998bff-4975-4ce0-8aa8-aa33abfa9531
успешна. Перед действиями заново проверить identities. Следующий этап
начинается с новой пары кандидатов для последовательных Standard с GUI.
Восстановление в эту пару не входит.
Ротация b458d805 завершена. Актуальный комплект recovery-20261216T144513843602Z.

## TEST-205 переход 0016055e → 1236d7b7, 16 декабря 2026

Windows full 38bc0241 завершён, 43 команды, 910 passed, 45 ignored.
Проверены coherent_startup_snapshot и crashes_before_receipt_or_handoff.
Main33 не запускался. Ротация 751f879a завершена. Перед TEST 46 GiB Debian
и 81 933 737 984 байта Windows. Launcher fa8a08b2 подтвердил Desktop и цепочку.
Start 4a19efd5-b0cc-4478-abba-b0fd91d7f256, ключ standard-c071d0af-6f10-4253-93d8-58f15e2c9d07, ID
c9e46985-7567-40ca-96e1-5567e40cbbe8. Состояние в
`.winbridge/installed-updates/84ecf636-8366-4b3d-9a67-0ef64a477b92/state.json`.
Committed revision 17, keeper и соединение подтверждены. TEST worker
generation bff4618e-c848-4da8-9982-67e362409a72. Совпали 184 задачи,
736 событий и 724 части вывода. Desktop 6556 вернулся в трей с черновиком.
Пакет 43c0b961 подтвердил цепочку launcher и выход за 169,554 с.
Новая задача 1efa644f-de56-4bac-a23d-f0d2bfea8875 успешна, ротация
6d0e03c6 завершена. Это управляемый переход с keeper, холодный запуск
из установленной 1236d7b7 отдельно не проходил.

## После таймаута Ready, 16 декабря 2026

Рабочий 3e273468 подключён к 1143 после штатного перезапуска.
PID 18108 birth 134418873693157121, generation 7fd9e624-1a72-4623-9da9-f607aebd4425.
Desktop 17328 остался запущен, TEST-205 на 1144 и launcher ниже.
Перепроверить identities перед действиями.

Попытка ddc00f59 завершилась failed_before_cutover rev 1, supervisor 17336
stopped rev 3. Запуск холодный после перезагрузки. В stderr owner_acquired
за 19,758 с из 20, родитель не получил Ready вовремя, Handoff не выдавался.
Наблюдение завершилось сразу при ошибке с остатком 557 с.
Launcher 8888504b и 166c10d9 подтвердили завершение, прежние исходники,
формы и отсутствие активной lease. Worker сохранял indeterminate в памяти.
Нового Start и abort не было. Снимки обоих журналов и квитанции в
`K:\_proj-26\winbridge\.winbridge\updater\archives\working-after-ready-timeout-ddc00f59`.
Пакет bebc3078 сохранил данные, 54803797 штатно остановил только worker,
c898239c запустил тот же EXE, 355a3c2f подтвердил historical failed_before_cutover,
подключение и совпадение 1903 задач, событий, вывода и журнала updater.
Независимое чтение f6d39037 подтвердило failed_before_cutover и русскую
диагностику после исправления передачи Unicode. Локальный report сохраняет
первый таймаут отдельно. Для fix/cold-supervisor-ready 1236d7b7 локальный
updater-dev прошёл (784 passed, 8 ignored). Windows full 38bc0241-839c-4f18-b63a-f338546475e0
запущен, до него 46 GiB Debian, 86 666 424 320 байт Windows.
Квитанция .winbridge/updater-dev/20261216-094201-20be59bf/accepted-run-info.json.
Следующий шаг — проверить изменение холодного Ready. Исходный worker
3e273468 по-прежнему использует 20 с независимо от нового архива кандидата.

### Вторая рабочая попытка, 16 декабря 2026

Рабочий 3e273468 → 0016055e после перезагрузки. Через TEST-205
отправлен один Start 064a49ae-6716-491c-a773-95fc97d79909, ключ standard-d3caad73-28b9-478a-824f-3135e5ea9dbc.
Исходная попытка ddc00f59-6b26-43ba-bd59-1df607cc7dbf по
`.winbridge/installed-updates/ed45bc2a-1dc7-4e29-bf19-bcbfe5fddca4/state.json`.
Не повторять Start. Пакет eeff2619 проверил владельца, установку и исходники,
запустил Desktop 17328 в фоне. Хеш настроек и форм совпал с первым переходом.
Перед стартом 46 GiB Debian, 87 049 850 880 байт Windows. Подготовлены оба
снимка в staging оператора и архив отката 3e273468. До попытки 1903 задачи,
7613 событий и 25006 частей вывода.

## TEST-205 после перезагрузки, 16 декабря 2026

Standard 3e273468 → 0016055e завершён на TEST, committed rev 17, keeper.
Generation 11a4cd9b-38f5-4b0d-a35d-27405f8f9061, Desktop 10104 вернулся в трей
с прежним непустым черновиком. Старые задачи и вывод совпали. Новая задача
f9d32252-92a9-4df4-b6db-becb673ac07d успешна. Launcher ce3ca710 подтвердил
выход за 131,352 с из 300 и преемника run 4. Ротация bc9ead86 завершена.
 Задача 5c71539c-ac64-4a38-ad40-2640241d96e6,
ключ standard-ac53fee3-3120-4151-8d02-e690e4b4d5ce, update ID db142654-790a-43aa-8e99-bef127dc8816.
Состояние в `.winbridge/installed-updates/8c9bafac-b358-4bd5-8c28-b744c5ef8861/state.json`.
Не повторять Start. При Prepare свободно 46 GiB Debian и 88 429 514 752 байта Windows.
Оператор создал task-checkpoint и rollback-checkpoint. До перехода
175 задач, 700 событий и 692 части вывода совпали с исходным снимком.

Рабочий 3e273468 на 1143, Desktop после перезагрузки не запускался.
TEST run 3 от предыдущей загрузки. Подтверждены обе свободные блокировки,
нет активных leases, работ и процессов слота. Пакет 2decd319 сохранил
снимки SQLite, guard и квитанцию в
`K:\_proj-26\winbridge\.winbridge\updater\archives\test-205-run3-reboot-20261216`.
Штатный reconcile-completed-restart для ddfb3f31 архивировал guard.
После сверки файлов и блокировок пакет eaee6dd0 перезапустил TEST launcher,
см. `/mnt/hgfs/shared/WinBridge/test205-restart-20261216-run3.json`.
Launcher 10056, клиент 8548, session ac3fcf68-7018-4603-b466-cd73f179b766.
Пакет 7a7f1b29 запустил run 4, PID 4908, generation ebdb7fe3-cb8e-429c-9eef-dfe55ef7bb25,
реальное соединение с 1144. Desktop 15872 запущен пакетом 557b5e16
в фоне с прежним черновиком. Ротация a79003ce завершена.

## Перезагрузка 16 декабря 2026, .205

Пользователь запустил рабочий worker и внешний launcher командами из
[README](../README.md#после-перезагрузки-windows-на-205). Контроллеры
Debian заново запущены из target/debug с конфигами controller-snapshot.local.json
и controller-test-205-20261207.local.json из .winbridge. Рабочий 3e273468,
PID 4224, generation 9651c1a0-b7ce-47ff-afeb-09c8375bfc20 подключён к 1143.
Desktop и TEST worker при проверке не запущены. Прежние PID и keeper устарели.
Launcher PID 13956, slot 205, run 3 indeterminate, прежний PID из квитанции
не использовать. Клиент управления PID 8168 запущен внешним launcher
операцией c6e0babb-f667-4174-9ea0-642ced86fc42, exit 0.
Сессия 0d2a2e57-7f6d-429b-ae2b-126a0a895e5b проверена ответом
e7e5eba0-92db-4238-ac87-11f031b5e9a1. Перед TEST проверить leases, Job,
процессы и квитанцию run 3, сохранить историю и восстановить слот.

Кандидат 0016055e ветки feat/standard-task-checkpoint прошёл Windows full
до перезагрузки. Задача 30839800-1e22-42ee-93ad-77b10e2c3707 succeeded 0,
отчёт в /mnt/hgfs/shared/WinBridge/updater-dev/20261215-203959-342d237f/result/report.json,
43 команды, 910 passed, 45 ignored, без Main33. До сборки 47 GiB Debian,
74 233 991 168 байт Windows. TEST и рабочий переход к 0016055e не запускались.

## Рабочий Standard 5599a7f1 → 3e273468, 15 декабря 2026

Первый рабочий GUI Standard A → B завершён, committed rev 17 и keeper.
Рабочий 3e273468 на 1143, PID 8940 birth 134418400821635698,
generation a6e762a9-de90-4a1e-a4a2-2aeb126e63b4. Desktop 14976
birth 134418406225474557 в трее. TEST-205 на той же версии, данные ниже.
Далее проверить B → C с supervisor из нового архива. До перехода
перепроверить обе установки и launcher. Для отката к B использовать
`/mnt/hgfs/shared/WinBridge/updater-dev/sources/winbridge-20261215T192056Z-3e27346-05649e4a.zip`
SHA-256 c5b8c0277ba23dbc8ee3af7f520135c0a82894dd99c5914e2f1aa23cb631e3b9.

Start через TEST-205, задача afe9b4fb-d9e0-4abe-b1b6-14dc0ebc7f06,
ключ standard-e79444cc-6a85-44d1-9143-baef150cbb4b, update ID
bdf997da-996b-4794-8f3a-feb94b612cfe. Итог в
`.winbridge/installed-updates/9a105c76-4269-4416-b0ef-c2b943bd4838/state.json`.
Не повторять Start. Проверка launcher ee0480b4 и оба снимка в
`K:\_proj-26\winbridge\.winbridge\updater\archives\working-before-standard-205-3e273468`.
До перехода 47 GiB Debian, 74 971 987 968 байт Windows.
Исходный Desktop 11076, хеш форм 476753976b32945772dae10cc00e0947d78b7e11488da892036a4ac7ae584242.
Сверены 1799 задач, 7197 событий, 24500 частей вывода (31654445 байт).
Новая задача 07b1a1d1-7f40-48d6-a45e-1d7947176252 успешна, три части вывода.
Launcher d6189f7a подтвердил saved за 176,931 с, exited за 221,847 с
из 300. Хеш форм и настроек совпал, рабочая форма была пустой.
Ротация 92dcd04c завершена, recovery-20261215T203836432788Z
и history-20261215T203836432788Z в каталоге archives.

## TEST-205 Standard 5599a7f1 → 3e273468, 15 декабря 2026

Windows full 32e60222-5d9a-4a56-aa59-5abf703d913b, 43 команды,
910 passed, 45 ignored, 0 failed, без Main33. Отчёт в
`/mnt/hgfs/shared/WinBridge/updater-dev/20261215-192100-d3d58184/result/report.json`.
Перед проверкой 47 GiB Debian и 76 364 787 712 байт Windows.
Ротация 4cf09085 завершена. Launcher 87a6b035 подтвердил исходный
TEST Desktop 23820 с черновиком и цепочку владельца. Перед переходом
75 839 660 032 байта Windows, 47 GiB Debian.

Start выдан один раз задачей 7f047ab6-3eec-4d0c-a0ff-b831f0935d8d.
Ключ standard-98e9f2da-a36c-4368-8cbc-cc15b1d4fff3, update ID
ddfb3f31-153e-4fb3-b0d5-2ad93765c1f5. Committed rev 17, keeper подтверждён.
`.winbridge/installed-updates/2d680160-c6c0-44bb-8e5f-a28a5fc7bafc/state.json`.
TEST generation 93161ae7-a444-4b81-b2b4-2350efd22f63. Launcher f0a56b8b
подтвердил цепочку и штатный выход за 118,944 с из 300. Desktop 15180
birth 134418385584965752 восстановил черновик в трее. Совпала история
56 задач, 224 событий, 218 частей вывода. Новая задача 9c146b73-c12d-47f1-9fad-531a2fb65550
успешна, ротация c52f5848 завершена.

Ветка feat/standard-task-checkpoint, 0016055e, добавляет снимок task DB
к подготовке с обоими флагами. Debian 33 теста оператора. На Windows
dba87465-ccfd-44e8-aad6-879de96139bb подтвердил три отказа до Start
на временной базе с записью причин. В Windows full 3e273468 этих изменений нет.

## Предыдущая установка 5599a7f1 после offline repair, 15 декабря 2026

На 1143 был подключён PID 15416, birth 134418357226650871,
generation f73d48c0-d36d-41ab-bf2f-9d6d0c188f57. Desktop 11076
birth 134418357752689033 в трее, настройки и SHA-256 форм совпали.
На 1144 подключён TEST-205. Перед действиями заново проверить обе установки.
Далее два рабочих Standard с GUI от 5599a7f1 через проверенные на TEST версии.

Попытка 761513a1 остановилась на candidate_verified rev 10. Save разрешён
за 19,262 с до дедлайна, обработчик закончил на 10,487 с позже срока.
Exit не выдавался. Оператор вернул indeterminate с остатком 475 с.
Ответ abort потерян, проверка 92825823 подтверждает failed_before_cutover,
abort completed rev 3, активных корней и leases нет. Start и abort не повторять.

После возврата src к 144ce709 применён перепроверенный план b6ec2ddb
пакетом efd2182c-8c4e-4754-bcc4-e42aedce39c1. Штатный выход Desktop
подтверждён a25911c8 после ошибки повторного чтения handle, worker вышел
с кодом 0. Сверены 1701 задача, 6805 событий, 24014 частей вывода
(30627483 байта) и журнал updater. Новая задача 19bf613f-0c08-4771-896b-a496d48825d7
успешна. В K:\_proj-26\winbridge\.winbridge\updater\archives сохранены
working-source-205-after-abort-761513a1\source, working-before-repair-205-761513a1,
recovery-20261215T082307308375Z и history-20261215T191416376943Z.
Ротация 40327577 завершена, новый комплект recovery-20261215T191855245106Z.

### Рабочий Standard 144ce709 → 5599a7f1, 15 декабря 2026

Start уже выдан один раз через TEST-205, задача
`425717a6-4a83-4894-a63c-d8f514a1f228`, ключ
`standard-f430386d-d4ac-480f-a654-8c21b05680bb`, update ID
`761513a1-333a-490e-8c26-0f7e29a18846`. Состояние оператора
`.winbridge/installed-updates/d71ccb85-182a-4f06-9418-2e0cdb4830f9/state.json`.
Попытка завершена, результат выше.
Перед стартом 47 GiB Debian, 77 490 130 944 байта Windows.
Проверка launcher ca5c2eb5-bb52-479f-bbaf-b12ae1f0eea0. Исходный Desktop
23324, birth 134417966497087661, пустые формы и настройки, SHA-256
`476753976b32945772dae10cc00e0947d78b7e11488da892036a4ac7ae584242`.


### Восстановление после отмены 9c6f63db

Launcher ec9da8a5-7401-45e2-bd63-6e9a33b9cc80 подготовил исходники 144ce709.
Публикация 9eedd148-1980-44a0-95c7-691b4f218dc8 под блокировками
архивов и updater сохранила прежний src целиком в
`K:\_proj-26\winbridge\.winbridge\updater\archives\working-source-205-after-abort-9c6f63db\source`.
Оба дерева проверены, journal status совпал. Сборка резервного комплекта
5599a7f1 в staging 4e4bf2fa-91b8-4f92-8b32-ca2d4487d960, до неё
47 GiB Debian и 77 813 145 600 байт Windows. Пакет подготовки
f0daa22d-7f93-4a30-a70c-dc246905c27d, план b6ec2ddb-0a0c-4c77-b1ee-8299b110a443,
`offline-repair-working-205-standby-5599a7f1/repair-plan.json`, применён позднее.

Рабочий worker перезапущен без смены версии и без закрытия Desktop.
Остановка e24cca98-efdc-4818-97ef-a0d508cf1d9e подтвердила выход 21448
с кодом 0. В этой консоли вызов проверки EXE после FreeConsole завершился
ошибкой 0x6. Пакет 729fc63f-4ca0-4296-b06a-4d9a294db6c4 проверил отсутствие
попытки запуска, остановку и снимки. Новый 22236 birth 134418343716247568,
generation f636c8fe-03bf-47ef-a348-73930b01b440 подключился к 1143.
Старая операция historical failed_before_cutover. Согласованные снимки
`.winbridge/updater/archives/working-before-standard-205-restart-9c6f63db`.
Сверены 1701 задача, 6805 событий, 24014 частей вывода (30627483 байта)
и журнал обновлений. Для будущих остановок разделять консоль и запуск.

## Совместимость подтверждена на TEST-205, 15 декабря 2026

Обе попытки run 3 завершились committed revision 17. По одному Start.
Состояния оператора лежат в `.winbridge/installed-updates/<каталог>/state.json`.

- 17cfaf68 → bf9bb4ee, каталог `c8568e52-8000-4821-a649-7b222dd8c1cf`,
  ID `3b56ef20-4134-4605-88f5-ed96a7a05521`. До сборки 47 GiB Debian,
  79 449 849 856 байт Windows. Оператор подтвердил 3 задачи, 12 событий,
  9 частей вывода (246 байт), загрузку Desktop и прежний хеш формы.
  Новая задача `8677243d-c2d4-4ada-b816-705cab08ae86` exit 0.
  Launcher `7f1f3b44-c6ee-43d6-9e3e-6a2b6ca60905`, Exit через 60382 мс.
- bf9bb4ee → 5599a7f1, каталог `5def25f5-bac9-4e89-86d1-acf6a227d339`,
  ID `111982c2-436b-49de-99d1-44604d5f822e`. До сборки 47 GiB Debian,
  78 703 312 896 байт Windows. Подтверждены 4 задачи, 16 событий,
  12 частей вывода (328 байт), хеш формы и ui.commandDraft.restored.
  Новая задача `227e1d1a-9c7b-4efe-b534-eab8cf67d88e` exit 0.
  Launcher `5c7d4887-40d8-4f89-9455-79f3cb871153` подтвердил четыре
  перехода, окно 120000 мс, saved через 61540 мс, exited через 78911 мс.
  TEST generation `1b7e9f34-11dc-4e91-833f-95f31406a402`, Desktop 23820
  birth 134418222483506330. Перед действием перепроверить.

Ротации 40796aa8-b991-41c2-8554-961d76355dfe,
f2e8f724-a03a-4323-a346-3cbc6ecce657 и 90c7abc5-3181-4a59-9097-656e9e17689a прошли.
Пакет `05439306-7cc4-4483-ab19-758bbc15cf8d` сверил SHA-256 supervisor
с записью launcher и проверил его --artifact-info (5599a7f1).
Рабочий worker 21448 и Desktop 23324 по-прежнему исходные. Отмена
9c6f63db подтверждена, active=0, completed revision 3. В памяти
indeterminate, рабочий src содержит bf9bb4ee при установке 144ce709.
Далее подготовить восстановление исходников, проверить комплект отката,
Desktop и оба журнала перед восстановлением рабочей установки.

## Сверка истории и тест потери ответа, 15 декабря 2026

Windows full `5599a7f1` с группой supervisor-frames завершён,
задача `61b12b52-9505-4cb3-9f73-cc5864bb73a7`. Отчёт
`.winbridge/updater-dev/20261215-142419-90fe732a`. SHA-256 ZIP
`ef5c4ee01afcd17acdb32b3e57c59fab4f59b0fe1810daf2bd2dbbe8ad4cc6cd`.
Перед запуском Debian 47 GiB, Windows 79 830 913 024 байта.
43 команды, 910 passed, 45 ignored, Main33 не запускался.
В supervisor-frames.jsonl и worker-update-control.jsonl подтверждены
`lost_reply_after_request_is_a_typed_timeout` и
`abort_with_lost_reply_reconciles_original_pending_lease` соответственно.
Новый параметр оператора `--verify-history` добавлен после упаковки.
Проверены 31 тест оператора и чтение TEST-205 через launcher
`c3a877cc-6317-428e-be8d-2d2f7244a0be`. Счётчики совпали с отдельным
SQL-запросом (3 задачи, 12 событий, 9 частей, 246 байт). Нужна сверка
оператором при смене версии. Для проверки совместимости использовать
управляемый TEST со старой парой bf9bb4ee и новым supervisor.
Архив bf9bb4ee повторно сверен с полным отчётом 20261215-034030-f866ed90.

## Проверка таймаута IPC и следующей поставки, 15 декабря 2026

Ветка `fix/supervisor-abort-timeout-205`. Контрольный тест до правки
воспроизвёл Other вместо TimedOut при истечении срока IPC после отправки.
После правки 19 тестов транспорта прошли. Локальный updater-dev
`local-20261215-085244-b4bbb3dd` — 779 passed, 8 ignored.
Тест `abort_with_lost_reply_reconciles_original_pending_lease` обрезал
ответ реального supervisor после первого байта заголовка. Проверены
завершение исходной отмены и освобождение pending lease без второй команды.
Проверка Windows завершена выше. Не входит в ZIP 17cfaf68.

На Windows пройден full чистого 17cfaf68 (оператор проверяет трей),
задача `3c094647-f53f-459b-a23d-eeb38ff62797`, каталог
`.winbridge/updater-dev/20261215-134903-c5efbb61`. Перед сборками Debian
47 GiB, Windows 81 208 524 800 байт. SHA-256 архива
`1f52e80a9c9227ff25a0cc09b24314598cf803693d3f5bb2e577b96fe812e492`.
42 команды, 904 passed, 45 ignored. Main33 не запускался.

TEST-205 run 3, управляемый переход 808816c0 → 17cfaf68.
Перед Start пакет `48b986e0-4f6c-43c6-9e3e-1df52e7609f4` подтвердил
Desktop 22416, форму и состояние трея. Свободно 47 GiB на Debian,
80 545 026 048 байт на Windows при Prepare. Точка отката 808816c0.
Оператор `.winbridge/installed-updates/86086977-363a-4f37-9df4-f550158821e0/state.json`.
Start `bd444ed0-5435-45e0-8069-06b9d02e68d2` выдан один раз,
ключ `standard-056ea94d-0319-4225-98dc-30aac03c4e21`, update ID
`2aceb522-d8de-4163-8df9-802d35ab3522`. Завершено, committed revision 17,
keeper и оператор подтвердили новую установку. Generation
`444d03a9-e3d4-4563-adea-3db07409208d`, Desktop 19516, birth
134418181087077177. Перед действием перепроверить. Подтверждены загрузка,
готовность Save/Exit, совпадение хеша форм и `ui.commandDraft.restored`.
Две прежние задачи и вывод сверены с `.winbridge/window3-205-before-F.json`
и `.winbridge/window3-205-before.json`. Новая задача
`c7ce6ccb-bf22-4522-ac26-5873197c628f` exit 0, три части вывода.
Пакет `63ad6a88-b013-4f41-9667-b93bebf1209e` проверил черновик и добавил
второго преемника launcher. При первом чтении не было поля reply, повторное
чтение той же квитанции подтвердило exited 0 и оба ID. Окно 300000 мс,
saved через 25538 мс, exited через 32134 мс. Ротация
`a0044529-361b-4c1e-90b6-907448bee096` завершена.

Далее проверить исправление 1ae67808 на Windows, включая потерю ответа
об отмене, и совместимость нового supervisor со старым worker на TEST.
Рабочий 144ce709 не изменён. Успех двух переходов TEST не снимает
неопределённость старого рабочего запроса. Не повторять его Start.

## TEST-205 после несовместимого окна, 15 декабря 2026

Windows full для чистого `808816c0` завершён, задача
`2756975c-0b50-4ea5-9baa-a451fc0f3828`, отчёт `20261215-093727-761cfc40`.
42 команды, 904 успешных теста, 45 ignored, Main33 не запускался.
Свободно перед запуском 47 GiB на Debian и 82 545 598 464 байта на Windows.
SHA-256 ZIP `08f1e79ef609434deafe25fee16fa0742bc733e35d9a6fe775fe74f52b112a9c`.

Пакет `701a48c6-c3df-4234-a211-92de4ee90a5e` проверил состав Job,
снимки журналов и точные процессы TEST run 2. Подтверждены выход всех
четырёх процессов и освобождение Job. Пакет
`9acad731-d980-4404-83c3-5672e8ace1f8` проверил обе блокировки и
перенёс остановленный runtime в архив ниже. Там же сохранены исходный
run.json и данные клиента. Перезапуск подтверждён в
`WinBridge/test205-restart-cb8186b1.json`. Новый launcher 12596, клиент 808,
сессия 22b61ca5-4407-4df3-a8de-40972570f368. Перед операцией перепроверить.
Сборка исходного bf9bb4ee для run 3 — пакет
`6e69178b-58e0-4bf1-bbd5-4b06bf0555e1`. Сборка прошла. Свободно 47 GiB Debian,
82 086 354 944 байта Windows. Пакет холодного запуска
`f8d76449-a725-42b2-a986-5a3c88e5917e`, worker 14300,
generation ffeab488-5062-4499-9cd2-ac7092906844, fixture
`7721c390-42af-40de-9d01-3dc311ecd3b1` exit 0, три части вывода.
Для нового слота включён возврат в трей.

Переход с холодного bf9bb4ee на 808816c0, launcher
`24170561-e04b-49ab-9670-78109388200c`, updateId
`91e02390-d6cb-449c-a9e3-5427b1570c03`, ключ
`standard-2de3f661-2200-4768-be95-1bb1f7956602`.
Подготовка `.winbridge/installed-updates/0647cd68-b596-4022-9dc6-0228656b15a0/state.json`,
до старта 81 752 023 040 байт на Windows. Не повторять Start, он выдан
в GUI-сценарии. Отчёт `WinBridge/window-gui3-205-808816c0`.
Run 3 завершён, committed revision 17, keeper подтверждён, launcher
отслеживает преемника. Generation a71c7842-0d28-4475-bae4-91f299116926.
Первоначальная задача и её вывод совпали, новая
`52d05713-770d-4238-b0ef-b5cc1989d122` exit 0, три части вывода.
Старый supervisor дал 120 секунд, Exit через 3641 мс. Наблюдение
`fe6b3742-bd72-4f6d-a1d5-d18d8358a865` подтвердило поля исходной формы,
`ui.commandDraft.restored`, загрузку и готовность нового Desktop 22416,
birth 134418159927429091. Нет поля notificationPreferences, действует
стандартный профиль без звука. Перед новым действием проверить процессы.
Ротация b667f858-f9bf-46cc-a928-ad7485bc91f3 завершена.
Следующий управляемый переход подтверждён выше.
Старый supervisor не проверяет выбор срока новой сборкой при старой паре.

## TEST-205 run 2 до архивирования

Не устанавливать e61c695b на рабочий runtime. На TEST-205 свежий
supervisor записал окно 300 секунд при старых читателях bf9bb4ee
с пределом 120 секунд. Попытка `cb8186b1-e1bb-4241-bff6-f8820b22e7fa`
осталась активной на candidate_verified, revision 10. Проверка
`25949ea9-c437-4562-bc40-4764c24abab9` подтвердила prepared, revision 0,
без Save и Exit. Старый worker отклонил отмену до отправки supervisor
(`897e6949-634c-456d-b031-d6c51c130dfe`). Не повторять Start или abort.
Пакет `e4b7ee62-3b5d-435a-9c0f-8d582772fd27` сохранил consistent backup
обоих журналов (62 задачи, 245 записей вывода), хеши и процессы в
`K:\_proj-26\winbridge\.winbridge\updater\archives\test-205-run2-window-cb8186b1`
с .keep. На момент сверки TEST Desktop 22424, worker 23056,
supervisor 10620, keeper 12476. Заново проверить по processes.json
и Job перед остановкой. Не переиспользовать слот до подтверждения выхода.
Рабочая установка 144ce709 не менялась.

Ветка fix/desktop-window-compatibility-205 выбирает срок по возможностям
двух исходных EXE. Прошли 15 локальных тестов desktop_exit с четырьмя
сочетаниями маркеров и cargo check Windows target. Нужны Windows full,
переход старой пары с окном 120 секунд и новой с окном 300 секунд.
Ранние статусы до записи корня учитываются по исходному ключу (5f4ce56b,
26 тестов оператора и 18 переходов PowerShell в пакете 25949ea9).

## Проверка увеличенного окна на .205

Архив `winbridge-20261215T085049Z-e61c695-a8058083.zip` из чистого
e61c695b, SHA-256 `e6f62460410a5a47cca6287e26676ec9df1a42dd57ef3053deee4c6eed792895`.
Для Windows full перед запуском свободно 47 GiB Debian и 79,7 GiB Windows.
Задача `2dee0af4-6d9c-4fb6-bac3-9b21046aec26`, квитанция
`.winbridge/updater-dev/20261215-085129-f7e5ec80/accepted-run-info.json`.
Все 42 команды выполнены, 902 теста прошли, 45 пропущены, ошибок нет.
Main33 не запускался. TEST-205 поколение b9cb8b68-ce65-42f4-a4a8-70bfe68e81c0, launcher 20344,
run 2 подтвердил последнюю замену b9ad9551-3701-4032-94a0-3fdfe0d8552c.
Перед действием заново проверять владельца. В TEST нет автостарта Desktop
и workflow. Отдельный запуск с проверкой черновика не засчитывает возврат
рабочего Desktop в трей.

TEST Save/Exit bf9bb4ee → e61c695b запущен пакетом
`9436e0f6-0870-40d9-af54-351b6f619187`, ключ
`standard-6f0c092f-19ed-40dc-91ac-03e31758f074`. Наблюдать только его.
Состояние подготовки `.winbridge/installed-updates/4ce74b1d-4973-4450-8ccf-dd20ddaffd94/state.json`,
сам Start выдан GUI-сценарием, не вызывать start оператора. Квитанции
в `WinBridge/window-gui-205-e61c695b` на shared. До запуска 78,26 GiB Windows.
Исходный пустой тестовый профиль сохранён в файле empty-test-profile.json
в каталоге staging оператора рядом с rollback-checkpoint. Свёрнутый TEST PID 22424.

Следующие изменения вне архива e61c695b и его Windows full.
Ветка `fix/gui-progress-observation-205` включает e6025db7
(41 тест скрипта, десятиминутное наблюдение Windows), f12074b3
(40 локальных тестов отмены, нужен реальный потерянный ответ),
504812d0 (13 переходов на Windows, пакет 47171d1f-2532-4efb-a6ee-657956b8ed6b)
и 8f431273 (дополнительный вывод после 30 секунд на реальном результате,
проверка искусственной задержки и ошибки e8f563d2-fb6c-42de-9d31-f372750e05cc).

## Рабочий Save/Exit 144ce709 → bf9bb4ee на .205

Start выдан один раз через TEST-205, задача `453ef7f4-8bde-43c9-8add-640b923fbceb`.
Ключ `standard-544ca9a5-40f4-4bc3-a58a-9c274aca542b`,
updateId `9c6f63db-37c7-4bad-8969-bbb53cb04beb`.
Состояние `.winbridge/installed-updates/5b78ee2b-c0d8-42c0-b7df-8d8589183eba/state.json`.
Результат — indeterminate на candidate_verified, ревизия 10. Start не повторять.
Оператор остановился с Original Desktop Save observation deadline expired,
до его собственного предела без прогресса оставалось 363 секунды.
Диагностика launcher `ee71672f-8eef-4a1b-805f-91e33378f5a0` и
`25023a09-c6c4-4e46-9c03-2574f176788b`: от допуска до save_issued
65 866 мс, при save.authorized оставалось 18 063 мс, frontend_ready через
112 мс. В журнале только prepared и save_issued. Нет подтверждённой
квитанции Save и выдачи Exit. Исходные PID и birth worker и Desktop
подтверждены, рабочая версия 144ce709. Переход не засчитан.
Отмена выдана один раз пакетом `17d564fb-1816-45c7-91f1-bba8b2ed4753`.
Ответ supervisor не получен за 3 секунды. Сначала наблюдался aborting,
затем `a283cf31-275c-4b28-bfa0-25a8bc46007e` подтвердил в SQLite
failed_before_cutover, active=0, update_aborts completed revision 3,
lease освобождена. Worker в памяти ещё показывает indeterminate.
Не выдавать повторно abort, Save или Exit. Перед новым циклом проверить
готовность Desktop и отсутствие старого владельца. Ветка
`fix/desktop-preparation-window-205` предлагает 300 секунд для новых
запросов. Нужны Windows full и TEST, измениться должен исходный runtime.
Архив 9650f96f собран до этой правки.
Локальный updater-dev `local-20261215-033937-e8dc8978` прошёл для
окна 300 секунд. Main33 и Windows для этой правки ещё не запускались.
Для ответа о приёме отмены до замены файлов применён CONTROL_TIMEOUT
(45 секунд вместо 3). После правки прошли 39 локальных тестов abort.
Потеря ответа всё ещё требует сверки журнала без повторной выдачи команды.
Ротация после отмены сначала остановилась до удаления из-за другого
манифеста в каталоге сборки. После проверки вложенного ZIP задача
`010c74a7-22b3-4466-9209-f6666dcebe4f` сохранила комплект
`recovery-20261215T082307308375Z` и снимок `history-20261215T084606725978Z`.
До старта свободно 47 GiB Debian и 80,15 GiB Windows. Рабочий Desktop
23324 (birth 134417966497087661) запущен в фоне, состояние загружено,
форм нет. Квитанция desktop-before.json рядом с repair-plan.json.
Пакет launcher `7a572c1b-98b8-47ed-b302-c712a4b5201b`.

## Рабочая установка .205 от 15 декабря 2026

Offline repair завершён. Перед остановкой проверены собственная консоль
и отсутствие Job, сохранены оба журнала. Пакет
`478359c7-3648-45fa-bd34-7917e82438c4` подтвердил выход PID 20708 с кодом 0.
Пакет `f7a193bd-c0f7-4b86-8786-05c7902b2b2e` подтвердил запуск 144ce709
на 1143, PID 21448, generation `85ad26cd-c877-4a9d-aa83-eea7505291ce`.
Сверены 1435 задач, 22514 записей вывода (27764982 байта) и журнал обновлений.
Архивы в .winbridge/updater/archives на Windows —
`recovery-20261214T223921760130Z` и `history-20261215T081918455396Z`.
Первая задача `3a858623-aeb3-4df1-9b98-185f07e9c73d` успешна.
Ротация 0a0a957b-de16-4308-87d0-ade4bedc75ba проверила комплект 144ce709
`recovery-20261215T082307308375Z` и снимок `history-20261215T082307308375Z`.
Это исходная установка для двух рабочих циклов. Перед действиями повторно
проверять generation и процессы. TEST-205 на 1144 оставлен для наблюдения.
Windows full bf9bb4ee прошёл 42 команды без Main33, задача
`2b7032dc-81c0-443e-b723-bb7d4f3893a8`, отчёт `20261215-034030-f866ed90`.

Пакет подготовки `f6d9fae1-6e74-4996-9d51-80459feff169` завершился с кодом 0.
Plan `9880c59d-4a1d-4be3-b67e-e43d717f4486`,
`K:\_proj-26\winbridge\.winbridge\updater\staging\offline-repair-working-205-resident-144ce709\repair-plan.json`,
SHA-256 `e8fc7efdd31b7dbd75ea20cefd90e1f4a8362159df9a791ff338a8903385ff60`.
Квитанция запуска — working-ready.json рядом с планом.

В ветке `feat/installed-desktop-evidence-205` добавлена проверка
`scripts/observe-installed-desktop.ps1` для PowerShell 7.5+. Квитанция
`af902f11-ff7d-4702-ab0c-6af69f62a4bb` подтверждает чтение рабочего файла
(на этот момент нет сохранённых команд, доставок, workflow). На временных
данных `e7dc9c93-2841-456f-ba03-ba06ccaa6a00` проверены изменения всех
трёх видов форм и настроек, независимость от курсора уведомлений. Нужна
проверка живого Desktop до и после обновления, непустых полей на TEST.

## Кандидат TEST-205 от 14 декабря 2026

Ветка `fix/resident-observation-timeout-205`. Задача чтения архива
`e22f154f-bb9a-4404-99ca-d52df37717d8` показала 55 838 мс входа в lifetime,
29 037, 28 841 и 28 742 мс внутри драйвера наблюдения. Общая длительность
этапа 205 738 мс. Таймаут 45 с включал ещё и подготовку проверенного ответа.
Длительность отдельных частей вне драйвера на прежней версии неизвестна.
`cf74e9e7` увеличивает ожидание удерживаемых ответов v27–29 до 150 с,
логирует длительность медленных IPC. Локальный updater-dev начат с этой
правкой до добавления Save/Exit, 636 тестов updater прошли, 5 пропущены.
Во время прогона добавлен `144ce709` (перенос 8550fa52), поэтому локальный
отчёт `.winbridge/updater-dev/local-20261214-221925-f35530f1` смешанный.

Windows full прошёл, 42 команды с чистым ZIP `144ce709` с UI, SHA-256
`300351e6be957eae031f3c36e532144e35b6571c032df558227f3a191a19a5b9`.
Свободно 47 GiB Debian и 92 202 336 256 байт Windows. Квитанция задачи
`42c11791-db47-490f-a757-76e31b26ad9f` по
`.winbridge/updater-dev/20261215-032230-1c28efa6/accepted-run-info.json`.
TEST-205 run1 остановлен, проверены обе блокировки, Job, отсутствие
активных leases и процессов. Два consistent backup и прежний runtime в
`K:\_proj-26\winbridge\.winbridge\updater\archives\test-205-run1-before-resident-144ce709`.
Сборка 0c599da9-d98c-41b6-88b6-f33e1ab2882d, cold start
604df06a-22be-466c-b16d-561de832c539. Launcher 20344, run 2, TEST worker
16668 подключился на 1144, задача 69c2311c-ccf6-4eab-b439-2e3758fcc2db exit 0.
Конфиг `.winbridge/controller-test-205-20261207.local.json`.

GUI TEST `144ce709 → bf9bb4ee` отправлен один раз. **Не повторять Start.**
Пакет b5fb87fa-791d-4203-a104-e5436ed20fa4, root
`b9ad9551-3701-4032-94a0-3fdfe0d8552c`, ключ
`standard-b0fb4469-3ad0-443b-850e-dce493fec90e`. Квитанции в
`WinBridge/resident-gui-205-bf9bb4ee`, Desktop 18288. Оператор только
подготовил `.winbridge/installed-updates/15632d4c-9ac4-485b-acee-3ddc6056cf4a/state.json`.
SQLite checkpoint `ccaebdc95d3e0f3bcdce001fb8f348068866a1c6623c1e73a329abe7fadcb633`.
Целевой коммит добавляет замер lifetime_view и таймаут GUI-наблюдения
после 600 с без новой ревизии. Проверены fmt и cargo check updater для MSVC.
Windows full выше относится только к исходному комплекту.
Рабочий worker 024ffbeb, новая поставка не принята.

GUI TEST завершился с кодом 0. Подтверждены уведомление, штатный выход
Desktop, keeper 12476 и committed на ревизии 17 через MCP Observe.
Замена до verifying_local заняла 132 с. На TEST наблюдение lifetime внутри
драйвера заняло 4,8 с, поэтому условия прежнего рабочего таймаута не воспроизведены.
Новая generation `b9cb8b68-ce65-42f4-a4a8-70bfe68e81c0`. Прежняя задача
и весь вывод совпали с `.winbridge/resident-205-before.json`. Задача
`b53beeeb-ef74-46e4-ba6f-24ad98103eb0` завершена с кодом 0, три записи вывода.
Ротация `0c38fa8b-1f77-4dc5-a641-db02f84f69dc` прошла. TEST оставлен
для независимых команд через 1144. Отдельный Windows full для bf9bb4ee
`2b7032dc-81c0-443e-b723-bb7d4f3893a8` ещё выполняется. Квитанция
`.winbridge/updater-dev/20261215-034030-f866ed90/accepted-run-info.json`.
Перед ним свободно 47 GiB Debian, 87 842 197 504 байта Windows.

В main включён 144ce709. Рабочий 024ffbeb ещё использует старый supervisor.
Собран отдельный комплект 144ce709 для штатного offline repair через
launcher `5226d1e3-6371-409f-a126-de01a316bfe1`. Старый комплект TEST
использовал изменяемый при обновлении каталог исходников, не использовать
его для установки. Offline repair не засчитывать как цикл A → B.

Ветка `feat/desktop-form-observation-205` добавляет событие после загрузки
формы команды без содержимого полей. Прошли typecheck, сборка UI, scaffold,
desktop-preparation, desktop-save-queue и npm run test:ui с Unix worker.
Windows для этой версии ещё не проверена.

## Рабочая попытка на .205 от 14 декабря 2026

**Откат завершён. Рабочая версия 024ffbeb.** Исходную попытку не возобновлять.
Короткий launcher-probe 0bdf31a8-454d-42fb-97cc-ea68df53f16a за 8 с
обнаружил три Supervisor IPC timeout в entering-resident-lifetime.
Решения финализации нет. До остановки проверены предыдущие файлы и данные,
обе БД сохранены через SQLite backup, runtime и управление закреплены в
`K:\_proj-26\winbridge\.winbridge\updater\archives\unfinalized-pre-rollback-205-fc954430`.
После сверки Job (14892, 16712) подтверждены остановка supervisor 20896
и пустой Job. Откат 0faabe88-2132-4e5d-987f-059e4340567f освободил lease.
Cold start 47cbf2fd-8be5-4a9a-8a87-458da809f54f подтвердил PID 20708,
generation 257c5873-6cd3-4535-b3be-6137346a1841 и подключение на 1143.
Задача 8d6aa7b3-0aed-48f4-9d85-678ec6bd4d87 сверила историю, вывод и конфиги.
Ротация 690b5c63-48a9-4493-b16d-749f71a42224 завершена, архив защищён.
Состояние оператора needs-inspection относится к моменту перед отдельным откатом.

Следующий шаг — разобрать задержку supervisor IPC при переходе в resident,
проверить исправление на TEST. Для следующей попытки использовать launcher-watch
с лимитом 600 с без прогресса и короткими чтениями журнала.

### Ход исходной попытки

На момент проверки в 18:12 EST исходный Start уже отправлен. **Не повторять.**
Root `fc954430-a9fd-49e2-bd6b-712f908824ce`, ключ
`standard-e94b2a2e-0b94-402b-a7c4-f3b05a32208d`, состояние
`.winbridge/installed-updates/5b07d110-6186-4342-8a56-e4176ab3898c/state.json`.
Prepare task `591b4d73-3496-4766-a6c0-18cae589b74e`, Start task
`dd2e3431-c0e5-4ee9-8e10-524d9212ce9f`. Оператор отправил только Start,
дальше наблюдение шло через launcher и MCP. Поэтому локальное состояние
`observing` не содержит root. Внутренний CLI вернул код 1, но MCP Observe
подтвердил исходный ключ и точное совпадение запроса с принятым root.

Исходный cold worker `024ffbeb` PID 23828, birth `134417601782118234`,
и launcher 20344 проверены вне внешнего Job. Desktop отсутствовал, режим
`headless`. Архивы установки под `K:\_proj-26\winbridge\.winbridge\updater\archives`
имеют имена `recovery-20261214T223921760130Z` и `history-20261214T223921760130Z`.
Снимок содержит 1 421 задачу, 22 182 записи и 27 707 563 байта вывода.
SHA-256 базы точки отката `e514f0758a69a9adbe3d59e086399f40500af32ed77a74703094b38bd89308ff`.
Свободно 50 GiB Debian и 94 603 505 664 байта Windows перед запуском.

Клиент launcher-control-205 запущен пакетом `a034c7d6-66ca-41a9-8fc0-495008e4c05e`.
Проверены сессия `91b2b903-c983-410a-8f57-3ba7cb92d44d` и ответ
`a96b0813-e82e-4d16-8714-924bfb3b44c3`. Перед дальнейшими действиями сверить
текущую ready.json. Завершена операция
`e2180dd5-b087-4032-b67b-08248723befd`. Она удерживала единственный слот
до терминальной фазы или истечения 5400 с. Это ограничение разового наблюдателя.
Следующую проверку делать короткими запросами с чтением ошибки coordinator.

Во время отключения подтверждены stopping → replacing → verifying_local.
Между наблюдениями замены и локальной проверки прошло 238,8 с. В журнале
`awaiting_controller`, sequence 240. Новый worker `c7bca825` подключился
на .205:1143 с generation `9dbc3833-74fd-4ace-818f-f292c9f2b594` и прежней
инкарнацией, но оставался в режиме чтения. До подтверждения committed, keeper,
рабочей задачи и истории не считать установку принятой.

Отдельная ветка `fix/desktop-active-observation-budget-205`, коммит
`8550fa52`, ограничивает активный опрос Save, сохраняя позднюю сверку квитанции.
Прошли локальный updater-dev (`.winbridge/updater-dev/local-20261214-174147-14561e38/report.json`),
два теста desktop_session и cargo check winbridge-update под Windows target.
Реальные Windows full и TEST с GUI для этой правки ещё нужны.

## Продолжение на .205 — 7 декабря 2026

`git pull --ff-only` обновил main с `e558f92f` до `00ded1bf`.
В main уже вошли rollback незавершённой activation (`217738c1`), бюджет
финализации (`7befb2d9`), замеры и сокращение перепроверок при замене
(`b9b30ef7`, `585b1a21`, `8cfcf565`). Правка Desktop `c7bca825`
проверяется в `fix/desktop-reservation-budget-205`. Офлайн-refresh `714afa06`
оставлен в отдельной ветке до приёмки запуска и восстановления Standard GUI.

Контроллер из актуального main выдаёт чистую build identity `a51f592a`
и обслуживает `192.168.44.205:1143`. MCP Inspect подтвердил рабочий worker
`024ffbeb`, Observe вернул прежний root `58c58959-aee5-4175-b7c0-389b2f98d2df`
с `failed_before_cutover`. Тестовый listener использует `.205:1144`. Общая папка VMware
доступна через mount `/mnt/hgfs`; независимый клиент для слота 205 запущен
служебной операцией launcher `dc64788c-9d1f-460b-8347-76b252031ec2`.
Свежий запрос через shared inbox подтвердил нативный launcher PID 11044.
Следующий package `798e3622-57b5-4509-bb28-6258b6504c26` подтвердил отсутствие
процессов и квитанции TEST-205. До сборки доступно 10 160 803 840 байт Debian
и 76 195 512 320 байт Windows.

Чистый ZIP `c7bca825` с UI прошёл 42 команды Windows `--mode full`,
87 файлов отчёта сверены. Включён тест ответа Reserve после 50 секунд,
который подтвердил получение штатного отказа по чужому PID. Task
`8e948712-1ada-4289-bce1-9066ec2741c8`, отчёт
`WinBridge/updater-dev/20261207-223449-8ed61c94/result`. Standard-комплект
собрала и проверила независимая операция `377f4eb7-8161-45e5-8918-25591160d826`.
Холодный старт `5bdb2668-dc46-4ced-b39c-8d738058fb06` подтвердил фактическое
подключение к 1144 и задачу `41f51279-1fcd-4a22-b2b3-a224230f7ed9`, exit 0.
Подготовлен откат с SHA-256 updater SQLite
`88059929a74d397b19fb22399f7a4dec0eff46d687bc428eb7a60d66e832313a`.
GUI Standard `c7bca825 → a51f592a` завершён. Один Start принят через launcher
`1d5bfaa0-95bf-43ab-bd4f-29b653f2b99a`, root
`fdfeaf7e-1299-48c9-81f3-19b6febd8cae`. Квитанции
`WinBridge/reservation-gui-205-20261207`. Start отправил GUI-сценарий через
launcher, локальный state оператора `77df45e2-65d5-416c-a5fa-b6edd88f35f0`
относится к подготовке и точке отката. Исход попытки читается по квитанции
launcher и тому же root. Launcher вышел с кодом 0. Desktop 8692 показал
уведомление и завершился с кодом 0. Reserve занял 680 мс, при записи Save
оставалось 119 195 мс исходного окна. Worker 10820 подключился на 1144,
keeper 13032 подтвердил тот же root. MCP Observe вернул `committed`.
Прежняя задача `41f51279-1fcd-4a22-b2b3-a224230f7ed9` и её байты stdout/stderr
совпали. Новая задача `68bf2c18-86a5-4624-8bd6-bb19f6a541f5` прошла с кодом 0.
Launcher удержал подтверждённого successor и затем штатно остановил его
операцией `83230a32-5cf5-4003-a38d-0f8ca2d85b7e`. Квитанция run 1 имеет
`stopped`, процессов TEST-205 нет. Рабочий worker и launcher остаются запущенными.

Проверка ответа после 50 секунд подтверждает транспортный предел, а GUI-прогон
показывает обычный рабочий путь при быстром Reserve. Длительную задержку рабочего
Desktop в этом GUI-прогоне не воспроизвели. Рабочая поставка требует
подготовить смену keeper предыдущего root и актуальную точку отката.

## Рабочий Save/Exit прерван до замены — 7 декабря 2026

Пользователь разрешил штатный Save/Exit рабочего Desktop при обновлениях без
повторного согласования. Правило записано в `AGENTS.md`, коммит `5c7e250c`.
Запрос с `save_and_exit` подготовлен отдельно от прежнего headless-запроса.
Оператор выдал один `Start` с ключом
`standard-42ccfe5d-68ca-47ce-b1f9-43a9c81f4f72`, update
`58c58959-aee5-4175-b7c0-389b2f98d2df`, состояние оператора
`.winbridge/installed-updates/24f35690-5a1b-47d2-aa5d-f99f79255327/state.json`.
Независимый launcher operation `56730e14-a95e-4e14-9e47-13dffaf90456`
наблюдал тот же root и завершился с кодом 0 после записи исхода в журнал.

Кандидат прошёл `candidate_verified`. Запрос резервирования рабочего Desktop
и последующее чтение того же резервирования истекли примерно через 45 секунд
каждый. При второй ошибке оставалось 29,5 секунды исходного окна Desktop.
Журнал сохранил только `prepared` для Desktop9620, без выдачи Save или Exit.
Штатный pre-cutover abort task `49c70d92-2bb5-4ed3-b051-691469b746c3` довёл
root до `failed_before_cutover`, sequence 223, активного обновления нет.
Supervisor5952 вышел. Рабочий worker7904, keeper18080 и Desktop9620 сохранили
исходную идентичность. Worker на `024ffbeb` обслуживает 1143, новая задача
`59373f42-5289-4ee8-85f2-c66c25488e12` прошла с кодом 0. Сверены
1 407 прежних задач, 21 995 записей и 27 616 413 байт вывода и прежняя
история апдейтера. Task сверки `8d545ef2-424b-471f-8b1e-36efd2c16a64`.

После отмены `src` содержал исходники кандидата. Launcher operation
`20eb1224-9189-40f5-8c70-8f0d2f453fd2` вернула согласованный `024ffbeb` и
проверила все 1 264 файла без перезапуска процессов. Исходники кандидата
сохранены в
`K:\_proj-26\winbridge\.winbridge\updater\archives\working-source-after-save-timeout-204-58c58959\src`.
Обслуживание архивов `245909b4-90e1-4780-9607-b87127061bd4` завершилось с
кодом 0 и создало `history-20261207T121348841944Z`. Ротация удалила первую
копию исходников кандидата. Launcher operation
`edde6c84-ba01-4d92-8b47-38ab94956077` восстановила их из закреплённого ZIP,
сверила всё содержимое и защитила каталог маркером `.keep`.
Разрешение предыдущего keeper на единственный successor занято этим root.
Новый Start требует подготовленной смены исходного keeper. Перед рабочей
поставкой воспроизвести задержку резервирования в TEST GUI и проверить,
помогает ли больший бюджет IPC в пределах согласованного окна Save/Exit.

## Подготовка рабочего headless-запроса — 7 декабря 2026

Оператор подготовил рабочий переход `024ffbeb → a51f592a` из TEST-worker.
Состояние `.winbridge/installed-updates/a3b53aec-ee15-4f5d-88b1-68a8f06c4c2f/state.json`
имеет статус `prepared`. Ключ `standard-9a8aaf49-245a-4d56-8c12-a22cb8478183`.
В рабочей установке проверены source, worker7904, keeper18080, соединение
1143, пустая очередь и updater journal sequence 210. Независимая проверка
launcher `95838d3a-8f91-4488-9abb-b74239e8043b` завершилась кодом 0 и
подтвердила снимок обоих журналов `history-20261207T113222033778Z`.
В снимке 1 407 закрытых задач, 21 995 записей и 27 616 413 байт вывода.
SHA-256 SQLite точки отката
`9d407a363ca6f505e0ece7b703b9dd381080d0ea340cb16243eba557d4d7f00a`.

Подготовленный запрос использует `headless`. При проверке обнаружен один
запущенный Desktop рабочего runtime, включена штатная настройка уведомления в
tray. `Start` не выдан, рабочий worker обслуживает задачи на `024ffbeb`.
Сохранить первоначальный запрос для аудита. Для перехода с запущенным Desktop
подготовить новый запрос с `auto` или `save_and_exit`. Пользователь
разрешил штатный Save/Exit рабочего Desktop при обновлениях без повторного
согласования. Если Desktop уже штатно
завершён, перед использованием исходного запроса заново подтвердить
baseline, очередь, квитанцию отката и отсутствие другого активного обновления.

## Разбивка проверок при замене runtime на TEST-204 — 7 декабря 2026

Снимок `a51f592a` прошёл MSVC check, Debian `updater-dev` и все 42 команды
Windows `full`. Native task `ce00af58-7cae-4be7-afc5-1e72629352dd`,
отчёт `WinBridge/updater-dev/20261207-104643-31c31a1f/result` на общей папке.

Штатный переход `c6e5dfe7 → a51f592a` завершил update
`5fb7d639-d8f8-44f6-afea-201dac31d9be` со статусом `committed`.
Launcher operation `9bb4d042-b9e0-421d-9b66-a4c6e5ee5625` завершилась с кодом 0.
Worker22772 подключён на 1144, keeper19452 закреплён за run4. MCP Observe
подтвердил тот же root. Сохранены исходная инкарнация, 130 прежних задач и их
события, 1 284 записи вывода / 3 106 190 байт и прежняя история апдейтера.
Новая задача `2f75c873-1c8c-4a10-8478-b9d30aa43c13` прошла с кодом 0.
Проверена точка отката. SHA-256 SQLite
`597f859174a01741cbf5f39e4d4fd1b2f625b4689863de4bd0dfa888ecaabdf2`.

Замена заняла 103 060 мс, проверки комплекта и прав владения — 78 756 мс.
Внутри проверок чтение и SHA-256 файлов заняли 34 720 мс, проверка имён и
идентичности файловых дескрипторов — 390 мс, остальные проверки — 43 645 мс.
Последняя группа включает проверки исходного процесса, каталогов и
фиксированных файлов, в том числе копии журнала. Квитанции, разбивка и SHA-256
исходного supervisor находятся в `WinBridge/replacement-check-costs-204/result`.
Штатное обслуживание архивов `c033cfd4-d7da-41fb-8d5f-9b0599153c65`
прошло с кодом 0. Новый снимок `history-20261207T113222033778Z`.

## Ускорение замены runtime подтверждено на TEST-204 — 7 декабря 2026

В `c6e5dfe7` удалена повторная проверка всего комплекта после перемещения.
Перемещённый handle по-прежнему проверяется на уровне Windows, полный комплект
проверяется в транзакции до записи квитанции и перед следующим перемещением.
Изменение прошло MSVC check и Windows `full`, 42 команды, task
`eee1dec0-0c43-482e-ab9c-494cd077a6e6`. Полный отчёт находится в
`WinBridge/updater-dev/20261207-013711-8bd02fa1/result` на общей папке.

Штатный переход TEST `b9b30ef7 → c6e5dfe7` для update
`81969d4f-6f17-4b39-8d1a-622721e347bb` завершился `committed`.
Launcher operation `7805df13-1e22-46bb-b3a5-f0f1b710d7ef` завершилась кодом 0,
worker18264 подключён на 1144, keeper8068 закреплён за run4. Сохранены
исходная инкарнация, 126 прежних задач, их события, 1 136 записей вывода
и 3 088 308 байт, а также прежняя история апдейтера. Новая fixture
`2a7f99d8-813f-47b6-b0e4-944138e1ec95` прошла с кодом 0. SHA-256 SQLite
проверенной точки отката `fe2206453142d8100b8457a219b1ca5424f99acc37f0b411cf1af1409ec9551d`.

На том же слоте с исходным supervisor из проверяемой сборки замена заняла
103 461 мс вместо 126 253 мс. Перепроверки комплекта заняли 78 771 мс вместо
101 554 мс. Чтение журнала и транзакции записи заняли суммарно 15 237 мс
вместо 15 296 мс, перемещения с собственными проверками — 2 719 мс вместо
2 646 мс. Экономия 22,8 секунды, или 18%, относится к этому этапу замены в
двух TEST-прогонах. Нативные квитанции и хеши supervisor находятся в
`WinBridge/replacement-validation-204/result` и `WinBridge/replacement-timing-204/result`.
Обслуживание архивов `3a8ed881-7c59-4887-bb09-e6fe838ead15` прошло с кодом 0.
Проверен новый снимок `history-20261207T055452454116Z`.
Рабочий `024ffbeb` на 1143 продолжает обслуживание.

## Замер штатной замены runtime на TEST-204 — 6 декабря 2026

Снимок `b9b30ef7` прошёл Debian `updater-dev`, проверку MSVC и Windows `full`
с 42 успешными командами, task `03cd30f3-c00f-4304-80cd-ee8e30e4ec38`.
Штатный преемник TEST `31998c02 → b9b30ef7` завершил update
`20358baf-a7a1-4a83-9ac5-34c5ac36f6e9`. Launcher operation
`2db63f19-e75c-4b9f-bd9c-135c8fc0ab7b` завершилась с кодом 0. Worker18220
подключён на 1144, keeper7404 закреплён за run4, исходная инкарнация сохранена.
Совпали 122 прежние задачи и 987 записей вывода / 3 070 427 байт. Новая задача
`a86ba7c0-5cfc-495e-825f-c9ae7f1b0715` прошла с кодом 0. Проверена точка
отката, SHA-256 её SQLite `0e3ef65c9d4afd9685ca821a852005648f66537075acb9382a4241f859921dc0`.
В квитанции реального `Start` сохранено читаемое сообщение UTF-8.

Файлы `replacement-timing.json` и `coordinator-build.json` находятся в
`WinBridge/replacement-timing-204/result` на общей папке. Замер того же
supervisor занял 126 253 мс. Перепроверка физических ресурсов и комплекта
заняла 101 554 мс, чтения журнала 7 347 мс, транзакции записи 7 949 мс,
перемещения с проверками отдельного файла 2 646 мс и остальное 6 755 мс.
Из времени транзакций вычтена измеренная внутри них физическая проверка.

## Windows full и штатный TEST-204 для правки Start — 6 декабря 2026

Чистый снимок `31998c02` с собранным UI прошёл Windows `--mode full`.
Task `e6273e50-b255-43ec-9326-a8e9a44b53da` завершила все 42 команды.
Проверенный отчёт находится в `WinBridge/updater-dev/20261206-203627-75d9384b/result`
на общей папке. SHA-256 клиента из отчёта
`9eb610cc655bf2a47a1179e40920a88f68506f3107e73f81124779f91fbfdcd9`.

Тот же клиент выдал один `Start` для штатного перехода TEST-204
`d190db41 → 31998c02`. Launcher operation `abecfb49-852d-474f-98a6-2559c37e01af`
завершилась с кодом 0. На ключ `standard-1ce040fe-f66d-4770-b0eb-0f61da9b798c`
приходится ровно один root `1d11ae54-9e3b-440a-9d48-fa13bc32fee7`, `committed`.
Ответ `Start` пришёл через 11 356 мс. Worker22968 подключился к 1144,
supervisor20328 остался keeper и закреплён за launcher run4. Совпали 117 задач
с событиями, 829 записей вывода / 3 049 745 байт и прежняя история апдейтера.
Новая fixture `87132b89-b502-44c9-8344-f4e9e1ae9181` прошла с кодом 0.
Сохранена исходная инкарнация TEST `0b6673bc-96eb-4f02-bc97-59b98babe2c4`.
Контрольная точка отката закреплена до `Start`, SHA-256 updater SQLite
`d53486b0d79ee3c977527288302696f8912771834d8acb4c12209c6a533e899f`.
Квитанции находятся в `WinBridge/start-reply-acceptance-204/result` на общей папке.
Рабочий комплект на 1143 использует `024ffbeb`.

Изолированный Windows IPC-прогон `0f14c35b-45c5-4c94-8357-d71895441d27` подал
тому же клиенту ответ через 50 126 мс. Клиент вернул код 0 за 50 265 мс.
В штатной квитанции обнаружилась неверная кодировка stderr. Оператор и тест
теперь используют общий захват с UTF-8 и восстановлением исходной кодировки.
Нативная проверка подтвердила русское сообщение в сохранённом
`delayed-reply.json` и синтаксис трёх изменённых PowerShell-сценариев.

По журналам обоих supervisor фактическая замена файлов заняла 128,2 секунды
в TEST и 152,9 секунды в рабочем прогоне. Широкая фаза `replacing` также
включает резервное копирование и подготовку файлов. Их отдельные замеры
составили 9,8 и 23,7 секунды в TEST, 41,2 и 38,4 секунды в рабочем прогоне.
TEST-разбивка сохранена в `cycle-timing.json` рядом с квитанциями.
Task `99704451-6f84-42ee-a546-3b4679e845e6` завершила проверку квитанции и
обслуживание архивов с кодом 0. Проверен новый снимок
`history-20261207T004418287509Z`, защищённые комплекты сохранены.

## Что готово и с чего продолжить

На .204 установленный WinBridge штатно обновил собственный Windows runtime
с помощью оператора на Debian и внешнего TEST-launcher.
Подготовка закрепила контрольную точку отката. После единственного `Start`
оператор и независимый лаунчер сохранили возможность наблюдать ту же попытку,
пока рабочий worker был отключён. Апдейтер проверил кандидата, дождался пустой
очереди, сохранил журнал, заменил комплект и подтвердил запуск нового worker.
Рабочий цикл выполнили без ручного ввода команд на Windows.

Критерий готовности проверен после установки: `committed`, keeper,
переподключение рабочего worker на 1143, исходная инкарнация, прежняя история,
новая успешная задача и MCP Inspect/Observe того же обновления. До рабочего
запуска на TEST проверили офлайн-переход с сохранением обоих журналов и
завершили штатный цикл с увеличенным сроком захвата финализации. Оператор
сохранил проверенный комплект восстановления. Текущая приёмка на .204
относится к режиму `headless`; результаты GUI Save/Exit зафиксированы отдельно
в приёмке .203.

TEST-204 подтвердил правку `Start`, ускорение замены и разбивку проверок.
Рабочий `024ffbeb` служит подтверждённой базой для следующей поставки.
[Приоритет](roadmap.md#приоритет-следующей-поставки).

## Рабочий штатный цикл d190db41 → 024ffbeb подтверждён — 6 декабря 2026

Root `efb41735-ce79-40f4-8285-5ae5bb686ae7` завершён штатно, sequence 210.
Независимый launcher `debf3639-dc52-4827-9aea-1206ae164c4a` завершился с кодом 0.
Оператор подтвердил `succeeded`: новый worker7904/birth134410608608300244,
generation `2794a741-5b7f-4a30-8ba6-54138482edc8`; keeper18080/
birth134410599256470561. Рабочая инкарнация
`48f843d5-a748-457f-bd7b-a4cb9da56a94` сохранена, updater owner epoch 30,
активного root нет. TEST-worker14120 и launcher13204 остаются запущенными.

Debian controller на 1143 переведён на проверенный EXE source1cb3203d,
SHA-256 `99577c91d7bb4dc0d29c08c3a08aa992a0957472c2a76ea5fffa1a6ed0a6a90c`,
PID36413. Worker подключился с прежней generation, session
`a0f27530-8b41-4830-af85-b19d19136156`. MCP Inspect и Observe подтвердили
baseline024ffbeb и тот же committed root. Квитанции находятся в
`.winbridge/session-204-20261205/controller-after-working-offline-standard120/ready.json`
и `.winbridge/session-204-20261205/production-standard120-after-offline-mcp/result.json`.

Рабочая задача `a597ad17-12cf-48dc-a0e5-759794976d05` завершилась с кодом 0.
Совпали все 1 405 прежних задач, их события, 21 985 записей вывода и
27 613 584 байта. Новая fixture выдала stdout и stderr. У того же supervisor
на `fresh_v7_observed` оставалось 114 776 мс, при записи исходного решения
финализации — 109 502 мс. Решение записано примерно через 10,5 секунды
после захвата, прежний бюджет 10 секунд был бы исчерпан.

Первый локальный ответ на Start истёк раньше готовности его supervisor, хотя
корневой запрос сохранился и завершился. Commit `31998c02` увеличивает только
ожидание локального ответа Start до 120 секунд и бюджет задачи оператора
до 180 секунд, сохраняя stderr отдельно от JSON. Пройдены 21 команда
Debian updater-dev, Windows MSVC check и нативная проверка stderr
`834b3bd5-64f3-417e-bfe4-bdc3e8fda414`. Изменение подготовлено в main для
следующей поставки. Текущий рабочий комплект прошёл приёмку как 024ffbeb.

Archive retention task `57095dde-13f4-4160-8c4f-c3084456a399` завершилась
с кодом 0. Новый комплект `recovery-20261206T201108755543Z` и снимок
`history-20261206T201108755543Z` проверены. Защищённые архивы обоих
офлайн-переходов и прежних откатов сохранены.

## Рабочий офлайн-переход на d190db41 — 6 декабря 2026

Prepare `5b0a0b74-1ccb-499e-8ddf-3b6628ebc368` закрепил план
`8a6549d3-98d7-4b58-b79d-ed71219a4bff` с SHA-256
`fed7ff2d0fa3a020537e32362fd2601ab6aa94618b49c670dce9c1e8127280f4`.
Старый worker21452 был вне Job в собственной консоли. После проверки
идентичности, пустой очереди и снимков обоих журналов штатный Ctrl+C завершил
его с кодом 0. Package `bfb093c0-cc49-4763-9ee7-3c2bfdb859a3` завершился
с кодом 1 после остановки: отсоединение от консоли сделало дескриптор
недействительным для запуска дочернего PowerShell. Замена ещё не началась.
Отдельный процесс лаунчера `fbb37fa5-b669-4668-a5f1-58477c6d2c89` подтвердил
отсутствие эффектов замены и продолжил тот же план без повторного Stop.
Apply, native verification и cold restart завершились с кодом 0.

Рабочий d190db41 worker9252/birth134410597676519951, generation
`b9966852-e02c-4eac-b592-3449100111fb`, подключён на 1143. Инкарнация
`48f843d5-a748-457f-bd7b-a4cb9da56a94` сохранена. Все 1 405 прежних задач и
их события, 21 985 output rows / 27 613 584 байта и полный логический снимок
updater SQLite совпали. Комплект восстановления `recovery-20261205T223449399479Z`
и снимок `history-20261206T194152999271Z` находятся в `.winbridge/updater/archives`.
Проверенные контрольные копии до остановки находятся в
`.winbridge/updater/staging/offline-repair-working-204-standard120-dec06/prestop`.
Windows free 84 161 957 888 байт, Debian 14 GiB перед штатной сборкой.
Для следующего штатного d190db41 → 024ffbeb используется независимый
TEST runner на 1144. Operator state `.winbridge/installed-updates/4fc5a5c9-decb-40c5-9408-19f4bdf518ea/state.json`.
Prepare task `60db9946-d951-4469-a29a-a7442dcee823` закрепила idle checkpoint
с SHA-256 `f9b1855647adda19c9648df60a0e509ca64e6e65432bdd8dd686f06264e35a71`.
Тот же Standard Start наблюдают независимые runner и launcher
`debf3639-dc52-4827-9aea-1206ae164c4a`. Start task
`3d3a7c61-9b40-4b0e-9823-f58be9653fa0`, key
`standard-2cae4dbe-0699-45fe-8f73-ac728dda451c`, root
`efb41735-ce79-40f4-8285-5ae5bb686ae7`. После разрыва наблюдать этот root.

## Офлайн-переход TEST-204 на d190db41 — 6 декабря 2026

На штатном launcher13204 подтверждён переход с 024ffbeb через существующий
`repair-windows-runtime.ps1`. Prepare `5bdaa579-ad0e-48d3-ad6f-bccffa9a6d99`
закрепил план `018b3440-20f1-40a7-8f6c-d3f76b4373c9` с SHA-256
`adfd33f375e411a4cddeec24377a2ce78b70b4c3324e819b2c18b36bee3dcbb5`.
Apply `500f0d61-0bf3-4a78-afdb-b9274a60f959` подтвердил выход TEST successor
из run3 по update ID `120942b6-4ba2-4b4b-a081-33649617675f`, архивировал
завершённый startup guard и установил проверенный Standard комплект.
Cold run4, worker14120, generation `4336edcd-e6c3-4386-b3b7-52938b92de65`,
подключён на 1144. Сохранены исходная инкарнация, все 6 задач с их событиями,
21 запись вывода и весь логический снимок updater SQLite. Новая fixture
`101d1edc-4b10-4ce2-a89c-501d643031a0` прошла с кодом 0.
Оба архива находятся в `.winbridge/updater/archives`, каталоги
`recovery-20261206T193732250949Z` и `history-20261206T193732250949Z`.
Все 9 тестов `test_repair_runtime.py` прошли на Debian. Диагностика до
перехода измерила 84 721 283 072 свободных байта на Windows и 14 GiB на Debian.

## Повторный рабочий таймаут исходного 26 и откат — 6 декабря 2026

Рабочая попытка `2eaa022f-240c-485e-a3aa-933704fc8609` установила
024ffbeb и достигла awaiting_controller, но старый supervisor26 снова
получил `Corrupt: Finalization original monotonic capture expired` в
finalizing-update. Launcher monitor9b4518e6 завершился по своему бюджету.
Свежая task `2190311d-a024-46ec-85c5-b0c032a6726a` подтвердила фактическую
ошибку исходного coordinator. Старый supervisor использовал прежние10s.
Повторять штатный переход из той же старой cold сборки больше не следует.

Helper inspection `a327c28c-91b3-4343-b11b-36ca14fa4f5d` подтвердил исходный
writer/lifetime, отсутствие решения финализации, совпадение данных с final
backup, epoch38 и прежнюю инкарнацию. Current worker/updater journals
и 62 control entries сохранены задачей `642a044e-d986-4ed8-a29c-19f5b82ab71b`:
`K:\_proj-26\winbridge\.winbridge\updater\archives\unfinalized-pre-rollback-204-20261206T1923315076259Z`.
Обе SQLite копии consistent, integrity ok, connections closed. Preservation
SHA `4bdad17eb23e078192511ae35249fc5374962ea23614a1a9f91ca543ff325315`.
Ownership task `7eee3a0e-f8ba-4642-98e8-30f274cef461` перепроверила точные
stamp и Job. Launcher operation `6470f320-b023-4daf-b1aa-82f585446cec`
завершила исходный supervisor17824 по handle и подтвердила пустую Job.
Native rollback `cfab9ae5-c96f-4954-a74c-4e6c47f0538b` exited0.
Lease освобождён, рабочий runtime/source26 и idle updater checkpoint
восстановлены. Cold start operation `55d98d14-cd4b-44c2-af26-39ef4491d755`
exited0: worker21452/birth134410587841320578, generation
f936819e-a8da-4430-b410-b84d61464762, session cd446ff6-f516-4bc6-be84-6c389b50b0eb
подключён на1143. Контрольная task `3ccd6042-62e1-4ee2-846b-c6aa39587bdf`
succeeded/exit0:1403 задачи и их события,21980 output rows/27611633 bytes
совпали. Инкарнация сохраняется, epoch38→39. TEST worker18684 и launcher13204
остаются в работе. Archive retention task `7ec374fa-ca6b-4fca-805c-203f6c3f4626`
завершилась с exit0. History `history-20261206T192731840367Z` создан и проверен.
Оба предоткатных архива защищены от ротации.

Для офлайн-перехода использовать существующий `scripts/repair-windows-runtime.ps1`
и его `Prepare`, `Apply` и `Restore`. Он сохраняет обе текущие БД, scope,
конфигурацию и историю и оставляет прежний комплект восстановления. Процедура
уже проходила на TEST в ноябре, см. [план и квитанции](plans/offline-runtime-repair-204.md).
На текущем комплекте сначала проверить d190db41 с 120 секундами в TEST-204,
затем провести офлайн-переход рабочей установки и штатный цикл с проверкой MCP.

## Штатный TEST цикл с 120 секундами прошёл — 6 декабря 2026

Тот же TEST root `120942b6-4ba2-4b4b-a081-33649617675f` завершён со статусом
committed. Operator verdict succeeded подтвердил keeper, фактическое соединение
нового worker18684 на1144, source024ffbeb, generation
0d6e5d63-d754-49d6-98f8-1cb98efd1f67 и session5ff6fc19-c1c0-4949-ba7f-b2f8a67a7cdc.
Инкарнация0b6673bc-96eb-4f02-bc97-59b98babe2c4 сохранена. Старая fixture
ce1e2cd6-688b-4304-98b2-0617859aa764 сохранила точную запись и82bytes вывода.
Новая fixture `1502380e-b521-4534-9102-1320fe107787` succeeded/exit0
с stdout и stderr. Исходный supervisor7344 опубликовал
fresh_v7_observed/remaining119103ms и original_root_decision_committed/
remaining117646ms, между ними1456ms. Это реальный цикл с120s в исходной сборке.
Launcher operation `dda20e1c-ccff-4471-bed3-6de954b974d2` exited0 и закрепила
этот update ID за run3. MCP `Inspect` и `Observe` также прошли через живой
TEST controller с source1cb: Inspect подтвердил baseline024ffbeb, Observe
исходного key/generation вернул тот же committed update ID. Квитанция
`.winbridge/session-204-20261205/test-standard120-mcp-reply/result.json`.
Для штатной остановки текущего TEST использовать
тот же run3 и ID successor, а не PID старого worker из run receipt.

Controller1143 дважды завершился с exit143 во время наблюдения. Он восстановлен
с тем же бинарником и config в отдельной сессии, PID25978, лог
`.winbridge/session-204-20261205/production-controller-1143-1796569107208829469.log`.
Рабочий worker17612 переподключился. Наблюдатель продолжил ту же TEST попытку,
без повторного Start. TEST controller1144 не перезапускался.

Первый рабочий Prepare `1ea62856-00db-4518-bb03-5a2b0be38e41` отказал:
source26 не поддерживает prepare-rollback-checkpoint. Start не выдавался.
Commit c9fecfac добавил `--checkpoint-updater` и обязательный SHA256 только
для подготовки checkpoint. Повторный Prepare с новым ключом прошёл Windows
task `5700d036-c1d7-4f99-bf65-5224b53e8c5e`. Windows free85864259584,
Debian14936854528 bytes. Idle checkpoint ownerEpoch26, lastSequence158,
databaseSHA `b25dbaffcbb25c9ce7549a5d9c66d09ed16377b83e261ccae2eff2cc8edffb85`.
Архивирование task `ab521895-4e66-49b2-9888-77f2e743e515` прошло,
свежий согласованный history-20261206T150222556469Z проверен.

Штатный рабочий переход26→024ffbeb запущен единожды task
`d7890f1c-a3a3-444c-9e48-92712abd472e`, key
`standard-0d4b48f2-8908-4966-9060-920729c0ec7c`, state
`.winbridge/installed-updates/a6af3013-360a-4673-803e-186006e33ed6/state.json`,
observer exec92617 (5400s). Независимый launcher monitor
`9b4518e6-19fe-4fe9-a594-f1b82795c391` был ready до Start.
Наблюдать тот же Start, state и monitor; при разрыве не повторять Start.
Independent monitor подтвердил исходный root
`2eaa022f-240c-485e-a3aa-933704fc8609`. Его итог и откат описаны выше. Во время
наблюдения TEST controller exec21929 завершился с exit143 и перезапущен с тем
же config в отдельной сессии PID26512. TEST worker18684 переподключился,
session d42fca46-47cb-4e36-a37f-057451004438.

## Исходные параметры принятого TEST цикла

Launcher operation `28a008b9-e03a-456c-b5da-a61291f5cb2d` завершилась с
кодом0. Исходный run2/PID11240 остановлен. Обе его SQLite DB сохранены и
проверены в staging `finalization120-standard-204`. Каталог прежнего слота
сохранён в `.winbridge/updater/archives/test-204-before-finalization120`.
На том же stable path установлен ранее проверенный Standard d190db41
с 120s в исходном апдейтере. Run3/PID15748 подключился к1144 за4348ms,
generation bba60f28-adc3-489e-a3cf-7820ee15ca2d, journal
0b6673bc-96eb-4f02-bc97-59b98babe2c4. Fixture
`ce1e2cd6-688b-4304-98b2-0617859aa764` завершилась с exit0. Её запись и82
байта вывода сохранены в локальном `standard-finalization120-before.json`.

Для штатной приёмки выбран отличающийся проверенный ZIP024ffbeb, также с120s.
Оба Standard комплекта используют одинаковый код runtime. Различия commit
относятся к нативному тесту. Operator state
`.winbridge/installed-updates/89ab2dc5-d142-438d-b27c-9cd3cec90f63/state.json`,
key `standard-6e2e7162-54ce-4d72-8e01-5d85bf492e0b`. Prepare task
`117edcc9-d41c-44a8-8df4-8769a30b5fe7` прошла, контрольная точка отката закреплена.
Start task `9f5a88f1-0805-48a8-b4dd-f92245e83956` выдана единожды через
рабочий runner для TEST runtime. Наблюдатель exec69672 завершился с кодом0.
TEST root `120942b6-4ba2-4b4b-a081-33649617675f` завершён и проверен выше.
Локальные сценарии проверки `verify-standard-finalization120-after.py` и
`standard-finalization120-fixture.ps1` сохранены вместе с результатами.

## Рабочий WinBridge восстановлен — 6 декабря 2026

Пользователь разрешил принудительно завершать исходные процессы WinBridge при
подготовленном откате зависшего обновления и подтвердил разрешение останавливать
и очищать TEST слоты. Правило закреплено в AGENTS.md, commit b7b230a8.
Скриншот `Screenshot 2026-12-06 145443.png` показывает тот же root85cfc886,
тот же key и ошибку срока `Finalization original monotonic capture expired`.

Launcher operation `e4e6c37e-c08f-4d6a-8535-2a4e0aed5392` exited0.
Перед остановкой сверены исходный typed graph и archive pins, birth/image/session
supervisor10788 и состав activation Job: receiver20784 и conhost20876.
Supervisor завершён по проверенному handle, пустая Job подтверждена.
Operation `81a322dd-631d-415d-8f03-ed1d2589c563` exited0, Standard
`rollback-unfinalized-standard` восстановил source/runtime26 и idle checkpoint.
Lease освобождён, epoch36 и CURRENT worker DB сохранены. Архив current journals
и61 управляющего файла:
`K:\_proj-26\winbridge\.winbridge\updater\archives\unfinalized-pre-rollback-204-20261206T1025595953199Z`.
Обе consistent SQLite копии прошли integrity check. Дополнительный native archive
updater и guard сохранены по rollback receipt.

Operation `cbc7094e-47db-408e-8f2c-df0dc24cf676` exited0. Рабочий worker26
PID17612/birth134410417443592020/generation50edfcad-45c6-479b-89e4-0bb636651560
подключился к1143, session fd2345e0-e37c-45e8-bec3-1d02fb405252. Новый cold
owner epoch37, прежняя инкарнация48f843d5-a748-457f-bd7b-a4cb9da56a94.
Новая задача `48a4fc0c-7e1e-4b2a-94d8-3e82bdd689bf` succeeded/exit0 и
подтвердила1306 прежних задач и их событий,21444 output rows/24836852 bytes
побайтно. Успешный откат и cold start подтверждены; обычный цикл обновления
с изменённым таймаутом ещё предстоит. TEST worker11240 и launcher13204 работают.

Операции можно проверить через `.winbridge/session-204-20261205/*dispatch.json`.
Обслуживание архивов `47aea6f4-3d25-4daa-abc8-9d60b8c14410` завершилось
с кодом 0. Новый снимок `history-20261206T144333153426Z` проверен,
предоткатный архив защищён. Удалены две устаревшие записи по retention.
Следующий шаг: проверить и применить поддержку120s в исходном апдейтере,
затем закончить штатный Standard update и подтвердить worker/keeper, прежние
задачи и вывод, новую fixture и MCP. У source26 по-прежнему прежний лимит,
поэтому замена только целевого пакета этот риск не устраняет.

## Native recovery принят, TEST восстановлен — 6 декабря 2026

Full component024ffbeb прошёл42 команды. Native d190db41 прошёл48 команд
через отдельный Standard CLI;58 файлов verified по ready manifest. Подтверждены
original pre-activation refusal, отсутствие finalization decisions, exact data
comparison, сохранение current authority, освобождение lease и cold open.
Оба native Jobs завершены и штатно архивированы. [Квитанции и ревью](validation/unfinalized-recovery-204-2026-12-06.md),
[границы CLI](guides/updater-unfinalized-recovery.md).

Операции launcher `ff70db2e-b80f-418c-844b-6fdf564af523` (native) и
`e9fc0000-b670-415a-9d01-ba6f74b39253` (restore TEST) exited/exit0.
Сохранённый обычный Standard TEST1cb вернулся в runtime-test-204.
Launcher13204 удерживает новый run2: worker11240, generation
6213e2a2-1400-42b1-b2d1-7343bd0b969f, journal1d98c409-d008-4e8c-894f-525ce998418b.
Actual connection1144 подтверждена за4387ms; новая fixture
`a56eed99-a9a1-47cf-967a-137a30fa0461` succeeded/exit0, stdout/stderr проверены.
History task `1279bc1a-da15-43be-b4e0-5ab25654996f` подтвердила24 прежних полных
records/events и513 output rows/69250bytes; current epoch2 после baseline1.
Это восстановление/проверка cold TEST, не новый Standard update/Save gate.

TEST controller использует новый pinned1cb binary
`.winbridge/controller-runtime-updates/20261205T231519Z-standard-main/winbridge-controller-0.2.0`
(SHA99577c91d7bb4dc0d29c08c3a08aa992a0957472c2a76ea5fffa1a6ed0a6a90c),
исходный config `.winbridge/review-204-2026-11-23/controller-test-204-v2.json`,
PID22441/exec21929, generation9cebc42c-bbd0-4399-a972-4969e5f0f56e. Fixture controller
22112/exec40118 остановлен. Production4918/exec50259 остаётся прежним на1143.

## Принятый таймаут и проверенная диагностика — 6 декабря 2026

Main7befb2d9 содержит capture120s и test-only exit wait60s. Timeout fix прошёл
Windows updater-dev24 команды; он применяется к новым процессам апдейтера.
В исходной попытке supervisor26 использовал прежние10s и остановился
на финализации. Этот процесс завершён в ходе рабочего отката.

В экспериментальной ветке добавлены readonly inspect и отдельный
`rollback-unfinalized-standard`. Обычный pre-activation rollback не расширен.
Новый путь требует confirmed writer/lifetime, отсутствия finalization decisions,
точного original owner/epoch, завершения всех трёх процессов, exclusive state
lock, пустых execution domains и совпадения всех данных с final backup.
CURRENT DB/header/activation history сохраняются. Возможность принята в main
и использована для рабочего отката. Полный новый цикл ещё предстоит.

Readonly task `d92ee1de-a481-4fd2-b58f-fc7a54327123` подтвердила рабочий root:
AwaitingController, noFinalizationDecision, userDataMatchesFinalBackup;
current epoch36, incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94, fingerprint
be233cdda0f8cb5dea408be9a29ba25ae82b1ef9f473407667246e8cb815293a.
Supervisor10788/birth134409848324007311 и worker20784/birth134409858298643121
живы на момент inspect. Original worker завершён. Inspect не создаёт authority.
Его c3e3edeb updater-dev прошёл24 команды; report SHA256
e7bf51d698e357d55019a2f2ed25b14ed1fdbee60a63f2523154209263830966.
Подробная последовательность подготовительных проверок перенесена в
[историю](history/updater/unfinalized-recovery-development-204-2026-12-06.md).

## История остановки рабочего перехода .204 — 5 декабря 2026

Ниже исходная диагностика до успешного отката 6 декабря.

**Рабочий переход не завершён.** Root `85cfc886-f113-4eb6-9c35-c0386d611a75`
остаётся `awaiting_controller`, coordinator завершил `finalizing-update` с
`Corrupt: Finalization original monotonic capture expired`. Это ошибка проверки
срока permit, а не утверждение о повреждении SQLite. Новые EXE source1cb уже
установлены, но worker остаётся local readonly и команды ещё не разрешены.
Не объявлять новую рабочую поставку, не повторять Start и не сбрасывать guard/lease.

Последняя readonly проверка через TEST .204: supervisor PID10788 и новый worker
PID20784 живы; generation `fb29dc65-80d1-4168-b784-1792c1734af9` подключается
к .204:1143. Подтверждены activation writer/service/controller/lifetime;
finalization не подтверждена. Обычный pre-activation rollback запрещён после
этой передачи authority. Не применять `recover-working-template.ps1` к текущей
фазе и не продлевать истёкший permit вручную. Подготовленный template не исполнялся.
Требуется разбор/исправление пути финализации и проверенный путь восстановления
после activation с сохранением данных и исходного ownership; существующий
pre-activation rollback этот случай не покрывает. Рабочие Windows действия, зависящие от завершения root85cfc886, остановлены. Независимая приёмка TEST продолжается.

Read-only диагностика `bbf43872-2919-49c6-8f76-fefa22d38d55` получила исходную
root-bound ошибку coordinator из stderr; `2b89b81d-ce36-4c19-9033-b0c8739a9a7a`
сверила записи activation. Guard ошибки:
`apps/update/src/journal/activation_finalization.rs`,
`commit_activation_finalization`; `MAX_OBSERVATION_AGE_MS=10000` в
`apps/update/src/activation/finalization.rs`. Повторная readonly task `61520f39-b02f-4cc4-a48d-17d8d782a0cf` подтвердила
ту же ошибку и живые PID10788/20784. Task `37d0c82a-d9f6-428b-8979-80eb495ab34e`
прочитала штатные timing events исходного supervisor26: свежий V7 probe
4787ms, затем `fresh_v7_observed` с remaining5204ms; финальный участок до
ошибки занял5285ms. Artifact hashing на последнем участке: 0 calls/bytes.
Это сужает причину до операций между fresh capture и commit, а не общей
длительности обновления или повторного хеширования EXE. Разделить стоимость
prepare_command, PinnedProcess::live и transactional checkpoints ещё требуется.
Обоснованное направление исправления — вынести допускаемые предварительные
process pins до fresh capture и сохранить их проверку под исходным COMMIT;
это предложение по оптимизации, в Windows не проверено. Пользователь затем
разрешил самостоятельно увеличивать таймауты ради рабочего цикла; прежняя
рекомендация сохранять10s отменена. В ветке `fix/finalization-time-budget-204`
окно увеличено до120s; проверки выполняются. Это не перезапускает уже
завершившийся исходный supervisor. Подробные events:
`.winbridge/session-204-20261205/finalization-timing-evidence.json`.
Не ослаблять freshness/data/owner gates. Путь продолжения уже принятой activation
существующим публичным CLI не предоставлен; локальный fix нового EXE сам по себе
не меняет код исходного живого supervisor26. Зависимые действия остановлены.
Повторная проверка `e2f46a1c-5268-48a0-942a-c8f9307c8f3f` снова подтвердила
ошибку и живые original supervisor/worker. Проверен путь через launcher:
это ограничение native owner, а не только отсутствие CLI. В
`supervisor/activation_finalization.rs` preparation failure переводит FilesActor
в `FinalizationPrepareFailed`; `can_finalize` разрешает лишь Serviced без
finalization_key, а `can_observe_finalization` — FinalizationHeld. Новый клиент
не может легально повторить решение или восстановить утраченный release permit.
Новая recovery-операция после activation требует отдельной реализации и приёмки;
существующий launcher wrapper сам этого ограничения не снимает.

Task `1c716e82-227f-435f-8791-37e0402637f8`, exit0, сохранила диагностический
комплект и проверила данные: **1263 прежние закрытые task records целиком,
включая events, 21106 output rows /22558207 bytes совпали побайтно**.
Maintenance task86958671 в исходном snapshot была running: её неизменная
submission, старые events/output подтверждены, текущее завершение succeeded.
Текущих задач1306. Исходная task DB не заменялась.

Архив с `.keep`:
`K:\_proj-26\winbridge\.winbridge\updater\archives\diagnostic-preserve-finalization-204-20261205T232445Z-85cfc886`.
Оба SQLite snapshot сделаны backup API с явным close и `integrity_check=ok`:
worker.sqlite SHA256 `a0b4fb99c9199d93b0764db75183f305fdc4bd7bd955ba83288c7af950fc5b35`,
updater.sqlite SHA256 `df267bffcbc55a27f517fabce5d4b2c2a9b992de94b023b7c0b0065ac1ad65f8`.
Архив не является разрешением восстанавливать старую task DB.

Debian observer session40991 завершился по1800s observation budget, exit1;
state2cd7b6de имеет phase `indeterminate`, исходный update не отменялся.
Существующий launcher monitor operation297f2628 /process9556 продолжает только
readonly наблюдение (budget3600s). Его running не доказывает работу coordinator.
Перед новой service operation проверить его исходный процесс и завершение;
не перезапускать monitor по одному отсутствию нового вывода.

Новый Debian controller собран чисто, source1cb, но **не активирован**:
`.winbridge/controller-runtime-updates/20261205T231519Z-standard-main/winbridge-controller-0.2.0`,
SHA256 `99577c91d7bb4dc0d29c08c3a08aa992a0957472c2a76ea5fffa1a6ed0a6a90c`.
Существующие controller4918/5211, TEST .203 PID14464, TEST .204 PID18224 и launcher13204
оставлены работать; их identities снова проверить перед действием.
Новые Desktop окна не открывались. Не запускать archive maintenance до разрешения
активной попытки; свежие snapshots и весь вывод сохранены.

## Рабочее обновление .204 — исходный запуск — 5 декабря 2026

Start выдан один раз. **Наблюдать ту же попытку, не повторять Start.**

- Operator state: `.winbridge/installed-updates/2cd7b6de-1ad0-41d7-ac43-846027d55b4c/state.json`.
- Key: `standard-d02c7c40-4fc1-4f29-b7f3-767b66ea4558`.
- Update ID: `85cfc886-f113-4eb6-9c35-c0386d611a75`.
- Source26 → `1cb3203d`, target manifest `4617fb89f0a298900b11f0bc555dab5218747356e3aeeae7db33e38fb1338300`.
- Start task `c57ed5c5-8b98-479c-a519-8982dc860957` принят; `start-result.json` exit0,
  native management initially `admitting`. Root принят как requested/rev0,
  исходный supervisor PID10788. Позднее пройдены preparing/source_applying/building;
  последнее подтверждённое состояние — validating_candidate, journal sequence167.
  Рабочий worker5768 переподключился с прежним generation, cutover ещё не подтверждён.
- Независимый launcher monitor: operation `297f2628-f73d-4e6d-8a20-148a7bc79275`,
  process9556, session control .204 прежняя. Он проверяет exact key/ID/scope/target,
  читает root из updater journal во время offline worker и сам ничего не запускает.
  Его terminal/exit0 означает только прочитанный terminal journal, не успешную поставку.
- Debian observer `update-installed.py start ... --timeout 1800` работает; локальный
  unified exec session40991. Если этот observer закончился, использовать `resume`
  того же state, не `start`. Проверять текущий task/process handle перед ожиданием.

Recovery перед Start: текущий installed set/source26 проверены, Desktop отсутствовал.
Точная предыдущая source ZIP в
`WinBridge/updater-dev/desktop-reservation-full-sources-204/winbridge-20261129T130746Z-26db774-ff7cedc6.zip`,
SHA256 `34ae032a8223ff51878bcdbb4456c3cfbaa5861eaeba1b90a578607fc152a15b`.
Новые Standard helpers закреплены по принятому candidate-report и скопированы в
`K:\_proj-26\winbridge\.winbridge\updater\staging\working-recovery-main-204-20261205`.
Нативная preparation через launcher `22778fce-0150-4924-9214-ee29ed58a6de`
создала sealed checkpoint исходного idle journal27 / sequence158 / epoch24,
связанный с тем же key. Checkpoint DB SHA256
`8241b9276b5a0e413ee0f0c863d2da66eaa07ec351f1f4254e381e75084189f9`;
recovery-plan SHA256 `a0f144a9a959471ad09921e1d9a9d1e7174df28bf95217868987bb4978ac4ffb`.
Source26 не поддерживает новый recovery CLI: сохранённые observer EXE оператора
не менялись. Отдельный template нового helper в delivery оператора
`recover-working-template.ps1` принимает exact update ID; не исполнялся.
Он сохраняет native owner/process/domain/data/phase gates. Успешная подготовка
checkpoint не считается отдельной нативной приёмкой полного rollback source26.

Перед Start task `86958671-2e6c-42e1-a107-08e88e8fccbb` повторно проверила recovery,
создала consistent history обоих журналов `history-20261205T225207689653Z`, exit0.
После результата сравнить **все прежние task records/events/output** с этим
снимком; исключить только активную maintenance task в момент backup и явно
сверить её terminal отдельно. SQLite не заменять. Заготовка readonly сравнения:
`.winbridge/session-204-20261205/verify-working-history.py`.
Затем проверить native verify-runtime, worker/keeper, прежний journal context,
новую fixture, пройти ревью и ротацию. TEST .203 и TEST .204 оставлены работающими.

## Продолжение на .204 — 5 декабря 2026

Main получен fast-forward `9c7150b0 → 34e7119e`. Ветки
`test/interrupted-runtime-files-203` и `test/rollback-preimages-203` уже входят
в main. `test/desktop-reservation-ack-203` сохраняет отдельный validation-only
сценарий; его native результат описан ниже, переносить всю ветку не требуется.

Прочитаны сообщения `WinBridge/history/.203/console-log-2026-12-05`.
Последний Windows full run `20261205-103524-897e735b` завершён: штатный
verifier проверил 87 файлов по manifest, frozen source ZIP, состав тестов,
provenance четырёх EXE, Desktop support и cleanup. Все 42 команды успешны.
Source identity `1cb3203d7af9fcb28660485ef3987a158620c23d` clean относится
к executable inputs main; merge `34e7119e` не создаёт новую code identity.
SHA-256 report.json:
`4e0b6152af10966e0de6a9dfec4000d72ab18483f1f2a24d2cccda47740c6048`.
Отчёт: `WinBridge/updater-dev/20261205-103524-897e735b/result` в shared.
Windows свободно до/после: 103060348928 / 96379596800 байт.
Это component full: установка, окна и сеть не запускались; отдельные
Main33 и Standard rollback подтверждены прежними квитанциями .203.
На .204 дополнительно прошли 18 тестов оператора и 14 launcher control.

Controller .204 запущен из закреплённого
`.winbridge/controller-runtime-updates/20261129T065200Z-agent-management-production/winbridge-controller-0.2.0`
с `.winbridge/controller-snapshot.local.json`, слушает `192.168.44.204:1143`.
Generation `c7159379-83ae-4d1e-9815-cebee08787fc`; worker пока offline.
Локальные результаты: `.winbridge/session-204-20261205/`.
Readonly запрос launcher .203 `f91a897e-4437-43e4-94e4-bb8137497866`
получил `observation_pending / WinError 2`; control .204 на запрос
`a93deecc-0c8e-428e-b3ca-6a9267c3e63b` пока не ответил. Старый ready.json
не доказывает доступность launcher. Windows действия, зависящие от worker,
приостановлены до восстановления фактической связи; Start не повторялся.

### Связь и обслуживание восстановлены позднее 5 декабря

После перезапуска с правильным config рабочий worker PID 5768 подключён
к .204:1143, source26 clean, generation `1763be15-baae-45f2-8806-39c964f19996`,
прежний journal `48f843d5-a748-457f-bd7b-a4cb9da56a94`, maintenance/recovery
errors отсутствуют. TEST .203 PID14464 продолжает работать отдельно.
Controller .204:1144 также запущен из закреплённого test image с config
`.winbridge/review-204-2026-11-23/controller-test-204-v2.json`.
Слот .204 не подключён: в runtime-test-204 нет worker config и slot run receipt.
Не использовать старые generation/PID/run23 как текущую установку .204.

Launcher .204 PID13204 работает из
`.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe`.
Рабочая task `1b40c6b7-be7f-4560-a4a8-bd7231fa778a` однократно передала
проверенный bootstrap service package. Независимый inbox затем подтвердил
exit0 операции `5d998327-e4b3-471b-9f39-be23ec770f98`.
Control client PID16836, session `4d6085a6-190a-4c2c-ac39-1b25ce854f5f`,
inbox `WinBridge/launcher-control-204`; client самостоятельно обнаруживает
PID launcher. Новый путь клиента:
`.winbridge/updater/staging/launcher-control-204-session-b88845cf86/launcher-control.py`.
Перед использованием снова проверять живые identities, а не только ready.json.

Ротация после full завершена через task
`f9ba0e7c-7439-42da-9cbe-d9bf0ac34fb9`, exit0. Scripts скопированы в новый
local staging с SHA256 проверкой. Сохранены recovery
`K:\_proj-26\winbridge\.winbridge\updater\archives\recovery-20261205T223449399479Z`,
три history, три diagnostic и семь pinned архивов. Актуальные task DB/output
не заменялись. Удалены только два устаревших recovery/history комплекта,
перечисленных в результате той же task.

Через launcher выполнен внешний CPU sample без задач в worker queue:
операция `6a9fc54f-2b22-4400-862e-6c1654258e80`, exit0. Два интервала по15s
дали 6.648% и 5.197% одного ядра (1000 и781.25ms CPU). Основная доля у двух
Tokio threads; короткий sample не устанавливает причину нагрузки.
Identity/generation/journal не менялись, компиляторы не работали.
Проверен report.ready.json по bytes/SHA256; результат в
`WinBridge/idle-worker-204-1db3bad5d5/result`. Это baseline, не оптимизация.

Предыдущий shared ready.json сохранён штатным codex-backup:
`/home/user1/backup/codex/snapshots/20261205T223459.384524761Z-5585/mnt/hgfs/shared/WinBridge/launcher-control-204/ready.json`.
Точная команда возврата (только при остановленном control-клиенте; старый
ready не восстанавливает процесс):
`cp -a -- /home/user1/backup/codex/snapshots/20261205T223459.384524761Z-5585/mnt/hgfs/shared/WinBridge/launcher-control-204/ready.json /mnt/hgfs/shared/WinBridge/launcher-control-204/ready.json`

Подготовка актуального Standard TEST .204 через initializer и launcher
затем завершена; квитанции и дальнейший этап приведены в следующем разделе.
Подготовленный rollback оператора
требует исходную установленную версию с `prepare-rollback-checkpoint`;
рабочий source26 этого контракта ещё не имеет. CPU оптимизации остаются вторичными.
Завершённые Main33, ACK-loss и Standard rollback повторять без новой причины
не требуется. Ниже сохранена хронология .203 и исторический checkpoint .204.

## Standard TEST .204 подготовлен и подключён 5 декабря

После восстановления launcher control выполнен следующий вертикальный этап:
обычная Standard сборка точного executable source main, fresh initializer,
холодный запуск вне Job, реальная сеть и успешная fixture. Это подготовка нового
TEST baseline, а не проверка обновления или Save/Exit.

- Build service operation `16e4d821-8638-42a0-aa64-1bb14c072cb0`, exit0.
  Source ZIP — `WinBridge/sources/main-standard-rollback-203-20261205/winbridge-20261205T103458Z-1cb3203-3c105762.zip`.
  Source tree/candidate:
  `K:\_proj-26\winbridge\.winbridge\updater\staging\standard-main-204-20261205\winbridge`
  и соседний `candidate`. Четыре EXE проверены по точному payload и identities,
  обычная сборка без validation flags. Candidate report SHA256
  `4150ba2cc8e243498066bdcfe119c8492ebb169d53e056da9f3851f09274f227`.
- Перед сборкой Debian 15287967744 байта; Windows K: до/после
  96066998272 / 95837822976 байт. Использован существующий Standard compiler cache
  `cache/installed-updates`, без очистки и параллельной сборки.
- Initializer service operation `426191f8-2119-4fba-9be3-7f89a0d89db1`, exit0.
  Перед подготовкой подтверждены отсутствие процессов слота, marker ownership,
  эксклюзивный probe lock и отсутствие launcher run receipt. Два прежних
  воспроизводимых probe-файла сохранены в
  `K:\_proj-26\winbridge\.winbridge\updater\archives\test-204-probe-before-standard-20261205`
  с `.keep`. Там нет прежних runtime/config/DB; данные TEST .203 не переносились.
  Новый config имеет отдельные instance/node/state, delivery и fixture project.
  Initializer подтвердил installed set и не запускал scheduler/worker/DB.
- Cold run1 service operation `0cbb1b34-79a2-4545-9d97-a459c562b16c`, exit0,
  phase `ready-for-standard`, `passed=false` по контракту KeepRunningForUpdate.
  Дубликат Start сохранил исходный PID; ownership outside-Job подтверждён.
  Подключение .204:1144 за4410ms, fixture за629ms. TEST Desktop не запускался.

| Текущий TEST .204 | Значение |
| --- | --- |
| Runtime / launcher run | `K:\_proj-26\winbridge\runtime-test-204` / run1 |
| Worker | PID18224, birth `134409842511814036`, gen `31b697c5-f98f-4ecb-b2cf-33aa87b6ec7b` |
| Source / manifest | `1cb3203d7af9fcb28660485ef3987a158620c23d`, clean / `4617fb89f0a298900b11f0bc555dab5218747356e3aeeae7db33e38fb1338300` |
| Instance / journal | installed-update-test-204 / `1d98c409-d008-4e8c-894f-525ce998418b` |
| Set ID | `329094cb-e475-45a7-b1c1-2737aac3fbc5` |
| Worker SHA256 | `59a35836db1a63351858a9813b9012ee5eed8066da7993bb729f01546592d0d6` |
| Fixture | `e9f08367-9b4f-4a1b-b3f3-a00a86b2acdb`, succeeded/exit0; stdout/stderr сохранены |
| Health | activeTaskCount0, maintenance/recovery=null, workflowAvailable=true |

Рабочий worker source26 и TEST .203 PID14464 оставлены прежними. TEST .204
удерживается launcher13204. Не запускать другой run поверх run1: наблюдать его,
перед slot reuse подтвердить штатное завершение процесса и ownership.
Квитанции и копии info/task/output: `.winbridge/session-204-20261205/`,
нативный cold report: соседний с candidate `cold-run1-report`.

Ротация после этапа прошла через task `ac7e2c0d-5552-4151-9cb4-b107710c8ba6`,
exit0: recovery перепроверен, создан history `20261205T224545546686Z`,
удалён только старейший history; восемь pinned архивов сохранены.

Ревью этапа: проверены раздельные state/config/source, стабильный сетевой EXE
path, настоящий connected session, вне-Job ownership, сохранение PID при retry
и фактический stdout/stderr fixture. Важных ошибок этапа не обнаружено.
Следующий продуктовый этап — подготовить переход рабочего source26 на новый
Standard с проверенным recovery-комплектом и наблюдением через launcher .204.
Сначала сверить возможности исходного updater26 и новый keeper/worker state;
не приписывать ему новый `prepare-rollback-checkpoint` и не повторять старый
production35. Тестовый baseline уже содержит новый контракт rollback.

## Сессия .203 от 3–4 декабря 2026

`git pull --ff-only` обновил main с `2d28fefd` до `9c7150b0`. Из
перечисленных веток deb4 все вершины уже в main, кроме отдельной диагностики
`fix/test-launcher-stack-204` (`e95cf7e0`, `99d3d3af`). Последний коммит этой
ветки описывает исходный сбой run 4 с PID 20476.

| Проверка | Результат на .203 |
| --- | --- |
| Controller 1143 | PID 5965, существующая сборка и `.winbridge/controller-snapshot.local.json`, реальное подключение `windows-host / local-development` |
| Рабочий worker | PID 20612, чистый source `62c27d273a4e8165861b7bccb340d5b26f631950`, maintenance доступен |
| Controller 1144 | PID 5964, `.winbridge/installed-update-preflight-203/controller-1144.local.json`, слушает, test worker offline |
| Launcher 203 | PID 14364, source `de57aa4e`, IPC `status` ответил, service packages v1, recovery v2, successor tracking v1 |
| Слот `runtime-test` | На диске run 4 `started`, PID 20476. Живой launcher вернул `indeterminate` без tracked updates. Среди WinBridge процессов в момент проверки были только рабочий worker и launcher. |

Проверка Windows `c0261718-85bb-46f7-9a81-9e6cd5670ac0` завершилась с exit 0.
Квитанция в `.winbridge/installed-update-preflight-203/inspect-launcher-slot203-20261203/result.json`.
Имя каталога `test-launcher-204-service-main15` допустимо с `--slot 203`:
параметр выбирает фиксированный runtime, named pipe и отдельную квитанцию.
Старый control-клиент в shared привязан к .204. Запрос статуса .203 прошёл через
рабочий worker и локальный CLI launcher. Windows загружена 2 декабря после исходного run 4 от 23 ноября. Повторная
проверка `5ee8fb4c-4eec-4738-bb3a-ed24cf32f9e6` подтвердила отсутствие PID 20476,
тестовых процессов и активного update ID в журнале schema27. Квитанция в
`.winbridge/installed-update-preflight-203/inspect-run4-journal-203-20261203/result.json`.
Launcher не переводит старую квитанцию в terminal после перезагрузки. Его
`recover` требует подходящую исходную update-транзакцию и state внутри runtime,
а state этого слота лежит в прежнем updater staging. Восстановление updater
и освобождение старой квитанции cold run требуют разных проверок.
Run 4 сохранён в архиве 4 декабря. Итог освобождения слота ниже.

Повторный preflight `d6925ef7-6793-4079-ad70-cea256f940aa` закрепил
неизменённую квитанцию SHA-256
`33570da97616d0d3d8e679dd3e000d2586e2e2084ad88d2a0f521969b5ee71fa`.
Её запись от 23 ноября 17:52:28 UTC предшествует загрузке Windows 2 декабря
09:03:39 UTC. Оба существующих lock-файла были доступны эксклюзивно.

Нормальный baseline `26db774d` собран в задаче
`c5a12bbf-5a7d-480c-83a2-c6d46f09071e`. Проверены четыре EXE.
Каталог `.winbridge\updater\staging\standard-baseline-26-203-20261203\candidate`
на Windows, SHA-256 candidate-report
`b044f6391f270dea1f8dcbf1a84ed62041afe7b785bdbab56568bc816a733fa3`.
До сборки Debian 24 576 237 568 байт, Windows K: 20 067 647 488 байт.
После сборки K: 19 847 553 024 байта. Эта задача только подготовила кандидат.

Подготовка сетевого сценария `26db774d → 6f1d31aa` проверена в задаче
`bd44f029-9988-4784-84da-6f40e1f2fe0d`. Целевой пакет собран обычным
профилем, `--bootstrap-support` вернул `buildFlavor=standard`. Подтверждены
четыре EXE и SHA-256 отчёта
`ad9239f5464ebb592c50fe4b2ba0bac68b82e2da7001207df7cdd6940025a469`.
Архив назначения с SHA-256
`a324d39f534859180797d997930658ba1f0a41c2b86a3bbd251d825c10e39666`
доставлен в `.winbridge\updater\staging\standard-target-6f-203-20261203\packages`
на Windows. В отдельном `rehearsal-runtime` initializer установил исходный
набор26 и подтвердил его через `verify-runtime`, без запуска worker, scheduler,
Desktop и сети. Контекст и результат в
`.winbridge/installed-update-preflight-203/rehearse-standard-26-to-6f-203-20261203/`.
Свободное место перед проверкой Debian 24 573 394 944 байта,
Windows K: 19 852 070 912 байт, после проверки K: 18 318 340 096 байт.

### Слот .203 освобождён 4 декабря

Правило [AGENTS.md](../AGENTS.md#проверки-и-стиль) разрешает освобождать TEST
слоты без дополнительного согласования. Операция
`ce8530b0-1ac8-4d97-ad33-3f5319b4edbe` повторно сверила boot, квитанцию,
PID/birth/EXE launcher и quiescence обоих журналов, записала архив и завершила
launcher PID 14364. Windows отказала в переименовании корневого
`runtime-test`. После проверки той же попытки задача
`ada73b2e-aa59-484d-8ad2-70a4c46d9bc2` перенесла все 13 элементов по одному,
перенесла квитанцию и проверила новый набор26 в прежнем `runtime-test`.
Результат в `.winbridge/installed-update-preflight-203/complete-release-run4-203-20261204/result.json`.

Архив `K:\_proj-26\winbridge\.winbridge\updater\archives\test-203-run4-20261204`
содержит весь прежний runtime, два согласованных SQLite снимка и
`original-run4.json` / `retired-run.json` с исходным SHA-256
`33570da97616d0d3d8e679dd3e000d2586e2e2084ad88d2a0f521969b5ee71fa`.
Исходный внешний worker state остался на месте. Для возврата квитанции после
желаемого восстановления старого runtime и состояния при остановленном
launcher: `[IO.File]::Copy('K:\_proj-26\winbridge\.winbridge\updater\archives\test-203-run4-20261204\original-run4.json','K:\_proj-26\winbridge\.winbridge\updater\test-launcher-203\run.json',$false)`.

Новый набор26: set `8a944b5d-54ad-45b8-99da-e156fbfbf196`, installed manifest
`5a8a0b7d594304240d3657499ac39d444d7c8c2922e43f486b22d8441fb3ea54`.
После одного запуска через Win+R launcher PID 16112 снова доступен из
Debian. Клиент .203 сам подтвердил новый PID по named pipe. Первую fixture
run5 `04490105-a412-4e16-b061-67999e68dcb9` worker PID 7028 выполнил на 1144.

Первый GUI пакет `bfb6ac26-8fe2-4f83-a44f-6a31270cc314` остановился
до отправки Start. TEST config без `delivery` возвращал
`workflowAvailable=false`, и Desktop отказал на подготовке формы.
`inspect-run5-form-failure-203-20261204` подтвердил exit Desktop, отсутствие
активного update ID и каталога `ordinary-update`. Проверку workflow добавили
в preflight сценария, error report читается до проверки выхода Desktop.

Задача `9f0af70d-eff2-4520-820f-5076676f7be4` штатно остановила run5,
сохранила конфиг и добавила delivery только для .203 TEST.
Архив конфига: `K:\_proj-26\winbridge\.winbridge\updater\archives\test-203-run5-before-delivery-20261204\winbridge-worker.local.json`.
Точная команда возврата при штатно остановленном TEST worker:
`[IO.File]::Copy('K:\_proj-26\winbridge\.winbridge\updater\archives\test-203-run5-before-delivery-20261204\winbridge-worker.local.json','K:\_proj-26\winbridge\runtime-test\winbridge-worker.local.json',$true)`.
Run6 PID 17276 подключился с workflow, fixture
`dab2f83b-ffba-4b38-99f8-8f3512874dbe` завершилась с exit 0. Запись, события
и 82 байта вывода run5 совпали после cold restart. Срезы двух задач перед
обновлением в `.winbridge/installed-update-preflight-203/prepare-run6-workflow-203-20261204/`.

Завершён сетевой Standard run6 `26db774d → 6f1d31aa` с `save_and_exit`.
Service operation `f69deac7-e7f8-4663-893a-0568a9491312`, request
`9b8124d4-b245-4b56-ba5b-299203221edf`, root
`afbdd7a6-9125-413b-97ac-1b2d867cf9e0`, key
`standard-504a04ec-f8ad-411f-8862-fb95a3a54858`. Исходный Desktop PID 18636
заполнил реальные формы в свёрнутом окне без звука. Штатный Exit с кодом 0
прошёл за 3725 мс от Desktop admission, первый Save выдан через 891 мс.
Уведомление показано, фокус остался у другого окна (32 из 32 измерений).
Формы восстановлены, Desktop PID 2052 ушёл в трей и завершился с кодом 0.
Оба прежних TaskRecord, события и весь вывод (82 байта каждый) совпали побайтно.
Новая задача `c71bb2a4-71e5-4614-9526-7122a93ec929` прошла с exit 0.

Root committed rev17, activeUpdateId=null, projection worker_confirmed.
Successor PID 10136 / generation `33f53c41-3522-472a-a8ae-e57550bd5e18` подключён
на 1144. Launcher PID 16112 удерживает root `afbdd7a6…` и keeper PID 9984.
PID 16468 из `verify-runtime` принадлежал короткому процессу верификации.
Run6 в ответе показывает прежний PID 17276 и phase indeterminate, а живого
successor подтверждает `trackedUpdates`. Слот занят, оба worker оставлены
для следующего этапа. Windows отчёты в
`.winbridge\updater\staging\standard-save-exit-run6-report-203-20261204`,
копии сверок в `.winbridge/installed-update-preflight-203/prepare-run6-workflow-203-20261204/`.
Перед прогоном Debian 24 478 691 328 байт, Windows K: 18 057 449 472 байта,
после проверки K: 17 507 053 568 байт.

Перед поставкой рабочий source62 отвечал на 1143 без активного обновления. Read-only audit
`fa861e75-952c-4525-ae09-66ef22f344ff` получил `Pinned source manifest SHA-256 mismatch`
для `K:\_proj-26\winbridge\src`. Рабочую установку оставили как есть.
Точный архив исходников62 `winbridge-20261128T163126Z-62c27d2-995e210e.zip`
в `WinBridge/resident-budget-main-204-20261128/full-sources`, SHA-256
`2be07346c489467193d77e4dea60145a9f6457e17563cf675c3ea1c64d91e4b1`.
На Debian сверены SHA-256 архива и манифеста, полный состав и хэши всех 1247 файлов.

### Рабочий Standard и новый Debian controller подтверждены 4 декабря

Операция launcher `2ea18a30-e7c7-4f49-b396-718d629bc66a` вернула рабочий
`src` к точному манифесту62 и проверила 1247 файлов на Windows. Прежний
`src` от `5a4936e3` сохранён целиком в
`K:\_proj-26\winbridge\.winbridge\updater\archives\working-source-before-62-reconcile-203-20261204\src`.
Само восстановление исходников сохраняло тот же PID, installed set, конфиги
и updater journal. Квитанция в `.winbridge/working-source-203-20261204/`.

Prepare `4de5bdf0-b533-428d-9cab-e6ed980bfffe` подтвердил рабочий PID 20612
вне внешнего Job и отсутствие рабочего Desktop. Пакет launcher
`1e2d2bc4-b3fe-47d4-b548-762a7d750c6c` сделал consistent backup обоих журналов
в `.winbridge\updater\archives\working-before-standard-26-203-20261204`
и ровно один раз отправил headless Start на обычный пакет `26db774d`. Root
`54494e19-4687-46e9-97a6-9f56dd2f2ebf`, key
`standard-e19b31a1-b00d-4225-ab0b-17e6ea5b5316`.
Запрос `da836a14-91a8-4310-b648-c1df1bee3fc0` через inbox .203 завершился с exit 0.
Подтверждены `committed` rev17, проекция `worker_confirmed`, set
`49bda562-c840-4217-9af3-2c4b213ff5e7`, worker PID 14436 с generation
`dfc94381-f8b8-4eaf-90ee-a1aea6318a74`, keeper PID 13920 и подключение к 1143.
Совпали 1 142 прежние записи задач, включая события, и 11 320 строк вывода
(20 723 123 байта). Наблюдение от ответа Start до полной сверки заняло 24 мин 55 с.
Свободное место на K: изменилось с 16 765 325 312 до 15 527 968 768 байт.
Квитанция в `.winbridge/working-apply-26-203-20261204/standard-response.json`.

На 1143 запущен Debian controller PID 18769 из чистого source `97923ef1`,
generation `0a975a9d-87d1-481a-b64f-03396d7d7ed3`, SHA-256 бинарника
`de5ca8788c210718df53de19febed7a8972b28e36dd8dad8cef82258adcebf4f`.
Рабочие MCP Inspect и Observe подтвердили текущий манифест и тот же root
в `committed`. Новая fenced задача `c4fa4e79-db0e-45d5-8454-755a60dd6da9`
завершилась с exit 0. Бинарники, ответы и build log в
`.winbridge/controller-runtime-updates/20261204T091930Z-203-standard/`.
При необходимости вернуть прежний controller после штатной остановки текущего
слушателя 1143 из корня репозитория:
`.winbridge/controller-runtime-updates/20261204T091930Z-203-standard/previous-winbridge-controller --config .winbridge/controller-snapshot.local.json serve`.
Тестовый controller и worker оставались запущенными до подготовки Main33.

Задача обслуживания `11897c84-7835-4454-abda-109f05140e01` подтвердила
Desktop PID 20788 в трее с тем же update ID и `mainVisible=false`. Ротация
создала проверенный комплект `recovery-20261204T094611636777Z` в Windows
archives. Закреплены `working-source-before-62-reconcile-203-20261204`,
`working-before-standard-26-203-20261204`, `test-203-run4-20261204` и
`test-203-run5-before-delivery-20261204`. Отчёты в
`.winbridge/working-archive-retention-203-20261204/`.

Архив `working-source-before-62-reconcile-203-20261204\src` содержит
историческое расходившееся дерево `5a4936e3`. Его можно вернуть в пустой
`src` при восстановлении именно того состояния и после остановки всех
операций с исходниками:
`Copy-Item -Recurse -LiteralPath 'K:\_proj-26\winbridge\.winbridge\updater\archives\working-source-before-62-reconcile-203-20261204\src' -Destination 'K:\_proj-26\winbridge\src'`.
Для согласованного отката на `62c27d27` нужен проверенный ZIP этого коммита
и штатное восстановление runtime с сохранением текущего worker journal.

### Main33 на .203

Для full `worker19-updater27-headless` сверены три полных архива
`26db774d → 30f3657f → 8ce9dc44` и эталонный worker17. Операция
`aa67fa9f-218d-4227-acad-95003792b938` освободила `runtime-test-204`.
Двенадцать исходных элементов, прежняя квитанция run 23 и два consistent
SQLite snapshots закреплены в `K:\_proj-26\winbridge\.winbridge\updater\archives\test-204-run23-before-main33-203-20261204`.
Проверены исходная квитанция, завершение старых процессов после перезагрузки,
закрытый root377, отсутствие активных операций и обе блокировки.
Сохранена исходная строка SHA-256 квитанции
`10ec709b36923244780a7f7af3e4cb3763f40d0d0d9f974d6de089d0d94ff70e`.
Её можно вернуть после восстановления старого runtime при остановленном .204
launcher:
`[IO.File]::Copy('K:\_proj-26\winbridge\.winbridge\updater\archives\test-204-run23-before-main33-203-20261204\original-run23.json','K:\_proj-26\winbridge\.winbridge\updater\test-launcher-204\run.json',$false)`.

Операция `96b198ef-c97c-4676-ba9a-3ad6348cde14` штатно остановила TEST run 6
на .203 с подтверждением выхода worker и keeper. Каталог `runtime-test` на
месте, его прежний Debian controller PID 5964 остановлен для Main33. Рабочий
controller на 1143, production worker/keeper/Desktop и внешний launcher
оставлены запущенными.

Принята одна задача `d7d0308b-1186-4e24-b7c9-4375f2442699`, run
`20261204-103242-c9102beb`. Controller Main33 PID 20021 слушает `.203:1144`,
observer PID 20017. Исходные request и run-info в
`.winbridge/update-preparation/main33-204-20261204-103242-c9102beb/`,
stdout observer в `.winbridge/main33-native-203-20261204/runner.log`.
До сборки свободно 23 598 952 448 байт на Debian и 16 083 206 144 байта
при предварительной проверке K:. Точный замер Windows перед сборкой
записан в raw report: 15 929 151 488 байт до сборки и 7 978 156 032 после.

Задача завершилась с exit 1. Проверка отказа несовместимого кандидата прошла.
Первый цикл выполнил пять замен, новый тестовый worker подключился на 1144.
Проверка lifetime остановила сценарий на сравнении 300 000 с устаревшими
240 000 мс. До второго цикла прогон не дошёл. Рабочая версия, generation и
контекст журнала на 1143 совпали до и после. 93 файла из ready marker сверены
дважды, SHA-256 `report.json`
`aa2f3f42b23314c0e8d36efc1ce34720dfa86b383b808e87b28d4d3bd31ff6af`.

Ревью нашло ту же константу в независимом verifier. Native fixture и verifier
теперь закрепляют ожидаемое окно по исходникам координатора и кандидата для
каждого цикла. Для этой тройки первый бюджет 300 000 мс, второй 240 000 мс.
Проверка по-прежнему сравнивает deadline с исходным моментом допуска и
выполняет наблюдение после его истечения. Изменения затрагивают проверку.

После повторного подтверждения завершения трёх исходных Jobs операция
`2dbdf84c-bd98-438e-84ff-b52c09924851` архивировала 12 элементов и два
согласованных SQLite snapshots в
`K:\_proj-26\winbridge\.winbridge\updater\archives\test-204-main33-first-cycle-203-20261204`.
Файлы сверены после переноса. В зарезервированном слоте сохранены базовый
ownership marker и lock. Свободное место K: 7 954 821 120 байт после архивации.

Исправление `d58651f0` прошло MSVC `cargo check` для `update_shutdown` с
`update-validation` из Debian, 4 wiring и 16 verifier tests. Чистый ZIP с
собранным UI имеет SHA-256
`e08c8cfd6bc9da4d3553218c5da1c6451aee216da5a4407bb9ebe2ba5cc289e7`.
Новый full Main33 принят как задача `630a92e7-52ce-46b4-9381-1fe5159a1386`,
run `20261204-111823-fe254bad`, observer PID 21867, controller PID 21885.
В исходном принятом запросе передано `300000,240000`.
Квитанции в `.winbridge/update-preparation/main33-204-20261204-111823-fe254bad/`,
лог в `.winbridge/main33-native-startup-policy-203-20261204/runner.log`.

Новый прогон завершился с exit 1 до замены файлов. `None-validation-error.json`
показывает `Preimages deferred: preserve 6 GiB plus copy bytes` при
6 514 896 896 свободных байтах (6,07 GiB). После прогона на K: свободно
6 514 728 960 байт. При той же сборке до отказа расход составил около
1,24 GiB. Требуется дополнительное место на K: для резервных копий файлов
и последующей сборки. Порог 6 GiB сохраняется. Нативная проверка нового
стартового окна ещё не достигнута. Рабочий build, generation и контекст
журнала на 1143 совпали до и после.

Квитанция завершения двух исходных TEST Jobs имеет SHA-256
`c8ad7bdb59342ca89d18c093da4e31c11e1902539f945e6183987e59a6854cb2`.
SHA-256 `report.json`
`4fc4cbd48ad0d80a2a08b6b2842eef932fe5e497610df162d55a4b648f4fa946`.
87 файлов из ready marker сверены дважды. Операция
`338fd7cd-16f0-4563-98fa-db1530d4d774` повторно проверила два Jobs,
архивировала 11 элементов и оба согласованных снимка SQLite в
`K:\_proj-26\winbridge\.winbridge\updater\archives\test-204-main33-storage-deferral-203-20261204`.
После архивации свободно 6 508 560 384 байта. В `runtime-test-204` сохранены
только базовый ownership marker и lock.

Повторная диагностика launcher `81eef766-7c4e-4033-9880-6622eb3cb084`
подтвердила 6 511 828 992 свободных байта на K:. В слотах 204 и 205 только
базовые файлы. Архивы без `.keep` соответствуют текущим лимитам ротации.
Крупнейший каталог сборки в проверенной области
`K:\_proj-26\winbridge\cache\validation-v1\targets\tests` на момент замера
занимал 19,4 GiB.
Квитанция в `.winbridge/main33-space-audit-203-20261204T114334Z/`.

Пользователь разрешил при нехватке места удалять устаревшие файлы в двух
каталогах WinBridge без повторного подтверждения. Правило записано в
[AGENTS.md](../AGENTS.md#работа-с-файлами-и-безопасностью). Штатная очистка
всего тестового compiler target остановилась при обнаружении сохранённых
SQLite и конфигов тестового прогона. Launcher `f1f2997a-9de9-49c8-9452-fbaa897e34d9`
удалил 2 185 устаревших файлов Cargo непосредственно из `tests\debug\deps`
под блокировками сборок. Свободное место на K: выросло с 6 556 897 280
до 10 850 193 408 байт. SQLite, конфиги, вложенные каталоги и два других
compiler targets сохранены. Квитанция в
`.winbridge/main33-stale-cargo-cleanup-203-20261204T115151Z/`.

После отказа по диску был восстановлен TEST .203. Операция launcher
`d45c9db9-5be2-45b3-a4a1-dd7798cdd961` запустила run 7, PID 6412,
source `6f1d31aa`, generation `73765726-f8c6-4964-8621-99d9be107ba0`.
Подтверждены соединение с Debian controller PID 22517 на 1144, доступность
maintenance и три сохранённые fixture-задачи run 5/6. Перед новым Main33
операция launcher `37404102-b6e3-4d44-b877-e650bf9b78fe` подтвердила штатный
выход run 7 и 10 849 521 664 свободных байта на K:.

Full Main33 `worker19-updater27-headless` пройден в задаче
`a7ee02dd-7bef-4fd2-8913-165ecbb8ba47` с exit 0, run
`20261204-115315-1b1ccf85`. Проверены архивы `d58651f0 → 30f3657f → 8ce9dc44`,
71 команда, оба сетевых цикла и исходные окна активации 300 000 и 240 000 мс.
Подтверждены два поколения worker, четыре сохранённые задачи, однократный
эффект контрольной задачи и завершение четырёх Jobs. Отдельная проверка
подтвердила отказ несовместимого кандидата до остановки worker. Build,
generation и контекст журнала рабочего worker совпали.

Независимый verifier сначала отклонил отчёт из-за устаревших ожиданий о
наборе resident-тестов и поддержке контрактов координатором. Исправление
`6951f44c` сверяет оба ожидания с закреплённым архивом. Повторный read-only
аудит исходных квитанций из чистого коммита подтвердил `fullMain33=true`,
151 файл дважды и отклонил 102 мутации итогового доказательства.
SHA-256 `report.json`
`0f45c3986cb8122a52f3b686f1931beb53371d8e3a87c481ccdf3bdabdb27112`.
Квитанции в `.winbridge/update-preparation/main33-204-20261204-115315-1b1ccf85/`,
результат независимой проверки там же в `audit-final.json`, лог в
`.winbridge/main33-native-after-cache-cleanup-203-20261204T115314Z/runner.log`.
Запас K: 10 749 140 992 байта перед нативной сборкой и 6 576 533 504 после.
Архив `runtime-archive-64b89b6f-9979-45b7-9ba9-eb1247b50f54` содержит 12
элементов. Полный путь и проверка плана записаны в `audit-final.json`.

Контроллер Main33 штатно завершился. Обычный TEST run 8 запущен операцией
launcher `1557be71-72c2-4d86-b68b-71978f8e6330`, PID 9988, generation
`0ed0a08f-5b4a-48f2-928c-c719d1dd6684`. Он подключён к Debian controller
PID 26417 на 1144. Ротация после прогона завершилась в рабочей задаче
`ba5f99d0-202a-411f-8272-5f35d7acfa7d`: текущий комплект восстановления и
закреплённые архивы сохранены, новым согласованным снимком заменён один
истёкший снимок. Оба worker и launcher оставлены запущенными.

После перезагрузки Debian оба контроллера подняты тем же проверенным EXE
`97923ef1` и прежними конфигами. Рабочий PID 3498 слушает 1143, тестовый
PID 3499 слушает 1144. Оба worker переподключились с прежними generation,
и контроллеры прочитали завершённые задачи из обоих журналов. Launcher .203
ответил на новый запрос в прежней сессии `6c9771ff-454a-4406-9e06-8257db12929a`.
После очистки пользователем launcher измерил 96 437 026 816 свободных байт на K:.
Windows workspace Main33, его архив и публикация исходных квитанций в HGFS
отсутствуют. Локальный итог независимого аудита, журналы наблюдения и квитанция
задачи сохранились. Состояние после перезагрузки записано в
`.winbridge/controllers-after-reboot-203-4UhhIxGL/`.

Локальный `check-updater.py --mode full` повторён после перезагрузки.
Прошли 1 476 Rust-тестов, проверка контрактов и Desktop preparation,
TypeScript и сборка UI. Отчёт в
`.winbridge/updater-dev/local-20261204-140939-07024b87/report.json`.

Для replacement faults добавлен профиль `worker19-updater27` в `661e2f40`.
Изолированная Windows-задача `8bec5499-d3dc-4399-bfd2-0f1ec96d81e0`
завершилась с exit 0, run `20261204-191359-24e549c2`, 14 команд.
Чистые архивы `661e2f40 → 6951f44c`. Пройдены занятый каталог, заблокированный
EXE, отказ записи квитанции и остановка после перемещения EXE до квитанции.
Во всех четырёх случаях история сохранена, обычный startup отказал, owned Job
завершён. После частичного перемещения в журнале осталась исходная операция
ревизии 3; повторного перемещения и активации не было. Проверены 36 файлов
дважды, независимый аудит отклонил 72 изменения proof. Свободное место на K:
96 324 861 952 байта перед сборкой и 93 412 880 384 после.
Отчёт, полное доказательство, аудит и записанные pins находятся в
`.winbridge/workflow-validation/20261204-191359-24e549c2/`.
Штатная ротация в задаче `ada4f39e-7518-4e5d-8bc1-632652606f71` проверила
текущий комплект `recovery-20261204T094611636777Z`. После создания
согласованного снимка `history-20261204T193843882588Z` убран один старый
снимок истории. Закреплённые архивы сохранены.
Следующий U2 checkpoint проверяет подготовленный возврат целого комплекта
после прерванной замены и запрет такого возврата после появления нового
владельца или новых записей в журнале.

На сохранённом сценарии прерывания после переноса файлы проверены пакетом
launcher `52908762-aa0f-404a-a5b2-678f392f85b7`. Все пять файлов прежнего
комплекта совпали с квитанцией. Содержимое worker schema19 совпало с финальным
согласованным снимком; изменение вывода в копии SQLite обнаружено. Рядом с
обеими базами сохранились пустые WAL и служебные SHM. Для текущего журнала
использован SQLite backup API с readonly подключением.
Квитанция в `.winbridge/rollback-readiness-203-20261204T194208Z/result.json`.

В `ed04949b` добавлен `journal verify-previous-runtime`, сверяющий
исходные файловые идентичности и хеши по журналу updater. Локальные тесты
preimages прошли 11/11. Windows updater-dev прошёл в задаче
`1d911110-3030-4cb1-9095-f40d4e123567`, отчёт `updater-dev/20261204-194527-69b346e9/result`
в HGFS. Launcher пакет `27b25aa4-9f3b-4f74-b7ca-0398c3d4564c` завершился с
exit 0. Новый EXE подтвердил исходную квитанцию и все пять файлов, отклонил
чужой update ID и сохранил смешанный стенд для следующего шага.
Квитанция в `.winbridge/rollback-previous-runtime-native-203-20261204/result.json`.
Штатный [offline repair](plans/offline-runtime-repair-204.md) рассчитан
на установку без активного root. При ревью дополнительно защищены apply
и restore от активной lease в worker SQLite при отсутствующем guard-файле.
Все 9 регрессионных тестов прошли на Debian и в том же Windows пакете.
Задача обслуживания `80984c30-49c7-46b8-b03f-e02744d85154` подтвердила
рабочий комплект `recovery-20261204T094611636777Z` и заменила один
устаревший снимок истории.
Для активного root требуется отдельное подтверждённое завершение исходной
попытки и её lease после возврата целого комплекта. При возврате сверить
также прежний source manifest: файлы runtime и рабочие исходники должны
соответствовать одному комплекту. До этого обычный запуск тестового worker
остаётся заблокирован.

В ветке `test/interrupted-runtime-files-203` коммит `e0b57d8b` добавляет
обратный перенос исходных файлов на сохранённом стенде. Два локальных теста
подтвердили допустимые положения после прерванной операции и отказ при новых
данных либо изменившейся линии владения. Windows updater-dev прошёл 24 команды в
задача `956c1063-c813-4602-a4e5-938ce6665e7a`, run
`20261204-215750-8f2bb5e3`. Для возврата файлов предназначен сохранившийся
сбой `fbe05f59-72b8-4eab-85ad-d0cd15efd10c` из native fault run.

Launcher `cc87c9d0-0db4-41f3-9288-56f7504efd49` завершился с exit 0 на
исходной попытке. Вернулся один перемещённый EXE. Все пять исходных файлов
совпали по идентичностям и хешам. Существующие SQLite и startup guard
совпали побайтно, два новых согласованных снимка прошли SQLite quick_check.
Чужой ID и повтор операции отклонены. Команда хранит intent и квитанцию
в `runtime/update/<update-id>/rollback-files`. Штатный холодный запуск
того же EXE после возврата отказал с исходным update ID и exit 1.
Отдельный пакет `cc8f4266-5892-4cfd-bcd3-f65c55b66b97` завершился с exit 0.
Квитанции в `.winbridge/rollback-files-native-203-20261204/`
и `.winbridge/rollback-files-cold-203-20261204/`.
Задача обслуживания `7074dcf4-0fc7-4442-9ba7-88af886d4bc4` подтвердила
рабочий комплект `recovery-20261204T094611636777Z` и обновила снимок истории.

Этот fault fixture использует один manifest как начальный и целевой source.
Для последующего прогона с запуском worker нужен отдельный штатный сценарий
с двумя разными проверенными source, чтобы возвращаемая версия и исходники
снова соответствовали зарегистрированной установке. В `864cd1ac` добавлен
`--rollback-fixture`. Один случай HoldBeforeReceipt берёт исходники
установленных EXE из закреплённого архива производителя и меняет их на
исходники кандидата. MSVC cross-check этого теста прошёл. Verifier отклоняет
отчёт со старым общим manifest.
Full-прогон нового стенда `7cf5db90-0daa-4bba-a3a2-82a027414ac0`
завершился с exit 0, run `20261204-221237-f9c5709a`. Подтверждены два
разных source manifest, исходный ID `1e176562-d541-40d2-bb66-1d1a6005a9f2`,
прерванная ревизия 3 и завершение owned Job. Аудит сверил 21 файл дважды
и отклонил 25 искажённых квитанций. Отчёт и pins сохранены в
`.winbridge/workflow-validation/20261204-221237-f9c5709a/`.
В `f9102a76` добавлен возврат исходников из закреплённого ZIP вместе с
файлами runtime. MSVC cross-check пройден. Совместный возврат на новом
стенде подтверждён пакетом launcher `af1d9379-af18-4eba-be7f-4570da38cbb0`
с exit 0. Вернулся исходный manifest
`140d158a3c1ea762ae16cea439a10ec0604996d8a97e7a0042b63db0540eb14d`,
исходники кандидата сохранены в `source-displaced`. Подтверждены
идентичности всех пяти файлов, побайтное совпадение обоих действующих
SQLite и guard, целостность двух новых снимков, отказ чужому ID и повтору.
Квитанция в `.winbridge/rollback-combined-native-203-20261204/result.json`.
Эта команда доступна из validation EXE для отдельного fixture.
Для заключительной проверки fixture сохраняет согласованный снимок исходного
idle updater journal в `rollback-updater-before` до регистрации обновления.
Уже принятый run `20261204-221237-f9c5709a` проверяет смену двух source;
он подготовлен до добавления снимка.
Для совместного возврата Windows updater-dev прошёл 24 команды в задаче
`0698d93f-2a5e-49d9-889c-27b1985ad012`, run `20261204-222637-f01875fa`,
из чистого архива `6b225d17`. SHA-256 updater из отчёта совпал с
EXE, использованным launcher. Локальный лог в
`.winbridge/rollback-combined-restore-build-203-o73JzjKv/runner.log`.
Задача `641746fd-cd5f-42d0-ac0a-1602536ac44b` завершила штатное обслуживание
и подтвердила комплект восстановления рабочей установки
`recovery-20261204T094611636777Z`.
До обычного запуска остаётся согласовать завершение попытки. Для этого
нужны подтверждённое завершение доменов из witness журнала worker, архив
актуального updater journal и его управляющих файлов, согласованный
прежний updater journal из того же комплекта и освобождение ровно
исходной lease на текущей worker DB. Guard остаётся до readback обеих
сторон. Следующая проверка включает фактический обычный запуск и новую
задачу с сохранением всей прежней истории.
Полный ZIP производителя для этого fixture сохранён в
`WinBridge/sources/rollback-journal-fixture-203-20261204/` как
`winbridge-20261204T223701Z-6b225d1-9a789c5b.zip`, SHA-256
`66482efbbb597dca21b61004988bbd0c0780d70ace00d53e49c80026476ae0c8`.

Стенд со снимком idle updater journal прошёл full в задаче
`f15ddc46-a7f9-4aed-9072-21c3717d202c`, run `20261204-224236-f179dd5e`.
Исходная попытка `70e3fe7b-395a-4683-889c-c46569e3321f`, replacement
revision 3, launcher перед возвратом подтвердил отсутствие процессов стенда.
Архив и pins в `.winbridge/workflow-validation/20261204-224236-f179dd5e/`.

В `252941c3` появился нативный шаг завершения fixture rollback.
Launcher `640db2b9-07b9-412b-83bb-78a92e68c22c` завершился с exit 0.
Журнал updater с прерванной попыткой сохранён как `rollback-files/updater-before.sqlite`,
SHA-256 `c0e91edc6fac97113cbdbbd5fcc09a4cd6ad265c113e87f1681f8a7a1c617265`.
Неверный хеш предшествующего снимка отклонён до изменений. Прежний updater
journal возвращён с сохранением fencing epoch и счётчика новых переходов.
На действующей worker DB освобождена только lease исходной попытки.
Startup guard перенесён в `worker-update-guard.rollback-<update-id>.json`
после readback. Обычный запуск прежнего EXE PID 11560 выполнил новую
задачу `f5a7e111-dd75-4df1-b56a-06fa7c8da225` с ожидаемым выводом.
Одна прежняя задача и три строки её вывода совпали побайтно.
Тестовый процесс завершён. Квитанция в
`.winbridge/rollback-finish-native-203-20261204/result.json`.
Это приёмка нативного закрытия и запуска для validation fixture schema3.
После ревью добавлен отказ, если снимок idle journal не содержит актуальные
строки других обновлений и переходов. Три целевых Rust теста и Windows
target check прошли после правки. Предыдущая нативная квитанция относится
к сборке `252941c3`.
Путь для установки с policy schema4 требует подготовленного комплекта
по операторскому контракту launcher. В `main` (`ed76e253`) recovery ZIP
приведён к формату нативного `verify-archive`. На Debian и Windows прошли
15 проверок ротации. Нативная проверка ZIP с готовым UI прошла через
launcher `60b18afa-7cd5-45fd-9dd9-2fc2c61f7866`; квитанция в
`.winbridge/rollback-source-format-203-20261204/result.json`.
Ротация рабочей установки завершилась в задаче
`025ede81-436b-476d-8deb-50ef1f24184f`. Установленный апдейтер проверил
`source.zip` комплекта `recovery-20261205T024543147719Z`. Семь закреплённых
архивов сохранены. Разбор квитанции в
`.winbridge/rollback-source-format-203-20261204/maintenance-verified-result.json`.
Windows updater-dev на `252941c3` прошёл 24 команды в задаче
`87b4727d-7a8e-4f60-8964-55adc7ee81a6`. Хеши updater и worker helper из
отчёта совпали с использованными при откате EXE. Отчёт Windows на shared
`WinBridge/updater-dev/20261205-023010-3bf16951/result/report.json`, локальный
лог в `.winbridge/rollback-finish-build-203-lUbUgp7A/runner.log`.

В validation-ветке команда `journal prepare-rollback-checkpoint KEY ZIP SHA256 NEW_DIRECTORY`
готовит комплект для одной новой попытки schema4. Она удерживает текущий
updater owner lock, проверяет установленный набор и архив прежних исходников,
сохраняет `source.zip` и согласованный `updates.sqlite`, затем публикует
`snapshot.json` с ключом запроса, scope и хешами. Launcher
`eda0c2f2-2a71-4f1e-a40b-13f8cb9f2b5c` проверил подготовку на работающем
Standard `26db774d`. Неверный ZIP SHA отклонён до записи, повторный запуск
сохранил исходные байты комплекта. Updater journal schema27, sequence 158 и
epoch 24 совпали до и после. Generation рабочего worker осталась
`dfc94381-f8b8-4eaf-90ee-a1aea6318a74`. Квитанция в
`.winbridge/rollback-standard-checkpoint-native-203-20261204/result.json`.
Windows updater-dev на `af2f043e` прошёл 24 команды в задаче
`c7516b77-4a9c-4e16-ab1a-b492659b5ee7`. SHA-256 EXE совпал с квитанцией
подготовки. Отчёт в
`.winbridge/rollback-source-format-203-20261204/checkpoint-verified-report.json`.

Для следующего прогона добавлен `--standard-rollback-fixture` поверх
`--rollback-fixture`. Он готовит комплект до допуска обновления на отдельном
schema4 стенде. Экспериментальный worker вызывает общий возврат файлов и
закрытие попытки командой `rollback-interrupted-standard`. До переноса файлов
сверяются ключ исходного запроса, recovery комплект, неизменённая история
и исходный worker execution domain. На `08cd600a` принят full прогон
`2458d862-2a69-449f-9f7c-9b33644d8820`, run `20261205-030018-8bb5a3ef`.
Он использует отдельный runtime в `shutdown-main-cases`. Наблюдать ту же
задачу. Исходные pins в `.winbridge/workflow-validation/20261205-030018-8bb5a3ef/`.
Launcher запускает следующий шаг только после подтверждения исходного fault,
отказа обычного запуска и закрытия owned Job.
Первый прогон schema4 завершился до допуска обновления. На чистом стенде
`UpdateJournal::open` создал базу без `owner.lock`, поэтому подготовка не смогла
открыть блокировку. Подготовка теперь использует штатное создание и захват
owner lock (`462bdc92`). Повторный full на новом стенде принят как задача
`5325a051-f398-44f8-bc9c-9a079b085eae`, run `20261205-031114-7e9c8995`.
Локальный лог в `.winbridge/rollback-schema4-fresh-lock-203-20261204/runner.log`.
Повторный прогон подготовил комплект на свежей установке и запустил тестовый
worker. Процесс завершился до инъекции сбоя. Standard при холодном старте
закрыл самообновление из внешнего Windows Job, а тестовый адаптер затем
попытался повторно привязать уже настроенный update control и получил
`Update control is already configured; no rebind`. Нативный
stderr сохранён в `WinBridge/workflow-validation/20261205-031114-7e9c8995/None-ReplacementHoldBeforeReceipt-stderr.log`.
В `08c43b2e` драйвер стенда использует существующую регистрацию Standard
после сверки пути, хеша апдейтера и текущего worker binding. Тестовый запуск
остаётся под собственным Job стенда. Обычный операторский Start требует
независимого TEST worker через launcher. Принят повтор с `08c43b2e`, задача
`e45bd804-a69e-4f71-8282-cc6aa39a1246`, run `20261205-032232-e6d5272b`.
Локальные логи ожидаемой проверки в `.winbridge/rollback-standard-registration-203-20261204/`.
Прогон `08c43b2e` прошёл существующую регистрацию и подготовил новые
исходники. Компилятор отклонил одновременные `-CompilerCacheDirectory` и
`-ValidationCacheDirectory`. Квитанция диагностики через launcher
`c753eb43-54a7-49ac-a75b-257e87b2ecaf`. В `d59ce794` Standard использует
штатный PowerShell и отдельный Standard cache для старого набора и кандидата.
Принят full `e14e9431-286e-4277-ab3d-e851e1135062`, run
`20261205-033304-78a783d5`. Full завершился с exit 0, все 21 файл из ready
manifest сверены. Launcher `2ecad289-7efa-474e-bc36-186804ac7e8c` выполнил
откат исходной попытки `6b7b1f99-048a-4b8d-a5c6-08c774e72a52` обычным
worker EXE из `shutdown-old-set` (SHA-256
`ac0c8954a60496a6b58f6355ecc768afc74818b3556b3eb421b1b2c4a883c8fa`).
Подтверждены отказ по неверному снимку, возврат пяти файлов, сохранение одной
задачи и трёх записей её вывода, обычный запуск и новая успешная задача
`114bbd5e-333c-4ef4-bea7-8fe2b7f54047`. Квитанция в
`.winbridge/rollback-standard-cache-203-20261204/result.json`.
Локальный лог `.winbridge/rollback-standard-cache-203-20261204/runner.log`.

В этой ветке `scripts/update-installed.py prepare --rollback-archive ZIP`
передаёт оператору ZIP прежних исходников из `shared/WinBridge`. Prepare
связывает комплект с ключом запроса и сохраняет его в каталоге операции.
Start сверяет receipt и текущий updater journal перед выдачей запроса.
PowerShell-проверка через launcher `05f61bd3-eb95-4b3d-9d40-f38a75baa4c9`
прочитала реальный Standard checkpoint и отклонила чужой ZIP SHA. Формат
оператора прошёл 16 локальных сценариев. Полный операторский Start с этим
параметром требует сборку с `prepare-rollback-checkpoint` и отдельную приёмку.
Операторский `rollback` передаёт связанный запрос через launcher, пока
целевой worker недоступен. Повтор команды и `resume` наблюдают ту же
операцию. В новой сессии launcher используется `inspect-package` с тем же
operation ID. 18 локальных сценариев оператора прошли. Нативная проверка
PowerShell через launcher `7d628902-24a0-43e0-b178-e45354629a9f` отклонила
чужой хеш запроса до создания rollback intent. Рабочий маршрут остаётся в
ветке до полной проверки обычного Start и запуска восстановленного worker.
Обычная подготовка обновления TEST .203 до `d59ce794` принята отдельно как
`e85bfe41-15e4-45fb-a5de-92681e440de8`. Операторский state в
`.winbridge/installed-updates/bc3d2842-af81-474e-b8d3-8282d4cdcb41/state.json`.
Подготовлен ключ `standard-8462ba25-97f8-49ad-9936-d95818ead0ba` для
generation `0ed0a08f-5b4a-48f2-928c-c719d1dd6684`. Start ещё не выдан.
После загрузки Debian 5 декабря в 04:15 контроллеры подняты прежним EXE.
PID 3900 слушает 1143, PID 3902 слушает 1144. Оба Windows worker offline.
Последняя подтверждённая сессия launcher `.203` не ответила на диагностику
`856915e6-310c-4b5d-aeb5-55759188450f`. Логи контроллеров и исходный запрос в
`.winbridge/controllers-restart-203-20261205-JevbXuYr/`. Для продолжения
проверить подключение, исходный TEST generation и живой launcher. Затем
выполнить запланированный Start и очередную ротацию архивов через worker.

5 декабря рабочий Windows worker PID 10812 переподключился к 1143 с прежней
инкарнацией. Задача `4915cb06-9420-40a5-833b-610466cbdb79` запустила клиент
launcher .203 для PID 14376. Новый клиент PID 15280 опубликовал сессию
`912e7f2a-f012-4ab3-979b-d51c1c526b10`. Старый bootstrap завершился с exit 1
из-за прежнего PID в собственной проверке готовности. Фактическую новую сессию
подтвердили ответы на пакеты launcher.

Launcher `c0cdbb0c-0349-4ca6-a9e4-c8f823f5c73d` подтвердил перезагрузку
Windows после исходного run 8, отсутствие процессов TEST и незавершённой
работы. Копия квитанции run 8 сохранена, TEST worker PID 13124 запущен
обычным `serve` в отдельном пакете. Подключение вернуло прежнюю инкарнацию
`2809aa5d-2548-4dad-85a2-86203515baa7`. Запрос, подготовленный до перезагрузки,
остался в `prepared`.

Обычный Standard Start на TEST обновил `6f1d31aa → d59ce794` в попытке
`5b26a40b-a1f0-47ee-87f9-934416fec40c`. После commit проверены keeper,
прежняя инкарнация и новый worker generation `39397c76-8459-42fb-b492-fdd30cdc4f55`
на 1144. Три прежние задачи и девять записей вывода совпали. Операторский state
в `.winbridge/installed-updates/e46588ed-8f33-4dda-b7b8-1070b16efea9/state.json`.
Для прогона отката Prepare с действующим keeper создал связанный комплект
на sequence 36. Операторский state в
`.winbridge/installed-updates/c58499f6-2a49-4273-8d55-05e6c141e3c1/state.json`.
Launcher наблюдает замену по точному ключу в операции
`dff83de8-970f-46fb-a44d-62715ab96b7c`. Логи в
`.winbridge/launcher-reconnect-203-20261205-AleLC6jp/`.
Оператор выдал Start один раз. Исходный update ID
`f659d019-e0be-4b9c-9c8e-c251b34898b0`, стадия `building` подтверждена
после истечения короткого ожидания CLI. Наблюдать тот же ID. Ротация после
первого TEST обновления завершилась в `673608fa-7b7f-4174-b602-a36b5065474a`.
Рабочий апдейтер повторно проверил `source.zip`, семь закреплённых архивов
сохранены.

Штатный прогон отката TEST .203 завершён. Launcher в
`dff83de8-970f-46fb-a44d-62715ab96b7c` подтвердил перенос первого EXE без
receipt (replacement revision 3), завершил исходный supervisor PID 10584 и
проверил отсутствие admission новой активации. Затем оператор `rollback`
через `4ae3d55f-5ac6-4718-a6cc-a1e5e051e2d3` вернул `d59ce794` и запустил
его worker PID 14464. На 1144 подтверждены generation
`8edc23b6-72d0-4a4a-9780-5b3178ef4d6b` и прежняя инкарнация журнала.
Три задачи и девять записей вывода совпали. Контрольная задача
`7c787624-71b5-4b35-b369-82cdcf91187d` завершилась с exit 0.
Прерванная попытка осталась в архивном updater journal с SHA-256
`2300c31de019d693b6bf2517194f1a0f8f8037dcc69e790e53e1124f0b2d49c5`.
Квитанции `fault-result.json`, `rollback-verified.json` и конечный вывод
контрольной задачи в `.winbridge/launcher-reconnect-203-20261205-AleLC6jp/`.
`resume` вернул ту же квитанцию и тот же operation ID. Ротация после
отката прошла в `2b9f628a-f118-4368-ade4-f4a1301bb62f` с повторной проверкой
recovery ZIP. Ревью выявило отсутствие SQLite backup feature при сборке
одного Windows updater. Зависимость исправлена, отдельный Windows target
check прошёл.

Канал управления .203 запущен из Debian через service package
`285baf16-fa13-4c2c-8a79-88dc0a58f936`. Клиент PID 13168, сессия
`6c9771ff-454a-4406-9e06-8257db12929a`, inbox
`WinBridge/launcher-control-203`. Через inbox проверен выход bootstrap с
кодом 0 и исполнен отдельный пакет `9d3f6985-e000-4c9d-bcba-da3df986f784`.
Он подтвердил свободные блокировки, отсутствие активного updater root и ноль
accepted operations, logical owners и update leases в worker journal schema19.
Ответ `b75e69d8-37f1-40ef-85d1-02defb68f3d5.json` в `responses` этого inbox.
Первый bootstrap `8e212de0-8f22-484d-805a-24bbee6840ac` завершился до
создания клиента из-за нескольких Python в PATH. Успешный пакет закрепил
`C:\Python311\python.exe`. Ревью и 14 тестов проверили разделение слотов,
отклонение пакета чужого слота и наблюдение без повторной отправки.

Windows full для `6f1d31aa` прошёл через 1143 в задаче
`163f2ecc-6135-4a31-9c2a-24ffdde8d2f8`. Подтверждены 42 команды и четыре EXE.
SHA-256 отчёта `1fb51164a9b39f644fcf1b6e18651176ae7d27c134863c8c5829df4f493c472a`.
Изолированный worktree ветки `test/desktop-reservation-ack-203`
`.winbridge/reservation-ack-203`, квитанция принятия
`.winbridge/updater-dev/20261204-001435-77b6ed39/accepted-run-info.json` внутри
worktree. Она использует чистый архив с built UI и сохранением копий EXE.
Перед подготовкой свободно 24 GiB на Debian и 28 059 664 384 байта на Windows K:.
Отчёт full измерил 27 753 549 824 байта на K: перед началом сборки и
22 646 001 664 после неё.

Для IPC-only GUI gate в worktree подключён флаг `--lose-reservation-ack`
к Windows harness и исходной квитанции наблюдения в коммите `72e23442`.
Задача `45f4430d-c0a3-4fd1-bd90-f7a938c25641` прошла с тем же архивом.
Квитанция `.winbridge/desktop-native/20261204-003652-8a829867/accepted-run-info.json`
внутри worktree. В отчёте проверены дважды 43 файла, SHA-256
`1e764d70cb083efa8a0146227df2419e44b203c685cd141d295d665c9bb4c149`.
Один Reserve (1266 мс), один Observe (365 мс), исходное окно не продлено,
Saved outbox rev2. Подтверждены штатный Exit, восстановление форм и завершение
всего owned GUI Job. Этот этап использовал локальный IPC и validation binaries.
Последовавший сетевой Standard на обычных EXE описан выше.

### Комплект восстановления Standard на .203

`ed76e253` привёл `source.zip` к формату нативного `verify-archive`. После
15 проверок ротации на Debian и Windows рабочий worker выполнил обслуживание
архивов в задаче `025ede81-436b-476d-8deb-50ef1f24184f`. Установленный
апдейтер проверил ZIP комплекта `recovery-20261205T024543147719Z`, семь
закреплённых архивов сохранены. Квитанция в
`.winbridge/rollback-source-format-203-20261204/maintenance-verified-result.json`.
Подготовка связанного снимка updater journal подтверждена в отдельной
validation-ветке `test/interrupted-runtime-files-203`. Полный откат schema4 затем принят в main после Standard проверки через
оператора и launcher 5 декабря, описанной выше.

## Сохранённый checkpoint .204 от 29 ноября 2026

Итог .204 сверён около 18:00 UTC после завершения последнего прогона.
Ниже зафиксировано состояние на ту дату. PID, наличие launcher и подключение .204
нужно сверять заново. Идентификаторы .204 не подходят для слота .203.
[Подробно: сделано, измерения, оставшаяся работа и отложенное](validation/updater-progress-204-2026-11-29.md).
Инструкции агента, архитектура и действующие руководства сверены с кодом:
[аудит документации](validation/documentation-audit-204-2026-11-29.md).
Runtime readiness от этого не меняется.
[Прежние промежуточные записи](history/updater/checkpoint-204-before-reconciliation-2026-11-29.md)
сохранены отдельно; их пометки «выполняется» исторические.

## Исторический TEST .204 от 29 ноября

Normal/full headless переход **5a→26**, root
**377ba214-4c31-428a-832e-8c75a409187b**, key
**reservation-install-4a09cf08-2acf-4bda-b474-272e26751ace**:
historical/committed, error=null, root rev17, activeUpdateId=null.
Все5 прежних полных task records/events/output совпали. Новая fixture после этого
перехода ещё не запускалась. **Save/Exit и ACK-loss этот прогон не исполнял.**

| Текущий TEST runtime | Подтверждённое значение |
| --- | --- |
| Каталог / связь | K:\_proj-26\winbridge\runtime-test-204; .204:1144 connected |
| Source | 26db774da2692155bed741265c8af7375d5390a9, clean |
| Generation | 5af48036-1a58-4e87-bc81-7937662eb9a6 |
| Process | PID5576, birth134404322326439729 |
| Set ID | e0b08a05-16a3-4059-b077-9ca5793a19ae |
| Instance / journal | installed-update-test-204 /d9460640-3af1-428d-88c7-818fb62d221a |
| Manifest | b7f34f11a8bc3f8f8c25ded9cfbe886738050c0a893625072daf06e0fb731eef |
| Build ID | bbd449f2e360264140e2e9c6d18cece9a0afb30a0b080cc32f970306a828b526 |
| Config SHA | c00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0 |
| Очередь / lease / ошибки | running /null /maintenanceError и recovery=null |

TEST Desktop отсутствует. Worker и внешний launcher оставлены запущенными.
Launcher11748/control4396, session e137319c-20c1-4de9-bad9-1f5a9850892f.
Run23 пока tracks root22; **track successor377 ещё не выполнен**.
Его phase indeterminate/PID20872 — исходный child, не текущий worker.
Не делать stop/cold start по одному историческому PID; сначала согласовать
tracking и проверить актуальные Job/ownership/generation.

Доказательства: `.winbridge/review-204-2026-11-23/reservation-install-*`;
последний readonly native audit42ea3767-2b25-4793-96a6-c62e31516932 exited0.
От accepted root до commit16:44.684, кандидат180.071s, замена132.023s;
полная таблица22 этапов и scope измерений — в подробном отчёте.

## Историческая рабочая установка .204 от 29 ноября

Runtime `K:\_proj-26\winbridge\runtime`, source62c27d273a4e8165861b7bccb340d5b26f631950,
worker18452/birth134404276947767598, gen c5f3aa86-5e22-4385-a20b-1f278d62fae0.
Context local-development/48f843d5-a748-457f-bd7b-a4cb9da56a94.
Installation ba610a3a-a384-42cb-913e-e5aac3a7f16c; scope
2e9ea5f8c20b6a988f76968fb850bf323e390d7fd2800b10a7a2526177bf61f2.
Последние pinned configSHA df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4
и manifestf1731707a21f25f69d16149928bce69f8f806dccbd11e052cd258d77900727ac
не заменяют fresh preflight перед следующим Start.
При итоговой проверке .204:1143 connected, queue running, lease=null, errors=null.
Desktop12936 прежний. Debian controller34085 прежний.

Production35 /key standard-c105e3e6-77e2-4eba-8a87-5af18640ce09 остановился
на Reserve Desktop:45s timeout, outbox Prepared/rev0, Save не выдан, cutover не было.
Root35e2885f-1594-459d-a08d-c4836711328d штатно отменён: failed_before_cutover,
supervisor stopped, lease released. Все1084 прежние задачи/10747 output rows/
18567144 bytes совпали; текущих задач1123. Start этой попытки не повторять.
Её operator checkpoint46816b17 может хранить needs-inspection; это старое
наблюдение до подтверждения abort, не текущая активная транзакция.

Root95 уже retired offline; runtime не откатывался и task DB не подменялась.
Consistent backup обоих журналов/guard/плана:
`...\.winbridge\updater\archives\history-20261129T120754121596Z`.
Текущую task DB/вывод сохранять; старую task DB поверх них не восстанавливать.

## Исторические ветки и проверки .204 от 29 ноября

- Main содержит typed agent/MCP update entry, Store admission fix,
  узкий retire-unstarted и on-demand Store timing. Рабочий runtime62 их ещё не получил.
- fix/desktop-reservation-recovery-204, **26db774d**: Observe исходной reservation
  после unknown Reserve, затем первый Save, без replay и продления окна.
  23 portable Desktop tests/MSVC Clippy passed; normal binaries установлены в TEST.
  В main код ещё не слит, native Save/Exit не проверен.
- test/desktop-reservation-ack-204, **6f1d31aa**: validation-only потеря ACK,
  проверка одного Reserve→Observe и согласованной квитанции.10 verifier tests,
  fmt/MSVC Clippy с update-validation passed. Full component/native GUI gate
  для этой ветки ещё не выполнялись; в main не слита.
- experiment/quiet-desktop-exit-204,2aaa2203: UIA save-and-quit эксперимент;
  не запускался, не принят в main.

## Исторический порядок работы .204 от 29 ноября

1. Согласовать track-successor377 с launcher run23; проверить новую fixture.
2. Выполнить обязательный full component и native GUI ACK-loss gate, проверить
   original outbox/публикацию; затем обычный TEST save_and_exit из26 на normal
   binaries с сохранением форм/истории и новой задачей. После этапов делать ревью.
3. Установить причину медленного Reserve, если она воспроизведётся. Не считать
   один успешный headless прогон или компиляцию доказательством исправления Save.
4. Принять проверенные изменения, подготовить первую production поставку с
   graceful Save/Exit через launcher: новый target не меняет исходный driver62
   до cutover. Сохранять актуальные данные и возможность проверенного отката.
5. После успешной production поставки обновить Debian controller и проверить
   production MCP. Frozen source1166277e уже проверен в TEST; старый activation
   script привязан к failed operator35 и target5a, его сейчас не запускать.
6. Закрыть оставшиеся release/Main33/fault gates отдельно в full режиме.

Отложены дальнейшая оптимизация scans/кэшей, удобная выдача Store timing,
универсальное recovery/downgrade и A0–A9. Они не должны задерживать рабочий
Save/Exit; обязательные ownership/data/release gates сохраняются.
