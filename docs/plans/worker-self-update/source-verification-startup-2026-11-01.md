# Полная проверка исходников в бюджете старта

Main32 run20261101-110018-6ba73003 прошёл consuming Start/Created/known Spawned/
writer close/owner release, но child PID1504 завершился до Ready. Pinned stderr
подтвердил expiry исходных10s до listener/owner. [Native evidence и cleanup](bootstrap-consuming-guard-2026-11-01.md#terminal-native-result-start-прошёл-child-startup-истёк).
Никакая сохранённая запись не используется для повторного Start/восстановления
custody. Рабочий worker0.2.0/source48 остаётся прежним, controller4326 на1143 жив.

## Измерение до изменения

Readonly task04e39797-6ac0-44fc-ab6b-42c13d0561d0 succeeded0. Exact archived helper
SHA b10c53558418c9eeec306ea04f203c94d3498605de8fcee05498b47310709b20,
config SHA37f6336f210fc473cfbe8cca8ccd513b9e7de54921ba74e4fc2879f198a8a2ad,
archive plan SHA7ade95f5969567fd7d1ff3ee0c84cf8aa57626cc315d1b5589ea2063cfd10ae3.
После readonly подтверждения cleanup/free leases три `verify-source` вызова
прочли те же1208 files/17,089,469bytes, manifest8e5e7030…/commitaf8ffea.
Время5058/5120/5080ms включает запуск CLI. Это измеренный существенный вклад,
но без child checkpoints ещё не полная разбивка десятисекундного старта.
Evidence `.winbridge/update-preparation/main32-source-timing-20261101T104108-e5c551`.
Ни archive/runtime/source, ни journal не менялись. Windows free37,676,122,112bytes.

## Изменение

`workspace-sync::source_tree::inventory` сохраняет прежнюю полную enumeration,
path/reparse/special-entry checks, лимит20,000 entries и policy unmanaged/missing/
type/content conflicts. Затем не более четырёх scoped readers читают все known
regular files целиком. SHA256 считается потоково64KiB buffers вместо выделения
до128MiB на файл. Лимит128MiB и ошибки сохранены. Ни cached SHA, ни проверки только
metadata нет. Spawn failure исполняет тот же reader синхронно. Все threads joined
до возврата, включая другой failure/panic; частичный inventory не возвращается.
Hashes назначаются исходным индексам после завершения всех readers.

Риски тестируются отдельно: каждый reader ровно один раз при failure/fallback,
max4/finished before return, panic fail closed, реальный многостраничный content,
равный размер с изменённым байтом после первого64KiB, missing/unmanaged/directory
replacement, Unix symlink. Windows не требует создания privileged symlink.

Supervisor выводит fixed bounded startup checkpoints: bootstrap inspection,
Spawned receipt, exact predecessor capture, config/scope, full source, image,
listener/journal и owner. Только elapsed/remaining/process ID; без nonce/config/
путей и без refresh deadline. Все прежние consuming checks и original10s сохранены.
Main32 diagnostic collection теперь охватывает sibling update ID следующего
coordinator; раньше stderr нового helper оставался только в local archive.

## Проверки и следующий шаг

4 focused Linux tests, Linux/MSVC updater+worker+workspace-sync all-target Clippy
с обоими validation features/-D warnings passed.3 reader tests, включая negative
audits, fmt/scaffold passed. Full workspace build/test --locked:1076 passed/17 ignored/130 groups, ошибок0.
Windows A/B и live Ready ещё не доказаны.

После завершения всех Cargo processes очищены79 старых (>24h) standalone ELF
Cargo test binaries из target/debug/deps, не используемых process maps/exe.
Перед unlink сверены inode/size/mtime, hardlinks/current artifacts сохранены.
Debian free7,844,904,960→12,888,002,560bytes. План и фактический список:
`.winbridge/review-2026-10-31/source-parallel-cache-cleanup-{plan,result}.json`.
Runtime/config/journal/reports/backup/Windows directories не менялись.

Повторяемый short native script `scripts/test-source-verification-timing.ps1`
собирает frozen clean snapshot из отдельной fresh source directory с прежним
owned build cache, выполняет3 Windows source guard tests и build updater. Затем
проверяет clean candidate build identity и сравнивает A(old archived exe)/B(new)
через CLI `verify-source` над тем же retained reference source/manifest.
WarmAB, measuredAB/BA/AB; все8 результатов обязаны совпасть целиком, input/image
hashes проверяются до/после. Никакого сервиса, SQLite, ownership, сети/UI или
обновления runtime. Worker нужен только как обычный исполнитель; desktop не нужен.
Ready marker закрывает report и оба Cargo logs; независимый
`scripts/verify-source-verification-timing.py` проверяет pins, команды,3 exact guard
names,6 measured samples, результаты и перечитывает ready/files второй раз.
Это измерение не доказывает Ready/новый workflow. Только после него — свежие
source/target и один Main32 с прежними3s/10s/240s и fixed runtime-test-204/1144.
Если снова expiry, читать child checkpoints, не повышать TTL ради passing gate.


## Actual Windows A/B: passed

Run20261101-155708-604f0f80/task7e24faba-3623-48fe-a7cf-74dfa0d3ce9f succeeded0.
Frozen producer`af92577621ff8ece4e6df4c7b2e39f1fe9530ad8`, archive
`winbridge-20261101T155631Z-af92577-fe23c0c0.zip`, SHA
`6f799f022b395576055b6a40c001c02d61968d06a92ba6c328824bfe61ee9a76`, manifest
`6217ade0935be655f5119aa2b76e425281e2d93a4268c1e5a5496924e31da1af`.
Candidate exact clean build1793548698304618600, exe SHA
`eb8a3aeae9e2bd262229dad73583046a71ec70ef437fc04a0dfe121255567d7e`.
3 Windows guard tests passed; build64s. Один expected reader panic обработан и
все остальные threads joined — stack trace в nocapture является частью этого
прошедшего теста, не runtime failure.

WarmAB5233/3427ms. MeasuredAB5141/3254, BA3123/5185, AB5155/3711ms;
median A5155/B3254ms, gain36.88%. Все8 полных результатов равны: retained baseline
commitaf8ffea/manifest8e5e7030…/1208files/17,089,469bytes. Native source guard tests
и CLI проверяют actual content; никаких сохранённых SHA вместо чтения нет.
3 ready files сверены дважды, independent audit и второй readonly reread идентичны;
report SHA`cab10e28c7c03fa2e98073d7f87645b57afa8cdeb03d87bb4db24067f08ad46d`.
Storage Windows30,820,569,088→30,624,858,112bytes; Debian before12,887,486,464bytes.

Metadata `.winbridge/review-2026-10-31/source-verification-ab-run-info.json`,
task/context/request/output `.winbridge/update-preparation/source-verification-ab-20261101T105708-34b47a`,
shared `WinBridge/workflow-validation/20261101-155708-604f0f80/source-verification`.
Installed source48/build1793126009319459400/genfa49/context прежние, active0/errors=null.
Worker оставить, desktop можно закрыть; окон/сети из test binaries не было.

После ревью native результата важных новых ошибок в implementation не найдено.
Оригинальный Root/owner/keeper/Start/10s startup ещё не проверен этим experiment.
Далее fresh distinct documentation target для этого frozen source и один Main32:
fixed runtime-test-204/actual.203:1144, full preliminary groups/child checkpoints,
original3s/10s/240s, positive cleanup/archive/independent audit. При failure сначала
сохранить trace той же попытки; никакого replay или расширения startup budget.


## Main32 после source A/B запущен

Run20261101-160308-11b44746/task1c853e01-62b7-424f-b467-0a591f9a82c8,
instance main32-204-411f2846d805, aux65395 на.203:1144, observer session92682.
Frozen source тот жеaf92577/ZIP6f799f02…/manifest6217ade0… из A/B выше.
Target`6ef03f6283ce2924770bdb4ab86016da623b5104`, archive
`winbridge-20261101T160227Z-6ef03f6-c6d160bb.zip`, SHA
`9ac3913e6847751e3f42f898e5c466d3312ae20962a452cfa8d51e9d654428c9`, manifest
`8172200614b58aea6fefb4be4ce5d34a3a5d1beaf8e43beb1274bad62e7cfb97`.
Zip comparisons подтвердили: Rust/UI одинаковы, отличаются3 docs и manifest.
Source/target имена и bytes immutable; текущий HEAD не подменяет frozen producer.

Readonly preflight753a5893-79f2-4a35-9fd6-f35633852dd4 succeeded0: предыдущие
Job.empty/native exit/slot process absence/exclusive slot+cache leases/marker/
archive plan/root fileID/worker17 hash подтверждены. Before launch Debian
12,886,175,744bytes, Windows30,616,518,656bytes; Windows script измеряет отдельно
перед build. Fixed runtime-test-204, exact retained worker17 SHA536d8637…,
cache owner20261017-061527-f4639971; original3s/10s/240s и profiles не менялись.

Run-info `.winbridge/update-preparation/main32-204-20261101-160308-11b44746/run-info.json`,
log `.winbridge/review-2026-10-31/main32-source-fix-native.log`.
Один saved fenced request/context/key/requestSHA; unknown ACK/observer timeout —
читать тот же task, не повторять Start. На checkpoint выполняется compilation
health-supervisor; outcomes preliminary/first workflow/B startup/cleanup ещё нет.
Рабочий worker оставить, desktop не нужен/окон нет. Primary4326/1143 прежний,
установленный source48/genfa49 не меняется. Controller65395 тестовый, должен
закрыться observer finally только после terminal. Public install/second workflow
ещё off. При terminal success — full independent verify и identical reread;
при failure — ready/partial files +B sibling stderr/startup checkpoints +actual
Job/process cleanup/архив, затем исправление измеренной причины без renewal TTL.


## Main32 terminal: startup после Spawned всё ещё не укладывается

Run20261101-160308-11b44746/task1c853e01-62b7-424f-b467-0a591f9a82c8
terminal failed.293 preliminary executions/57 groups passed. First full workflow
и runtime replacement5/5 прошли; replacement122062ms, W1 PID908 Ready66278ms/
StateOwned82899ms, actual controller generation68cc12af/sessionafc4a8da established.
Lifetime с original deadline1793550723738, finalization Confirmed/pinsRetired/
keeper conversion прошли. Pipeline901.97s/exit101; stage НЕ завершён.

B updatefe602a67-b2e8-4877-acf8-7ea51f4f2fa5/launchdab3039d-d889-420b-aa44-8f2875ca125c,
PID11556/birth134380244727320858 created. Fresh query2018ms, prepare13974ms,
admit3423ms (actual traced admission1912ms), Start1885ms, Spawned1685ms,
release398ms. Known Spawned/writer close/owner release прошли; original_session
сохранён. Child exited до Ready. Его sibling stderr теперь автоматически входит
в ready report — отдельная ручная доставка логов не требовалась.

Child checkpoints (elapsed/remaining ms): bootstrap_inspected45/6252,
spawned_receipt2379/3919, predecessor_captured2397/3901,
scope_verified3542/2756, source_verified6590/0, image_verified6726/0.
Ошибка: `Original supervisor startup budget expired before listener/owner`.
Полный source verify фактически3048ms, что подтверждает A/B improvement; оставшееся
время тратится также на ожидание Spawned и повторный scope/journal snapshot.
Original10s не продлён; более поздние listener/open/acquire costs пока не измерены.

79 ready files проверены дважды, report SHA
`25868b4e97b5b5908d1191aa099c96c68377861947b5441b40566b8bf64ce37d`.
Archive в shutdown-main-cases/runtime-archive-fac12071-0346-4174-9269-59a6370d22b4,
plan SHA`6ba46b4024eb0cddd8461af71aa5bdc9ae70aaa3bf03c3533b4398378eb4717e`,10 entries.
Отдельный readonly cleanup task7786edbf-c150-4111-b639-357f7a26f947 succeeded0:
exact plan/retirement hash/оба actual Job.empty/native exit/no slot processes/
original root directory identity/free slot+cache leases/worker17 SHA подтверждены.
Windows available29,091,733,504bytes. Evidence:
`.winbridge/review-2026-10-31/main32-source-fix-failed-audit.json`,
`.winbridge/update-preparation/main32-source-fix-cleanup-20261101T113722-6a51dc`.
Primary4326 жив, observer65392/aux65395 exited. Installed0.2.0/source48/build
1793126009319459400/genfa49/context прежние, active0/errors=null. Worker оставить,
desktop можно закрыть, окон теста не было. Старый Start не повторять/архив не adopt.

Следом короткий historical readonly journal profiling на отдельной consistent
копии закрытого test store. Проверить вклад full finalization graph validation в
`info`, `supervisor_snapshot`, `read_snapshot`, `open/acquire_owner` отдельно.
Последние два только в отдельном synthetic/copy fixture, НИКОГДА в архиве/runtime.
`inspect_supervisor` уже вызывает full `supervisor_authority_snapshot` и отбрасывает
полученные installation/update; затем `validate_inputs` снова вызывает full
`read_snapshot`. Рассмотреть один coherent transactional startup snapshot вместо
двух независимых чтений. Не убирать finalization/blocking/hash/physical guards,
не переносить grants из history, не увеличивать3s/10s/240s. Следующий полный gate
только после измерения/portable regression/native short verification. Это ещё не
готовая реализация оптимизации; public install/second workflow/U2–U4 off.


## Short journal read profiler prepared

Добавлены Windows-only ignored test `journal::native_startup_profile::historical_journal_reads_keep_validation_without_owner_or_effects`,
`scripts/test-journal-startup-profile.ps1` и independent reader/tests.
Production startup/journal checks пока НЕ изменены. MSVC all-target Clippy
(update-validation, без bundled SQLite на Debian), fmt/scaffold и3 reader tests
passed. Первый cross command с bundled SQLite отказал из-за отсутствия lib.exe;
системные инструменты/настройки не менялись. Native Windows использует bundled
SQLite штатно.

Script требует completed test archive/plan hash/retirement/Job.empty/no slot
processes. Original directory/file pins плюс exact identity/size/SHA удерживаются
при чтении bytes. Закрытые updates.sqlite/-wal/-shm копируются в fresh
journal-read-copy, owner.lock НЕ копируется. Original SQLite никогда не открывается
как SQLite и не меняется; paths в retained rows НЕ переписываются. Native тест
открывает только read-only connections к копии; open/acquire_owner/supervisor
startup запрещены этим сценарием.21 timings:3 rounds × installation_info,
finalization_blocking, info, confirmed_finalization, supervisor_row,
supervisor_snapshot, read_snapshot. Все results стабильны, tuple согласован,
B остаётся Requested/Spawned, DB bytes до/после те же, owner.lock отсутствует.
Proof — historical read performance, НЕ live grant/owner/startup evidence.

Exact Cargo selection/build identity/21 timings/result hashes/copy identities/
archive plan/ready files проверяет independent reader с повторным чтением.
Windows actor/network/UI не запускаются; установленный worker нужен только для
обычной fenced task. После clean export выполнить один short profile над архивом
fac12071, затем измеренный вклад определит оптимизацию. Следующий full Main32
пока не отправлять. Cold copy не использовать для writable open/owner acquisition.


## Actual readonly journal profile: passed

Run20261101-165234-99fc827c/taskfd3f0a43-6516-47b0-beaa-04e11ca4eb8b succeeded0,
frozen producerb1c209ddde046fec12e9052bc24849072f0a8800. Archive
winbridge-20261101T165200Z-b1c209d-4b6524e5.zip SHA9279256a62765f8bcc3d379186affaa039597c66db431fe181e82b9f089cf4ba.
21 readonly measurements, equal results/unchanged copied DB/no owner.lock.
Native compile105s, test20.04s.4 ready files twice, independent audit/reread
идентичны, report SHA8e278fc6a63f51612abfeeb925872f08ce8b463c89d64b2ac2655e0068d952d2.
Median ms: installation_info5.796; finalization_blocking1402.994; info1396.323;
confirmed_finalization1393.908; supervisor_row0.424; supervisor_snapshot1302.921;
read_snapshot1202.654. Это historical CPU/SQLite reads на отдельной verified cold
copy; live grants/owner/startup не доказаны и не создавались.
Metadata `.winbridge/review-2026-10-31/journal-profile-run-info.json`, task artifacts
`.winbridge/update-preparation/journal-profile-20261101T115235-ea84dd`, shared
WinBridge/workflow-validation/20261101-165234-99fc827c/journal-profile.

Ревью обнаружило явный повтор внутри той же read transaction:
activation_finalization::snapshot сначала вызывает activation_controller::snapshot,
потом activation_lifetime::read снова загружает тот же controller snapshot.
Следом factor lifetime::snapshot (controller+ledger один раз) и reuse в finalization.
Ни graph/history checks, ни transaction/fencing/physical checks не удалять.
После portable checks — short same-input profile и сравнение всех result hashes
с этим baseline; original Main32 deadlines прежние, full replay пока не нужен.


## Transaction-local prefix reuse prepared

lifetime::snapshot теперь возвращает controller snapshot + validated lifetime
ledger из одного caller transaction. lifetime::read остаётся wrapper. Finalization
использует этот результат вместо повторного controller::snapshot внутри lifetime.
Все schema/presence/graph/history/root/record checks сохранены; изменяется только
повторная загрузка одной и той же immutable SQLite read snapshot. Это не cache
между transactions/requests и не trusted proof/grant из сериализованного JSON.

Test-only thread-local counter считает controller Graph::load; native profiler
требует1 prefix load для каждого полного read и0 для installation header/row.
Reader поддерживает baseline без counter и новый proof с counter, сравнивает
оба independently pinned source/archive/DB и все21 result hashes +full snapshot.
Это native regression на настоящем retained graph без публикации database в Git.
5 reader tests (включая counters/changed snapshot/result),106 focused activation,
396 updater-library tests/4 ignored, Linux/MSVC updater all-target Clippy с
update-validation/-D warnings, fmt/diff прошли. Native comparison ещё впереди.

Отдельный архитектурный риск: blocking проверяет все retained finalization roots,
поэтому время растёт с историей. Этот локальный фикс не заявляется решением всей
масштабируемости. Не выключать orphan/corruption/history checks для ускорения.
Далее измеренный same-copy native comparison; после него coherent startup
snapshot вместо выброшенного supervisor installation/update и повторного read.
Original3s/10s/240s неизменны, следующего full Main32 пока нет.


## Native transaction-local prefix comparison: passed

Run20261101-170655-f2cb3bf2/taske1f62b38-a162-4db6-9eb7-2f4f612acdb7 succeeded0,
frozen5574fb29ba6c1dfe45603c3d59ce61bda703a6c9. Source archive
winbridge-20261101T170618Z-5574fb2-7d181f05.zip SHA
ccd70919c0cddbc5066358619b1f66dad6d1d63d944ff91f2c2f39a459117bc2.
Native compile108s/test10.13s. Тот же archivefac12071/plan6ba46b40…,
DB40b1ea11… (включая123632bytes WAL/32768bytes SHM в consistent cold copy).
Все21 result hashes и full snapshot ИДЕНТИЧНЫ independent baseline b1c209d;
для каждого полного read ровно1 controller prefix load, для header/row0.
Median info1396.323→644.648ms, blocking1402.994→660.648ms,
confirmed_finalization1393.908→709.815ms, supervisor_snapshot1302.921→652.482ms,
read_snapshot1202.654→749.582ms. Граф/история/causal checks сохранены.

4 current +4 baseline ready files verified twice, independent audit/reread
совпали, current report SHA39675cfafb455aa2b41f7c8fef84c5eb9ef529b9b1691099fc7d62f6542a1366,
baseline report SHA8e278fc6a63f51612abfeeb925872f08ce8b463c89d64b2ac2655e0068d952d2.
Current metadata `.winbridge/review-2026-10-31/journal-prefix-run-info.json`,
task artifacts `.winbridge/update-preparation/journal-prefix-profile-20261101T120655-ae7922`,
shared WinBridge/workflow-validation/20261101-170655-f2cb3bf2/journal-profile.

Ревью после native comparison: новые важные ошибки не найдены; historical
snapshot не считается owner/Ready/live authority. Installed source48/genfa49
прежний/idle0/errors=null, никаких network/UI/runtime effects. Worker оставить,
desktop можно закрыть. Следующий шаг — использовать installation/update из уже
полученного coherent supervisor snapshot при startup вместо повторного read,
с теми же current config/source/image checks. Original3s/10s/240s не менять.
Live B Ready/second workflow/U2–U4 всё ещё не доказаны.


## Coherent startup snapshot prepared

Startup теперь сохраняет installation/supervisor/update из одного
`supervisor_snapshot` read transaction, завершившего Spawned receipt poll.
Прежний inspect_supervisor уже вызывал тот же API, но отбрасывал installation и
update, после чего validate_inputs делал второй full read_snapshot. Повтор убран.
Private validation provider вызывается один раз. Default validate_inputs для
остальных caller по-прежнему читает snapshot в прежнем месте проверок.
Дополнительно проверяется совпадение update ID со spec.

Current config hash/safe local paths/installation scope/worker binding+config SHA/
Requested/full source content/full copied image hash+identity остаются обязательны
после snapshot; predecessor capture/clock/listener/owner порядок прежний.
Metadata tuple НЕ authority: acquiring owner и advance_supervisor Ready по-прежнему
проверяют fresh exact epoch/owner/scope и Requested-root в write transaction.
Original10s и3s/240s не меняются, full history/corruption audit не удаляется.

Реальная SQLite/file regression проверяет coherent tuple, другой update/scope,
same-size source mutation и worker config mutation ПОСЛЕ чтения metadata;
после восстановления files проверка снова проходит, root остаётся Requested.
397 updater library tests/4 ignored, Linux/MSVC updater all-target Clippy с
update-validation/-D warnings, новая focused regression,10 boundary readers
(5bootstrap/3finalization/2keeper),5 profile reader tests/fmt/scaffold passed.
Whole workspace1076/17 был пройден ранее для source hashing; не приписывать его
этому последнему commit. Изменены private updater paths, protocol/schema прежние.

Добавлена mandatory native group startup-coherent-snapshot с exact prefix
supervisor::tests::coherent_startup_snapshot_ и required case
keeps_current_file_checks_and_rejects_mixed_scope. Старые groups сохранены;
следующий Main32 должен выполнить294 preliminary executions/58 groups до pipeline.
Независимый reader отказывает при отсутствии этой проверки. Actual новый Main32
пока не отправлен. Далее clean distinct source/target exports, owned slot/cache/
retirement/storage preflight, fixed runtime-test-204/actual.203:1144 и один gate.
B Ready/два workflow/U2–U4/public install всё ещё off. Installed worker оставить,
desktop не нужен; окон нового gate не будет. Если failure — читать original
startup trace/known facts, подтвердить Jobs/process/lease cleanup, не replay Start.


## Frozen source для следующего coherent Main32

Source `56ecf1e2380cad4570d4b7d3217adfccd03ac4d4`, archive `winbridge-20261101T172223Z-56ecf1e-3fe640d2.zip`,
SHA `186102b84e4ed8e1f925b66a341d88f07120615ff942be562ad72bf368b8f9fa`, manifest `f442bf31c768c73f31106738d48cb31f22ad80d8e4bc56b7157b5442cc5ef564`.
Этот documentation-only commit создаёт distinct target; Rust/UI прежние.
После target export сверить все zip bytes (кроме docs/manifest) и сохранить
новые run-info. Source/target имена не переиспользовать для других bytes.
Gate ещё не отправлен. Full preliminary294/58 и exact original budgets3s/10s/240s;
fixed runtime-test-204/actual.203:1144, worker нужен/desktop не нужен/окон нет.
Перед отправкой ещё раз read-only retirement/slot/cache/space preflight.


## Coherent Main32 RUNNING

Run20261101-172424-fd6687c5/task0cf60d45-a6d7-417a-8f1a-a1946927dbc5,
instance main32-204 (exact ID в run-info), aux71611 на.203:1144,
observer71610/session62440. Source56ecf1e/ZIP186102b8…/manifestf442bf31… выше.
Target02a2158aef2f014ec24df02b44b1e589d374cd72,
archive winbridge-20261101T172311Z-02a2158-a4e2eb8c.zip,
SHAe4ede28b0df1463ec5ec4cbd5e46d0a9beb7f6e20bd631acb8e85d8788e4623a,
manifest30643d9f0ea679ae56721faf53e1b32d57ff175f803daca6707c464fc3030891.
Full zip comparison: только этот doc и manifest отличаются; Rust/UI идентичны.
Текущий HEAD не подменяет frozen producer, имена/bytes immutable.

Readonly preflight3ffce656-653a-4352-a983-27d721250446 succeeded0: оба Job.empty,
original native exit/archive plan/rootID/free slot+cache leases/no processes/
worker17 SHA подтверждены. Debian before12,858,986,496bytes, Windows28,495,224,832.
Fixed runtime-test-204, cached owner20261017-061527-f4639971, exact worker17
SHA536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.
Original3s/10s/240s и19/25 profile сохранены; new mandatory coherent group,
ожидается294 preliminary executions/58 groups до pipeline.

Run-info `.winbridge/update-preparation/main32-204-20261101-172424-fd6687c5/run-info.json`,
log `.winbridge/review-2026-10-31/coherent-main32-native.log`, source/target pins
`.winbridge/review-2026-10-31/coherent-main32-pins.json`.
На checkpoint compilation ещё начинается, результата tests/B Ready/cleanup нет.
Наблюдать тот же task/session; unknown ACK/timeout не повод отправить новый key.
Primary4326/1143 прежний, installed source48/genfa49/context не меняются.
Worker оставить, desktop не нужен/окон нет. При success full independent audit
и identical reread, positive owned cleanup/archive. При failure first preserve
original startup traces/known facts и actual Job/process/lease cleanup; не
replay Start и не adopt archive. Second workflow/public install/U2–U4 off.


## Coherent Main32 preliminary failed; canonical fixture correction

Run20261101-172424-fd6687c5/task0cf60d45 terminal failed в новой обязательной
group startup-coherent-snapshot.6 launch guards+1 diagnostics passed; первая
positive validation assertion нового fixture отказала на Windows. Pipeline не
запускался, runtime reservation/archive отсутствуют (оба report fields null).
6 ready files twice, report SHA43b6ef38f41aa07bcca22bffc694768acfa356f7e2c1a1e5803b9bbedcd22586.
Observer71610/aux71611 exited; primary4326 прежний. Installed worker исправен.

Ревью fixture обнаружило несоответствие реальному caller: f.state() обычный DOS
path, тогда как run_inner передаёт local(runtime)/canonical extended-drive path.
Production validate_inputs строго требует canonical directory. Fixture теперь
canonicalize один раз; Windows negative case сохраняет отказ обычного пути,
positive unwrap печатает точную причину при любом новом отказе. Production guards
НЕ ослаблены. Linux corrected exact test passed, MSVC all-target Clippy passed.
Подтверждение на Windows ещё впереди; первый assert не печатал Err payload,
поэтому не приписывать логу более точную диагностику, чем он содержит.

Новый профиль StartupGuards подключён к existing lifetime runner/PS/verifier:
updater build +один exact coherent guard test, local files/SQLite only,
no actor/network/UI/runtime replacement. Test выводит compiled BuildIdentity;
reader требует exact commands/single executed test/clean source pin.3 новых
reader+3 profile selector+3 SQL reader+4 files reader tests passed. Старые selectors
и mixed-profile rejection сохранены. Сначала frozen short Windows run, затем
возвращаться к full Main32; live Ready всё ещё не доказан. Worker оставить,
desktop не нужен; обновление установленного worker не требуется.


## Canonical StartupGuards Windows gate: passed

Run20261101-173553-8ac10b61/task81851f42-5f18-44d1-a25d-448c6d4be297
succeeded0. Frozen source8f0ebb24b9651a46ffb7c074db7e38760d0ec17e,
ZIPwinbridge-20261101T173509Z-8f0ebb2-87f1be3b.zip,
SHAf66fdf3ebcc46a5fa24a8443b3c96a77ed34bfe33d20c849d18af7c9f4c73e2d,
manifest9d3208ce127d70e2469e8ab889ad9da3dd7ed2bc99e6a15b064e080a10b7fc34.
Actual compiled BuildIdentity/source pin совпали. Updater build и один exact
coherent snapshot test прошли, включая Windows canonical directory и rejection
обычного DOS path, mixed update/scope, changed source/worker config; SQL root
остался Requested. Production guard не ослаблен.3 ready files twice,
independent audit/readonly reread и повтор после паузы идентичны. Report SHA
fe5960af2e53011e8a48fec876f2e2b431752199e503d47c9d61524b65f87e5a.

Run-info `.winbridge/update-preparation/startup-guards-20261101-173553-8ac10b61/run-info.json`,
shared WinBridge/workflow-validation/20261101-173553-8ac10b61/result.
Storage28,434,534,400→28,657,057,792bytes; installed source48/genfa49 unchanged,
active0/errors=null. Никакого actor/activation/network/UI; live startup НЕ доказан.
После паузы20:43UTC primary4326/1143 жив, worker того же build/generation/idle0.

После ревью важных новых ошибок не найдено. Этот documentation-only commit —
следующий distinct target для frozen source8f0ebb2; Rust/UI те же. Далее target
export/zip byte comparison/fresh storage+retirement+slot/cache preflight и один
full Main32 с294 preliminary/58 groups и original3s/10s/240s. Fixed
runtime-test-204/actual.203:1144. Рабочий worker нужен/desktop не нужен/окон нет;
full B Ready/second workflow/U2–U4/public install пока не завершены.


## Canonical full Main32 RUNNING

Run20261101-204541-3f3b766d/taske7df210a-b6c4-43cd-8516-7f805d217ca2,
observer73411/session30550/aux73414 на.203:1144. Frozen source8f0ebb2,
ZIPf66fdf3e…/manifest9d3208ce… из successful StartupGuards выше.
Target2aa56c1c77f302947ea7220a377e55d2e214ffd7,
ZIPwinbridge-20261101T204454Z-2aa56c1-646bc34b.zip,
SHAdef3d3f09e384865d35d4ffd7532ece92c5a75ab8bb9d740680e40e2ceb588b2,
manifest100067d9c5cef4b53fa4d0a22bdb56a539c0c6d7b60a27aa48fd12c22fe6b4a6.
Полный zip comparison: только2 docs и manifest различаются; Rust/UI одинаковы.
Текущий HEAD не равен frozen producer; имена/bytes source/target immutable.

Fresh readonly preflight8ccb1c5b-ca2e-4509-a415-2a382536f475 succeeded0:
retirement/оба Job.empty/native exit/no slot processes/slot+cache leases/rootID/
worker17 SHA подтверждены. Before Debian12,863,229,952bytes/Windows28,646,760,448.
Fixed runtime-test-204, cache owner20261017-061527-f4639971, retained worker17
SHA536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.
Original3s/10s/240s, worker19/updater25, mandatory294 preliminary/58 groups.

Run-info `.winbridge/update-preparation/main32-204-20261101-204541-3f3b766d/run-info.json`,
log `.winbridge/review-2026-10-31/canonical-main32-native.log`, pins
`.winbridge/review-2026-10-31/canonical-main32-pins.json`.
Accepted one saved fenced request/context/key; observer timeout/unknown ACK —
читать тот же task, не отправлять новый. На checkpoint идёт health-supervisor
build, preliminary/B Ready/cleanup ещё неизвестны. Primary4326/1143 прежний,
installed source48/genfa49/context unchanged. Worker нужен/desktop не нужен/окон нет.
После terminal full independent verify+identical reread и actual owned cleanup;
при failure сохранить traces/known facts/partial logs прежде повторов. Нельзя
replay Start/adopt archive/ослаблять guards/продлевать budgets ради pass.
Даже success Main32 доказывает B bootstrap при Requested, НЕ второй workflow.
Public install/second full workflow/U2–U4 остаются off.


## Canonical Main32 terminal: explicit Stop contract

Run20261101-204541-3f3b766d/task e7df210a-b6c4-43cd-8516-7f805d217ca2
terminal failed1; native pipeline failed101/876.18s. Frozen source/target из
предыдущего раздела неизменны.294 preliminary executions/58 groups прошли,
включая coherent startup guard. First workflow/replacement5/5/Ready64967ms/
StateOwned82964ms/actual controller/lifetime Confirmed/finalization/keeper прошли.

Actual B update590ea492-1dbb-4c2a-badd-b04df697e178,
launch9011131b-7a31-42e3-bc31-4d5751747e72, PID16568/birth134380414200491392.
Created/Spawned/writer closed/owner released/Ready/Handoff прошли. Child startup
elapsed/remaining: inspection43/6432, Spawned2008/4468, predecessor2045/4430,
scope2071/4404, source4954/1522, image5087/1389, listener5698/778,
owner6288/187ms. Ready receipt независимый driver подтвердил в original10s;
owner checkpoint187ms не равен запасу Ready commit. Запас мал, deadline не увеличен.
Скопированный B image SHAf79b02c46356368bd67620195cbace8c617b8e86ab34b6321a20f2ea418a6581.

Failure apps/worker/tests/update_shutdown/next_bootstrap.rs после explicit Stop:
child Stopped/exit подтверждены, но root FailedBeforeCutover сравнивался с
Requested. Existing journal.advance_supervisor Stop через тот же SQL transaction
записывает Fail; существующие supervisor tests уже требуют FailedBeforeCutover.
Поэтому production контракт менять нельзя. Native fixture теперь сохраняет fresh
beforeStop snapshot равный original intent.update (Requested/revision0), после
Stop требует ровно FailedBeforeCutover/revision1/original ID/request/acceptedAt,
nondecreasing updatedAt и тот же reason, что stopped supervisor. Independent
reader и synthetic fixture согласованы, negative audits32 (ранее23).
Это исправление проверки, НЕ новый production grant и НЕ full successful gate.

Все80 ready files проверены bytes/SHA и прочитаны дважды; report SHA
1d1b84cf2e1e11c4f3db1d5ca86c1644c424110e1d1658ee1ce2ee0523067a80.
Runtime archive7980b2a1-82ec-4f66-8257-b742af681d12/10 entries:
plan SHA589e9c19a5e372074c2f10866985c2cecbdc3f3afb077b793c57f78540c39268.
Путь under tmp-main32-204-20261101-204541-3f3b766d/shutdown-main-cases.
Readonly cleanup task43b48140-e8be-40b9-a6b7-74581063b4f1 succeeded0:
actual оба Job.empty/native exit/no slot processes/rootID2765797879:1835008:72775,
slot/cache exclusive leases available. Windows free27455119360bytes,
Debian12851851264bytes. Ничего не удалялось/не восстанавливалось из cold archive.
Observer73411/aux73414 exited; primary4326/1143 жив, installed source48/genfa49
build/context прежние/idle0/maintenanceError=null. Desktop не запускался.

10 Python reader tests прошли, включая32 corruption audits bootstrap; fmt,
Windows target worker/update_shutdown Clippy -D warnings и scaffold349 прошли. Следующий шаг: corrected
source +distinct docs-only target, сверка zip bytes/current idle/storage/retirement,
один новый Main32 original3s/10s/240s/fixed runtime-test-204/actual1144. Старый
Start не повторять, старый failed report не переименовывать в passed. После gate
full independent audit/identical reread/actual cleanup, затем ревью и actual second
workflow под B с W1 exit/old keeper retirement/не более двух keepers. Public
install/second workflow/U2–U4 off; рабочий worker оставить, desktop не нужен.


## Explicit Stop corrected source frozen

Reviewed source b0256c32d4504f67b858dd275265c63cdb0f76ed,
ZIPwinbridge-20261101T212113Z-b0256c3-d037db74.zip,
SHA4aae8f2f255bf63cdba2e8094e5385359c849ae47ab28a403868e6f12e1ac38b.
Native fixture/reader only; production updater unchanged.32 negative audits,
10 reader tests/MSVC Clippy/fmt/scaffold349 passed. Этот docs-only commit —
distinct target. Перед новым full Main32 проверить source/target zip и unchanged
Rust/UI, current installed idle/storage и archive7980b2a1 retirement/slot/cache.
One new run original3s/10s/240s, runtime-test-204/actual1144; не replay failed run.


## Explicit Stop corrected Main32 RUNNING

Run20261101-212201-5d14c644/task52dc70f8-1ea2-439c-bf6f-7c2b0440d258,
observer74496/session25937/aux74497, primary4326 unchanged.
Run-info `.winbridge/update-preparation/main32-204-20261101-212201-5d14c644/run-info.json`,
log `.winbridge/review-2026-10-31/stop-fixed-main32-native.log`.
Sourceb0256c32d4504f67b858dd275265c63cdb0f76ed/ZIP212113Z-b0256c3-d037db74,
SHA4aae8f2f255bf63cdba2e8094e5385359c849ae47ab28a403868e6f12e1ac38b,
manifest85ebcf9b61afcfa597ac6c49258c42ce50742fb5466f84851873b2a66d830eda.
Target5c2d6185a8a28e3ce532979ec4e0f4f351cbbb29/ZIP212140Z-5c2d618-f94869cf,
SHA03d0a851f47c378acd37f8f48773f5e9b900c4d1c71bfa5004cfcc7150aacd44,
manifest756579d31b1771f71f19cbd2be12ec3e15c1dd081feee0b5471e7c399130a25d.
Full archive comparison: только этот document/manifest отличаются, Rust/UI равны,
1222 files. Pins `.winbridge/review-2026-10-31/stop-fixed-main32-pins.json`.

Fresh preflight865c70f6-fa41-4a50-b5ea-28e5d5784a4d succeeded0:
archive7980b2a1/plan589e9c19 retirement actual Job.empty/native exit/no processes/
rootID/slot+cache leases/reference17 SHA подтверждены. Before storage
Debian12850802688bytes/Windows27436064768bytes. Fixed runtime-test-204,
actual.203:1144 required; original3s/10s/240s,294/58 preliminary. На checkpoint
идёт compilation. Новые observation не продлевают TTL и не повторяют Start.
Дождаться terminal той же task, independent audit/identical reread и actual
owned cleanup. Previous failed run/report не заменять. Installed source48/genfa49
unchanged/idle before dispatch; desktop не нужен/окон нет. Second workflow/U2–U4 off.


## Explicit Stop corrected Main32 PASSED

Run20261101-212201-5d14c644/task52dc70f8-1ea2-439c-bf6f-7c2b0440d258
succeeded0. Frozen sourceb0256c32d4504f67b858dd275265c63cdb0f76ed →
target5c2d6185a8a28e3ce532979ec4e0f4f351cbbb29; ZIP/manifest pins предыдущего
раздела immutable.294 preliminary/58groups passed; actual pipeline879.19s/
wall880368ms/build920ms. First runtime replacement5/5/Ready67484ms/
StateOwned85018ms/controller/lifetime/independent Active/keeper прошли.
Actual W0 gen dfa0b3a8-b575-4f04-917c-539343ea84b7/sessione4bca18d…;
W1 PID8516/birth134380432758664243/gen c841fe12-864c-46bd-900e-fec97ef3f304/
session574d715c-1c38-45b5-b593-b04d81fbeaf5. Original lifetime deadline
1793569862672 не продлевался. Coordinator A/K0 PID17780/birth134380427559790570;
keeper idle CPU0ticks/3000ms. Original keeper/job retained, новая OS ownership
и normal deduplicated task прошли.

B update1d3aacff-7e91-4814-991e-45c86f1debe1,
launche23fcb72-922e-4aef-a5a4-19fde551fe47,
PID5556/birth134380435914058112. Created/Spawned/writer closed/owner released/
Ready/Handoff прошли. Accepted1793569988299, original expiry1793569998299,
Ready.updatedAt1793569998046:253ms запаса до original10s. Child checkpoints
elapsed/remaining: inspection45/6546, Spawned1923/4669, predecessor1957/4634,
scope1986/4605, source4892/1699, image5027/1565, listener5630/961,
owner6337/255ms. Запас мал; не считать один pass доказательством стабильного
времени на произвольной нагрузке/истории и не повышать deadline. Перед Main33
сохранить измерения, profiling делать по наблюдаемой причине.

Fresh beforeStop root Requested/revision0 равен original intent.update;
explicit Stop записал FailedBeforeCutover/revision1 с тем же ID/request/acceptedAt
и reason, actual B exit подтверждён. B находился вне K0 Job/task domain и внутри
explicit fixture guardian. K0 в этот момент жив. `bootstrapCreationProved=true`,
`secondUpdaterWorkflowProved=false`. Это не завершение второго source/build/
replacement/Active цикла и не proof естественного K0 exit при W1 shutdown.

83ready files bytes/SHA проверены и прочитаны дважды. Report SHA
88b75cb4e18c2c2ab8c874d6b7a3c63240f315b1b77c5104b2ab939ecbf38526,
proof SHAbfab53f0be2f9f21ed65a030bbe225ab0f6543f359ca17066f8cb71cfc2ff321.
Independent audit32 bootstrap negatives/10 marker negatives/3 native markers,
1734 controller observations и11 activity records passed. Activity SHA
ef4f349e36f738300948a916b3acc037ba0962b4719ef113de384d7c42694da2.
Standalone readonly verifier повторно вернул идентичный JSON. Observer commit
361f12f/observer files clean (это отдельный observer, НЕ frozen producer);
добавленные позднее test-only Main33 helpers в Windows run не входили.

Runtime archive4ece003d-6d0b-4982-942f-bf85fba9f8b6/10 entries,
plan SHAb220fb0b9768afac2c21c9d9fe129ba061f9edbb9a78c55c401a36c0174656d0,
under tmp-main32-204-20261101-212201-5d14c644/shutdown-main-cases.
Readonly cleanup taskaec09606-0055-4c27-b4c1-316431cbe20f succeeded0:
actual обе named Jobs empty/native exit/no processes/rootID2765797879:1835008:72775,
slot/cache exclusive leases free. Retirement executionBodyCompleted=true,
archivalOnly=true/newActivationPermit=false. Не было cold adoption/delete/path
rewrites; installed runtime не менялся. Windows before27322191872→after25947000832,
cleanup25946505216bytes; Debian12470980608bytes. Primary4326/1143 жив,
observer74496/aux74497 exited0. Installed source48/genfa49/build/context unchanged,
active0/maintenanceError=null. Рабочий worker оставить, desktop можно закрыть/
держать закрытым; окон не было.

Post-stage review: Stop contract согласован с existing SQL state machine,
nonce/process/Job/epoch guards и original timers сохранены. Проверена гипотеза
Python False==0: full independent reader уже отказывает boolean revision и в
beforeStop, и в reservation (`Invalid counter: revision`) через общий recursive
validator. Исправление reader не потребовалось; код observer в ходе live run не
менялся. Подготовка Main33 history/client прошла3 portable tests и MSVC Clippy;
никакой новый production capability по этим проверкам не объявляется.

Далее [Main33 plan](two-generations-native-plan-2026-11-01.md): explicit generation
context/root/private path/effects, source A/B/C отдельными ролями, существующий
B IPC вместо blocking worker mailbox task, second workflow/W1 exit/K0 drain+
retirement/W2 Active/K1/max2, strict independent reader и один automatic native
run после portable/compile checks. Public install/remaining U2 faults/management/
U3/U4 ещё off. Уже пройденный Main32 повторять без новой причины не нужно.
