# Recovery9038: Requested bootstrap с незавершённым Intent

26 ноября2026/.204. Прототип в `feat/abandoned-bootstrap-recovery-204`.
Production по-прежнему b48/worker5068, journal48f843d5; root9038f0f0-4134-4e7d-8592-ae0c4e7dccbd Requested0,
supervisor Intent0 без process/Spawned receipt. Native readonly taskdc6cfdcd
подтвердил ownerEpoch10=spec.parentEpoch10. Не повторять update Start/abort.

Цель — сохранить все tasks/output и runtime b48, архивировать обе базы через
SQLite backup API, завершить только неудачную попытку и холодно запустить b48.
Затем обычным updater установить код57b с неизменяемым domain и проверить
обновление/возврат. Это не восстановление старой worker DB и не fake commit.

## Транзакция

Trusted Rust `retire_bootstrap_after_offline_cleanup` меняет Requested0→
FailedBeforeCutover1 и Intent0→Stopped1 атомарно. Immutable reservation и Intent
receipt остаются прежними; source/runtime/worker journal этот метод не пишет.
Проверяются actual root/request/supervisor, installation/scope, отсутствие более
поздних supervisor receipts и весь readiness graph. Physical callback вызывается
до транзакции и перед COMMIT; он не должен ждать Worker mutex.

Это узкий repair первого следующего owner epoch (11 для текущей попытки).
Другие epochs отвергаются; schema27 owner rules не ослаблены. Не заявлять этот
прототип универсальным crash recovery. После потерянного COMMIT ACK читать тот
же root/receipt, не повторять изменение или acquire_owner автоматически.

Пять Linux SQL tests прошли: atomic retirement/history, rollback обоих records
при отказе physical checkpoint, другой epoch/request/revision, later receipt,
сохранение полного readiness gate. Synthetic graph fixtures отдельно проверяют
транзакцию через installation_info; public production метод всегда вызывает info
с проверкой unresolved finalization. Это не native process proof.

## Native граница и упаковка

Example `recover_bootstrap_204` не устанавливается в runtime и не добавляет RPC.
Он принимает только --inspect или --retire EXISTING_VERIFIED_ARCHIVE, fixed .204
production/root9038. --inspect ничего не меняет в worker/journal. --retire требует:

- проверенные config/installed-set/source и backup hashes/integrity;
- пустой original activation Job и execution domain, exclusive worker-state lock;
- Desktop launch gate (сначала сохранить/закрыть Desktop5308 обычным Exit);
- эксклюзивные write/no-sharing handles исходного keeper image и candidate image,
  с прежними FileId/SHA: они исключают существующий image mapping и новый запуск;
- тот же worker journal incarnation и отсутствие прежнего recovery-write-intent.

Физическое свойство exclusive-image проверяется отдельным Windows test на копии
собственного local-only test executable: live child блокирует pin; после exit pin
доступен, а новая process creation под ним отвергается. Ни network/firewall, ни
production процессы этот test не трогает. Native gate ещё нужен.

Нужна PowerShell-обвязка: backup до первой записи, pause admission/dispatch,
подтвердить idle, закрепить original PID/birth handles, остановить только их,
вызвать --retire и подтвердить exact failed/stopped, затем cold restart и вернуть
прежний queue mode по той же revision. При неизвестном результате не повторять.
Работающий test launcher204 production не запускает: при необходимости один
готовый recovery launcher вне Job давать только после проверки всего пакета.
Системные настройки, firewall и Job policies не менять.

71 keeper/SQL tests passed (12,88s), Windows MSVC all-targets Clippy прошёл.
Native readonly preflight подтвердил epoch10/parent10 и прежний Requested0/Intent0.
Статус: SQL gate и cross compilation пройдены; actual Windows physical tests,
PowerShell package и реальное восстановление ещё не завершены.


## Первый Windows gate и follow-up

Task9b2e4b5b: SQL5 passed, exclusive-image native1 passed/1 fixture ignored.
Но readonly --inspect у helper5ad упал с stack overflow на реальном глубоком graph;
production не менялся. Исправлено тем же command-thread stack8MiB, что уже принят
в штатном updater CLI. Старый helper5ad не использовать для восстановления.

Добавлен fixed --start после подтверждённого failed/stopped и пустых Jobs: только
прежний b48/config, creator и ребёнок должны быть вне Jobs, без breakaway/shell.
Stdout/stderr передаются непосредственно как file handles, без зависимости от
PowerShell pipes/жизни окна. Native test закрывает parent Child/stream handles
до разрешения ребёнку писать и проверяет оба output-файла и actual child exit.
Spawn latch и actual PID/stamp сохраняются до ожидания подключения; нового Start
после неизвестного исхода нет.

PowerShell coordinator сохраняет/закрывает Desktop только через обычный user Exit,
держит совместимый byte-range launch gate перед остановкой original worker/keeper,
создаёт обе consistent backups до queue pause, закрывает admission/dispatch,
проверяет отсутствие work и actual execution-domain processes, закрепляет PID/birth/
image handles до terminate, подтверждает failed/stopped и холодный actual child.
После сверки всех исходных tasks/output возвращает running по exact queue revision.
Первый native parser/C# gate4f2026c4 passed; readonly Windows idle подтвердил0
active tasks/imports/workflows/applications. Python2 tests passed: committed WAL
попадает в backup, archive не перезаписывается, ready application блокирует stop,
новые tasks допустимы, изменение старого output отвергается.

Этот код всё ещё в отдельной ветке. Нужны повторный Windows gate с исправленным
stack/file-output и реальный --inspect перед подготовкой frozen пакета. Рабочая
установка не остановлена/не изменена. Универсальное восстановление других epochs,
потери питания между owner acquisition и COMMIT, frontend recovery UI отложены;
данные/архив и rollback должны остаться доступны, а успех не обещается заранее.


## Windows v2: gates пройдены, production ещё не восстановлен

Native taskd6c56486-4edd-4dab-b890-2a29cea08416 succeeded, source6969c8fb,
helperSHA60322b3086ab1d52f5b25134f9fb2551c617c1e3c430f47a7cb412f8e3c97d57.
Два native tests прошли: image exclusion и file-output после drop parent handles;
два ignored entrypoints запускаются как owned children этих tests. Сборка tests5,50s,
сами tests1,11s; сборка helper4,81s. Повтор SQL gate не требовался: body/fixtures
не менялись после native5 passed на5ad. Mirror copied5/reused1230, verify1,91s.
Readonly --inspect прошёл: requested0/intent, epoch10/parent10,
executionDomainEmpty=true, desktopAbsent=false, Sourceb48. Stack исправлен.
Windows free18,70GB→18,55GB. Report `bootstrap-recovery-native-report-v2.json`.

Review coordinator: оба native stdout/stderr читаются одновременно, native ошибки
сохраняются в архив. Live child не перезапускается по observation timeout.
Pause ACK unconfirmed разрешается readonly Observe commandId. Перед остановкой
проверяются SQL statuses (включая application ready), activeTaskCount и actual
execution domain; после cold start — actual PID/birth, generation, context,
config SHA/build и connected к .204:1143. История сравнивается до resume очереди.
Пакет ещё нужно заморозить и проверить через -InspectOnly; запуск Apply не делался.


## Frozen пакет доставлен; ожидается запуск пользователем

`K:\VMs\shared\WinBridge\recover-bootstrap-204-9038-20261126\Start-recovery-204.cmd`.
Local staging `.winbridge/updater/staging/recover-bootstrap-9038-204-20261126`.
Native helper6969/SHA60322b30..., coordinator901d/SHAf0a9bf4a..., PythonSHA6b468128....
Файлы локально закреплены hash checks; launcher использует реальный portable
PowerShell `K:\_portable\_utils\ps765\pwsh.exe`, без изменения execution policy.

Delivery task6ee9f43c-6127-4fa5-9f06-f70a68adfbd3 succeeded. Frozen coordinator
реально вызван с -InspectOnly, C# и новая обработка stdout/stderr работают;
requested0/intent/epoch10, domainEmpty=true, Desktop присутствует. Shared
package-inspection.json/ready.json подтверждают проверку пакета, не Apply.

Пользователю отправлен запрос: выбрать в трее «Завершить интерфейс…», открыть
CMD из Проводника; worker и TEST launcher не закрывать вручную. Запуск нужен
вне Job: установленный test launcher управляет только тестовыми слотами.
Применение ещё не наблюдалось; не повторять старый update Start или native --retire
по тайм-ауту. Наблюдать тот же внешне запущенный процесс и новый archive
`.winbridge/updater/archives/recover-bootstrap-9038-*`.

После запуска native retirement и cold-start имеют отдельные create-only intents.
Сначала подтвердить RootFailed/SupervisorStopped, actual новый b48 PID/birth,
новую generation, прежний context48f843d5, history-verified.json и restore running;
затем отдельный обычный Standard устанавливает код57b. Нынешний пакет binaries
worker не заменяет. TEST2672/launcher2948/run14 остаются независимым observer.

## Полный пакет следующего штатного обновления подготовлен

Пока внешний recovery запуск ожидается, из отдельного чистого worktree main/d6e0b4c1
экспортирован полный source57b1c8d00519172a93ddfc8773dd13bc5e948b40 с built UI:
`production-standard-204-20261125/immutable-domain-main-source/winbridge-20261126T070423Z-57b1c8d-071a2337.zip`.
SHA256 `64bc013a206d5d14824de5401670095fcda02d1e5ae5f947e88bb6223bd8dfd2`,
manifest `9c55fc92c57a6379966230b354ad7c4f1c89e8d732662a902e6432d7c0e2cedb`.
Frontend собран заново; его исходники и lockfile совпадают с main. Readonly archive
verifier проверил все entries/manifest/hashes; отдельно каждый executable source
blob сверен с main, frontend bytes — с только что собранным web-dist. Dirty=false,
1232 files. Экспериментальный one-off recovery код в пакет не включён.
Debian свободно16,40GB. Это готовность архива, не native install/full gate.

Readonly observation task3c4d2b4d подтвердил отсутствие запущенного coordinator/helper
и новых recover-bootstrap-9038 archives. Production и TEST подключены к1143/1144;
recovery Apply ещё не наблюдался. Пакет57b не применять до завершения исходного9038.


## Recovery завершён через новый launcher

26 ноября: actual launcher27368, operation3139568c, cold b48/21444 connected.
Original coordinator ожидал EOF после exited helper; после проверки cold child
завершён по original PID/birth/image. Отдельный finish taskaecb08c0 сверил611
TaskRecords/5680 output rows и вернул running revision2. Retirement/start не
повторялись, worker DB не восстанавливалась. RootFailed1/SupervisorStopped1/epoch11.
Json follow-up и SQL/helper остаются в экспериментальной ветке; launcher package
API принят отдельно в main92431a09. [Приёмка](../../validation/launcher-service-packages-204-2026-11-26.md).
