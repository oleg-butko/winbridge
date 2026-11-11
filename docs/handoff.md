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
| Новый SDK25 pre-SQL gate | feat/original-session-pre-sql-203, /home/user1/winbridge-presql-sdk25-203 | 8b07ddc в текущем прогоне. d4342c6 публикует маркеры целиком. ef64661 удерживает наблюдение при обрыве IPC |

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

[Доказательство5→7](plans/worker-self-update/original-parent5-verified-203-2026-11-10.md),
[доказательство7→8 и точные pins](plans/worker-self-update/original-admitted-verified-203-2026-11-10.md).
Оба использовали immutable release helper26 f81/SHAacd45952… . Это не проверка
нового pre-SQL helper. Завершённые task не повторять при ошибке локального reader.

## Новый pre-SQL источник: готовность и ограничения

[Подробный source review и поэтапные проверки](plans/worker-self-update/pre-sql-cleanup-203-2026-11-10.md).
Реализованы отдельные строгие DTO, producer/client FSM с первым nonce/result,
early actual receiver, zero-SQL guard, opaque actual-worker grant, readonly own
journal confirmation без active lease и keeper observer после child exit/lost ACK.
Общие physical/Active checks выделены независимо от cleanup families. Исправлена
потеря attested creator при поздней entry-pin ошибке.15 worker bridge +10 updater
models и Windows-target Clippy passed. **Native pre-SQL путь ещё не доказан.**

Новый stateless --pre-sql-cleanup-support/query3 имеет отдельные DTO/marker/inspect,
связан с pinned image/descriptor/actual probe process. Старые query1/query2 и
fixture-scope неизменны. Normal updater всегда возвращает unsupported(None),
explicit validation fixture —Some(2). Положительный ответ требует validation и
schema>=26; SDK20/25 может честно вернуть None. Наличие query/marker не authority.
Проверены12 models,11 actual Linux CLI/fixture checks, затем final2 compatibility
checks, MSVC updater/worker Clippy, generated TS/schema. Windows discovery нового
image прошёл. Первый сквозной pre-SQL тест выполняется.

## Текущий Windows прогон и продолжение

[Точные inputs, SHA и пути проверки](plans/worker-self-update/pre-sql-native-preparation-203-2026-11-10.md).
SDK25 consumer/driver/parent и PS/Python runner/reader проверены на Debian и
MSVC Clippy. 81 защищённый файл SDK25 сохранился. Прежние native отчёты прошли
повторный аудит. Windows собрала helper f137467 и подтвердила query3/contract2,
а затем разобрала оба новых PS selectors из pinned A. Сценарий owner5 запущен.
После начала прогона сохранены два исправления для следующих пакетов.
`d4342c6` устраняет гонку между созданием маркера и записью его содержимого.
`7d5df66` удерживает исходный запрос Attest, физические дескрипторы и первый
ответ keeper. Истёкший startup допускает наблюдение и отмену по прежнему scope.
Прошли 48 Linux reentry checks и MSVC Clippy. Windows исполнение этих двух
исправлений предстоит подтвердить на новых образах.

1. Наблюдать тот же task `d1f2c778-b7d0-4dc5-87d7-5aa23c2d5d19`, run
   `20261110-234845-05e91198`. Нужны actual normal exit и финальный SQL25/owner5,
   отчёт по четырём Jobs, archive и независимый аудит. В V2 авторизация не
   выдаётся. Отсутствие Ready само по себе ничего не подтверждает.
2. После освобождения слота выполнить admitted pre-SQL. Свежие A и C
   подготовлены. Использовать owner7 argv и preflight из записи с точными pins.
   Для lost Attest/expiry позже потребуется отдельный helper.
   Должны остаться SQL26/owner7, старые roots и один V1 failed root. Затем
   выполнить прежний opening regression с helper f137467.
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
Дальше подключить доставку результата, уведомление открытого desktop,
сохранение форм и подтверждённый выход перед заменой EXE.

## Внешнее состояние и правила продолжения

- Controller .203 PID13783:192.168.44.203:1143, immutable binary
  .winbridge/controller-runtime-updates/20261028T071841Z-203/winbridge-controller-0.2.0,
  config .winbridge/controller-snapshot.local.json. Socket
  .winbridge/controller-session/controller-local-development.sock.
- Installed worker PID15084/source48c834c/version0.2.0/generation47d2d8e3 unchanged,
  последний info healthy/idle0/errors null. Работать с actual info, не памятью о PID.
- Aux1144 PID61206 и runner61205 обслуживают task owner5. Windows worker
  оставить, desktop не нужен. `runtime-test-204` занят прогоном. Перед новым
  запуском подтвердить освобождение; config/state/instance/report всегда новые.
- Последний Windows free18531115008bytes, Debian45GiB. Перед новой тяжёлой сборкой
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
