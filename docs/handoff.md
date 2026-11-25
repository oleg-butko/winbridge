# WinBridge: текущая точка продолжения

Актуально25 ноября2026, .204. Апдейтер: проверены сбой helper → отмена →
успешное GUI обновление → возврат предыдущей версии с сохранением новых данных.
Простое исправление cold restart также прошло Windows-проверку.
[Результаты и времена](validation/helper-build-recovery-204-2026-11-25.md).

## Текущая работа: оператор Debian

**Production восстановлен явным offline rollback; e964 сохранён как неудачная попытка.**

После разрешения пользователя возвращены прежние CE5 files/source1225 и только
updater control snapshot с двумя committed roots. Текущий worker journal сохранён
полностью:374 tasks/4576 output rows, authority epoch8; изменена только matching
lease e964 quiesced4→released5. Guard и management attempt перенесены в архив,
никакого e964 commit не создано. Initial apply остановился на Windows file sharing
из-за незакрытого Python sqlite connection; отдельное продолжение подтвердило
закрытие на реальной Windows-копии и завершило тот же откат.
Архив: `K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-e964-204-20261125T184049370732Z`.
Bootstrap автоматически запустил CE вне Job. Actual production1143 connected:
generationad6c572f-444d-42ea-ba11-4778a58f9f39; incarnation48f843d5 прежняя.
GetTask/ReadOutput54e6e45a после старта: succeeded/786 bytes/SHA21bd6cb3...
совпадают с before-history. Последующая native Windows проверка исправления IPC
и доставка исправления ещё не выполнены. Ниже хронология сбоя; старые PID не
использовать как текущее состояние.

Self-hosted update ниже завершился неуспешно на `starting-local-service`.
Screenshot `WinBridge/Screenshot 2026-11-25 201626.png`:
`Supervisor response frame length 189083 rejected; limit 65536 bytes`.
Read-only diagnostic, выполненный пользователем:
`WinBridge/diagnostics/update-e964-204/report-20261125T172408958Z-e9816320.json`.
На17:24UTC: root `verifying_local`, revision15/sequence52, schema27, ownerEpoch6;
пять runtime files уже заменены7202. Supervisor12652/birth134400993321967437
ещё active; worker18188 уже завершён, normal pipe отсутствует. Launcher6084 жив.
Trace: `starting-worker`18,020s, `handing-off-state`14,984s,
`activating-journal-writer`17,556s confirmed, `starting-local-service`42,184s
unconfirmed. Новый writer успел открыть журнал и подтвердить authority;
контроллер/Active до нового worker не дошли. Не считать DB неизменённой.

Обнаружен дефект: `activation/service_probe.rs` читает обычные LocalRequest
Info/ListTasks/GetTask/ReadOutput через supervisor client с64KiB limit вместо
штатного normal IPC1MiB. На production крупная история/вывод, тестовая fixture
этого не покрывала. Нужен normal IPC client с сохранением same-user/server PID
проверок; не увеличивать supervisor command admission. Правка реализована в
`fix/activation-normal-ipc-204`: normal IPC с прежней PID/same-user проверкой,
без смены DTO/schema/deadline. Локально прошли740 test executions updater-dev,
15 transport tests и Windows MSVC Clippy; native Windows путь исправления
ещё не проверен. Три regression-теста включены в профиль updater-dev.

Debian observer e05 завершён exit143 (причина не установлена), Windows операция
не отменялась. State переведён в needs-inspection на основании отчёта. Не
повторять Start и не запускать другой update поверх активного root. Сначала
подготовить восстановление с архивом текущих данных и сохранением истории,
затем native проверку большой истории/вывода. Production recovery после
writer/failed startup пока не реализован; test-launcher recovery только для
test runtime, его нельзя применять к production. Не подменять доказательство
commit и не удалять guard/журналы ради старта. Working main не менялся.

Recovery-runner запущен пользователем из Explorer, actual connection1144:
launcher6084/run10, worker9244/generationc50cf7ba-bb24-49f3-bd29-b4acc68aca64.
Временное allowDirectCommands=true для fixture разрешено пользователем;
после восстановления вернуть исходный config SHA79737a8a... из
`.winbridge/updater/staging/recovery-e964-runner-204/config-backup.json`.
Не закрывать bootstrap: до19:55UTC он ждёт подтверждённый rollback-ready,
после чего однократно запускает известный прежний CE worker вне Job.

Read-only preflight подтвердил хеши прежних5 runtime files, CE ZIP и1225 source
files; текущие1230 source files не менялись. Activation Job пуст; текущая база
worker schema19/authority epoch8 исправна,374 tasks/4576 output rows, контрольный
output54e6e45a совпадает с before-history. Старый **только updater control**
snapshot restart-204-20261125 исправен: schema27, два committed root.
Подготовлен разовый offline rollback в shared `WinBridge/recovery-e964-204`:
`rollback-plan.json`, `offline-rollback-e964.py`, `apply-rollback-e964.ps1`.
На Windows-копии настоящей worker DB4 проверки прошли: wrong spec/ignored write/
release/repeat refusal; все остальные таблицы и authority8 сохранены.
**Откат разрешён и выполнен** (итог в начале раздела); он
заменил updater control snapshot и архивировал startup barrier/management attempt.
Не считать e964 committed и не восстанавливать старую worker DB. После разрешения
однократно submit `apply-rollback-e964.ps1` через независимый test runner; при
неизвестном исходе наблюдать тот же task, не повторять. Bootstrap получает сигнал
только после native verify-source и data verification.

**История до обнаружения сбоя: production update была принята.** После ручного cold restart
worker19492/generationf8361ae4-8c00-481d-97a4-27864cd45ab1 подключился к1143.
Новая подготовка прошла; state
`.winbridge/installed-updates/e05dade5-665b-4ef8-9e7e-110e6b735399/state.json`,
key `standard-5d2659f0-2f1e-4961-9d8c-4eec40a9f269`,
root `e964b28d-4995-4361-9cdd-7dad77143718`.
Prepare taskd8a07185-4f53-46b1-82e5-15785d664cf4;
Start task5f7b2e08-88d1-4082-aa4f-6c85a8db74f4, **issued once**.
Native preparation в процессе; один временный Worker response timeout уже
восстановился без повторного Start. После прерывания только `resume` этого state.
Pre-update history/output proof скопирован в `before-history.json` рядом.
Windows28,47GiB до build. Desktop modeheadless, рабочее окно/launcher не закрывать.
Target7202ca8e — тот же проверенный полный archive, описанный ниже.
После успеха: сверить старую task/output SHA, выполнить новую маленькую fixture,
провести итоговое ревью и слить оператор в main.

**Production Start получил определённый отказ, update не начался.** Self-hosted operator:
`.winbridge/installed-updates/ce4f5933-bcdf-40f7-8bd4-fd42bdccd426/state.json`,
key `standard-2f900f92-a66d-4357-a206-2e061506d61e`.
Start был отправлен один раз (task4c64b2ac-4df7-4d02-ac21-a80c756a5c86),
native exit1: `Cold worker belongs to an unverified external Job; no ordinary
updater breakaway permitted`. Probe подтвердил operation=null, root не создан;
production worker18720/sourcece остаётся прежним. Этот Start не повторять.
Пользователю предложен однократный cold restart через Win+R вне Far/Terminal.
После ответа проверить новый generation и подготовить **новую** операцию:
прежняя попытка имеет известный отказ, это не повтор неизвестного исхода.
Target `7202ca8e4953651ab90a28be7fab2f357804fd74`, full ZIP:
`WinBridge/sources/installed-operator-204-20261125/winbridge-20261125T163856Z-7202ca8-ac962fa6.zip`,
SHA c9d84907f08b05d8a9e1a8c531efc4007720fc4688143dca86f96e30d55240a5,
manifest4a6a1054c2610543866aaed0992df3d1b3778d769bcf58194932e5c3632e55d5.
До Start проверен previous full ZIP ce59138-e2fd6a97 (SHA bcbbd76e..., manifest
e8cdc933... совпадает с current baseline). `before-history.json` рядом со state
фиксирует старую task54e6e45a и SHA output; после успеха сверить и выполнить новую
маленькую задачу. Отдельный runner больше не участвует: обновляется сам worker,
через который оператор отправляет команды. Test runtime run9 уже stopped.

Ветка `feat/installed-update-operator-204`: добавлен
`scripts/update-installed.py` (prepare/update/start/resume/status) и короткие
Windows actions поверх существующего native updater.
[Использование и ограничения](guides/installed-update-operator.md).
Восемь Python проверок прошли, включая потерю ACK Start и отказ повторного Start.
Windows prepare прошёл15,131s; сквозной separate-runner прогон прошёл,
Start→worker-confirmed/keeper1012,398s.
[Проверка и пределы](validation/installed-update-operator-204-2026-11-25.md).

Launcher6084 завершил **run9 stopped**, trackedUpdates=[], оба locks свободны.
Оператор обновилd5→c21, **не production runtime**; cold18156 и successor15216
штатно остановлены. Следующий cold run —10:

- Local state `.winbridge/installed-updates/67a601f0-05ab-47c9-be2d-c1a62e0ccb02/state.json`.
- Key `standard-23db759d-81a3-4e62-ba4e-491fda0aa075`.
- Root `6400b0c8-4051-4933-bb69-211c9d503e2b`.
- Prepare taskc1329461-ae95-4e9a-a0b8-e36ed8de4ebf;
  **Start issued once**, taskbb61b690-8984-41a4-a7a1-6e876f20e534.
- Start command использует короткий45s budget наблюдения для проверки resume;
  его истечение не отменяет update. Далее только `resume STATE`, не второй Start.
- Прежняя fixture сохранилась; новаяe0dcad67-2051-4c2d-97cc-248e2692387d прошла.
  Track-successor и owned stop run9 подтверждены. Production18720 и launcher6084
  оставить работать.
- Далее — fresh full source package с cold fix и self-hosted operator при
  обновлении production, где direct commands уже разрешены. Fixture test project
  direct commands запрещает; его policy не менять ради проверки.

## Рабочая установка

- Windows: `K:\_proj-26\winbridge\runtime`, worker0.2.0/sourcece59138b.
- PID18720, generationdad5be23-5046-4e98-85f2-59751eb30926;
  journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94.
- Actual connection `.204:1143`, Debian controllerPID4086; конфиг
  `.winbridge/controller-snapshot.local.json`. EXE/controller-runtime-updates
  20261027T211517.857967Z не подменять во время работы.
- Production worker и config остались прежними (SHA1bc8a534... /df72ab306...).
  Эти проверки новую версию в production не устанавливали.
- После reboot прежний keeper PID2624 оказался svchost; разовое восстановление
  выполнено без замены EXE/config и без сброса баз. Offline копии DB+WAL+SHM и
  прежний guard: `.winbridge/updater/archives/restart-204-20261125` на Windows.
  Shared отчёты `WinBridge/restore-worker-204-result.json` и
  `WinBridge/restored-production-204-inspection.json` подтверждают результат.

## Проверенная новая функциональность

- Compiler failure до запуска helper: abort разрешён после подтверждения
  завершения исходного compiler/Job/readers. Исходная история сохранена;
  собственный helper-start.json архивируется как helper-start.aborted.json.
  Новые попытки работают после замены процесса; старый key не replay.
- Новые Save/Exit intents получают120s; прежние30/60s не продлеваются.
  Диагностика native Save показала68ms записи и≈14,4s проверок полномочий.
- Cold restart завершённого обновления использует свободные original worker/
  updater locks, matching committed journals/runtime и пустой activation Job.
  Исторические PID не запрашиваются. Native busy-lock отказы и холодный запуск
  проверены на Windows; большой process-snapshot эксперимент отложен.
- Test cycle поддерживает явный `-Headless` с отключённым tray notification,
  соблюдая Rust defaultfalse при отсутствующем поле. Проверки GUI-форм
  выполняются без этого флага. Source/candidate ownership guards сохранены.

## Состояние тестового слота

До текущего operator run9: `runtime-test-204` содержалd5c058ef;
run8 **stopped**, trackedUpdates=[]; worker21232 exited, оба locks свободны.
Debian test controller1144/PID6261 работает. Текущее состояние run9 описано выше;
не повторять run7/run8/run9 Start или их мутации.

Run7:4da→d5 (root94c428cd), helper failure/abort, GUI d5→c21 (rootce8a64be),
headless c21→d5 (root82d85363). Задачаeb4448b5, созданная после GUI update,
сохранилась после rollback и cold restart; новые задачиf5841c7a/708fafcd прошли.
Context test:incarnation1d8424f8-1705-4be2-84a7-80529fa67bb0; configSHA79737a8a...

Cold fix проверялся helper из commit5a101e53 в отдельном staging. Первый
сценарий после успешного переноса guard остановился на PowerShell wildcard
обработке `\\?\` path. Продолжение подтвердило SHA архива и запустило/остановило
run8 **без повторного reconcile**. Исходный failed report сохранён.

Shared evidence: `WinBridge/helper-recovery-204-20261125/` — activation-run7-retry,
failure-run7, valid-retry-run7, rollback-run7, cold-restart-run8,
cold-restart-resume-run8, post-run8.json. Local task contexts/scripts:
`.winbridge/review-204-2026-11-23/`. Все перечисленные задачи завершены.

## Продолжение

1. `updater-dev-helper-recovery-fixed-20261125` завершён:740 test executions,
   17 commands,248,224s, passed=true. Первый run с прежним тестовым лимитом60s
   сохранён как failed; тест границы исправлен (без изменения runtime поведения).
   Windows Clippy, native12+14/desktop check и реальные installed/recovery/rollback/
   cold сценарии пройдены. Main33/workspace целиком заново не запускались.
2. Ветка `feat/updater-helper-recovery-204` слита fast-forward и опубликована
   в main (d53cc959); последняя code revision482cbfee. Рабочая установка остаётсяce.
   Experimental native snapshot не перенесён. Следующие промежуточные изменения
   оператора выполнять в отдельной feature ветке.
3. Следующая задача — один переиспользуемый оператор обновления из Debian:
   подготовка → короткий Start → наблюдение того же key → проверка нового worker;
   сохранять контекст для resume, без повторного Start при неизвестном исходе.
   Возврат версии для совместимых схем выполняется тем же механизмом из старого
   архива, с текущей базой задач. Универсальный downgrade схем не обещан.
4. Скорость улучшать по замерам после рабочего сценария. Общий native process
   observer, cold/lost-owner framework и новые службы/системные настройки
   не добавлять. Default checks — updater-dev; full/GUI только при необходимости.

[История и прежние checkpoints](handoff-history-204-2026-11-25.md).
