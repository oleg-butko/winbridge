# Desktop read cohort, .204, 2026-11-14

## Текущий итог, 2026-11-15

Реальный isolated GUI cutover и оба native workflow source969ca77 прошли:
original task6ae861d0-dff2-4d00-82b9-984b799e7a87, run20261115-104327-eb51a503.
377 tests,69 commands,65 test summaries — все exit0. Original GUI Save/Exit,
5/5 moves, actual Ready/StateOwned/controller sessions, finalization/keeper,
следующий bootstrap и очередь проверены. Windows17154183168→14482563072 bytes.
Ниже WIP/RUNNING записи — история промежуточных попыток.

Внешняя оболочка FAILED ПОСЛЕ этих эффектов: archive policy сравнила обычный
K:\... и canonical Rust \\?\K:\... как разные строки. До сверки saved-state
hash/bytes она не дошла. Original failed reportSHA
881e7a47f5a88cf4f3e738428cf148230caa463caef3be97910c1d846bd27469,
141 files verified twice, не изменён и НЕ объявляется passed.

Исправлен только lexical drive-prefix binding: UNC/device, traversal, streams
и trailing-dot names по-прежнему запрещены; реальные FileID/hash guards сохранены.
Native archive policy taskb38e095f-8e44-4759-a1e9-d4b79b0949d8 passed20 checks,
raw outputSHA795411400087ebbdf5d58c1bfa598aa9e3e042a11c133b8b95af7dff5022e67f.
Явная support actor pair19/27 добавлена без смены frozen defaults; unknown28 и
другие worker schemas отвергаются. Python support4 и Main33 graph16 tests passed.

Readonly task7eb69264 восстановил исходный proof, который оболочка не успела
скопировать после archive exception. Supplemental proofSHA
337d64e596e0ab9524b44412829dab2ab0e4cf0fb60256db26b5f411a0dc3395;
это копия завершённого исполнения, не новый запуск. Independent execution audit
подтвердил оба полных графа,102 corrupted-graph refusals,15 original-session,
10 marker cases, cold17→19 migration и actual resident connections. Publication
сверена с final committed root/confirmed fact и сохранённым native file hash.
Это execution/publication evidence, не исправленный задним числом successful
full wrapper. Reconciliation JSONs в main worktree
.winbridge/review-204-2026-11-14/third-main33-*.json.

Авторизованный manual archive task8f13cd8f-11a2-4280-8085-3d51d85a76c4 succeeded0:
13 data entries,643890222 bytes (~614 MiB), все original FileID/bytes/hash сохранены,
0 original files deleted. Raw outputSHA
f70b14f8ca050be56162873f14fdcc43925c9e19078c220e0dd622561c005e5b.
Destination original retained-main33-204-20261115-104327-eb51a503/
runtime-failed-1073a1ef-940c-4f73-9a85-cc1417a2e9ba. Все4 исходных Jobs и GUI Job
пусты. Два постоянных marker/lease файла остаются; новая обычная reservation
разрешена, исходная execution custody НЕ восстановлена из JSON.

| Измерение | Время |
| --- | ---: |
| Native command window целиком | 54 мин 12.9 с |
| Два workflow внутри Main test, включая вложенные builds/ожидания | 30 мин 43.8 с |
| Остальные commands и промежутки | 23 мин 29.1 с |
| Cargo reported build intervals (перекрывают строки выше) | 11 мин 53.9 с |
| Первый цикл: замена5 файлов | 138.8 с |
| Первый цикл: activation до writer/service | 146.6 с |
| Первый цикл: controller confirmation | 31.8 с |
| Первый цикл: lifetime, включая намеренное ожидание original deadline | 107.5 с |
| Первый цикл: resident/finalization/keeper | 30.2 /28.5 /11.5 с |

Reported test-body times включают вложенные команды; не складывать их с build
как независимые затраты. Обнаружено медленное продвижение файловых/SQL проверок,
но hashes первого replacement занимали лишь~1.1s из138.8s; хеширование не объясняет
весь этот интервал. Приоритет сейчас — production admission/headless, profiling
каждого SQL/disk вызова и расширенный fault matrix отложены.

Обычный worker48/gen3d78c949/fenced context не менялся, healthy/idle0; ordinary
controller4117/.204:1143 оставлен работать, aux60387 завершён. Тестовых окон нет.
Public install off. Новый headless/compatible-drain блок остаётся в отдельной
feat/updater-headless-disposition-204 и пока не является production capability.


WIP в feat/updater-desktop-cohort-204. Реализован потребляющий factory
RuntimeReplacementGuard::acquire_with_desktop: сравнивает original GUI driver,
исходный ShutdownExitGuard, request/owner/supervisor/worker/runtime и SQL outbox.
Только после revalidation закрываются вместе worker installed set, GUI driver
installed set и отдельный session image pin. Исходные kernel process handles,
state/config/launch gate остаются в guard; failure сохраняет всю оставшуюся custody.
Desktop prepared/old ownership использует настоящий write image exclusion.
Добавлены synthetic scope regression и две native Windows sharing regressions.

Проверки ещё не завершены, factory не подключён к mailbox. Общий v17 Desktop
запрет не снят. Generic read handoff по-прежнему отвергает Desktop exclusion.
Это не installation/activation/keeper/launcher proof и не работающий публичный
updater. Main готовит отдельный проверенный SDK27 snapshot; промежуточный код
остаётся на этой ветке. Далее — отдельный typed activation read handoff под
исходным launch gate с проверкой того же FileID/bytes/hash и retention при ошибке;
нельзя молча использовать generic conversion или реконструировать custody по PID.

Продолжение: typed activation handoff реализован отдельно от generic conversion.
Под исходным DesktopLaunchGate удерживается metadata handle того же файла;
после close WRITE-owner открывается strict read pin и проверяются исходные
FileID/bytes/hash. Интервал не атомарен и не заявляет continuous write denial.
Чужой writer, одинаковые bytes в другом FileID, изменение bytes и утрата authority
обязаны дать failure с исходной metadata reference/уже полученным read handle,
не grant на запуск. Добавлены три native tests с этими реальными файловыми рисками.

В этой ветке factory подключён к original supervisor v17: original quiescence
потребляется только после fresh replacement admission; если shutdown custody
ещё имеет loans, GUI ресурсы возвращаются actor. Ошибка acquisition сохраняет
весь guard. Actor не допускает historical/headless fallback после Desktop Start.
Keeper retirement допускается только после подтверждённой finalization, когда
оригинальная GUI custody прошла через replacement; обычные ownership guards не сняты.
Для первого результата автоматическое GUI reopen отложено: original gate/state
освобождаются вместе с verification pins только после durable Committed и fresh
resident proof, затем Desktop открывается вручную. Public install ещё off.

MSVC all-target Clippy updater/platform с validation прошёл после wiring.
Native тесты этого нового пути и сквозной GUI→worker replacement ещё pending;
успешные main30f3657 component checks не подменяют их. Следующий короткий gate:
scripts/test-desktop-read-handoff-native.ps1,6 tests, no GUI/network/install.
Затем нужны actual GUI Main33 и явное безопасное headless disposition; отсутствие
GUI endpoint/PID само по себе не должно становиться разрешением на замену.

Native primitive gate fcc9a43 прошёл: taskb8a6a29a-f7d4-4f88-9bd8-9e1b9459264b,
run20261115-001458-830a5c53,6 tests,7 verified files. ReportSHA
69fb92ef3ea046b64e16a958393e9be4dc53f9407d289caea712588964511d00.
Source archive WinBridge/sources/desktop-cohort-204-2026-11-14/
winbridge-20261115T001243Z-fcc9a43-b53175fc.zip, SHA
cb009889c235f8b6d97c7165f244a923982a1747d65fc5e2c784f40ebe614289,
manifestf004a250f6fef472f4f961b2c2b86e447fc879839228d2043e40f34e28ffa873.
Все три группы дали exact positive counts3+2+1. Native sharing/gap/writer/identity
cases подтвердились. Windows27,443,548,160→27,143,131,136 bytes; GUI/network/
installation не запускались, test slot204 не использовался. Обычный worker оставить.
Linux updater-dev также passed; updater599/5ignored, остальные выбранные группы
положительные. Отчёт .winbridge/review-204-2026-11-14/cohort-updater-dev/report.json.
Это подтверждает primitives, не GUI→cutover/activation или public readiness.

Следующий gate подготовлен в явном профиле worker19-updater27-desktop:
нормальный hidden GUI Save/Exit перед первым cutover, затем два существующих
Main33 replacement/finalization/bootstrap цикла. Новое доказательство связывает
исходные GUI process/Save receipt/state FileID/hash с worker и первым shutdown.
Архиватор принимает два дополнительных фиксированных файла только с этим
доказательством; без него прежний unknown-file отказ сохранён. Полный GUI Main33 ещё pending, публичная готовность не заявлена.

Production compatible-drain wiring сохранён отдельно в experiment/
desktop-compatible-drain-204. Он не нужен для первого Main33, который намеренно
использует isolated v13 и отдельно проверяет production v19 refusal. Эти guards
не менять ради успешного теста. Автоматическое GUI reopen и дополнительные
fault permutations отложены; сейчас обязательны реальный успешный cutover,
сохранение state и подтверждённая очистка original Jobs.

Archive policy 3114b7d actual Windows passed18 checks. Task
5d19e4a0-6cf3-4fcb-85ce-6a710fbf2439, run20261115-013337-95eee786;
raw output SHA c355879a9204c6345320077fc709f4309e73bd6f9524a243d1eaf648a54efaff.
Default unknown GUI data, changed state SHA and occupied actual Jobs refused;
exact state/lease identities and bytes preserved by archive. Original processes
stopped. Previous attempt ecf7247c failed before fixture process creation because
of an escaped generated path; original failed metadata retained, not replayed.

Full GUI Main33 source916e343 is RUNNING, not passed. Original task
c13bdfb1-192d-494b-bd64-d5267a8e902a, run20261115-041008-c2c74886,
metadata .winbridge/update-preparation/main33-204-20261115-041008-c2c74886/run-info.json
in this worktree. A916e343/B30f3657/C8ce9dc4 all genuine worker19/updater27;
explicit worker17 reference536d8637 remains separate cold migration gate.
Fixed runtime-test-204; original controller4117 and ordinary worker48 unchanged.
Do not resubmit or reuse slot until actual original retirement is confirmed.

All-target Linux Clippy with both validation features found one new cross-platform
compile error in the fixture: Windows-only desktop module called without cfg.
Added explicit non-Windows refusal; strict workspace Clippy recheck passed.
This changes no compiled Windows path in frozen source916e343; its native run
continues under the original task. Linux log:
.winbridge/review-204-2026-11-14/gui-main33-linux-clippy-recheck.log in main worktree.

Main33 source916e343 FAILED before cutover. Report86 files independently verified;
task c13bdfb1 exit1, native pipeline0 passed/1failed. Candidate build and health
passed, actual fixed-slot TCP session9814c507 confirmed, then new fixture tried
runtime/desktop-launch.lock. Actual registration is update-state/desktop-launch.lock.
The same wrong-root assumption also existed in the new typed handoff primitive;
its tests had copied that assumption. Correcting both to the real layout and
making the native wrong-gate case reject a same-runtime but wrong-level gate.
Normal GUI also creates runtime/logs, which must be conserved by the explicit
GUI archival profile (legacy unknown-entry refusal remains unchanged).

Read-only original-case task34b42c46-4e07-4c10-b408-b3ca4f53914c succeeded0:
both original named Jobs and original GUI Job empty; full exclusive file inventory
captured1423 entries/281724776 bytes. Root state265 bytes and original lease
under update-state confirmed. Raw inspection SHA
7da7b09bf5d8fed86ed059bdd8ec1e3e8e31b033822570df99348ce188837a9a.
Original full-run retirement says nativeExitConfirmed=true, executionBodyCompleted=false,
activationJobs=[], no runtime replacement. Aux controller52483 is absent;
ordinary worker generation3d78c949/source48 still healthy idle, unchanged.
Failed runtime-test-204 retained; original reservation is closed, never cold-adopt.
Do not rerun until fixed primitive gate and explicit archival/reuse are resolved.

Corrected-layout native gate3b3625e PASSED: task4586c3d2-aaad-4d97-8d01-18d5d4842b5f,
run20261115-044719-58634203;6 primitive tests plus18 archive-policy checks,
9 files twice verified, reportSHA
0aef67e17d4eb11199f304b1b3bd381c65364dacd1b439df836cada59d1ff8a3.
Actual state-directory gate is retained; same-runtime WRONG root-level gate
refused. Metadata/read/writer/FileID failure cases unchanged. GUI archive keeps
normal logs plus root saved state and nested update-state/desktop-launch.lock.
No GUI/network/install; original failed slot unchanged. Native group times:
56.3s image tests;253.2s read cohort (includes recompilation);3.9s SQL scope;
15.2s archive policy. Windows19,386,847,232→19,389,497,344 bytes.
MSVC Clippy passed;14 Python graph tests passed. Full Main33 still failed,
not promoted to main. Archive plan for original failed runtime prepared separately;
manual archival must not pretend to reacquire original execution reservation.

2026-11-15 continuation: explicit Windows archival approval requested, pending.
Prepared manual script does not open journals, recreate execution custody or
weaken normal runtime reservation guards. It conserves the WHOLE closed failed
runtime (15 top-level entries,281724776 bytes) under its original retained run,
checks original Jobs/processes and full native inventory before/after rename,
then creates a fresh empty slot. Source and archive FileIDs/bytes remain intact;
serialized paths stay historical, never executable adoption evidence.

Original read-only inventories over plain stdout lost the Unicode Привет.txt
name. All FileIDs/hashes stayed equal; refusal prevented any move. Fresh task
61356ae3-d068-4990-9e64-6653f06ee788 returned base64 of UTF-8 JSON, preserving
all1423 names. Prepared plan now uses this inventory and checks typed fields,
not JSON object-property order. Read-only dry run d8673135-58a6-4ef6-b21e-34250837e4e3
succeeded0, rawSHA6e56b257b7bd9e0ee2335e54598447f56e1ae7d3a94d7e279bb39b8a1c072778.
PlanSHA77fd70c1eff437ce5d637954570a947efcceae144ae09539696832bed6a331d9;
scriptSHAc5b416e1c92123add189399c8e19b8a52e57e78125569f73cf6d468ba4d589c6.
Both delivered under WinBridge/maintenance/failed-main33-204-20261115-c13bdfb1.
No archive/slot reuse authorized or executed at this checkpoint.

2026-11-15 user explicitly authorized future archival/cleanup of runtime-test-204,
then runtime-test and runtime-test-205 as well. Persisted in main AGENTS.md,
commits74cb3bb/dfde372, merged into feature. No further approval for these slots;
actual ownership/lease/Job checks still required.

Original failed runtime archival succeeded in taskbbd0b686-a4fa-410c-8125-2b3d9351b3e2.
A missing helper import and denied whole-directory rename stopped earlier attempts
before any move. Used normal per-entry conservation instead: retain exclusive
slot lease and two reusable ownership files, move13 data entries, verify every
original FileID/bytes/hash. No sharing or normal reservation guard was weakened.
ReportSHAeb5c98778d7ce30c98336b0d9e5a2840e36d0610ce26ae6202509826fbb1a7bb,
281724776 total inventoried bytes,1423 original entries, deletedOriginalFiles0.
Archive under the original retained run, runtime-failed-0d973cf9-410f-4e07-a18d-2dee05f6063f.
Historical serialized paths unchanged; no cold execution authority reconstructed.

Fresh full GUI Main33 is RUNNING, source3b3625e/B30f3657/C8ce9dc4:
taska54386d1-d4e3-4bf0-a747-a82d73270361, run20261115-094035-ef4235d4.
Original run-info/request/context saved in this worktree
.winbridge/update-preparation/main33-204-20261115-094035-ef4235d4/.
Observe same task, no slot reuse until original cleanup confirmed.

Second full GUI Main33 source3b3625e FAILED after REAL5/5 replacement, revision22,
before activation. Taska54386d1/run20261115-094035-ef4235d4 terminal1,86 verified
files; reportSHAab6aef1bd3e11896d37d3b08ef559772e140ebc86cd58aa167655f555373cfab.
GUI Save/Exit, exclusive launch gate, drain, original worker exit and final backup
passed. RuntimePreparation5/5 and replacement10 original/prepared owners plus
all native moves succeeded. The historical test observer assumed READ+DELETE
sharing for Desktop and attempted a new DATA read; actual exclusive Desktop
owner correctly refused native32. This is a fixture read issue, not authority
to weaken the original owner, and not a completed activation/install proof.

Fix keeps early Desktop observations to real metadata FileID/size (and proves
DATA open refused32), with no claimed early hash. Ordinary four files still hash
normally. Actual Desktop hashes are read after original finalization confirms
verification pins retired, before second workflow changes installed paths.
Independent reader binds both metadata observations to those actual files and
same finalization command/time. Added a native fake-image observer regression
and --ObserverOnly file-only selection (2 tests). Strict MSVC Clippy passed;
16 Python tests passed including8 corrupted late-read correlations. No production
custody/SQL/API or startup deadlines changed. Native observer and repeated full
GUI gate still pending. Failed runtime remains retained until actual exit audit
and user-authorized per-entry archival; no further permission needed for slots.

Observer-only969ca77 native PASSED: task2ef83b92-2f59-4adf-b92e-32a84bc0484f,
run20261115-103441-21b04947,2 tests,3 files twice verified. ReportSHA
b55e113673a9abed18ab1fdfd7c7970d8cd521e09ff05d57878bdba95df6f1c9;
195029ms includes compilation. Source archive desktop-observer-204-2026-11-15/
winbridge-20261115T103222Z-969ca77-dd8ea1ba.zip, SHA
71b5458f9e28878414fc5495c7fa806df4f4156fbf97605e81904e8490de6432,
manifestf3a44cf7058cdb2959160f41488941f5e75c6a6a3396e3a39a8a3d7c8d578c3a.
Windows17526702080→17154101248 bytes, no GUI/network/install.

Fresh original-case Unicode inspection8e415604 confirmed all3 old Jobs empty
and1434 inventory entries/362579040 bytes. Authorized archival taskdf117034-
7f6d-4c65-83d3-4fb70ebf9994 succeeded0,13 data entries conserved, two ownership
markers retained. Archive rawSHAca2a5585ad8faa0d8e9e84167ef3695390fcf38c7eb7357b5336dc3d97bdb819,
destination original retained-main33-204-20261115-094035-ef4235d4/
runtime-failed-1e0ff7e1-8d0c-460e-871d-07cc2475f332. No original file deleted,
no installed runtime changed, no further approval requested.

Third full GUI gate source969ca77 RUNNING: task6ae861d0-dff2-4d00-82b9-984b799e7a87,
run20261115-104327-eb51a503. A969ca77/B30f3657/C8ce9dc4; same explicit full
worker19-updater27-desktop profile, fixed runtime-test-204. Original run-info/
request/context are in .winbridge/update-preparation/main33-204-20261115-104327-eb51a503/.
Not passed; observe original task and preserve any partial outcome. Do not weaken
ownership, production-refusal or genuine source/schema checks for green output.


2026-11-15, third attempt in progress: first real GUI cycle reached durable
Committed/Confirmed, original verification pins retired and permanent keeper
conversion completed. The actual late Desktop data/hash observations also passed;
this is stronger than the earlier FilesMoved-only failure. First-cycle measured
stages: runtime preparation27.6s, replacement138.8s, activation146.6s,
controller confirmation31.8s, lifetime107.5s (includes intentional original-deadline
wait), resident connection30.2s, finalization28.5s, keeper11.5s. These are sequential
fixture checkpoint intervals, not a claim that every interval is pure product work.
Actual replacement-worker generation4a8ca5e7-d82c-4e64-9866-e58538563ebf connected
on auxiliary204:1144, sessiona0d68871-6daa-44a0-b61a-fd9d16476600.
Second generation is now running under the SAME task6ae861d0/run20261115-104327-eb51a503;
full report, independent audit and all original Job retirement remain unproven.
Do not merge/declare the whole GUI Main33 passed from this partial observation.

Current branch Linux updater-dev PASSED:671 selected tests,8 ignored; updater599,
worker-control33 and all other selected broker/original-parent/abort/opening/CLI
checks passed. Report in main worktree
.winbridge/review-204-2026-11-14/cohort-final-updater-dev/report.json;
available bytes20323233792→20321988608. Build29.1s, updater group118.7s
(includes compilation; actual test body53.9s), worker-control46.1s
(actual test body25.6s). Graph reader16 tests, Desktop preparation reader2 tests,
and Main33 runner wiring3 tests passed. MSVC/native observer evidence above
still applies; no product source changed after source969ca77.
