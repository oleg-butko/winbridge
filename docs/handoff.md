# WinBridge: текущая точка продолжения

25 ноября2026, .204. **Исправленный worker работает в production и подключён.**
Fixed native update в тестовом runtime прошёл с сохранением2MiB output;
первая доставка исправления в legacy production выполнена отдельно, автоматически
после уже сделанного пользователем Explorer запуска. Новых ручных команд не требуется.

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
