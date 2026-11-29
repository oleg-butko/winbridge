# Апдейтер: итог работы .204 на 29 ноября 2026

Состояние повторно проверено после завершения последнего прогона, около18:00 UTC.
**TEST обновлён и работает. Рабочая установка остаётся на прежней версии.
Save/Exit и восстановление потерянного ACK на новой версии ещё не проверены.**
Новых обновлений, GUI-прогонов, остановок или подмен файлов при этой итоговой
сверке не выполнялось: использованы readonly наблюдения и сравнение истории.

## Что сделано за последнее время

| Направление | Реальный результат | Где зафиксировано |
| --- | --- | --- |
| Независимый launcher control | Debian управляет пакетами через уже запущенный внешний launcher; канал не зависит от availability worker. Исправлены привязка PID/SHA/session и ложный terminal при временном timeout. | [Проверка launcher](launcher-control-discovery-204-2026-11-28.md) |
| Скорость тестов | Добавлен опциональный parallel-tests с повторным использованием собранных тестовых бинарников. Paired/serial сравнение дало31,47% экономии; штатный Windows updater-dev:792 tests/44 ignored,13:52. Это не полная установка. | [Измерения](prebuilt-test-pair-204-2026-11-28.md), [режимы](../guides/updater-development.md) |
| Вход агента в updater | Общий management dispatch и отдельный typed MCP Inspect/Start/Observe; закреплённые context/generation, наблюдение одной принятой попытки, отсутствие shell fallback. Поздние queued calls после закрытия serving отклоняются. | 1166277e, b5dcab4f, 3daea2a9; [native gate](updater-agent-entry-204-2026-11-28.md) |
| Store admission | Store закрепляется перед синхронным bootstrap admission, без ожидания worker mutex внутри updater SQL.12 Linux/13 Windows tests и MSVC Clippy; затем реальные TEST переходы. | de537b10/d5201559; [ревью](updater-bootstrap-store-204-2026-11-29.md) |
| Незапущенный root после отказа | Добавлена узкая offline-команда journal retire-unstarted для Requested/rev0, с исходным key и без восстановления task DB.6 unit+2 CLI,40 runner tests, Linux/MSVC Clippy;8 native Windows tests. | 79bfd54b/24e91576; [границы](updater-unstarted-recovery-204-2026-11-29.md) |
| Восстановление production95 | Через launcher сохранены оба SQLite согласованным backup, завершён точный старый Job, retired незапущенный root95, архивирован completed guard53; запущен прежний worker. Все1083 tasks/10737 output rows/18514380 bytes совпали. | Native130ad6cb; архив ниже |
| Диагностика Store | Добавлен on-demand stderr log waitMs/heldMs после освобождения Store; ошибка записи не меняет известный SQL outcome. | 5a4936e3/a34ea87b; [границы и замеры](updater-store-timing-204-2026-11-29.md) |
| Восстановление Desktop reservation | Реализован Observe исходной reservation после неизвестного Reserve, затем только первый Save. Исходные handles/deadline сохраняются; Reserve и выданная Save не повторяются. | Ветка fix/desktop-reservation-recovery-204,26db774d; в main ещё не слита |
| Проверка потерянного ACK | Подготовлен отдельный validation-only GUI fault: реальный broker обрабатывает Reserve, клиент отбрасывает ACK до записи reservation в driver. Verifier требует один Reserve и один Observe того же root. | Ветка test/desktop-reservation-ack-204,6f1d31aa; native ещё не запускался |

Обычный рабочий runtime не получил последние исправления Store/MCP/reservation.
Наличие их в Git и даже успешная установка в TEST не означает поставки в production.

## Чем закончились последние реальные обновления

| Переход TEST | Root | Итог и сохранность |
| --- | --- | --- |
| e102→79 | d7b089f4-30e8-43a5-bb91-4ec8e43cabf4 | Подтверждён;3 прежние полные истории совпали, новая fixture55f0b9c4 succeeded0. |
| 79→5a | 22a76ac0-67a7-4a93-b71e-5d10e97d5026 | Подтверждён; Store guard реально выполнялся в79.4 прежние истории совпали, новая fixturea475b098 succeeded0. |
| **5a→26, последний прогон** | **377ba214-4c31-428a-832e-8c75a409187b** | **historical/committed, error=null; подключён новый worker26, все5 прежних полных историй совпали. Новая fixture после этого перехода ещё не запускалась.** |

Последний переход выполнен normal/full пакетом в режиме **headless**.
Он подтверждает сборку, замену runtime, активацию, finalization и связь новой версии.
Он **не исполнял Save/Exit, восстановление reservation или тестовый ACK-loss hook**.
Состояние root принято 13:11:10.398 UTC; commit записан13:27:55.082 UTC:
**16 минут44,684 секунды от accepted root до commit**. Это не полное время caller:
сборка свежего helper до root и окончательное подтверждение идут отдельно.

Закреплённые данные последнего прогона:

- Key: `reservation-install-4a09cf08-2acf-4bda-b474-272e26751ace`.
- Source: `26db774da2692155bed741265c8af7375d5390a9`, clean.
- Manifest: `b7f34f11a8bc3f8f8c25ded9cfbe886738050c0a893625072daf06e0fb731eef`.
- ZIP: `winbridge-20261129T130746Z-26db774-ff7cedc6.zip`, SHA256
  `34ae032a8223ff51878bcdbb4456c3cfbaa5861eaeba1b90a578607fc152a15b`.
- Пакет: `K:\VMs\shared\WinBridge\updater-dev\desktop-reservation-full-sources-204`;
  копия доставлена в настроенный sourcePackagesDirectory TEST.
- UI не менялся; переиспользованы ровно4 файла из проверенного5a ZIP.
- До сборки: Windows18135560192 bytes, Debian10292785152 bytes; при итоговой
  диагностике Windows17607467008 bytes, около16,4 GiB.

## На что ушло время последнего прогона

Ниже фактические confirmed stages исходного coordinator из supervisor stderr.
Это длительности этапов, а не benchmark всех тестов или только Cargo.

| Этап | Секунды |
| --- | ---: |
| runtime-baseline | 7.383 |
| runtime-preimages | 18.497 |
| preparing-source | 37.611 |
| building-candidate | 180.071 |
| verifying-artifacts | 18.005 |
| checking-candidate-health | 54.350 |
| checking-production-support | 52.920 |
| production-drain | 104.576 |
| stopping-old-worker | 38.386 |
| final-state-backup | 18.604 |
| preparing-runtime-files | 27.475 |
| replacing-runtime-files | 132.023 |
| preparing-activation | 10.971 |
| binding-activation-files | 23.951 |
| starting-worker | 21.424 |
| handing-off-state | 15.842 |
| activating-journal-writer | 21.459 |
| starting-local-service | 57.397 |
| connecting-controller | 41.527 |
| entering-resident-lifetime | 64.098 |
| confirming-resident-connection | 20.653 |
| finalizing-update | 19.019 |

Сумма этих этапов986,242s; разница с accepted→commit включает orchestration и
наблюдения. Сборка кандидата180,071s, замена файлов132,023s, drain104,576s.
Активация распределена по нескольким этапам; один «запуск worker» её не описывает.
В предыдущем production35 сборка была47,595s: один прогон не доказывает
универсальное ускорение или регрессию. Его [отдельная таблица](updater-store-timing-204-2026-11-29.md)
позволяет сравнить подготовку исходников и проверки.

## Рабочая установка и отказ production35

Рабочий worker: source62c27d273a4e8165861b7bccb340d5b26f631950,
generation c5f3aa86-5e22-4385-a20b-1f278d62fae0, последняя подтверждённая
process identity PID18452/birth134404276947767598. Controller на1143 прежний,
PID34085. При итоговой сверке: connected, queue running, lease=null,
maintenanceError/journalRecoveryRequired=null. Desktop PID12936 остаётся прежним.
PID здесь — историческая квитанция, не самостоятельное разрешение на stop/replace.

Production35 (`35e2885f-1594-459d-a08d-c4836711328d`, key
`standard-c105e3e6-77e2-4eba-8a87-5af18640ce09`) остановился **до cutover**.
Source/build/artifact/health/support прошли. При резервировании канала Desktop
истёк45s IPC budget; outbox остался Prepared/rev0, Save не был выдан.
Причина долгого Reserve пока не доказана. Invalid-frame probe закрылся за118ms,
что подтверждает только доступность listener после сбоя.

Штатный abort отправлен один раз через launcher6866409f. Отдельный native proof
362a1dbe подтвердил failed_before_cutover, supervisor stopped, lease=null,
queue running/connected и неизменность всех1084 прежних tasks/10747 output rows/
18567144 bytes. Текущих tasks после operator/observer-запросов1123.
Откат runtime не требовался; task DB из старой копии не восстанавливалась.
Operator checkpoint `46816b17-2dd6-4a63-9f18-b02f3db6c92a/state.json` может
содержать сохранённый needs-inspection; terminal/settlement установлены последующим
readonly journal и native proof. Не повторять его Start.

Архив согласованных данных восстановления root95:
`K:\_proj-26\winbridge\.winbridge\updater\archives\history-20261129T120754121596Z`.
Содержит consistent snapshots обоих журналов, прежний guard и план.
Это не разрешение восстанавливать старую task DB поверх актуальных задач/вывода.

## Что находится в отдельных ветках

`fix/desktop-reservation-recovery-204` /26db774d:

- Исходный driver после неизвестного Reserve один раз наблюдает ту же reservation;
  только matching Bound позволяет первый Save. После Save issue recovery не
  повторяет Save, даже при неизвестном SQL COMMIT.
- Exchange ограничен оставшимся исходным120s окном; wall и monotonic deadline
  не продлеваются. Сохранены config/process/file pins и outbox checks.
- 23 portable Desktop tests и Windows MSVC Clippy прошли. Установка normal
  binaries в TEST завершена; настоящий Save/Exit с этим кодом ещё не выполнен.

`test/desktop-reservation-ack-204` /6f1d31aa:

- Private fault разрешён только объявленному GUI fixture; hook отсутствует
  в обычных бинарниках и ограничен desktop-case namespace validation-сборки.
- Используется существующий GUI runner с `-LoseReservationAck`, без нового
  сервиса или RPC. Проверяется реальный Reserve, отброшенный ACK, затем Observe
  и первый Save; квитанции tied к исходным root/revision/deadline.
- Windows MSVC Clippy с update-validation, fmt check и10 data-only verifier
  tests прошли. Три новых verifier tests отвергают повтор Reserve, чужой root,
  продление окна, ошибку обмена и несогласованные квитанции.
- **Новый full component report и native GUI запуск отсутствуют.** Эти10 tests
  не доказывают исполнение GUI. Existing full component/custody/cleanup gates
  не ослаблены. В main и рабочий runtime ветка не переносилась.

`experiment/quiet-desktop-exit-204` /2aaa2203 — сохранённый UIA эксперимент
обычного save-and-quit. Не запускался; в main не переносился. Force kill Desktop
не заменяет сохранение его состояния.

## Что осталось сделать, в рекомендуемом порядке

1. Согласовать bookkeeping launcher с подтверждённым successor377: launcher
   run23 пока tracks root22. Его phase indeterminate/PID20872 относятся к исходному
   child, а не к текущему worker5576. Перед stop/reuse закреплять актуальные
   generation/Job/ownership. Затем выполнить новую fixture и проверить её вывод.
2. Для ACK-loss ветки получить требуемый **full** component gate и выполнить
   существующий IPC-only native GUI-сценарий с `-LoseReservationAck`. Проверить
   исходный режим, оригинальный outbox и опубликованные файлы дважды. Ревью по
   результату этапа; компиляция не заменяет эту проверку.
3. Выполнить обычный TEST Standard **save_and_exit из26** на normal binaries:
   фоновый/свёрнутый Desktop, звук выключен, реальные формы, Save/Exit, замена,
   подтверждение worker/keeper, сохранение истории и новая задача. Сверить
   окончательное состояние обоих журналов и отсутствие активной maintenance.
4. Если Reserve остаётся медленным, установить место задержки на реальном
   обмене. Recovery потерянного ACK само по себе не доказывает устранение причины.
   После native результата сделать ревью и только затем принять исправление в main.
5. Подготовить первую рабочую поставку исправления с учётом исходного source62:
   подготовка Save выполняется кодом **исходного** runtime. Новый target сам по
   себе не исправляет участок62 до cutover. Нужен проверенный автоматический
   graceful Save/Exit через launcher, если старый путь продолжает отказывать;
   затем обычная установка с сохранением текущих данных и возможностью отката.
   Завершённые root35/root95 не переиспользовать, неизвестную команду не повторять.
6. После успешной рабочей установки обновить Debian controller и проверить
   настоящий production MCP Inspect/Observe. Frozen controller1166277e уже
   проверен в TEST; заново собирать без изменения controller code не требуется.
   Старый activate-production-final-controller.py привязан к неудачному operator35
   и target5a; перед новым rollout переподготовить привязки, не запускать его сейчас.
7. Выполнить оставшиеся release/fault/Main33 gates в предусмотренном **full**
   режиме. Ни updater-dev, ни текущий headless переход не закрывают весь fault gate.

## Что отложено до рабочего результата

- Оптимизация всех файловых scans, подготовки исходников и мелких повторных
  проверок; дальнейшие CPU/cache эксперименты. Сначала надёжный Save/Exit и
  подтверждённая рабочая поставка; ownership и data checks сохраняются.
- Удобное долговременное получение Store timing. Лог добавлен в stderr, но
  в прочитанном supervisor stderr root22 событий Store timing не найдено;
  извлечение live resident capture пока не подтверждено. Не объявлять эти
  измерения уже полученными или считать отсутствие строки отсутствием admission.
- Универсальный recovery framework/process observer, произвольный downgrade
  схем и общий архитектурный переход A0–A9. Для текущего результата достаточно
  существующих согласованных backup/rollback и узких проверенных переходов.
- Необязательные рефакторинги вне обнаруженных критичных ошибок.

Обязательные native Save/Exit и release gates перечислены выше как незавершённая
работа, а не отложенная косметика. Принятые defaults: updater-dev, звук выключен,
Desktop --background; full выбирается для обязательных интеграционных сценариев.

## Где лежат доказательства

Локальный namespace: `.winbridge/review-204-2026-11-23/`.
Последняя попытка: reservation-install-start-args/start-reply/watch.log/
last-observation.json; все пять полных историй в
reservation-install-history-before.json и reservation-install-history-after.json.
Новая задача после377 не отправлялась.

Повторный actual Info: reservation-install-final-info.json. Независимый native
readonly audit42ea3767-2b25-4793-96a6-c62e31516932: journal committed/rev17,
activeUpdateId=null, current process/build/config/set ID и времена всех этапов.
Shared пакет `WinBridge/reservation-install-final-audit-204-20261129`.
Локальная квитанция — reservation-install-final-audit-observe-204-20261129/response.json;
stdout малый и полностью получен, exit0. Production actual Info —
production-current-info-20261129-late.json.

MSVC проверки: desktop-reservation-windows-clippy.log и
reservation-ack-windows-final-clippy.log;23 portable tests —
desktop-reservation-portable-tests.log.10 verifier tests повторно прошли при
фиксации checkpoint. Runtime/config/SQLite/output/logs в Git не добавлялись.

Прежние промежуточные записи сохранены в
[историческом архиве](../history/updater/checkpoint-204-before-reconciliation-2026-11-29.md).
