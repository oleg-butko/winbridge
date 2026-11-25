# Production: первая доставка исправления normal IPC

25 ноября2026, .204. Рабочий runtime CE заменён на fixed2de, новая версия
actual connected к1143. Доставка завершена без новой ручной команды после уже
сделанного пользователем Explorer запуска `Start-fixed-launcher.cmd`.

## Почему потребовался отдельный перенос

При cold Standard установленный CE actor сам содержал ошибку private64KiB/3s
на normal worker IPC; incoming ZIP не исправляет уже работающий actor.
Поэтому сначала проверен настоящий Standard fixed D1024→2de в отдельном runtime,
включая TaskRecord и2MiB output. Затем выполнена разовая доставка проверенных
файлов в production. Новый journal root/commit для неё не создавался.
Это не доказательство ordinary production Standard после миграции; он следующий.

## Действия и результат

- Full candidate2de/sourceBC026b1c проверен native inspect-candidate-files и
  check-worker-config. Production installation/scope, оба config SHA, previous
  installed set и source manifest закреплены. Windows rehearsal3 tests:
  сохранение всех DB bytes/unknown files/restorable preimages, отказ unowned
  collision и changed image до изменений. Отдельный readonly preflight прошёл.
- Launcher2948 подтвердил stop всей updated цепочки run12; completed guard
  штатно reconciled. Независимый временный runner run13 использовался только
  для legacy migration, затем stopped, оба locks свободны, generated fixture
  policy возвращена байт в байт к SHAc00c690e.../allowDirectCommands=false.
- Exact worker2932/birth134401057525952230 штатно завершился по Ctrl+C в его
  отдельной консоли; retained handle подтвердил exit. Неожиданные console members
  запрещались. Оба production OS locks удерживались при замене.
- Первое Apply остановилось **до запуска installer**: PowerShell native invocation
  после FreeConsole получил invalid console handle. Файлы/базы оставались прежними.
  Отдельное продолжение использовало ProcessStartInfo с двумя redirected streams,
  проверило отсутствие files-install-intent и не повторяло остановку.
- До первой замены сохранены прежние5 runtime files, manifest-owned source и
  обе consistent SQLite backups через backup API с explicit close. Неизвестные
  source files не удалялись/не перезаписывались. Архив:
  `K:\_proj-26\winbridge\.winbridge\updater\archives\production-fixed-first-migration-204-20261125T213423728460Z`.
- Заменены4 verified executable и installed-set с прежними installation/scope IDs,
  новый source проверен. Обе текущие DB/WAL сохранились **побайтово**, DB rows не
  редактировались. Config не менялся. Native verify-runtime/verify-source прошли.
- Сигнал только после проверок/освобождения locks разбудил уже ожидавший bootstrap.
  Он независимо перепроверил runtime/source/IDs/отсутствие active root/процессов и
  однократно запустил worker вне Job. Фактическое соединение, а не firewall rule,
  подтвердило доступ к .204:1143.

Production: PID4828 вне Job, generation170d5558-6dbb-4288-aeec-20851e1bd7f2,
source2de5d672699cd0c5b074789476d28f3bd1dfd83a,
manifestbc026b1cae6c21ae743a203c07680bf948d371214a15d6b90045e2ff4967f0b8.
Incarnation48f843d5 прежний, schema19/27, installationba610a3a/scope2e9ea5f8 прежние.
Active update=null; update-info работает, recovery/maintenance ошибок нет.

Исторический task54e6e45a прочитан через новый API: succeeded/0, прежние786 bytes,
SHA25621bd6cb34f7f48edc10e80d130d81ce3cdc07b9810b86a592569e7e9ae5f3e5d.
Новая production задача2a1be776-8c26-4542-9465-50672873c778 прошла.

## Ревью и ограничения

Критично сейчас: независимый наблюдатель/runner, фактический exit/locks до замены,
полные preimages, сохранение **текущих** данных, verified delivery и actual connection.
История updater не переписана под ложный успешный Standard.

Общий recovery framework, новый native observer и ускорение каждой проверки
отложены. Последний source follow-up normal connect budget/launcher idle прошёл
Windows5 tests/MSVC Clippy, но production2de его ещё не содержит. Переход к нему
следует проверять обычным fixed Standard, без повторения разовой legacy доставки.
Main33/full GUI здесь не повторялись. Desktop не запускался, звук не включался.
Для отката прежние binaries/installed-set/source доступны в архиве; текущие
worker/updater DB сохранять, не восстанавливать архивные DB поверх новых задач.

Evidence shared `WinBridge/activation-normal-ipc-204-20261125/`:
`production-preflight.json`, `production-fixed-files-installed.json`,
`production-fixed-finished.json`. Локально `.winbridge/review-204-2026-11-23/`:
Apply task042a59f3 failed до установки, continuation6d056790 succeeded,
finish994fd84d succeeded, history proof `fixed-production-history-proof.json`.
Конкретные one-off scripts/intent/stop proof/native verification остаются в
`.winbridge/updater/staging/production-fixed-first-migration-204-20261125` на Windows.
