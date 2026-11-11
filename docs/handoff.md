# WinBridge: текущая точка продолжения

Дата: 2026-11-10, .203. Полная цель — автоматическое обновление worker/desktop
на постоянных путях с понятными уведомлениями, проверками, восстановлением и
ручными действиями только после ошибки. Она **не завершена**, public install off.
[Полный план U0–U4](plans/worker-self-update/README.md),
[архитектурные требования](architecture.md), [UX](ux.md).

## Рабочие деревья и граница SQL

| Назначение | Ветка / каталог | Состояние |
| --- | --- | --- |
| Main26 | main, /home/user1/winbridge | источник runtime SQL26; экспериментальные изменения пока отдельны |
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
| Новый helper f137467, admitted owner7: V1 admitted → V2 abort до SQL | task 554c600d / run 20261111-004257-b61505b2: exit 0, schema26/owner7, 197 files twice, 35+25 mutations, 4 Jobs retired |

[Доказательство5→7](plans/worker-self-update/original-parent5-verified-203-2026-11-10.md),
[доказательство7→8 и точные pins](plans/worker-self-update/original-admitted-verified-203-2026-11-10.md).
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

[Подробный source review и поэтапные проверки](plans/worker-self-update/pre-sql-cleanup-203-2026-11-10.md).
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

[Точные inputs, SHA и пути проверки](plans/worker-self-update/pre-sql-native-preparation-203-2026-11-10.md).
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

1. Opening regression f137467 запущен. Task
   `d225d884-4377-44a5-867f-09d70a47f2b2`, run
   `20261111-043951-446115f4`. Main log
   `.winbridge/review-2026-11-09/pre-sql-opening-native-203.log`, exact argv
   `pre-sql-opening-command-203.json`. Наблюдать тот же Task ID до
   terminal/audit/retirement. Ожидаются SQL26/owner7, прежние два root,
   V1 no-SQL и V2 opening/claim. Новый pre-SQL путь уже проверен отдельно.
2. Для lost Attest/expiry собрать helper из `7d5df66`.
3. Проверить lost ACK, expiry, partial endpoints, late entry-pin и sibling/config
   faults. Далее initial pre-attestation retention, SQL-attempted no-owner-write,
   committed V2 abort/Handoff, succession, providers и полный U2–U4 с уведомлениями.

## Параллельный этап U3

`feat/updater-desktop-background-203` в `/home/user1/winbridge-desktop-background-203`,
коммит `72ad147`. `--background` создаёт скрытое окно без фокуса. Pending
предупреждения до запуска видны в трее, новые следуют настройкам уведомлений.
Повторный фоновый запуск сохраняет видимость существующего окна. На Debian
прошли Cargo check, Clippy и отдельный тест аргументов.

Windows проверка холодного запуска с новым pending warning и повторного
запуска скрытого desktop подготовлена в companion gate. Код пока в отдельной
ветке. После текущих pre-SQL прогонов использовать точный argv из
`.winbridge/review-2026-11-09/desktop-background-command-203.json`, из checkout
этой ветки. Source ZIP
`WinBridge/sources/desktop-background-203/winbridge-20261111T001902Z-72ad147-cb9e719e.zip`.
SHA256 ZIP `b96484c0307d06099c8cb588e54b8f0c4a3ce0187e8d68982054b0c085db2b64`,
manifest `bd3a3ce55dcf5a3ee3eba92dd7c845ac8788c4dea1a01bcdc360940311b903e4`.
Перед тестом сообщить о двух интерактивных тестовых фазах и фоне без окна.
После него проверить отчёт и выход тестовых процессов. Коммит `6d642d6` в той же ветке добавляет
`winbridge-update.exe journal desktop-status UPDATE_ID`. JSON v1 доступен
при недоступном worker. Чтение одного SQLite снимка проверяет scope, отделяет
`committed` от `worker_confirmed` и сохраняет отдельную finalization revision.
Пройдены 16 journal integration tests, тест pending/unknown/confirmed и MSVC
Clippy. Пины Windows desktop проверки выше по-прежнему относятся к `72ad147`.
`a1041d2` добавляет `journal publish-desktop-status`. Последняя запись
журнала атомарно публикуется в `runtime/update-state/desktop-status.json`.
Desktop показывает её в панели «Tray и уведомления» и в подсказке трея,
включая случай недоступного worker. Проверки 17 journal tests, CLI, MSVC
Clippy, Linux desktop Clippy, TS contracts и сборка UI прошли. Новое поведение
пока не проверено в Windows. Подготовить отдельный чистый экспорт и offline
desktop gate. Подключить публикацию supervisor вне Active deadline, затем
уведомление открытого desktop, сохранение форм и подтверждённый выход.
Файл `docs/plans/worker-self-update/desktop-background-203-2026-11-10.md`
в U3 ветке описывает проверки и следующие шаги.

## Внешнее состояние и правила продолжения

- Controller .203 PID13783:192.168.44.203:1143, immutable binary
  .winbridge/controller-runtime-updates/20261028T071841Z-203/winbridge-controller-0.2.0,
  config .winbridge/controller-snapshot.local.json. Socket
  .winbridge/controller-session/controller-local-development.sock.
- Installed worker PID15084/source48c834c/version0.2.0/generation47d2d8e3 unchanged,
  последний info healthy/idle0/errors null. Работать с actual info, не памятью о PID.
- Aux1144 PID74562 и runner74560 обслуживают opening regression.
  `runtime-test-204` занят текущим прогоном. Windows worker оставить,
  desktop не нужен. Перед новым запуском подтвердить освобождение;
  config/state/instance/report всегда новые.
- Fresh preflight перед opening подтвердил 14546771968 bytes Windows free, Debian 43 GiB. Перед новой тяжёлой сборкой
  измерить оба диска снова; меньше6GiB — остановить новые builds. Не удалять
  Windows validation dirs; CARGO_INCREMENTAL=0/один Cargo/shared target на Debian.
- Actual goal/worker неожиданно нездоров — остановить зависящие Windows действия.
  Обычные test-script fixes/recommended reruns разрешены без нового подтверждения.
  Unknown task/Job не повторять: наблюдать SAME handle до известного retirement.
- Main .winbridge/review-2026-11-09 содержит логи, exact argv и проверки; runtime/
  secrets/базы/вывод не коммитить. Есть final admitted report в shared
  WinBridge/workflow-validation/20261110-182414-6cb2d99f.

## История

[Архив прежнего main handoff](history/updater/handoff-main203-through-2026-11-10.md)
сохраняет прежние этапы и ошибки. Его ACTIVE/PID записи исторические; не читать их
как текущие разрешения или как повод повторять Windows действия. Таблица выше и
actual процессы/IPC имеют приоритет.
