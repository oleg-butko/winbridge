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
| Pre-SQL producer/client | feat/update-pre-sql-cleanup-203, /home/user1/winbridge-pre-sql-203 | source4f07dd6→981e74d→821b2a5→999f609 + query3 f137467 |
| SDK25 no-SQL/admitted proof | feat/original-session-admitted-203, /home/user1/winbridge-admitted-203 | docs8e02810, code dfc214f, обе старые native проверки пройдены |
| Новый SDK25 pre-SQL gate | feat/original-session-pre-sql-203, /home/user1/winbridge-presql-sdk25-203 | от8e02810; consumer перенесён по allowlist, проверки идут; driver впереди |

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
image и сам pre-SQL путь ещё не выполнялись.

## Следующие действия — выполнять в этом порядке

1. Query3 checkpoint f137467 проверен и pushed. SDK25 consumer backport сейчас в работе; см. actual Git status перед экспортом.
2. В новом SDK25 дереве перенести allowlist protocol/data validators/client/native
   consumer + worker grant/read/observer/query. Не копировать main26 journal/native
   SQL producer; сохранить SDK25 fixturePreviousWorkerConfirmation и прочие proof
   exports при merge. Проверить schema константы25/19 и Source diff allowlist.
3. Добавить явный ReentryMode::PreSqlAbort, default OpeningConflict/старый wire
   shape без нового поля. FirstMode NoSqlAttempt/AdmittedBeforeSource сохраняется.
   Нельзя выбирать cleanup по отсутствию Ready/неизвестному ответу авторизации.
4. Exact parent/CLI/PS selectors+independent readers для genuine current5/schema25
   и current7/schema26. Реально удержать V2 authorization, guardian/child pins,
   abort, challenge, own-worker result, direct keeper ACK и actual normal0.
   У current5 final SQL25/owner5, у current7 SQL26/owner7; V2 SQL не пытался.
   Не объявлять future-reader refusal для DB25; только реально проверенные flags.
5. Freeze НОВЫЙ clean main26 helper/query3 и три clean SDK25 A/B/C с полным driver.
   Прежние f81/Cdfc не поддерживают новый путь. Полные native gates + lost ACK/
   expiry/partial endpoint/late entry-pin/sibling/config faults, old opening
   regression с НОВЫМ helper;4Jobs/архив/installed/SHA twice/negative audits.
6. Затем initial pre-attestation retention, SQL-attempted no-owner-write,
   committed V2 abort/Handoff/current-owner succession/providers/full mixed U2–U4,
   production install/desktop/tray/success/failure notifications. Ничего не
   вычёркивать на основании отдельных source/unit gates.

## Внешнее состояние и правила продолжения

- Controller .203 PID13783:192.168.44.203:1143, immutable binary
  .winbridge/controller-runtime-updates/20261028T071841Z-203/winbridge-controller-0.2.0,
  config .winbridge/controller-snapshot.local.json. Socket
  .winbridge/controller-session/controller-local-development.sock.
- Installed worker PID15084/source48c834c/version0.2.0/generation47d2d8e3 unchanged,
  последний info healthy/idle0/errors null. Работать с actual info, не памятью о PID.
- Aux1144/runner47839/47840 exited0; нет pending Windows task/окон. Worker оставить,
  desktop не нужен. Stable approved test slot runtime-test-204/port1144 пустой
  (readonly e298f2a6); config/state/instance/report всегда новые.
- Последний Windows free19514224640bytes; Debian46GiB. Перед новой тяжёлой сборкой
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
