# WinBridge: текущая точка продолжения

25 ноября2026, .204. **Исправленный worker работает в production и подключён.**
Fixed native update в тестовом runtime прошёл с сохранением2MiB output;
первая доставка исправления в legacy production выполнена отдельно, автоматически
после уже сделанного пользователем Explorer запуска. Новых ручных команд не требуется.

## Текущий этап: ordinary production и staging contention

Ordinary Standard2de→main code226d **прошёл**, root0ddcbe42-885e-49f3-8463-953226b2d7b8.
Operator state `.winbridge/installed-updates/1a460915-011a-40ad-9578-26b04cbe4878/state.json`
подтвердил committed/worker_confirmed/keeper. Live worker20320,
generation5d7f6da3-1ad3-4c5e-b4b8-07ebd35af25e, source226d943a,
manifest6bda436eec429e4fa2516cae46e2a2eabc631508687b4072f2cfee551b0b81bf,
прежний journal48f843d5. Все588 исходных задач/5532 output rows/4,894,598 bytes
сверены без изменений. Новая задача4ad95faf создала126 bytes на226d,
SHAa9a2e66a03b8d0382ebc83b543768667f8bcaf375ec7f8541b46ff8252868c96.
Native стадии841,848s (build182,756; replacement136,723); shared report
`WinBridge/production-standard-204-20261125/forward-stage-times.json`.

Self-hosted возврат226d→2de остановился **до root/helper/build/runtime changes**:
state `.winbridge/installed-updates/2c01fd34-fa5e-4322-982e-81a0040e8c6c/state.json`,
keystandard-323e9a3f-b83a-4f58-9625-c16d40399c0a,
ошибка `Bootstrap execution domain busy/poisoned`. Native abort того же key
подтвердил **aborted**, root=null; task053b3bd8 succeeded. Start не повторять.
Рабочий226d/root0ddcbe42 продолжает работать. Это ещё не успешный rollback.

Найдена важная причина: try_lock execution-domain Mutex неверно превращает
WouldBlock в фатальную ошибку. Непустой domain на admission уже разрешён;
это конкуренция mutex, не необходимость отключать проверку занятости процессов.
Ветка `fix/active-bootstrap-contention-204`: typed Busy/poison distinction и
ограниченные повторы только staging вне updater SQL; SQL callbacks по-прежнему
не ждут Worker locks. Четыре новых tests проверяют domain/mode/recovery contention,
повторную проверку authority, конечный budget и немедленный отказ poisoned.
Linux11 focused и worker198 tests прошли/3 ignored; MSVC Clippy прошёл без bundled.
Actual bundled Windows12 tests прошли, sourceb48f16e1; shared
`production-standard-204-20261125/bootstrap-contention-native-report.json`.
Native task5f73f139 succeeded, build/test80,931s (tests1,56s), Windows free22,3GB.
Исправление ещё не установлено. До компиляции 10s idle sample worker20320
показал74,816% одного ядра, keeper19152 —0%. Позднейший census обнаружил
Desktop12700, автоматически запущенный failure presentation после первого отказа.
Это высокая загрузка, но не доказанный изолированный idle без Desktop; связь
с mutex contention не установлена.
Shared `production-standard-204-20261125/production-idle-after-main.json`.
Сначала установить/проверить исправление self-hosted, затем раздельно измерить
scheduler/watchdog/Store pins; не ослаблять проверки владения ради снижения CPU. Bundled SQLite cross-Clippy в Debian не работает
без lib.exe; cross-check без bundled, actual bundled tests — на Windows.

**Первая доставка b48 старым actor тоже остановилась на staging**:
root0fb33c94-e680-4b2f-93ce-ef6b384b1922 Requested0, `Bootstrap Store busy`,
state6e40ec8b... Native abort подтвердил failed_before_cutover1/aborted,
причина «before contacting the keeper; runtime unchanged»; task89194e4a succeeded.
Старые Start/abort не повторять. Prepared-only stateeb94ffb7... headless
superseded (sidecar); **Start не отправлялся**, не использовать его.

**Текущая попытка** — state
`.winbridge/installed-updates/feff859a-4f4b-49db-9f86-bc7dc722bb87/state.json`,
keystandard-e83d0612-be9d-4981-81c8-77b59e9310a7, Desktop auto→save_and_exit.
Start отправлен ровно один раз, task9cf5fc94-0a43-4f35-b6d0-e165ad172410.
На bootstrap старого actor полноценные Info probes временно не запускаются;
readonly journal observer task/контекст
`observe-legacy-bootstrap-journal-feff-204-20261125` использует независимый updater,
не трогает Worker Store и читает latched attempt-result при early failure.
Readonly observer task44465852 подтвердил root2295a578-7f86-4ca5-9645-8d78bf23dcb0,
Preparing после155,550s, workerInfoQueried=false. Bootstrap старого actor пройден.
Обычный resume **того же** state уже запущен; Start не повторять. Это первая доставка в старый actor, не приёмка исправленного
self-hosted пути. Desktop12700 нужно сохранять/закрывать через штатный Save/Exit,
не завершать принудительно; он появился автоматически после отказа.

**Независимый observer сейчас работает:** launcher2948/run14, test worker2672,
incarnation7032e8c9. Временно generated fixture direct=true; вернуть byte-for-byte
SHAc00c690e... из
`.winbridge/updater/staging/production-standard-runner-204-20261125/original-generated-fixture.json`
после подтверждённого owned stop run14. Не использовать прежний run13 finish повторно.
Следующее: Windows проверка fix, доставка через independent runner (installed226d
сам ещё содержит mutex bug), затем self-hosted update/возврат и сохранение нового4ad task.

Ниже — исходный подтверждённый checkpoint до ordinary Standard; PID4828/2de/run13
**уже исторические**, актуальные процессы и операция указаны выше.

## Рабочая установка

`K:\_proj-26\winbridge\runtime`, source2de5d672699cd0c5b074789476d28f3bd1dfd83a,
manifestbc026b1cae6c21ae743a203c07680bf948d371214a15d6b90045e2ff4967f0b8.
Actual ws://192.168.44.204:1143 connected, PID4828 **вне Windows Job**,
generation170d5558-6dbb-4288-aeec-20851e1bd7f2.

- Journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94 сохранён; schema19/27.
- Installationba610a3a-a384-42cb-913e-e5aac3a7f16c и scope2e9ea5f8... прежние.
- Оба production config сохранены байт в байт (workerSHA df72ab30..., updater102c6079...).
- До нового старта SQLite DB и WAL обеих баз не менялись при замене файлов.
  Старый task54e6e45a через новый API вернул прежние786 bytes/SHA21bd6cb3...;
  новая задача2a1be776-8c26-4542-9465-50672873c778 прошла.
- `update-info` работает; activeUpdateId=null, recovery/maintenance ошибок нет.

Архив прежних binaries/installed-set/manifest-owned source и consistent SQLite backups:
`K:\_proj-26\winbridge\.winbridge\updater\archives\production-fixed-first-migration-204-20261125T213423728460Z`.
Это **разовая доставка файлов** для обхода ошибки установленного CE actor,
а не успешный Standard root. Journal roots не переписывались и commit не подделывался.
При откате не восстанавливать старую worker DB поверх текущих задач.
[Сценарий, ревью и доказательства](validation/production-fixed-migration-204-2026-11-25.md).

Рабочую консоль нового worker4828 оставить открытой. Старую остановленную
CE-консоль и завершённое bootstrap-окно можно закрыть. Desktop не запускался.

## Тестовый слот и лаунчер

Launcher2948/source7da12a3f остаётся ready, slot204/port1144.
`runtime-test-204`: source2de, incarnation7032e8c9-3d22-4319-954d-159b65e2b754.
Run12 обновлён/закреплён/штатно stopped со всей цепочкой worker/keeper/Job;
completed guard затем штатно reconciled. Migration runner run13 также **stopped**,
trackedUpdates=[], оба locks свободны. Generated fixture config восстановлен
**байт в байт**, SHAc00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0,
allowDirectCommands=false; две recipes fixture-success и fixture-flood сохранены.
Тестовые workers сейчас не должны быть запущены. Launcher окно оставить ready.

User Explorer bootstrap завершился, production-start-ready уже использован.
`Start-fixed-launcher.cmd`, Apply и продолжение **не повторять**.
Старый indeterminate run11 целиком сохранён в
`.winbridge/updater/archives/runtime-test-204-unconfirmed-982614f0-f963-494c-b879-db69ac355022`.
Его root982614f0 не объявлен committed. Старый incarnation1d8424f8 больше не live.

## Что проверено в текущем этапе

1. Standard D1024→2de через Debian operator: root40542a83-461f-40e7-8e11-53031e65ed64,
   committed/worker_confirmed/keeper, новый worker actual connected.
   State `.winbridge/installed-updates/8601dfdd-4750-498a-afaf-dd7584618a6e/state.json` — succeeded.
   Полный TaskRecord и2,097,181 bytes output task49539eaf сохранены; SHA совпал.
   Новая задача2bb9f52e прошла; launcher track/owned stop всей цепочки прошли.
2. Normal IPC использует1MiB и normal10s/caller budget, а не private64KiB/3s.
   При ревью устранены также скрытый3s connect timer и aliased private idle query.
   PID binding/границы private channel/startup grants сохранены, запросы не повторяются.
3. Linux4 normal tests, actual Windows5 transport tests, Windows10 launcher tests,
   MSVC Clippy transport/worker, operator16 Python tests и scaffold484 прошли.
   Перенос файлов проверен ещё3 Windows rehearsal tests; production API/history/new task прошли.
   Main33/full GUI заново не запускались. Ранний VerifyingLocal Recover нового launcher
   проверен unit/capability тестами; отдельный intentional native fault не создавался.
4. Native этапы заняли587,715s: build175,191s, замена файлов131,042s,
   запуск локального сервиса19,397s. [Измерения и пределы](validation/activation-normal-ipc-204-2026-11-25.md).

Shared evidence: `WinBridge/activation-normal-ipc-204-20261125/`:
`production-fixed-files-installed.json`, `production-fixed-finished.json`,
`run12-stage-times.json`, `run12-tracked.json`, `normal-connection-budget-v3-report.json`.
Local proofs/tasks/scripts: `.winbridge/review-204-2026-11-23/`.

## Следующий вертикальный сценарий

Обычное **production Standard обновление fixed2de → актуальный main** через
`scripts/update-installed.py`, с независимым runner и сохранением текущей истории;
затем совместимый возврат версии и cold restart. Перед Start подтвердить target,
исходную установку и возможность наблюдать ту же попытку независимо от target worker.
Run12 уже подтверждает Standard на fixed baseline, но не этот production сценарий.
Текущий production2de ещё не содержит последнего connect-budget/launcher-idle follow-up;
тот проверен на Windows и находится в исходниках, это не повод повторять legacy migration.

Важное сейчас: работающий install→confirm, сохранение актуальных данных и доступный
откат, одно наблюдаемое выполнение при потерянном ACK. Отложено: общий recovery
framework/process observer, новые службы, универсальный downgrade схем и оптимизация
каждого filesystem scan до рабочего ordinary production сценария.

[Исторические checkpoints](handoff-history-204-2026-11-25.md).
