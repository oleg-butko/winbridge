# Activation: normal IPC frame bound

25 ноября2026, .204, `fix/activation-normal-ipc-204`.

Production update e964 остановился на starting-local-service: ответ189083 bytes
был отклонён supervisor client с64KiB limit. После handoff новый writer уже
открыл текущий worker journal, поэтому восстановление старой worker DB могло
потерять данные. До контроллера/Active новый worker не дошёл.

Normal worker endpoint допускает1MiB; activation probes ошибочно использовали
supervisor client. Добавлен normal `call_pinned[_with_timeout]`: прежние
same-user/server PID проверки соединения, normal framing, прежние deadlines,
без повторной отправки запроса. Private supervisor request/reply limits остаются32/64KiB.
Переведены только обращения к normal endpoint; DTO/schema не меняются.

Regression tests воспроизводят отказ старого клиента на saved output192KiB raw,
читают полный output новым клиентом, отклоняют чужой PID до отправки запроса и
ответ более1MiB без повторного соединения. Это local IPC, не network listener.

Локально:15 transport tests,740 Rust executions updater-dev (старый17-command
profile; новая группа из3 тестов проверена отдельно),38 profile runner tests,
Windows MSVC all-targets Clippy прошли. В новый profile включена группа
worker-normal-ipc:18 commands. Actual Windows regression3 tests passed
(source d1024cc4, task19b17650, build77,137s/tests0,14s),
`WinBridge/recovery-e964-204/normal-ipc-native-report.json`. Первая попытка
компиляции остановилась на rustup network check, успешная использовала
установленный direct rustc1.97.1 без глобальных изменений. После ревью также
исправлен V8 delivery client; Windows MSVC Clippy этого follow-up прошёл.
Полный Main33, native V8 delivery и новая production installation не подтверждены.

Пользователь разрешил временный direct recovery runner и отдельный offline
rollback. Проверены прежние5 binaries/source archive, пустой activation Job,
текущие374 tasks/4576 output rows, контрольный output786 bytes. На Windows-копии
базы прошли4 проверки lease/data preservation. Первая попытка остановилась на
SQLite file sharing: Python context manager commit не закрывает connection.
Продолжение использует explicit closing, проверенный на disposable Windows DB.
Текущие worker data/authority8 сохранены, только lease e964 released с явной
причиной offline rollback. Возвращён только старый updater control snapshot;
неудачный e964, текущие файлы/source/journals, guard/management сохранены в
`K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-e964-204-20261125T184049370732Z`.
Операция e964 не объявлена committed. CE worker автоматически запущен вне Job,
actual1143 connected и старый output SHA совпал. Test launcher6084 подтвердил stop run10; оба locks были свободны. Generated
fixture config возвращён байт в байт к SHA79737a8a.../allowDirectCommands=false;
успешная задача21741aba через production доказывает новое исполнение после rollback.

Позднее actual C21→d1024 с tiny latest task82bytes остановился не по размеру,
а по старому supervisor timeout3s (starting-local-service70,661s, original
coordinator indeterminate). Таким образом compact history не гарантирует
legacy migration. Normal pinned client использует штатный worker budget10s,
при прежнем startup grant. Добавлен четвёртый regression test: малая normal
reply после4s отвергается старым client и принимается новым; Linux passed.
Native Windows этого нового теста и fixed-baseline full update ещё впереди.


## Fixed baseline: native run12 прошёл

Пользователь выполнил Explorer bootstrap. Старый run11 сохранён целиком в
`.winbridge/updater/archives/runtime-test-204-unconfirmed-982614f0-f963-494c-b879-db69ac355022`;
его indeterminate root не объявлялся committed. Fresh D1024 baseline запущен
launcher2948/run12, journal incarnation7032e8c9-3d22-4319-954d-159b65e2b754.

D1024→2de, root40542a83-461f-40e7-8e11-53031e65ed64, прошёл через Standard
оператор: новый worker connected, root committed, worker_confirmed, keeper.
State `.winbridge/installed-updates/8601dfdd-4750-498a-afaf-dd7584618a6e/state.json`.
Начальная задача49539eaf с2,097,181 bytes output сохранена **полностью**:
TaskRecord не изменился, SHA256 до/после
1e5da44b00557c8c6fb879cadd42b4547ae7c0412e2adf5cda7a9e3e3a05b3ef.
Largest actual JSON page787,924 bytes превышает старый64KiB limit.
Новая задача2bb9f52e прошла после обновления. Generation09847485, actual1144 connected.
Successor закреплён за launcher; stop run12 подтвердил всю цепочку/Job,
завершённый guard затем штатно reconciled перед отдельным migration runner run13.
GUI не открывался; это не новый full Main33 или GUI acceptance.

Время стадий из actual supervisor stderr, всего587,715s:

| Этап | Секунды |
| --- | ---: |
| Подготовка baseline/preimages/source | 35,781 |
| Сборка candidate | 175,191 |
| Проверка artifacts/health/support | 37,713 |
| Drain и остановка старого worker | 43,659 |
| Финальная резервная копия | 5,978 |
| Подготовка и замена runtime files | 153,813 |
| Подготовка activation, pins, start, handoff, writer | 58,949 |
| Локальный сервис | 19,397 |
| Controller, resident lifetime/connection | 46,687 |
| Finalization | 10,547 |

Shared evidence `WinBridge/activation-normal-ipc-204-20261125/`:
`reset-cycle11-completed.json`, `run12-stage-times.json`, `run12-tracked.json`.
Полные TaskRecord/output proofs остаются локальными в
`.winbridge/review-204-2026-11-23/fixed-run12-large-{before,after}` (after — JSON).

## Follow-up review: connection budget и launcher idle

Normal client ещё наследовал private3s **connect** timer на занятом pipe,
несмотря на больший caller budget. Теперь общий budget ограничивает и ожидание
соединения, и exchange; отправленный запрос не повторяется. Private channel
сохраняет свои прежние ограничения. Найденный aliased `pipe::call` в launcher
idle-query также заменён normal client. Running launcher7da этим не подменялся.

Linux4 normal tests, Windows MSVC all-targets Clippy transport/worker и native
Windows5 normal tests passed. Source226d943a, taskfbba78bd,
shared `normal-connection-budget-v3-report.json`: compile8,29s, tests8,04s,
whole command16,869s. Busy pipe удерживается всё время6s: отказ раньше5s
выявляет ошибочно унаследованный3s connect timer. Два предыдущих варианта
стенда с переподключением instance отказали из-за Windows/Tokio pipe lifecycle;
их failed отчёты сохранены, runtime они не меняли.
Operator16 Python tests и scaffold484 также прошли.
Ранний VerifyingLocal Recover нового server пока проверен unit/capability
проверками; намеренный новый native fault отдельно не создавался.
