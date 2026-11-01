# Два последовательных обновления: следующий вертикальный сценарий

Main32 закрыт run20261101-212201-5d14c644 (см. handoff). Первый пункт ниже
выполнен; полный Main33 и native proof второго workflow пока не завершены. Актуальный
прогон находится в [handoff](../../handoff.md). Production worker обновлять для
подготовки этого изолированного теста не требуется.

## Что именно ещё не доказано

Main32 проходит W0 → coordinator A → W1 → keeper K0; W1 через K0 создаёт
coordinator B, затем fixture явно останавливает B до source effects. Root нового
update остаётся Requested до Stop и становится FailedBeforeCutover после Stop.
Это не второй workflow. В следующем сценарии B должен действительно обновить
W1 до W2, а K0 — завершиться после освобождения своего дерева и output readers.

Имена обозначают роли: coordinator A и K0 — один процесс до/после retirement;
coordinator B и K1 — следующий процесс. Новые процессы keeper при retirement
не создаются. Объекты Job/процесса/владения сохраняются в исходном владельце;
SQL rows и архивы не используются для восстановления физического разрешения.

## Последовательность реализации

1. Закрыть Main32 независимым reader, повторным чтением ready files и actual
   cleanup. Сохранять failed runs как failed. Original budgets3s/10s/240s не
   увеличивать; наблюдение того же RPC после потери ответа не повторяет эффект.
2. Добавить opt-in Main33, сохранив Main32 и его explicit Stop как отдельную
   регрессию. Ввести третий clean source pin C: A → B → C. Первый пилот может
   менять только документацию между snapshots, но каждый build/source/manifest
   связывается со своим pin. Не подменять C значением глобального target B.
3. Выделить reusable fixture context: exact SupervisorRecord/private client,
   root/runtime/state paths, current update/request, baseline history и effects
   project. Current modules читают первый supervisor-control.private и требуют
   глобальные counts0/1 в worker_journal_activations: это предположения первого
   поколения, их нельзя переносить на второй запуск. Сохранять immutable
   baseline всех прежних rows; требовать ровно один новый receipt текущего
   update и неизменность прежних, а не ослаблять assertions до count>=1.
4. Main33 parent может вести B через уже выданный ему private client после
   подтверждённого live bootstrap/Handoff. Это тот же authenticated IPC, которым
   существующий native parent управляет A после W0 exit. BootstrapValidation
   продолжает удерживать original SupervisorHandle B; не создавать новый handle
   из spec/PID/SQL. В server authorize только Handoff требует exact parent PID,
   остальные действия проверяют nonce и собственные versioned physical/SQL guards.
   Поэтому для этого fixture не нужен новый long-running task внутри W1 или
   новый public mutation RPC. Повторить команды baseline/preimages/source/build/
   artifacts/health/support/drain с observe-only ожиданием; exact action versions
   остаются существующими. Не переносить многоминутную сборку в poll resident
   mailbox. Для будущего production orchestration выделить driver из уже
   проверенного пути отдельно от native parent. Он не должен удерживать Arc W1
   после принятого shutdown и сохранять тем самым instance lock.
5. Выполнить second source/build/health/drain/shutdown W1 один раз. Observer
   сохраняет каждый accepted command, revision и PID/birth до ожидания ответа.
   После потери ACK — только наблюдение того же owned actor. Backup и runtime
   replacement остаются под теми же физическими/SQL/file guards.
6. До превращения B в K1 подтвердить, что исходный query-only predecessor
   handle наблюдает exit K0. K0 сам ждёт exact W1 exit, пустой original Job и
   завершение обоих readers. Coordinator B не должен находиться в K0 Job или
   task domain. Подтвердить W2 Ready/StateOwned/writer/service/controller/lifetime/
   independent Active, затем retirement B → K1 и normal task через W2.
7. Добавить independent Main33 reader с обязательными negative audits; затем
   один настоящий Windows run в том же stable runtime-test-204 на actual1144.
   На стороне пользователя рабочий worker запущен, desktop не нужен, окон нет.
   После terminal — actual owned cleanup/archive, рабочий worker оставить.

## Какие факты требовать в результате

- Два разных update ID, exact source pins A/B/C, monotonic installation owner
  epochs, immutable request/operation keys и initial journal incarnation.
- Физически наблюдаемые PID/birth A/K0, W1, B/K1, W2. Для каждого live role —
  реальный Job membership, а не сериализованное заявление о нём.
- K0 остаётся живым при B Ready. После W1 exit K0 не завершает B/W2; его Job
  пуст и readers finished до собственного exit. Проверка использует сохранённый
  original handle, без повторного открытия по одному PID.
- B не получает право создать следующий keeper, пока predecessor K0 жив или
  исход его завершения неизвестен. Нельзя считать исчезновение IPC exit proof.
  В каждый момент не больше двух процессов, удерживающих keeper/Job custody;
  coordinator, ещё не ставший keeper, показывается отдельной ролью.
- Две independent Active confirmations и два ровно один раз записанных
  receipt. Старые history/output/request dedup rows неизменны, кроме явно
  контрактных owner epochs и новых transitions. Один deduplicated task effect
  до/после обновления и queued task переживают принятый drain по текущей policy.
- Отдельный nonowned sentinel process переживает managed shutdown/cleanup.
  Fixture guardian управляет только зарегистрированными test descendants.
- Отчёт, ready marker, source archives, test selector и build identities
  связываются независимо; полнота pipeline не выводится из одного Passed=true.

## Что можно вести отдельно

`feat/native-run-report-reader-203`: read-only разбор verified ready reports,
сравнение этапов/build/test durations, связанный список task/PID/role и безопасные
указания после terminal. Не требует новых worker contracts или сетевого exe.
Reader должен отказывать при неполном/изменившемся manifest и не превращать
частичный результат в full pass. Такая ветка слабо пересекается с Main33.

`perf/updater-history-read-203`: только измеренные transaction-local чтения
historical graphs, одинаковые результаты и corruption regressions. Не вводить
cross-transaction grants/cache и не исключать orphan/history checks. Сначала
профиль реального журнала, затем изменение. Это может стать нужно при росте
числа поколений, поскольку B startup уже имеет небольшой запас original10s.

Публичное управление update через CLI/MCP, U2 fault matrix, U3 desktop/tray/
уведомления и U4 установленное самообновление остаются последующими задачами.
Пройденный Main33 сам по себе не включает их и не заменяет release gate.


## Подготовка истории поколений: source only

Подготовлена часть шага3 в native fixture activation_writer/activation_service.
Новая `snapshot_retaining_prior_activations` исключает только activation row
текущего update ID, а все прежние rows включает в тот же readonly SQLite
transaction/digest. Проверка остаётся 0 receipts до writer и ровно1 после него
для текущего update; typed receipt lookup, stale authority rejection и остальные
history/output/policy checks сохранены. Legacy snapshot API продолжает прежний
контракт для существующих отдельных readers.

Portable real-SQLite regression прошёл: synthetic prior/current receipts,
изменение каждого прежнего поля/ID, удаление старой строки, лишняя строка,
NULL update ID, смена schema shape/отсутствующая таблица и точная policy epoch
normalization. Synthetic receipt contents не являются activation proof или
разрешением. Windows target Clippy -D warnings для update_shutdown и
journal_history прошёл. Production code/contracts/schema не менялись.

Изменение НЕ входит в frozen Main32 sourceb0256c3→5c2d618 и не влияет на
running task52dc70f8. Его actual Windows execution ещё не проверено; оно войдёт
в следующий frozen Main33 source с тем же mandatory history test. Остальное
из шага3 (явный supervisor context), шаги4–7 и второй workflow остаются впереди.


## Уточнение после ревью orchestration

Повторный `FixtureLayout::bind` с BuildIdentity W1 недопустим как сокращение:
original reservation/lease source A остаётся у native parent, а runtime уже
содержит B. Не подменять build identity A в W1, не переписывать marker и не
ослаблять его guard. Main33 parent использует свой исходный pinned layout и
явный context B/private client, а сервер B сохраняет реальную authority.

Native private clients двух путей имеют разную исходную форму: первый
`SupervisorHandle::validation_private_client` возвращает v15/ObserveStateBackup/
current revision; bootstrap client публикуется раньше Start как v1/Observe/
revision0. Context должен проверять launch/token SHA и явно строить нужные
version/action/current revision по actual confirmed supervisor record. Нельзя
считать старый revision0 разрешением на mutation или молча читать первый
supervisor-control.private при выборе B.

Также Main30/Main31 имеют постоянные task keys/marker names. Для второго
поколения нужны отдельные scoped effects, а replay первого saved submission
проверяет dedup между W1/W2 отдельно. Изменение исторических Main30/31 selectors,
контрактов либо archived proof readers для этого не требуется; Main33 получает
explicit generation-specific context/reader и сохраняет legacy defaults.


## Клиент подтверждённого поколения: source only

Добавлен test-only Client в tests/support/supervisor_client.rs. Он связывает
nonce с launch ID/token SHA подтверждённого Active/revision3/known process,
принимает private clients двух существующих форм и строит команды с current
revision. Ошибка не содержит nonce; тип не имеет Debug/Serialize. Это metadata
для уже разрешённого IPC, не SupervisorHandle/OS grant и не восстановление
процесса из SQL. Server authorization/physical/SQL guards неизменны.

Next-bootstrap fixture использует Client для explicit Stop вместо ручного
изменения pre-Start request. Два portable tests проверяют оба origins и11
negative cases (foreign nonce/launch, future revision, wrong command/version,
unconfirmed phase/revision/process/schema и injected worker command). Они и
real-SQLite history test прошли; MSVC Clippy -D warnings update_shutdown и
update_fixture_context прошёл. Первый compile теста потребовал явной type
annotation SupervisorRecord; исправлен до успешных проверок.

Это подготовка общего context, не завершение Main33. Root/private path и
per-generation effects ещё надо передать в reusable fixture modules; новый
Main33 profile/third target/second workflow/keeper retirement ещё отсутствуют.
Изменение также НЕ входит в frozen running Main32 b0256c3→5c2d618. Следующий
native source должен включить оба новых portable tests в обязательную группу,
а independent reader — проверить selection/single execution/clean source pin.


## Независимые роли трёх source pins в reader

Main32 request для B указывает тот же target, из которого уже работает W1:
source effects намеренно не запускаются. Поэтому его legacy verify_bootstrap
сравнивает и requesting worker BuildIdentity, и request.source с одним target.
Для Main33 это было бы неверно: requester/installed source = B, requested source
= C, fixture producer = A. Проверять их тремя отдельными параметрами. Expected
baseline manifest/config/build binding берётся из W1/B, а новый package и его
candidate receipt — из C. Same-Rust docs-only pins допустимы для первого пилота,
но source/build identities всё равно разные.

Нельзя прогонять второй workflow proof через Main32 explicit-Stop verifier:
тот требует Requested до Stop и FailedBeforeCutover после него. Для Main33
переиспользовать first workflow/keeper prefix reader, отдельно проверить live
bootstrap B и second pipeline B→C. Извлечение common bootstrap-creation checks
делать после terminal audit текущего frozen Main32, сохранив его старые defaults
и обязательные negative audits. Полноценный Main33 должен проверять собственный
exact selector, третий archive, generation-specific effects и cleanup, а не
присваивать существующему Main32 второй смысл по наличию необязательного поля.


## Явный контекст подключён к native-модулям: source only

Test-only Generation хранит SupervisorRecord, bound Client и namespace текущего
update. Все reusable backup/replacement/activation/controller/lifetime/Active/
keeper modules теперь получают этот context. Initial case явно читает первый
private file только для declared final-backup сценария; legacy cases без private
client не могут отправлять через context команды. Bootstrap B создаёт next context
со своим private request, без fallback к первому файлу и без нового OS handle/
writable journal из history. Public protocol/schema и physical guards прежние.

Serialize Generation выводит только прежний SupervisorRecord, без nonce и без
дополнительных report fields. First generation сохраняет старые task keys,
command marker filenames и report paths; next generation получает UUID-scoped
keys/markers и `generation-<update-id>` для локальных test reports. Active/keeper
commands и user-pause observations используют этот scope. Directory создаёт сам
owned native parent; metadata context не создаёт файлы или разрешения.

Ревью нашло inherited test hook: новый activated worker раньше сохранял
WINBRIDGE_SHUTDOWN_MAIN_INPUT/SHA256 от W0. Его следующий backup helper вызвал
бы FixtureLayout::bind с BuildIdentity W1 и отказал по чужому original input;
ослаблять этот guard нельзя. Windows private activation entry в feature
update-validation теперь удаляет только эти2 vars из своего процесса до запуска
receiver. Normal W0 Main, его explicit backup fault cases и отдельные generation-
aware bootstrap/finalization hooks неизменны. Default production build этого
кода не содержит. Actual second backup на Windows ещё предстоит проверить.

4 portable client/context tests +1 real-SQLite history test passed; MSVC Clippy
-D warnings для winbridge-worker binary/update_shutdown/update_fixture_context
passed. Проверены legacy serialized bytes, отсутствие nonce, scoped keys/files,
невозможность implicit client fallback и traversal через update ID. Clippy
сначала отклонил duplicate module import; исправлен одним общим module, без
allow-lint. Все изменения пока source-only; не повторять пройденный Main32 ради
самого refactor — Main33 должен исполнить first prefix и второй workflow вместе.

Следующие integration risks: old afterOwnedExit helpers требуют неизменный whole
worker DB/authority одного поколения. Их нельзя подделывать или ослаблять, чтобы
принять два workflow. Main33 должен отдельно сохранить first immutable prefix и
проверить historical receipt/row preservation при новых expected epochs/rows;
latest-generation cold checks применяются к W2. Store::journal_activation_receipt
уже умеет historical receipt при более позднем authority epoch и не выдаёт permit.
