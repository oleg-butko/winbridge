# WinBridge: текущая точка продолжения

26 ноября/.204: **подготовленный откат99421 завершён, B48 работает.**
Worker27948/birth134401672490635628, generation36baf30b-19fc-455e-99fc-a7c89a3c096b,
source b48f16e1, build e8970966..., manifest488daa2c...; connected .204:1143,
queue running, maintenanceError=null. Journal context48f843d5 прежний, worker
journal schema19/authority15. **611 исходных tasks и5680 output rows сверены
целиком**, старую task DB поверх нынешней не восстанавливали.

Нативная попытка main57b99421d13-d0dd-4d99-aac9-b88e89279e33 НЕ завершилась:
240s startup window истекло в10:33:27.520UTC, lifetime failure в10:33:27.973
(дельта453ms). Local IPC и controller успели подтвердиться, worker19636 завершился
до resident lifetime. Original statec16328fe-076a-476c-b7d3-ddba601fabc5 остаётся
историческим needs-inspection; **не resume/Start старого ключа**.

Архив `K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-99421-204-20261126-20261126T114316871260Z`
содержит оба текущих consistent DB backups, неудачные файлы/исходники, все более
новые updater control directories/history. Для рабочего updater восстановлен
согласованный snapshot epoch4 с двумя ранними committed roots; это offline
rollback, не fake commit99421. Worker task authority сохранена14 и штатно стала15
при cold start. Откат выполнил launcher, пользовательских команд не потребовалось.
Initial rollback остановился на незакрытом SQLite connection; phase-only resume
закрыл handles и закончил DB swap/lease release без повторного runtime copy.
Финальная проверка отдельно исправила путь Python; worker spawn не повторялся.
Task505ccf2b подтвердил completion. Shared receipt:
`recovery-99421-204-20261126/recovery-completed.json`.

Launcher27368/code81b13e38, TEST run15/worker25236 остаются независимым observer
на1144/context7032e8c9. Temporary generated direct policy сохранить до окончания
owned run15; original backup SHA c00c690e... вернуть после его штатного stop.
User разрешил в дальнейшем подготовленные откаты без новых вопросов (AGENTS.md).

**Следующее:** доставить обе исправленные worker/updater роли, затем повторить
Standard. Увеличение startup budget в коде main:480s для marker-capable target,
300s для старого SDK; верхняя граница600s, сохранённые окна не продлеваются.
89 activation+8 worker tests и MSVC Clippy passed; Windows taskea6e6336:
3 native tests passed/0 ignored и новый readonly marker query прошёл. **Установленный B48 supervisor по-прежнему использует старый default240s**:
не считать замену только candidate достаточной. First delivery исправленного
updater выполнять через проверенный outside-Job launcher с архивом/данными;
далее ordinary update и совместимый возврат. Никакого нового update Start пока нет.
После отката задача6d9d0066-bf13-438c-bd74-9ca2a24cdd0f успешно выполнена,
119 bytes/SHA64035264e38022be191f2249a8753b98c883c4b0c11d148c056c88c71203aeac;
полный TaskRecord/output baseline в `.winbridge/review-204-2026-11-23/post-rollback-99421-data-baseline.json`.
Текущее число tasks612. Полный следующий source package уже проверен:
`startup-budget-204-20261126/full-sources/winbridge-20261126T120533Z-9f8d10e-9e5c72c0.zip`,
SHA a9dcb57e6e682ecd1cc349cce08a8f4d98067d6299757c4835db729385ef3c6a,
manifest59e60ad5dd41916038628ff47eeb07cf1ac26fe45957d841e446263d4306c86d.
Code9f8d10e6; executable source blobs совпали с native-tested archive04137a1a...,
frontend inputs не менялись с57b, built UI включён. Это source package, не готовая
Windows установка. Active working tree теперь main; разовые helpers сохранены в
feat/launcher-reviewed-operations-204 и frozen Windows staging, не смешивать их с main.
[Разбор](analysis/activation-timeout-99421-204-2026-11-26.md).

25 ноября2026, .204. **Исправленный worker работает в production и подключён.**
Fixed native update в тестовом runtime прошёл с сохранением2MiB output;
первая доставка исправления в legacy production выполнена отдельно, автоматически
после уже сделанного пользователем Explorer запуска. Новых ручных команд не требуется.

## История bootstrap9038 до восстановления 26 ноября

Ordinary Standard226d→b48f16e1 **прошёл**, root2295a578-7f86-4ca5-9645-8d78bf23dcb0.
State `.winbridge/installed-updates/feff859a-4f4b-49db-9f86-bc7dc722bb87/state.json`
завершён succeeded: committed/worker_confirmed, keeper22452, actual1143 connected.
Worker5068, generation71ef4aba-9f69-4dee-a30d-5953ee097d4d,
build e897096640dd2de11d65d9420f6855cacb435f1e50456df9bfda219b07cf1254,
manifest488daa2c1324907c887fc052d4ed2085f620600dde7bbfc2b8e1d27ad427e21b.
Исходный journal48f843d5, installation/config сохранены. Все588 исходных задач,
5532 output rows/4,894,598 bytes сверены; новая задача4ad95faf целиком совпала
с baseline TaskRecord и126 bytes/SHAa9a2e66a... (не только статус).

Первую доставку выполнял независимый TEST runner: старый226d ещё содержит
ошибку staging mutex. На bootstrap читался только updater journal, затем тот же
operator resume. Desktop12700 штатно прошёл Save/Exit. Новых ручных команд не было.
Это **не** приёмка self-hosted запуска исправленного actor.

Self-hosted b48→226d отказал до cutover: root9038f0f0-4134-4e7d-8592-ae0c4e7dccbd
Requested0, state `.winbridge/installed-updates/3c2da7e9-38b4-446f-8f63-53819e63a2c7/state.json`,
key standard-8ff52d48-d384-46a0-bcb2-1ac8507bd871, `Bootstrap execution domain busy`.
Runtime остаётся b48/worker5068. Native abort taskbd3f694d отказал:
`No acknowledged original supervisor; preserve bootstrap/helper custody`.
**Не считать отменённым, не повторять Start/abort и не начинать новый key.**
Независимый observer14 использовался для диагностики; теперь штатно stopped перед перезапуском launcher (см. верх документа). Readonly SQL task4b877d60/ec84ba66
подтвердил **reservation=1, supervisor intent=1, только intent receipt**.
Следующее — проверить actual исходную keeper attempt/процессы и восстановить
эту попытку; Requested0 не доказывает отсутствия process creation.

В ревью найдены дополнительные nonblocking checkpoints в observe_keeper до/после
readonly discovery (оба вне updater SQL). Добавлен тот же bounded2s staging retry
и явные pre-probe/post-probe error labels. SQL callbacks/keeper capture expiry
не менялись. Linux11 focused и198 worker tests прошли/3 ignored; Windows MSVC all-targets
Clippy и fmt прошли.
Это follow-up **ещё не установлен и не проверен в native self-hosted цикле**.
Он сам по себе не доказывает устранение текущего отказа: reservation уже создана.
Management теперь сохраняет redacted bounded bootstrap-failure.json с phase,
startAttempted и существующими admission traces; ошибки admission/publish-spawned/
release-owner получили разные префиксы. Readonly process census taskccb6ecbd
видит только production5068/keeper22452 и TEST2672; процесса нового supervisor
на момент census нет, но это не доказательство отсутствия более раннего запуска.
По одному старому тексту нельзя уверенно
отличить post-COMMIT checkpoint от publish-spawned до записи SQL.

Рефакторинг domain: ветка `fix/immutable-execution-domain-204`, source57b1c8d0.
ExecutionDomain назначается один раз через OnceLock, без read mutex во время
CreateProcess/observations. Original identity/Job/Store checks сохранены.
Linux198 tests/3 ignored, MSVC Clippy, actual bundled Windows12 tests passed,
task5db248fd; сборка53,03s/tests1,62s. В production **ещё не установлен**.
[Ревью и proof](analysis/immutable-execution-domain-204-2026-11-25.md).
Следующий шаг — native восстановление исходного9038, затем доставка fixed57b
и повтор обычного update/возврата. Не путать unit gate со сквозной приёмкой.

Перед recovery readonly census task745d77af подтвердил606 terminal tasks,
imports/workflows/applications пусты, все5 worker update leases released/inactive.
**Production Desktop5308 жив** (создан01:53:30UTC). Не останавливать keeper/его
Job до сохранения Desktop: он мог унаследовать этот Job. Обновление9038 ещё
не дошло до Save/Exit. Production worker5068 подключён. TEST2672/run14 позднее штатно остановлен для замены launcher (см. верх документа).

Следующий практический этап: узкий recovery Requested0+supervisor Intent без
Spawned receipt, с архивом через SQLite backup API и сохранением TaskRecord/output.
Нужны native proof завершения исходных процессов/отсутствия candidate child и
освобождения locks; затем атомарно отметить именно неудачу root и retire Intent,
сохранив immutable reservation/receipts. Это не commit и не откат worker DB.
Существующий cold completed-restart guard требует activeUpdateId=null, поэтому
просто перезапустить worker сейчас нельзя. Работающий test launcher умеет только
тестовый слот: не подменять его config на production и не обходить Job restrictions.
Сначала подготовить/проверить recovery package; только затем, если необходим
внешний запуск вне Job, объяснить точную причину и дать один готовый launcher.
Не тратить следующий этап на повторное расследование старого PID/CPU.

Native archive57b в `immutable-domain-source` имеет includesBuiltUi=false,
предназначен только для unit gate. Для installed update нужен новый проверенный
full source archive `--include-built-ui`; cache/native test binary не является
проверенным installed-set candidate.

Code review fix: Busy отличается от poison; bounded2s retry только вне updater SQL,
SQL callbacks сохраняют nonblocking try_lock и проверку исходного Active owner.
Linux198 passed/3 ignored; actual bundled Windows12 passed; MSVC Clippy passed
без bundled (для bundled cross в Debian отсутствует lib.exe).
Ранние неудачные keys323e9a3f/8e665eac штатно aborted до cutover, не повторять.
Prepared-only headless stateeb94ffb7 superseded, Start не отправлялся.

Высокая CPU worker226d74,816% одного ядра воспроизведена; пробник не снимал
Desktop census на границах, поэтому изолированный idle не доказан. Позднее найден
Desktop12700, автоматически запущенный failure presentation. Причина CPU ещё
не установлена; сначала закончить self-hosted приёмку, затем измерять отдельно.

Независимый observer: launcher2948/run14, test worker2672, context7032e8c9,1144.
Generated fixture direct=true временно; после подтверждённого owned stop run14
вернуть exact original SHA c00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0
из `.winbridge/updater/staging/production-standard-runner-204-20261125/original-generated-fixture.json`.
Не использовать старый run13 cleanup. Перед stop дать маленький fixture-success,
чтобы старый launcher не переполнил свой64KiB Info probe; историю не удалять.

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
