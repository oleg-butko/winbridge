# Два последовательных обновления: следующий вертикальный сценарий

**2026-11-05/.205: Main33 closed.** Saved actual Windows run20261104-144804-2a1f32ce
прошёл оба workflow; independent audit102 negatives/10 marker negatives и143 files
twice подтвердил полный isolated proof. [Результат, reader fixes и оставшиеся
границы](../../analysis/updater-main33-completed-205-2026-11-05.md).
Далее — remaining U2 production admission/management/faults, U3/U4/public install.
Ниже сохранён исходный план и последовательные source-only checkpoints; их
формулировки «не завершены» исторические.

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
   регрессию. Ввести третий clean source pin C: A → B → C. После исключения документации из build identity snapshots должны различаться
   реальным build input. Для изолированного пилота использовать versioned test
   marker; docs-only/empty commits не создают новое поколение. Каждый
   build/source/manifest связывается со своим pin. Не подменять C значением глобального target B.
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


## Второй pipeline собран, native admission пока CLOSED

После2d1600c next_bootstrap разделён на begin и legacy execute/Stop. begin
сохраняет original B query handle и original K0 query handle; возвращает bound
Generation и creation evidence. Requested source передаётся отдельно: baseline
остаётся B, request.source может быть C. Legacy Main32 execute сохраняет прежние
report keys и explicit Stop/FailedBeforeCutover check; не требует второго target.

GateInput получил optional secondTarget {source,archive}. Setup проверяет имя,
полный archive SHA и отличие C от A/B, копирует package C в owned local packages.
Old profiles по-прежнему не могут запускать второй workflow: общий native entry
явно отклоняет secondTarget до setup. Новый Main33 selector/PS/runner/verifier
ещё НЕ зарегистрирован. Удалять этот guard ради ручного запуска нельзя; сначала
нужны все pending safety checks и независимый admission выбранного профиля.

second_workflow::execute ведёт уже подтверждённый B по существующему IPC:
7 baseline →8 preimages →2 source →3 build →5 artifacts →10 health →18 support →
19 compatible drain →15 shutdown/export →backup/files/replacement →existing
receiver/writer/service/controller/lifetime/independent Active/keeper modules.
Каждый mutation frame отправляется один раз; сначала сохраняется intent, после
write — отдельный sent fact без nonce. Потеря ACK приводит только к typed observe.
Ни один loop не продлевает original3s/10s/240s. Перед каждым I/O проверяется тот
же retained B process handle, а не новый процесс с похожим PID. Transport errors
сохраняются bounded для диагностики. Scope/schema adapter запрещает effect
commands как observations, foreign launch/update и отсутствующие required blocks.

Новый код ждёт original W1 exit и K0 exit по retained handles, требует original
keeper exit event с Job.empty/readers finished и делает отдельный OS Job empty
query по verified first activation identity. B должен остаться жив. Затем
переиспользуются existing backup/replacement/activation/finalization/keeper steps
для W2; проверяется journal incarnation, ровно+1 worker authority epoch и stale
cached authority. Во время backup не удерживается лишний SQLite reader; stale
reader для последующей проверки открывается после consistent backup.

Подготовлена first/second cold-finalization ветка после закрытия guardian Job.
Уточнение к предыдущему review: именно finalization::after_owned_exit (путь
Main30+) уже читает immutable old record и original process exit; его можно
переиспользовать для обоих поколений. Более ранние writer/service cold helpers
имеют whole-DB single-generation assertions, их ослаблять не надо. Исторические
факты и актуальные epochs не подменять ради формы старого отчёта.

Проверки:7 portable tests passed (4 context,1 real-SQLite history,2 new observer
adapter),7 реальных SQLite projections и62 negative vectors (56 scope/effect/
version +6 missing-block). MSVC Clippy -D warnings worker/native/adapter passed,
после последних независимых Job/freshness checks повторный native Clippy passed.
Actual Main33/новые source-only helpers на Windows ещё не исполнены. Installed
worker после паузы снова проверен healthy/source48/genfa49/idle0/errors=null,
primary4326/1143 жив; новый установленный worker пока не требуется.

### Что завершить перед первым Main33 Windows run

1. Queue case: current policy считает queued/running accepted operations и не
   разрешает shutdown при accepted_operations!=0. Нельзя обещать перенос живой
   очереди через cutover или менять policy ради теста. Проверить WaitingAccepted,
   explicit user-style resume только собственной fixture queue, завершение
   принятой работы до cutover, сохранение pause/истории и dedup после W2.
   Практичный controlled fixture: gate task, который остаётся Running до release
   marker; после resume дождаться Running, сохранить Paused до завершения task,
   затем освободить marker. Это избегает гонки между быстрым task exit и
   CloseDispatch; updater сам не отменяет задачи и не возобновляет user pause.
2. Отдельный owned-by-fixture sentinel вне targeted updater Jobs. Копировать
   local IPC-only fixture EXE вне runtime slot, иначе его image мешает замене
   runtime. Подтвердить выживание при W1/K0 cleanup и затем точный owned cleanup
   самого sentinel; незавершённый cleanup запрещает slot reuse.
3. Retirement proof должен покрывать main guardian, обе activation Jobs и
   sentinel Job, с exact names/binding и actual empty checks. Current native-main
   archive validator принимает1–2 Jobs — это ещё не Main33 контракт. Не пропускать
   проверку новых Jobs и не реконструировать custody из их сохранённых имён.
4. Новый exact Main33 test selector и независимый selected mode (typed enum /
   отдельный entry), третий pinned ZIP в PS/runner, export обоих generation
   traces и ready files. Current global admission guard заменить только после
   этих условий. Для двух циклов нужен отдельный outer observation budget;
   original startup/activation budgets не увеличивать.
5. Independent reader A/B/C roles отдельно. Сохранить legacy Main32 defaults,
   создать explicit scoped effects validation для second prefix. First prefix
   факты исторические; cold-finalization views можно проверять после общего
   cleanup. Проверить две confirmations/историю/атрибуцию/queued dedup/max2/
   predecessor exit/source pins/process birth/неполный отчёт/несовпавшие Jobs.
6. Portable/compile checks, fresh storage+retirement/slot/cache lease preflight,
   один actual Windows run fixed runtime-test-204/actual.203:1144. Worker нужен,
   desktop не нужен/окон нет. Запрос network permission может ждать900s ДО новых
   grants; нельзя продлевать оригинальные windows ради firewall.

Внутренний core result теперь содержит remainingSentinelAndRetirementChecks=true и пока
не может быть объявлен полным Main33 proof. Windows execution остаётся закрытым,
U2 fault matrix/management/U3/U4/public install off. Пройденный Main32 не повторять
без причины; следующий run должен проверять весь Main33 после завершения matrix.


## Управляемая очередь между поколениями: source-only

QueueCase подключён к second workflow после candidate support и до compatible
drain. Fixture parent устанавливает DispatchPaused и один раз сохраняет/подаёт
fenced request для gate task в отдельном bootstrap-fixture project. Запрос пишется
до Submit; ответ с Task ID — сразу после. v19 observe даёт coherent SQL phase,
а отдельный readonly v13 — фактическую телеметрию WaitingAccepted с одной
принятой операцией, исходным RequestContext и DispatchPaused. Без этой телеметрии
fixture не возобновляет очередь. Effect commands наблюдением не повторяются.

После explicit user-style Running fixture ждёт настоящий PID/start marker,
возвращает Paused ещё при Running task и только затем создаёт release marker.
Таким образом accepted task завершается ДО cutover; updater не отменяет задачу,
не возобновляет пользовательскую паузу и не получает обход accepted_operations.
Сохраняются queued/running/done records и отдельные pause/resume facts. После W2
тот же неизменный fenced request должен вернуть целиком прежнюю TaskRecord;
runs.log должен содержать ровно один gate effect. RequestContext сохраняется
через штатное обновление, authority epoch исполнителя повышается отдельно.

winbridge-fixture получил mode gate с ограниченным ожиданием60s и отдельными
started/release filenames. PID marker публикуется hard_link только после полной
записи/sync, без замены существующего marker; staging остаётся рядом в собственном
fixture cwd. Это закрывает гонку чтения пустого/частичного PID. При существующих
started/pending/release файлах fixture отказывает и сохраняет их содержимое.
Это тестовая утилита, не новый публичный updater RPC или production policy.

Проверки: реальный portable process/queue/journal-reopen test passed; он проверяет
Queued→Running→Succeeded при explicit pause/resume и dedup после reopen без
второго процесса. Дополнительная regression проверяет сохранность трёх видов
существующих markers. Observer adapter расширен только readonly13/view5;
8 реальных SQLite projections и71 отрицательная проверка scope/action/version/
required blocks. Windows cross-Clippy проверяет native integration; это НЕ
исполнение на Windows. Main33 admission остаётся CLOSED: sentinel,4-Job
retirement, explicit selector/PS/runner/independent reader ещё не завершены.
Уже закрытый Main32 не повторялся; installed worker/desktop не менялись.


## Sentinel и раздельный retirement: source-only

Fixture parent теперь создаёт собственный sentinel до запуска W0. Это long
fixture в отдельном named Job, с query-only original process pin. EXE копируется
create_new в case/sentinel-fixture вне runtime и проверяемых исходников; он не
открывает сеть, поэтому случайный путь здесь допустим. Image SHA, PID/birth/
host/session и исходный Job записываются до resume. Проверяется actual startup
по единственной записи runs.log, own Job membership и отсутствие в main guardian.

Перед вторым workflow дополнительно проверяется отсутствие sentinel в ещё
существующем original activation Job K0. После natural K0 exit проверяется его
выживание; после W2/K1 — отсутствие в втором activation Job. Missing/denied Job
не считается exclusion proof: уже закрытый Job повторно не открывается для этой
цели. Retained sentinel pin должен остаться жив после общей guardian cleanup.
Затем только его исходный ManagedChild завершает собственный Job; проверяются
root exit, Job.empty и завершение обоих output readers, сохраняются logs/proof.
При неизвестном результате retirement не публикуется, слот не переиспользуется.

Native retirement producer для secondTarget собирает main guardian, оба actual
activation Jobs и sentinel Job. Успешный body требует ровно2 activation identities
и4 разных Jobs; каждый empty факт проверяется через OS. Failed body сохраняется
как failed с теми созданными activation Jobs, которые удалось наблюдать. Новый
scenario называется native-main-two-generations; legacy native-main сохраняет
старую report shape. Этот новый scenario пока намеренно НЕ принят PowerShell
archive validator: нельзя свести4 Jobs к прежним1–2 или молча пропустить sentinel.
До добавления строгого archive profile/negative tests запуск Main33 запрещён.

Sentinel source и native integration прошли MSVC Clippy -D warnings; это не
actual Windows sentinel/двойное обновление. Новых Windows jobs/окон в этой
итерации нет; установленный worker не изменён, desktop не нужен. Внутренний
partial core flag теперь remainingRetirementAndReaderChecks=true. Следующее:
добавить archive contract для2–4 observed Jobs (4 при successful body), проверку
role/identity/scope/уникальности, отдельный exact Main33 selector/три ZIP/exports и
независимый reader с negative audits. Только затем открыть admission и выполнить
один полный Windows run. Original3s/10s/240s по-прежнему неизменны.


## Archive profile подтверждён на Windows, полный Main33 ещё CLOSED

После3be35ab добавлен отдельный data-only policy
scripts/lib/test-activation-retirement-profile.ps1, вызываемый archive validator
только для native-main-two-generations. Он требует typed archive-only/no-permit
flags, exact role order, unique canonical guardian/sentinel UUID names, distinct
activation update IDs и physical PID/birth, единые host/session, полное sentinel
cleanup и original survived identity. Successful body требует4 Jobs/2 activation
records. Failed body может содержать0–2 созданных activation Jobs плюс обязательные
guardian+sentinel; он не превращается в успешный Main33. После data checks caller
независимо спрашивает actual active process count КАЖДОГО Job и отсутствие процессов
в runtime. Ни JSON, ни архив не создают physical custody или activation permission.

Actual short Windows policy run20261102T025032Z-64608b0f:
- task a0fb22fc-6bbf-40c9-ac30-e5031f454a0f succeeded0;
-4 positive cases/38 negative vectors passed в PowerShell на Windows;
-13 archive-policy checks passed. В4 отдельных actual Jobs по очереди запускался
 owned fixture long. Каждый живой Job независимо запрещал archive, хотя synthetic
 JSON утверждал cleanup. После exact fixture kill/wait/Job.empty тот же query
 проходил. Metadata здесь synthetic, не proof реальных W1/W2 transitions;
- старые regressions unknown files/hardlinks/junctions/collision/occupied target/
 wrong hash/open handle/lost move result/identity preservation/closed reservation/
 new slot generation также passed. Role children и старый policy child завершены;
- archive plan SHA a73c61ae8f31be91fa49f951476c6db100a86134aece43edf7e02c13370fb315;
 Windows workroot K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-main33-retirement-jobs-20261102T025032Z-64608b0f;
-9 scripts/C# bytes pinned и повторно сверены с shared/local source. Pins в
 .winbridge/review-2026-10-31/main33-retirement-jobs-pins.json; independent local
 audit main33-retirement-jobs-audit.json; request SHA
 041ba2a8d5d96ebc5d0c00dc0cca69a62f8585dda2bb25ce3337beb48261c0c8;
 output chunks SHA36e6491aef9c04dbe3dfac71ae4f419274f44dc7a4e0921aff24be0567a16dc9.

Installed source48c834c/genfa49/context unchanged, idle0 after run. Installed
fixture SHA354d152f8dd4203f69260159fe640eff1e338c811bef50bccd4527f09fb7bd21
unchanged; runtime не обновлялся, desktop не запускался/окон не было. Windows
free26410078208 bytes; новые validation directories сохранены, не удалены.
Перед этим отдельный data-only task354b6072 succeeded0 проверил первые36 negative
vectors; поздний run включает их и2 дополнительных canonical UUID regressions.

Это завершает archive POLICY integration; actual Main33 two-workflow/sentinel
execution ещё не состоялся. Не повторять весь Main32 или эти короткие проверки
без причины. Следом exact selected-mode/test selector для Main33, отдельный PS
switch/третья ZIP pin/runner/exports обоих поколений, независимый reader и negative
trace audits, затем один полный Windows run на runtime-test-204/actual.203:1144.
General native entry всё ещё отклоняет secondTarget до setup; не снимать guard
до завершения independent admission. Partial flag теперь
remainingNativeAdmissionAndReaderChecks=true. Original3s/10s/240s неизменны.


## Независимый reader: явное поколение и создание без Stop

Reader finalization/keeper теперь принимает типизированный Generation.FIRST либо
Generation.SECOND из data-only update-native-generation-proof.py. Default FIRST
читает прежний case/target и старые effect filenames. SECOND явно читает
cases[0].secondWorkflow и proof.secondTarget, требует canonical update ID из
проверяемого lifetime и scoped filenames/idempotency keys. Неизвестный mode,
строка "second", bool и отсутствие C отклоняются; данные отчёта сами не выбирают
режим проверки. Проверка producer build по source A остаётся общей для обоих
поколений: native fixture собран из A, тогда как actual W1 — B, actual W2 — C.
Нельзя подменять исходный source A или target B ради проверки второго case.

Native second case сохраняет actual beforeReplacement snapshot непосредственно
до замены и ownedJobEmpty только после общего verified cleanup. Это даёт reader
ту же причинную структуру shutdown→replacement→finalization без нормализации или
выдумывания недостающих полей в Python. Observer source pin list включает новый
transitive generation helper, чтобы изменение зависимости не прошло незамеченным.

Bootstrap reader выделил verify_creation с независимыми baseline и requested
pins: loaded W1/build/config/baseline manifest проверяются по B, новый request
source — по C. Created/Spawned/Ready/Handoff/original10s, actual original keeper
alive at Handoff и Requested-before-effects сохраняются. Main32 отдельно требует
свои explicit Stop/exit/FailedBeforeCutover; их проверки и defaults не ослаблены.
Для Main33 creation checker не требует остановить B перед его вторым workflow.

Проверки:14 Python test methods passed (4 новых scoped-generation/creation,
3 legacy finalization,2 keeper,5 bootstrap). Включены coherent scoped task fields,
несовпадение key/filename с legacy/foreign generation, pin C vs loaded B, deadlines,
bool revision и ошибочные creation scope flags. MSVC native Clippy -D warnings
passed. Saved actual Main32 был readonly перечитан новым reader:83 files twice,
32 bootstrap+10 marker negative audits passed, исходные report/proof SHA прежние.
Это не новый Windows run и НЕ готовый Main33 verifier. Full two-workflow reader,
связь queue/sentinel/history/двух поколений и exact profile/runner ещё pending;
общий native admission guard всё ещё CLOSED. Worker обновлять пока не требуется.


## Queue reader component: causal facts и actual counter

Добавлен независимый update-two-generations-queue-proof.py. Его verify получает
second case, проверенный previous keeper binding/build B, external runtime и
project root, а также bytes экспортированного runs.log. Component проверяет
оригинальный fenced request/scope, exact gate argv/timeout, queued/running/done
TaskRecord, тот же whole-record duplicate через W2, provider B и подтверждённую
цепочку queue revisions DispatchPaused→Running→Paused. Нужны actual v13
WaitingAccepted telemetry с одной accepted operation и generation W1, выполнение
до shutdown и ровно одна новая строка PID gate в actual counter bytes.

Resolved cwd сравнивается с полным внешним project root, а не basename; source
snapshot не должен получать marker-файлы. Последовательность времён требует,
чтобы user pause применился ещё до task finish. Bool-as-counter/revision,
чужой provider/context/generation, cancellation, несохранённый whole record и
согласованная подмена всех cwd либо idempotency keys отклоняются. Absent optional
snapshotId соответствует текущему TaskSubmission serde; нельзя ожидать поле null,
которое настоящий producer пропускает.

4 synthetic Python methods passed: один согласованный positive component и
48 negative vectors (38 individual field faults,3 actual-counter mutations,
5 malformed revisions,2 coherent foreign cwd/submission mutations). Это не
Windows execution evidence; component возвращает fullMain33=false. Он ещё не
подключён к full verifier/exports/runner. Для full Main33 обязательны
None-main33-queue-runs.log в ready manifest и external project root из verified
reservation.runDirectory/None/bootstrap-fixture. Не доверять root из task JSON.

Следом: независимый sentinel/K0-retirement/4-Job component с exported original
handle facts и K0 stderr event; связывание двух prefix receipts/owner epochs и
pipeline source C; затем exact native selector/third ZIP/PS exports/runner и
единственный полный run. Общий native admission остаётся CLOSED. Уже пройденные
Main32 и короткие Windows archive-policy тесты не повторять без новых причин.


## Sentinel/retirement reader component: original process и actual traces

update-two-generations-sentinel-proof.py проверяет independent component и
возвращает fullMain33=false. Он связывает оба actual activation Jobs с original
worker PID/birth/host/session и original B→K1 process, distinct update IDs и
последовательные sentinel observations. Имена guardian/sentinel должны иметь
canonical UUID; роли не могут разделять Job или original process. Sentinel PID
не может быть использован другим process, пока sentinel остаётся жив.

Файл initial before-resume закрепляет исходные process/own Job/image/long argv,
полный external case path и command budget. Copy SHA/bytes должны совпасть с old
fixture из first replacement batch, FileIdentity должна отличаться. Во всех
стадиях проверяется тот же original stamp/image и exact live exclusion список.
После guardian cleanup sentinel ещё alive; только затем original own process
exit/Job.empty/readersFinished. Один actual runs.log entry и сохранённые stdout/
stderr связываются с PID. Для K0 требуется ровно одно matching original_keeper_exit
в actual stderr, с workerAlive=false, successorReadyKnown/Job.empty/readers=true
и outputIncomplete=false. Native assertion добавлена для последнего флага:
прежний source-only test требовал readers finished, но не исключал неполный output.

Retirement schema/scenario/reservation/source/marker/runtime/run должны совпасть
с external verified binding. Job list ровно guardian/J1/J2/sentinel; activation
IDs и полные physical identities связываются с обоими prefix records. Все flags
строго bool, birth/PID/session сохраняют типы; coherent bool-as-session при
одинаковом exported trace не принимается. Duplicate JSON fields в traces и
K0 stderr events отклоняются; malformed/missing/duplicated exit события не
заменяются обобщённым «процесс исчез». Archived JSON не является новым grant.

Для full ready bundle обязательны10 файлов:

- None-supervisor-stderr.log (original K0)
- None-sentinel-before-resume.json
- None-sentinel-before-second-workflow.json
- None-sentinel-after-previous-keeper-exit.json
- None-sentinel-after-second-keeper.json
- None-sentinel-after-main-guardian-cleanup.json
- None-sentinel-retired.json
- None-main33-sentinel-runs.log
- None-sentinel-stdout.log
- None-sentinel-stderr.log

PS export этих новых trace names ещё не подключён; reader не может компенсировать
отсутствующий export значениями из core proof. Native retirement должен также
быть частью verified report/архивного binding. Required queue export отдельный:
None-main33-queue-runs.log. Exe sentinel IPC-only и вне runtime; нового firewall
разрешения не нужно, сеть открывает только stable runtime-test-204 worker.

Проверки:5 synthetic methods/67 negative vectors passed. Вместе с previous
finalization/keeper/bootstrap/generation/queue suites23 Python methods passed.
MSVC native Clippy -D warnings passed после outputIncomplete assertion. Fresh
passive Info installed source48/genfa49/context прежний/idle0/errors=null; новых
Windows задач не было. Debian free12511576064 bytes, caches не чистились.

Далее cross-generation/pipeline source C/owner/history/at-most2 binding и full
reader, exact selector/PS/runner/exports, затем full native Main33. Пока admission
CLOSED, U2/U3/U4/public installed update off. Компонентные positive fixtures —
synthetic metadata, их нельзя выдавать за Windows process/custody evidence.


## Review обнаружил несовместимость Main33 с production admission — нужен выбор

В следующем review найдено неожиданное противоречие source-only плана: второй
pipeline требует CaptureCandidateSupport с blockers.is_empty(), затем v19
DrainCompatibleCandidate. Этот predicate на текущем SDK не может стать true.
UpdaterDriverContracts::implemented_windows в
crates/protocol/src/update/updater_compatibility.rs объявляет activation,
controller_confirmation и desktop_update как None. Private native prototypes
activation/controller действительно существуют, но это не готовый production
same_schema_install_v1 путь, включающий desktop. Кроме того, original B собран
с feature update-validation; compatibility policy отдельно запрещает
ValidationExecutor. Изменять эти флаги или удалять blockers ради прохождения
Main33 нельзя. До нового Windows run обнаружено, что нынешний support loop
остановился бы по90s deadline ещё ДО queued case, а v19 не допустил бы drain.

Проверены существующие core regressions:6 tests passed, включая matching schema
with missing drivers, claimed future contracts, frozen validation executor и
unknown contracts. Production policy/SDK/схемы/старые startup budgets не менялись.
Зависимый Main33 pipeline/runner/Windows run остановлен; вопрос выбора пути
передан пользователю (согласно условию цели остановиться при непредвиденном).

Рекомендованный путь: оставить Main33 изолированной проверкой двух настоящих
runtime циклов, использовать trusted native v13 drain так же, как первый цикл
закрытого Main32. CaptureCandidateSupport сохраняет реальные blockers; отдельная
negative проверка подтверждает отказ production v19. Все source/build/backup/
replacement/activation/controller/lifetime/Active/keeper/queue/sentinel эффекты
остаются настоящими. Нельзя писать, что production compatibility admission
passed или public updater готов. v19/U2/U3/U4 остаются обязательными позже.
Альтернатива: сначала реализовать и проверить production activation/controller/
desktop drivers и работу standard executor, потом вернуться к Main33 через v19.
Пока ответ не получен, переключать сценарий на v13 или заявлять Some contracts
не разрешено; native admission остаётся CLOSED.

Отдельно исправлена настоящая ошибка queue reader из49a6cbf: ShutdownRecord НЕ
имеет updatedAtMs. Теперь task.finish сравнивается с delivery.receipt.acceptedAtMs
и delivery.atMs при state=exited, с тем же update ID.4 queue methods/51 negative
vectors passed. Дополнительно reader component проверен с синтетической очередью
и настоящим сохранённым shutdown DTO из Main32 proof SHA
bfab53f0be2f9f21ed65a030bbe225ab0f6543f359ca17066f8cb71cfc2ff321;
actual delivery содержит atMs/physical/receipt/state, верхний record —
delivery/intent/revision/schemaVersion. Это контрактная regression, не новый
Windows execution и не full Main33 proof. Evidence:
.winbridge/review-2026-10-31/main33-queue-shutdown-dto-regression.json и
main33-production-admission-review-core.log. Рабочий worker/desktop не менялись;
новых Windows задач не было. После ответа обновить staged plan/reader/selector
с явно выбранной admission policy; не возвращаться молча к старому v19 predicate.


## Выбор пользователя2026-11-02: isolated v13 + отдельный v19 refusal

Пользователь выбрал вариант1 и разрешил нужный refactoring тестов. Противоречие
production admission больше не является ожиданием ответа: продолжать изолированный
Main33, не объявляя production capabilities готовыми. Native second pipeline
теперь CaptureSupport18/Checked (не empty blockers) → trusted DrainCandidate13/
ObserveCandidateDrain13/view5 →existing shutdown15 и последующие реальные стадии.

Найден и сохранён существенный guard: journal/drain.rs отказывает admit_drain,
если для того же update уже есть compatible_drain record. Поэтому НЕ отправлять
v19 на positive Main33 root перед13; не удалять или редактировать blocked row.
Отказ19 проверяется отдельным уже реализованным actual Main scenario
candidate_support::actual_main_blocks_incompatible_production_drain_before_worker_effects.
Он сохраняет Blocked до ACK, проверяет no drain intent/BeginDrain/shutdown,
duplicate, отказ13 fallback и explicit owned cleanup. Для нового gate запускать
его на disjoint support-main-cases с собственными source/state/runtime и targetC,
без controller/network, с тем же frozen sourceA/old-set/cache. Полный PS/runner
ещё должен подключить этот дополнительный case и его ready proof.

Positive source проверяет отсутствие compatible decision до13 и сохраняет
admissionPolicy.mode=isolated_native_v13, drainContract13,
productionAdmissionPassed=false, productionRefusalRequiredSeparately=true.
Native support helper выделен в tests/support/native_support.rs и portable
update_native_support: exact clean C/current19/25 SDK, standard candidate report,
существующие15/16/17 contracts и незаявленные activation/controller/desktop;
assessment сравнивается целиком с текущим frozen validation-executor context.
Ни одного blocker нельзя удалить.2 portable tests passed;14 negative metadata
mutations проверяют source/schema/flavor/descriptor/partial capability/попытку
изобразить readiness. MSVC native/helper Clippy -D warnings passed после последних descriptor assertions
(36.25s); нового Windows исполнения этих helpers пока не было.

QueueCase теперь использует уже полученный live13 telemetry вместо второго IPC
в каждом poll. История explicit user resume/pause/release и all original handles
сохранена. Support negative case cleanup усилен: actual owned Job.empty и root
exit обязательны до joins/publishing; new proof содержит original ownedFixtureJob,
ownedJobEmpty/originalMainExited/readersFinished. Это проверка тестового дерева,
не управление чужим процессом или installed runtime.

Independent support reader переиспользуется с explicit worker_schema19/
expected_schema25; default16/16 и старый16/17 неизменны. Добавлены строгие numeric
workerJournalSchema/workerConfigSchema/protocolVersion и profile tests. Actual
старый run20261024-085627-3a106020 перечитан:27 files twice/38 negatives passed,
proof SHA d3e279a686f3c66933dd30ed27409b9fa2fdf33c019a3ef51b8a8ccdf888fc6f.
Synthetic metadata rebind19/25 +recomputed support digest также прошёл38 audits;
это НЕ actual25 Windows evidence. Логи main33-refusal-legacy-reread.json и
main33-refusal-profile25-synthetic.json в .winbridge/review-2026-10-31.
Installed worker после паузы source48/genfa49/idle0/errors=null прежний. New
Windows runs ещё не шли; Main33 overall admission CLOSED. Далее full causal
reader/typed selector/third ZIP/PS exports/runner/separate negative actor, затем
один full Windows run. Original3s/10s/240s остаются прежними.

## Reader composition checkpoint2026-11-02 — source only

После выбранного варианта1 подготовлены независимые компоненты:

- `scripts/update-native-trace-proof.py`: общий bounded byte parser для public
  JSON/logs, отказ duplicate keys, float/nonfinite, private nonce/grant fields.
  Sentinel reader использует его без изменения фактов/legacy prefix.
- `scripts/update-two-generations-pipeline-proof.py`:9 original B stages с
  Requested C, immutable root, original owner/worker/source lease, completed
  compiler Job и source C. Для каждой стадии требуется raw view +intent +sent,
  exactly1 send/lost ACK. Actual compiler stdout/stderr bytes сверяются по длине
  и SHA, support descriptor/process/full blockers — отдельно. Production readiness
  не заявляется; isolated13 и отсутствие v19 decision обязательны.
- `scripts/update-two-generations-history-proof.py`: W1 authority равна результату
  первого writer, W2 advances ровно один epoch в том же incarnation, old cached
  authority отвергается; updater owners связаны с original B bootstrap. Полная
  W2 history должна содержать все прежние records/output плюс first Active task,
  first Keeper task и gate task. Сравнение не ограничивается кратким TaskSummary.
- `scripts/update-two-generations-proof.py`: подготовленная композиция обоих
  explicit-generation keeper prefixes, bootstrap creation B→C, pipeline/history/
  queue/sentinel/native barriers и ОТДЕЛЬНОГО actual production refusal25/19.
  Новый helper дополнительно требует original support-fixture Job identity,
  root exit/Job.empty/readers finished и disjoint update ID. Exact selectors
  Main33 и separate refusal проверяются отдельно от тестов старого Main32.

Native producer дополнен `previousRetirement`: original K0/W1 pins exited,
independent original activation Job empty, original B live, timestamp ПОСЛЕ
shutdown observation и ДО нового activation intent. Снятая до backup/replacement
запись сохраняется в generation report. Это проверка перехода исходных custodians,
не enumeration всех updater query processes и не разрешение adopt по JSON.
QueueCase читает actual output ещё через W1 после завершения задачи, а затем
сравнивает те же chunks через W2; reader проверяет bytes/cursors/sequence и
whole-record dedup. ReadOutput не запускает никакой дополнительной задачи.
Legacy native marker reader выделен в `verify_native_barriers(...,scope=...)`;
старый entry остаётся scope=None. Second scope требует тот же update ID в
original handoff record, не только другое имя экспортированного файла.

Required PS exports в дополнение к прежним queue/sentinel спискам:

- Для9 стадий: `None-generation-<secondUpdateId>-<01-baseline|02-preimages|
  03-source|04-build|05-artifacts|06-health|07-support|08-drain|09-shutdown>.json`,
  а также `-intent.json` и `-sent.json` перед расширением:27 raw files.
- `None-main33-build-stdout.bin` и `None-main33-build-stderr.bin` из
  `runtime/update/<secondUpdateId>/compiler/<build.spec.attemptId>/`.
- `None-generation-<secondUpdateId>-previous-retirement.json` из retained
  generation report и3 scoped activation state/writer markers.
- `main33-production-refusal-proof.json` — отдельный actual support-main-cases
  `proof.json`. Полный independent support reader25/19 должен пройти до проверки
  дополнительных owned Job cleanup fields. Нельзя подставлять synthetic profile
  rebind или старый support proof без новых actual cleanup observations.
- Queue output chunks встроены в `secondWorkflow.queue.outputBeforeCutover` и
  `outputAfterW2`; сохранить также raw `queue-output-before-shutdown.json` как
  диагностический trace (этот массив не читать public object-only parser).

Проверки:52 Python methods в12 suites прошли, включая9-stage forged exports,
согласованно изменённые JSON+raw views, source/owner/schema/support blockers,
lost output/cursors и cross-generation history corruption. Основные51 methods:
`.winbridge/review-2026-10-31/main33-pipeline-history-python.log`; добавленная52-я
separate-refusal cleanup regression прошла отдельно. Portable Rust fixture/context/
support checks passed; MSVC Clippy для actual native `update_shutdown` с
feature update-validation/-D warnings passed38.96s:
`main33-history-msvc-final.log`. Вызов с bundled-sqlite при cross-check на Debian
не имел MSVC lib.exe; повтор без bundled feature корректно проверил Windows Rust
код. Это не запуск Windows SQLite/процессов и не изменение native build profile.
Новый native producer ещё не запускался на Windows.

Saved actual Main32 после barrier refactoring перечитан:83 files twice/32 bootstrap
+10 native-marker negatives, прежние report88b75cb4… и proofbfab53f0…;
`.winbridge/review-2026-10-31/main33-barrier-refactor-main32-reread.json`.
Debian available до Rust checks12,372,418,560bytes, >6GiB; cleanup не требовалась.
Рабочий controller/worker/runtime не заменялись, Windows jobs/окон не запускалось.

**Admission CLOSED:** common composition пока не имеет coherent positive fixture
всех модулей вместе и runtime mutation audit. Native entry всё ещё отвергает
secondTarget до setup, а producer сохраняет remainingNativeAdmissionAndReaderChecks.
Следом завершить общий fixture/audit, затем explicit selector/mode/PS/third ZIP/
exports/runner; только после этого убрать оба placeholders и выполнить один
fresh Windows run. U2 faults/U3 notifications/U4 public install остаются off.

## Coherent full reader прошёл synthetic admission,2026-11-02

Общая композиция теперь проверена одним coherent fixture без mocks: оба keeper/
finalization prefixes, W1 bootstrap B с Requested C,9 стадий, worker/updater epochs,
полная history/task/output, original custodian transition, sentinel/4-Job retirement,
оба native barrier scopes и ОТДЕЛЬНЫЙ complete production-v19 refusal ledger25/19.
`scripts/update-native-test-fixtures.py` строит только synthetic DTO в памяти;
он не читает saved reports, не пишет файлы, не запускает процессы и не импортируется
actual reader. Prefix constructors принимают explicit test-only inputs, чтобы
второй target/owner/process/root задавались ДО расчёта causal digests; actual JSON
не переписывается или нормализуется под первый workflow.

Review обнаружил несогласованность старого keeper fixture: его Task ID был копией
Active task. Реальный Rust producer делает разные submissions/tasks. Fixture
исправлен; actual runtime code не менялся. Дополнительно generic fixed PID в
synthetic actualJob заменён на process из того же fixture с host/session/birth.
Legacy finalization/keeper/bootstrap/generation unit suites проходят.

Review композиции добавил независимые связи: exact same shutdown/root в
beforeReplacement, backup sourceAuthority=actual W1, immutable Requested fields
в AwaitingController, а также drain observation≤accepted shutdown≤shutdown view.
Перед legacy marker checker обеих generations common public parser отклоняет
duplicate/private fields. Новые native grants/capabilities не добавлялись.

`audit()` прогоняет95 corruptions всей композиции. В том числе каждый из48
required files по очереди отсутствует; main/second receipts, authority, tasks,
output, source/build, original pins, handoff, cleanup и production refusal
подменяются отдельно. Список mandatory inputs задаётся контрактом, не всеми
произвольными filenames в ready report: optional diagnostics разрешены и остаются
под byte/SHA ready verification wrapper. Separate support synthetic ledger также
проходит все38 существующих policy audits через unchanged support actor reader.
Это проверки самого reader, НЕ Windows execution, lock или process evidence.

55 Python methods/12 suites passed:
`.winbridge/review-2026-10-31/main33-full-reader-python.log`.
Нет новых Rust runtime изменений или Windows jobs этого checkpoint; installed
worker/controller не заменялись. Main32 actual result не повторялся.

Дальше explicit Main33 typed selected mode и exact selector (legacy должен
по-прежнему отвергать third target), PS third archive/schema/pin validation и
separate support case на собственном input/state/runtime; required exports;
runner/readonly verifier с тремя ZIP и общим audit. До завершения этой wiring
native entry по-прежнему отвергает secondTarget до setup и сохраняет
remainingNativeAdmissionAndReaderChecks. Admission CLOSED; убирать placeholders
только вместе с полной wiring и её contract regressions. Затем frozen A/B/C,
fresh storage/slot/lease preflight и один actual Windows run, original budgets.

## Main33 source wiring готова, actual gate pending,2026-11-02

Новый exact Rust entry
`actual_active_worker_completes_two_isolated_native_update_generations`
выбирает private `NativeGenerationMode::Two`. Старые selectors используют Single
и отклоняют third target ДО seed/setup. Two требует полного bootstrap/keeper/
finalization пути, не принимает compatibleDrain/candidateSupport flags первого
Main и проверяет оба target ZIP полностью до первого source effect. Новый proof
kind — activation_two_generations_main_native_proof, с отдельным secondTarget.
Source-only placeholder remainingNativeAdmissionAndReaderChecks убран вместе
с полной wiring; это НЕ означает, что Windows gate уже пройден.

`test-update-health-actor.ps1 -TwoGenerationsGate` принимает Third ZIP через
SecondTargetArchivePath/SecondTargetArchiveSha256. Source A/B/C используют только
worker19/updater25; third ZIP size/SHA/raw manifest SHA, clean commit/built UI,
distinct A/B/C и SDK проверяются до build. Positive input содержит third pin;
ОТДЕЛЬНЫЙ support-main-cases получает отдельный create-only JSON, target C,
собственные source/state/runtime и no controller. Command-specific input
восстанавливается в finally, positive journal не получает v19 decision.
Отказ v19 проходит ПЕРЕД positive runtime reservation; затем source-A validation
worker собирается/проверяется для постоянного runtime-test-204.

Refactoring в `lib/test-two-generations-profile.ps1` экспортирует47 новых файлов:
scoped stages/intent/sent, previous retirement, queue output,3 scoped barriers,
compiler bytes, sentinel/counters, raw runtime retirement и archive plan/completion.
Старые generic exports добавляют first barriers/K0 stderr; отдельная command
копирует completed support refusal proof. Missing required export делает report
failed, а partial evidence сохраняется. Нет private control/token copies, новых
process grants или cleanup чужих процессов. Parent directory/reparse guards и
create-only copies сохраняют предыдущие результаты.

Новые entry scripts:

- `run-update-two-generations-main-native.py` — explicit Main33, три verified ZIP,
  отдельный controller1144/instance, один saved fenced request; timeout7200000ms.
- `verify-update-two-generations-main-native.py` — только readonly. Bind source
  archives/profile/task/ready bytes twice;95 graph audits; обе real Debian sessions
  и resident observations; raw archive plan/retirement/completion hashes и entries.

Main33 native observation5400s и task budget2h охватывают две полные сборки и
separate refusal. Это не продление actual capture3s/startup10s/activation240s.
Перед новым startup по-прежнему нужен actual preflight, unknown owned attempt
не перезапускается. Старые Main25–32 CLI/defaults/budgets не изменены.

### Review исправил неверные feature/build expectations

`cargo tree --workspace --features winbridge-worker/bundled-sqlite,winbridge-worker/update-validation -e features -i winbridge-update`
подтвердил feature unification: explicit native build включает update-validation
и в updater candidate C. Прежнее ожидание Standard C было ошибочным. Native
support helper и независимый pipeline reader теперь требуют Validation C и все8
реальных blockers: ValidationExecutor, ValidationBuild и6 missing/driver pairs.
Ни один production flag не подменяется. Separate negative case использует обычный
build adapter без ValidationWorkerBootstrap, его candidate/executor Standard и
6 missing/driver blockers сохраняются. Production contracts остаются None.
Evidence: `.winbridge/review-2026-10-31/main33-bootstrap-feature-tree.txt`.

Вторая ошибка ожиданий: native harness source A не является coordinator второго
цикла. B updater копируется из actual первого candidate build и сам пишет native
barrier markers. Их build должен быть B, не A и не C. Reader получает explicit
executor source для каждой generation; synthetic builder создаёт эти markers
до их hash verification. Regression согласованно меняет все3 marker copies на A
и требует отказ. Это data-only исправления; installed worker не менялся.

### Проверки source wiring

-82 Python methods/17 suites passed (`main33-wiring-python.log`); после последнего
  marker correction повторно прошли9 full-proof methods
  (`main33-wiring-final-proof.log`). Exact boundary method names, repeated/missing
  commands, archive completion/entries и оба resident controller sessions покрыты.
-8 portable Rust fixture/context/support tests passed (`main33-wiring-portable.log`).
  MSVC native selector/helper Clippy -D warnings passed36.66s
  (`main33-selector-msvc.log`). Formatting/diff/scaffold проверяются перед commit.
-Readonly actual Main32 reread83 files/32+10 audits прошёл, прежние report/proof
  SHA; `main33-wiring-main32-reread.json`. Его Windows workflow не повторялся.
-Windows metadata-only PS gate: latest task49fa0156-044b-42b1-8560-8a0aa7f820e1
  succeeded0,19 checks и47 export mappings.4 source files pinned/read twice,
  proofSHA5c1504d85ffc5e9640b3d5d83b484a0ab2dbf67a9ac7560e7abe636e638481b0.
  Shared validation-scripts/main33-metadata-20261102T133231Z-1568f861;
  local `main33-metadata-audit.json`. Тест создал только synthetic ZIP/JSON/files;
  application processes/desktop/network fixtures/runtime effects отсутствуют.
  Earlier attempt5ac9972a failed из-за пропущенной скобки тестового сценария до
  fixture creation; исправлен, terminal/evidence сохранены. Затем c94cb535 passed,
  после parent directory guards повторён latest successful metadata gate.

Debian available до сборок11,742,695,424bytes (>6GiB); очистка не требовалась.
Primary controller4326/1143 и installed source48/genfa49/idle0/errors=null прежние;
Windows test directories сохранены, runtime-test-204 пока не использован заново.
Worker оставить запущенным, desktop можно держать закрытым; UI окон не было.

Следом: freeze чистые A/B/C (B/C docs-only, Rust/UI идентичны), publish3 source ZIP,
fresh Windows storage/slot/cache lease/previous retirement preflight, один actual
Main33. Это всё ещё НЕ доказанные два updater workflow на Windows. U2 faults/U3/
U4/public installed self-update не готовы; source readiness не закрывает эти этапы.

Source B anchor для первого полного Main33: docs-only target относительно
frozen source A3324f98. Это различие source pins, не результат Windows проверки;
Rust/UI/SDK должны совпадать байт-в-байт перед отправкой.

Source C anchor для второго цикла того же Main33: docs-only target поверх B,
проверяется отдельным commit/manifest/archive pin. Не обозначает production
compatibility admission или уже выполненный Windows workflow.


## First native attempt stopped before Main33 body, 2026-11-02

Run `20261102-165521-ac997d2c`, task `d07038c4-5e00-4e1a-8093-8495a5c8abc9`,
failed in `service-history-epoch-check` (exit101), after300 preliminary tests/
59 groups and the separate production-v19 refusal. The latter passed38 independent
negative audits and confirmed its owned Job/root/readers cleanup. Public report
and68 other files were read twice with matching bytes/SHA. Report SHA
`b9c63c3640ca5cc9568da677d67380fe3d371f8be23a8090735819d8f33e662c`;
refusal proof SHA `747044b646ee0f4fe9ae84c020965409a6cbe4eee82baf83824be78790e55912`.
No shutdown-main-pipeline command was invoked, so neither positive cycle ran.

Bundled Windows SQLite has foreign_keys ON. The synthetic prior-activation
receipt test had inserted children without lease parents. It now explicitly
requires FK enforcement and seeds four inactive/released parents before baseline;
the history-corruption checks remain intact. Portable journal_history passed.
The PS history check now precedes service-cache-layout/reservation, preventing
this particular preliminary failure from stranding the fixed network slot.

Reservation d7e25fd1 was already closed by the failed script. Its actor/archive
API was NOT cold-adopted. Readonly task575feecc confirmed the exact four slot
files, original root identity2765797879:1835008:72775, no running slot processes,
a free mutex and an entirely empty shutdown-main-cases directory. A separate
one-off generated-file conservation (task ec397024, succeeded0) bound the failed
report, exact marker/image snapshots and moved only worker.exe then declaration,
without overwrite/deletion or process operations. No retirement receipt or
execution permit was created. It saved intent/move-issued/move-done/complete in:

`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-main33-204-20261102-165521-ac997d2c\unstarted-slot-files-d7e25fd1-f836-45d8-85f3-12573e687b1e`

Intent SHA `3065e6ce3b349187e038f9e5bdbe5a47265aae7c9b837ddd665c011d6da75bdb`.
The runtime root/base marker/mutex were preserved; two files remain in the slot.
This is a narrowly scoped preservation of an unstarted test, not general recovery
for an activation that may have started. Do not use it for partial native runs.
Installed source48/genfa49/build/context remained healthy and unchanged, idle0.
Windows free bytes before25357574144/after23916802048; after conservation23624114176.
Debian free11617939456. No Windows directories were deleted. Retry must use new
clean frozen A/B/C sources and a fresh reservation/actual controller connection;
original budgets and isolated-v13/separate-v19 policy remain unchanged.

Retry source B anchor: docs-only target over corrected fixture source A e4d341a; no Rust/UI/SDK changes.

Retry source C anchor: distinct docs-only target for the second update cycle; executable contracts remain identical to A/B.
