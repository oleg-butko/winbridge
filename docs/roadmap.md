# Roadmap WinBridge

29 ноября/.204: offline retirement root95 выполнен на Windows без восстановления
старой task DB;1083 tasks/output сохранены. TEST79→5a завершён, guard реально
исполнен, все4 records/output сохранены, новая fixture succeeded0. Production
Standard Save/Exit остановился до cutover на broker Reserve; root35 отменён,
supervisor stopped/lease released и вся исходная история verified. Далее исправить/проверить Save reservation;
production controller остаётся прежним. [Gate](validation/updater-store-timing-204-2026-11-29.md).

29 ноября/.204: узкий offline retire незапущенного Requested/rev0 подготовлен
для root95 без отката runtime/task DB;6 unit+2 CLI/40 runner tests и Clippy
Linux/MSVC passed. Native/application pending. [Решение](validation/updater-unstarted-recovery-204-2026-11-29.md).

29 ноября/.204: при production rollout обнаружен Store contention ДО cutover.
Сохранность всех1068 tasks/10617 output rows подтверждена. Guard fix прошёл
12 Linux/13 Windows tests и MSVC Clippy; полный workflow/recovery root95 ещё
впереди. [Ревью и scope](validation/updater-bootstrap-store-204-2026-11-29.md).

29 ноября/.204: typed updater MCP Inspect/Start/Observe проверен настоящим
headless TEST обновлением, сохранением task/events/output, новой командой и
exact/changed duplicate. Full Linux1467 и Windows884 плюс late-close12 passed.
Далее production rollout этого API; Main33/fault matrix этим не закрыты.
[Gate](validation/updater-agent-entry-204-2026-11-28.md).

2026-11-28/.204: исправлены PID-bound launcher client и ложный terminal status
после временного timeout.13 tests/actual discovery+service requests passed,
новый control4396 установлен без ручных команд. TEST run22 stopped; production
прежний/connected. [Ревью и backups](validation/launcher-control-discovery-204-2026-11-28.md).

2026-11-28/.204: штатный Windows updater-dev --parallel-tests прошёл792 tests/
44 ignored за13:52 всей task. Verifier/cleanup/default-Cargo smoke passed.
В main добавлена рабочая опция, лабораторный meter остаётся в perf ветке.
Full/Main33 и установленный runtime не меняются. [Ревью](validation/prebuilt-test-pair-204-2026-11-28.md).

2026-11-28/.204: повтор paired→serial подтвердил31.47% экономии тех же групп,
все результаты совпали. Опциональная интеграция из perf ветки/source10990e72
проверяется настоящим updater-dev task7fdd4f71. До terminal/verified report
успех интеграции и merge не заявлять. Details — верх docs/handoff.md.

2026-11-28/.204: первый Windows serial/prebuilt-paired опыт дал30.38%
для двух тестовых групп (611.657→425.813s), все679 passed/44 ignored неизменны.
Эксперимент/ревью5 local tests сохранены отдельно. Следующее — reversed-order
повтор, затем opt-in интеграция в runner при подтверждении выигрыша. Default/full/
Main33 не менялись. [Доказательства](validation/prebuilt-test-pair-204-2026-11-28.md).

2026-11-28/.204: ordinary production root53 завершён на source62c27d27.
Все1021 прежние задачи и16005715bytes вывода сохранены, новая fixture succeeded0.
CompleteReadonly20s подтверждён actual11873ms; fresh finalization3943ms/10s.
Независимый launcher channel восстановлен автоматически, исправлена потеря клиента
при ошибке публикации HGFS. Desktop --background/sound false. Следующее — измеренный
speed experiment на отдельной ветке. [Отчёт](validation/production-resident-update-204-2026-11-28.md).

2026-11-28/.204: production bridge доставлен,981 прежних tasks сохранены.
Последующий ordinary root a1088011 отказал на resident readonly timeout; new5f
connected, но validation mode/awaiting_controller16, рабочий успех НЕ подтверждён.
Следующее — native checkpoint diagnostic через launcher, восстановление текущих
данных и проверка bounded readonly budget отдельно от IPC/freshness. Windows
perf прогон отложен; существующая telemetry уже разобрана без новых прогонов.

2026-11-28/.204: post-repair ordinary TEST прошёл (1022.709s), вся прежняя
история6 tasks сохранена, новая задача успешна. Final main5f full candidate готов;
production repair a34c863f выполняется через launcher после штатного Save/Exit
Desktop. Production outcome ещё не подтверждён; далее ordinary рабочий update
и измеренный speed experiment. Детали/тот же operation — docs/handoff.md.

2026-11-28/.204: offline whole-set repair принят в main после actual TEST
apply/restore/apply/cold restart и7 native regressions. Все прежние task/output
и65 таблиц/496 строк updater journal сохранены. First package имел CRLF bookkeep
error; отдельный finish0 исправил только pins, без повторных runtime actions.
Обычный post-repair root67e1cd07 выполняется, начальный Ready20s прошёл.
Далее ordinary outcome → подготовленная рабочая поставка с drain/rollback;
production остаётся de57. Успех полного updater/Main33 ещё не заявлен.

2026-11-28/.204: initial supervisor startup20s/Ready observation22s принят в main
после Linux13/Clippy Linux+MSVC и native updater-dev19 stages (983.121s).
Explicit bootstrap deadlines/freshness/handoff не менялись. Full candidate
собирается; отдельный offline whole-set repair сохраняет оба журнала и ещё
требует actual TEST apply/restore/restart gate. Production остаётся de57.

2026-11-28/.20409:49UTC: production Standard59 отказал ДО cutover на initial
supervisor Ready; checkpoint ownership10.005s/45ms remaining. Все942 прежние
task rows/9287 output rows/14065585bytes неизменны, production de57 прежний.
Следующее — bounded cold startup20s (отдельная ветка), native проверка и
доставка через проверенный путь; keeper/bootstrap freshness не увеличивать.

2026-11-28/.204: source59 прошёл cold GUI переход, два Active GUI перехода
59→canary→59 и cold restart той же установки с сохранением всей task/output history.
Исходный resident отказ не воспроизведён; новые probes4.715s/6.144s в прежнем10s.
Далее штатная рабочая поставка59 с recovery и полным сравнением production history,
затем измеренный эксперимент ускорения тестов. Production пока de57.

2026-11-27/.204: actual GUI chain0f→236 остановилась после Save/Exit и запуска
нового worker: readonly resident connection не подтверждён, root awaiting_controller,
coordinator indeterminate. Все7 задач/21 chunks/580 bytes подтверждены неизменными
через consistent readonly SQL; production прежний. Исправляется потеря actual
resident.reason в ошибке coordinator, добавлены checkpoint/IPC timings.
Следующее — native repro с диагностикой и исправление причины, затем оба GUI
перехода/cold recovery и рабочая поставка. Предыдущие component gates остаются
valid; они не подтверждают успех этой цепочки.

2026-11-27/.204: native display polling принят после полного Windows874,
paired CPU и настоящего GUI Save/Exit/restore. Desktop hidden27.91→16.76%,
visible21.02→20.53%; worker от UI в hidden1.56→0.21%. Скрытый display poll1→1.
Stale actions при native show исправлены, whole real-Unix browser suite passed.
GUI reader согласован с protocol120s, native42 files twice verified без replay.
Далее actual GUI keeper chain0f→236→0f и рабочая поставка; residualCPU отложен.
[Ревью и ограничения](validation/native-display-polling-204-2026-11-27.md).

2026-11-27/.204: Active idle CPU fix принят в main. Native16, Linux/MSVC Clippy,
Windows full874 passed results и keeper→Active через launcher прошли.
CPU12–13%→2.2–2.3% одного ядра; тот же journal, anchor/new fixture подтверждены.
TEST12520/keeper7756 retained by11748/run19/root81c9; production de57 прежний.
Далее native Desktop visibility/CPU/GUI, затем итоговая рабочая поставка.
Остаточные~2% отложены ради завершения продукта.
[Ревью и доказательства](validation/active-worker-state-pins-204-2026-11-27.md).

2026-11-27/.204: первый CPU fix установлен без обновления worker: controller
использует один свежий Info на readiness publication вместо N+1.
External idle30–36%→4.2–4.7%, Linux18/Clippy/native commands passed.
Далее Active-origin CPU; native display polling остаётся отдельным экспериментом
до Windows full/CPU/GUI. [Проверка](validation/native-visibility-and-controller-idle-204-2026-11-27.md).

2026-11-27/.204: завершена ограниченная ротация updater archives1/3/3 с verified
recovery kit и consistent SQLite snapshots.12.377GiB→234.2MiB, повторное
обслуживание не дублирует recovery,840 tasks/7648 output rows неизменны.
Правило последующего обслуживания закреплено в AGENTS;
[проверка](validation/updater-archive-retention-204-2026-11-27.md).

2026-11-26/.204: full baseline05c и candidate5f passed, но native CPU pair не
подтвердил пользу document.hidden display polling: hidden29→34%, visible19→20%
одного ядра Desktop. Perf ветка остаётся экспериментом, production не менялся.
Исправлен измеритель Job (штатный conhost, partial evidence), Windows passed,
все owned Jobs empty. Далее — сопоставление native/renderer visibility;
[результаты и ограничения](validation/hidden-desktop-polling-204-2026-11-26.md).

2026-11-26/.204: sealed keeper return в production и full GUI chain на точных
main15 binaries подтверждены. Два обычных обновления с непустыми формами,
keeper tracking и финальным stop прошли; последующий cold run18 также прошёл.
Production8300/keeper18572 остаются рабочими, TEST остановлен, launcher19772 готов.
Следующее — CPU: без TEST/компилятора worker90–94% ядра, renderer37–38%, keeper0%.
[Результаты, время и ограничения](validation/updater-gui-chain-204-2026-11-26.md).

2026-11-26/.204: ordinaryfc→827 с автоматическим Save/Exit после restart прошёл;
все720 tasks/6524 rows сохранены, activation296/480s. Return отказал до root из-за
2s Store budget, штатно aborted/keeper slot unused. Outside-SQL budget15s и
checkpoint diagnostics готовы, Linux11/MSVC Clippy passed; native Windows и
sealed keeper return ещё нужны. Далее использовать независимый TEST runner.

2026-11-26/.204: fixedfc доставлен через launcher; все719 tasks/6522 rows и обе
текущие DB сохранены. Worker cold restart с тем же background GUI прошёл,
source/runtime согласованы; sound off. Далее ordinary Save/Exit этого GUI после
restart, затем keeper переход обратно. Эти acceptance gates ещё не пройдены.

2026-11-26/.204: root185 проверил candidate, но живой Desktop отказал Save/Exit
после cold restart worker из-за устаревшей привязки. Штатная отмена завершена;
worker connected/running, все690 tasks/6296 rows сохранены, lease освобождена.
Fix в `fix/desktop-worker-restart-binding-204`/fc962759: native Windows Clippy passed,
реальные restart→Save/Exit и последующий paired keeper transition ещё нужны.

2026-11-26/.204: обычный self-hosted164d→canaryc2 прошёл, startup480s/release234s,
644 tasks/5932 output rows сохранены. Return отказал на Store mutex перед Handoff;
новый supervisor сам stopped/failed_before_cutover, старый runtime сохранён.
Точечный outside-SQL staging wait исправлен, Linux3/MSVC Clippy passed;
Windows gate, cold restart и повтор keeper transition ещё нужны.
[Разбор](analysis/bootstrap-handoff-store-385-204-2026-11-26.md).

2026-11-26/.204: sharing fix164d установлен через launcher; все643 tasks/5930
output rows и обе DB сохранены. Новый worker actual connected/running, новая
task7442484f succeeded. Linux233/MSVC Clippy/native Windows3 gates passed.
Следующее — ordinary self-hosted цикл между fixed generations, возврат/cold restart;
этот full сценарий ещё не подтверждён. [Разбор](analysis/activation-sharing-2eba-204-2026-11-26.md).

2026-11-26/.204: first delivery9f8d прошла, ordinary2eba выявил sharing violation
до activation. Rollback launcher восстановил9f8d и сохранил643 tasks/5930 rows.
Capability read переводится на original moved DELETE handle, без ослабления
file sharing; native regression и повтор ordinary ещё нужны.
[Разбор](analysis/activation-sharing-2eba-204-2026-11-26.md).

2026-11-26/.204: ordinary main57b99421 дошёл до actual controller session,
но не до resident lifetime:240s window истекло (failure+453ms). Выполнен
подготовленный offline rollback B48 через launcher,611 tasks/5680 output rows
сохранены; recent updater history архивирована, current worker healthy.
Новые capable startup windows480s, legacy300s; Windows3 native gates/readonly
query passed. Исправленные worker/updater9f8d установлены через launcher;
612 tasks/5682 output rows и обе текущие DB сохранены, actual connected.
Повторный ordinary installed сценарий ещё нужен. [Разбор](analysis/activation-timeout-99421-204-2026-11-26.md).

2026-11-26/.204: actual launcher packages приняты; recovery9038 завершён с611
TaskRecords/5680 output rows без изменений. Cold b48/21444 connected, queue running,
rootFailed1/supervisorStopped1/epoch11. Helper EOF hang исправлен без replay:
Windows4 gates passed. Далее ordinary b48→main57b и совместимый возврат.
[Доказательства](validation/launcher-service-packages-204-2026-11-26.md).

2026-11-26/.204: launcher получил reviewed service packages вне TEST Job:
Linux10/Windows15 tests и MSVC Clippy passed. Run14 штатно stopped; новый EXE
доставлен рядом со старым. Один ручной restart launcher, actual package probe и
production recovery9038 ещё ожидаются; не считать эту функцию сквозным recovery
proof. [Приёмка](validation/launcher-service-packages-204-2026-11-26.md).

2026-11-25/.204: domain mutex заменён неизменяемым OnceLock owner (57b1c8d0):
Linux198/3 ignored, MSVC Clippy и actual Windows12 tests passed. Это устраняет
конкуренцию при чтении domain во время process creation без ослабления Job checks.
Production остаётся b48, bootstrap9038 не восстановлен; новый код не установлен.
[Ревью](analysis/immutable-execution-domain-204-2026-11-25.md).

2026-11-25/.204: contention fix b48 установлен обычным Standard через независимый
runner; committed/worker_confirmed/keeper, все588 исходных tasks и новый4ad output
сохранены. Self-hosted b48→226d затем отказал до cutover на keeper-checkpoint contention;
root9038 Requested0, native abort отказал без supervisor. Follow-up добавляет
bounded retry до/после readonly keeper discovery; восстановление исходной попытки
и native приёмка ещё нужны. Не повторять Start и не объявлять rollback успешным.
[Состояние](handoff.md).

2026-11-25/.204: ordinary production2de→main code226d прошёл;
все588 tasks/5532 output rows/4,894,598 bytes сохранены. Следующий self-hosted
возврат отказал **до root/helper/runtime changes** на transient domain mutex;
исходный key штатно aborted. Исправление staging contention в отдельной ветке,
Linux198 worker tests passed/3 ignored; actual Windows и self-hosted proof pending.
[Состояние и времена](validation/production-standard-204-2026-11-25.md).

2026-11-25/.204: fixed Standard D1024→2de прошёл с2MiB сохранённого output,
committed/worker_confirmed/keeper и новой успешной задачей. Затем исправление
доставлено в legacy production:2de, actual1143 connected, PID4828 вне Job,
обе исходные базы/config/installation сохранены. Тестовые цепочки штатно stopped,
launcher ready, временная direct policy возвращена. Connect-budget/idle follow-up
прошёл Windows5 tests/MSVC Clippy. Это не новая Main33/GUI приёмка.
Далее — ordinary production Standard fixed2de→main, возврат и cold restart;
разовую legacy доставку повторять не нужно.
[Точное состояние](handoff.md#рабочая-установка),
[рабочая миграция](validation/production-fixed-migration-204-2026-11-25.md).

2026-11-25/.204: Debian оператор prepare/Start/observe/resume прошёл реальное
обновление отдельного runtime и восстановление наблюдения после SIGTERM;
native engine не менялся. Следующее — self-hosted прогон при установке рабочего
runtime с cold restart fix. Fixture direct-command policy остаётся запрещающей.
[Результат и пределы](validation/installed-update-operator-204-2026-11-25.md).

2026-11-25/.204: Windows helper failure→abort→GUI update→возврат прежнего snapshot
прошли с сохранением новых задач и форм. Cold restart упрощён до matching journals,
held store locks и пустого activation Job, проверен отдельно. Следующий практический
шаг — переиспользуемый Debian оператор Start/observe/resume. Общий recovery framework
и отдельный rollback engine отложены. [Доказательства](validation/helper-build-recovery-204-2026-11-25.md).

**Два последовательных ordinary update одной тестовой установки без cold restart
прошли на .204:**4da→ce→3c, тот же launcher run5, затем подтверждён stop всей цепочки.
[Подтверждения, ревью и времена](validation/successive-installed-updates-204-2026-11-24.md).
Следующие этапы: production recovery с сохранением config/history, общий production
operator, затем оптимизация по измерениям. Эти этапы ещё не завершены.

24 ноября: **полный installed GUI update на .204 прошёл** (50440aba→9475fc0b),
включая всё состояние формы, историю, tray/quit и остановку successor через
тот же launcher. [Квитанции и измерения](validation/installed-gui-update-204-2026-11-24.md).
Рабочий runtime не менялся. Settings rejection/abort и сквозной protocol2
recover также прошли: [отказ](validation/installed-update-refusal-204-2026-11-24.md),
[восстановление и времена](validation/test-launcher-recovery-204-2026-11-24.md).
Актуальный main/ce прошёл full Linux/Windows и обычный installed GUI cycle:
[приёмка](validation/installed-main-ce59138-204-2026-11-24.md).
**Рабочий переход523→ce на .204 прошёл**: committed/worker_confirmed/keeper,
конфиг и история сохранены, новая задача успешна.
[Подтверждения и времена](validation/production-update-204-2026-11-24.md).
Следующие улучшения — скорость замены и более общий production recovery;
неизвестные исходы не перезапускать автоматически.

Текущая установка, принятые Windows-задачи и точки продолжения описаны
в [handoff](handoff.md). Квитанции прошлых прогонов и исходные критерии
этапов сохранены в [истории roadmap](history/updater/roadmap-through-2026-11-21.md).

## Текущий приоритет — самообновление

23 ноября: первая версия test launcher готова и проверена на .204.
Один ручной запуск, затем cold cycle, Standard→stop successor/keeper и ещё
один cold cycle обновлённой версии выполнены из Debian. Слот свободен;
работающий launcher оставлен для следующих updater проверок.
[Квитанции и ревью](validation/test-launcher-204-2026-11-23.md).

Рабочий sealed Standard-переход827→de57 сохранил все763 исходных TaskRecords
и6859 output rows и выполнил новую задачу. Изолированный full GUI chain
на точных production binaries проверил Save/Exit, весь state непустых форм,
keeper→новый supervisor и холодное открытие после финального stop.
[Текущее состояние](handoff.md) и [детали](validation/updater-gui-chain-204-2026-11-26.md).

Порядок работы в режиме без ручных команд на Windows:

1. Save/Exit, восстановление форм и остановка TEST подтверждены на de57
   двумя последовательными full GUI-переходами и cold run18. Повторять этот gate
   после изменений соответствующих путей, не после каждой правки документации.
2. Измерить CPU Active worker и Desktop по отдельности. Проверить эффект
   изменений при пустой очереди, открытом окне и в tray.
   [Замеры и изменения](analysis/updater-idle-cadence-203-2026-11-18.md).
3. Выбрать самые долгие нативные тесты по фактическому времени.
   Сокращать повторную подготовку при сохранении проверок владения,
   восстановления и совместимости. [Профили](guides/updater-development.md).
4. Следить за местом перед сборками. Убирать воспроизводимые кэши завершённых
   прогонов после проверки, что их больше не используют.
   [Хранение и отчёты](validation/validation-storage.md).

Полный сценарий замены runtime проверяется отдельно от full и GUI-гейта.
Основания, этапы U0–U4 и предыдущие проверки находятся в
[плане самообновления](plans/worker-self-update/README.md).
Команды оператора собраны в [руководстве](guides/installed-updates.md).

## Завершено — первая версия launcher тестового worker

Один раз запустить launcher в сеансе Windows, затем из Debian запускать и
останавливать тестовый worker на 1144 между прогонами апдейтера. Первая версия
обеспечивает холодный старт в одном `runtime-test` и подтверждает завершение
перед повторным запуском. [План и проверка готовности](plans/worker-self-update/test-launcher.md).

Проверено явное восстановление неудавшегося тестового обновления:
launcher `recover` → архив всего закрытого runtime → существующий initializer
→ следующий start. Это отказ от тестовой попытки с сохранением журналов,
а не возобновление транзакции. Native unit tests и сквозная Windows приёмка
protocol2 прошли, включая missing successor/empty Job после startup deadline.
Run8 архивирован; новый launcher запущен и провёл два цикла без нового ручного запуска. [Контракт](plans/worker-self-update/test-launcher.md#восстановление-незавершённого-теста-проверено-24-ноября).

## Остальные направления

- Этапы 0–7 завершены. Проверки по каждому этапу доступны в
  [архиве этапов](done/stage0-7/README.md), а возможности повседневной работы
  описаны в [руководстве пользователя](user-friendly-guide-v1/README.md).
- Долгосрочный переход A0–A9 отложен до возврата к архитектурному плану.
  В нём сохранены последовательность внедрения и результаты этапов.
  [План Actor Model и FSM](plans/architecture-transition/README.md).
- Устройство системы, границы компонентов и контракты остаются в
  [архитектуре](architecture.md).
