# Main32 после ревью .204 и полного параллельного hash

**Terminal failed, проверено2026-11-01:** task завершён,75 ready files прочитаны
дважды, report SHA`c09fa8c1f88e1978994d2b19cf3cc7f776acab3b9ae1fd076cada1a28737ff35`.
Reservation/admission прошли; original phase`original_attempt`, `Start` не
отправлялся. Keeper capture истёк перед Start. Это не passed Main32 и не два
workflow. Runtime archived/cleanup отдельно подтверждены; подробности ниже.

Сессия2026-10-31/.203; timestamps artifacts используют UTC2026-11-01.
Source worker19/updater25; public install выключен. Это продолжение
[ревью](../../analysis/updater-main-review-203-2026-10-31.md) и
[измерения runtime](runtime-revalidation-performance-2026-10-31.md).

## Что изменилось перед прогоном

Main включает исправление known-COMMIT `c200727` и bounded joined full-image
verification из `perf/runtime-revalidation-203`, merge`3080a21`. Ранний отказ
после SQLite COMMIT сохраняет original opaque fact; это не даёт разрешения
Start/replay. Все четыре image readers завершаются до возврата, включая ошибки
и panic; spawn failure использует прежний serial inspection. SHA/path/file ID
проверки сохранены, после readers повторно проверяются directory/manifest.

Windows readonly measurement на retained archive: serial median504.155ms,
parallel262.174ms, одинаковые6 hashes/69,338,962bytes на sample. Это основание
для live проверки, не доказательство устранения original3s expiry.
После merge полный workspace1088 passed/17 ignored/130 groups, ошибок0.
Linux/MSVC updater all-target Clippy с update-validation/-D warnings, fmt,
scaffold345 и3 synthetic reader tests passed. Budgets3s/10s/240s не менялись.

## Точная попытка

- Run`20261101-010233-d4f1fa54`.
- Accepted task`4a8fc185-3027-4b15-9d84-b6e709aa060d`.
- Local run-info `.winbridge/update-preparation/main32-204-20261101-010233-d4f1fa54/run-info.json`.
- Observer log `.winbridge/review-2026-10-31/main32-bounded-runtime-native.log`.
- Shared report `WinBridge/workflow-validation/20261101-010233-d4f1fa54`.
- Source archive`winbridge-20261101T005953Z-32981f6-2c6dba91.zip`,
  clean commit`32981f6064f856728b6a28ef79355c24a08a208c`,
  ZIP SHA`4aca2409d0f4ac8b309d76885b304f9a48f4334f299853b060c16e0827c5c95e`,
  manifest`346febdaa14f6cd0e405f9efa1c3e7afbe2db2ebddecf74bb75d60863bdf8824`.
- Target archive`winbridge-20261101T010027Z-df11c57-86c3f682.zip`,
  clean commit`df11c57f3176171136911963c61b4badf9d5d0d9`,
  ZIP SHA`b6944a1313546f9d76699315970851242f20268c7a715e50ee30fa3ed2f2ea34`,
  manifest`44f99aa23250517f97033cfc952983cbd2dbb92070e5d02b6ad9ccdd78f90972`.

Commits различаются документацией; Rust/UI идентичны. Оба clean exports включают
built UI. Их нельзя подменять текущим HEAD или заново экспортировать под теми же
именами. При потере наблюдателя читать этот task/key, не отправлять новый.

## Изоляция и условия Windows

Нужен установленный worker0.2.0/source48; desktop не нужен, окон нет.
Рабочая пара .203:1143/PID4326 и установленный runtime не заменяются.
Отдельный controller запущен на .203:1144/PID28579, instance
`main32-204-f9994740681f`; его owner/config/endpoint сохранены в local run directory.
Постоянный test slot`K:\_proj-26\winbridge\runtime-test-204`.
Actual network connection проверяется сценарием; прежнее firewall разрешение
пути не считается подтверждением нового image/port. First connection budget900s
отделён от исходного startup budget апдейтера.

Readonly preflight task`c2cf01ee-782e-42dd-8fc2-198fbdb3dab4` подтвердил lease/cache,
отсутствие процессов, old archive plan и directory ID2765797879:1835008:72775.
Сам Main32 заново проверяет ownership, preflight не выдаёт permit. Cache run
`20261017-061527-f4639971`; retained worker17 SHA
`536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712`.
Debian free15,484,297,216/shared42,043,334,656bytes перед запуском; Windows free
пишется самим gate. Build caches/Windows validation directories не удалялись.

## Порядок продолжения

Последующее ревью нашло и исправило аналогичную потерю acknowledged Spawned
COMMIT при post-check error. Общий internal typed failure удерживает факт и
передаёт его original launch attempt; replay/current fencing не менялись.
394 updater library tests/4 ignored и Linux/MSVC updater+worker all-target Clippy
passed. [Подробности](../../analysis/updater-main-review-203-2026-10-31.md#дополнительное-ревью-known-spawned-commit).
Это исправление сделано **после** frozen exports этой попытки и не входит в них.
Нельзя объявлять его Windows execution проверенным на основании этого Main32.

Первоначальный checkpoint при запуске superseded terminal результатом ниже.
Не replay эту попытку. Не увеличивать capture/startup deadline и не заменять
hash metadata. Новый полный Main32 нужен после новых данных и исправления причины.

Main32 доказывает первый полный workflow/Active/keeper и создание следующего
координатора, но намеренно останавливает его до второго updater workflow.
После passed Main32: второй полный workflow на новом поколении и retirement
старого keeper; затем stable fresh-updater bridge/mixed-version gate, U2 fault
matrix, U3 attention/UI и U4 actual installed update. Future SDK нельзя объявлять
совместимым простым снятием exact-schema guards. Installed source48 не содержит
нового bridge; его обновление понадобится отдельно перед actual U4.

## Что можно вести независимо

1. `perf/native-build-cache`: унификация feature наборов и предсборка test binaries
   с сохранением exact selectors, source/build identity, cache lease и отчёта
   Cargo/test timings. Не менять bootstrap FSM или сокращать обязательные checks.
2. `feat/updater-ui-status`: представление имеющихся readonly состояний и ошибок,
   mock/Chromium tests; без кнопки установки, новых полномочий и изменения wire DTO
   до согласования стабильного updater API.
3. `docs/updater-handoff-index`: компактный current-state index и разделение
   исторических checkpoint; source/report/receipt pins сохранять неизменными.

Bootstrap/keeper ownership, journal migration и mixed-version bridge пока вести
последовательно: у них общие причинные связи и native evidence. Отдельные агенты
в этой сессии не запускались. Performance ветка уже проверена и слита в main.

## Terminal evidence и следующий эксперимент

Observer завершён1 после terminal failed/exit1. Из60 native commands59 прошли,
в том числе286 test executions/55 groups до main pipeline; только pipeline failed.
Executions могут повторять один selector в разных группах. По logs finalization
достигла Confirmed, parent pins retired, keeper сообщил writerClosed/authorityReleased.
Целиком Main32 prefix не объявляется независимо passed: candidate-health-actor
proof не создан. Worker17→19 cold migration test отдельно passed в том же наборе.

Native bootstrap result: fresh updater query2008ms, preparation13839ms,
`admit`4315ms, knownOriginalCommit=true. `admit` включает работу до получения
capture: эти4315ms **не означают** продление его3s. На следующем шаге
`Original keeper observation expired or changed worker process`, original
resources retained=true, startAttempted=false, supervisor=null. После panic
enclosing fixture guardian завершил owned процессы; старый task не повторяется.

Runtime archive`runtime-archive-de3c85f4-064a-4584-8d59-f1c3e47b052a`,
plan SHA`03d83bde66d5940b2176632b752cdca6df0d780e620c508379f3009adf5d4ef9`,
10 entries; путь внутри этого run/shutdown-main-cases. Windows available bytes
41,930,764,288→40,539,906,048. Никакие validation directories не удалены.
Readonly cleanup task`05e9f089-ab89-4582-b24a-2a3d66999478` succeeded0:
original retirement SHA/marker/scope проверены, nativeExitConfirmed=true,
обе named Job пусты, процессов под slot нет, slot/cache leases доступны,
directory identity2765797879:1835008:72775 прежняя. Preflight не даёт нового grant.
Local cleanup artifacts:
`.winbridge/update-preparation/main32-failed-cleanup-20261101T045135-8f3472`.

Первый audit75 files и штатный `summarize-update-timings.py` независимо подтвердили
те же bytes/report SHA. Сохранены `main32-failed-ready-audit.json`,
`main32-terminal-timing-audit.json`, `main32-failed-cleanup-audit.json` в review
directory. Installed source48/build1793126009319459400/genfa49/context прежние,
active0/maintenance/recovery errors=null; controller4326 жив, auxiliary28579 вышел.
Рабочий worker оставить, desktop можно закрыть; окон не было.

Найдено ограничение диагностики: successful admission не сохранял snapshot trace
в owner, `admissionDiagnostics` был null при последующей ошибке Start. Подробные
stderr timings активированного child были только в bounded RAM tail keeper и
не попали в файлы отчёта. Считать их измеренными по eprintln нельзя.
Source исправлен: completed original phase snapshots удерживаются в
PreparedBootstrap/Attempt/Session и failure, success validation report сохраняет
их перед finish. Максимум8 phases×32 checkpoints, first result сохраняется,
нет tokens/paths, SQL/IO/timer/authority effects. Это наблюдения, не freshness grant.
Новый portable regression проверяет successful phase→later failure, first-result
retention и bounded growth. Полный updater-library395 passed/4 ignored, Linux/MSVC
updater+worker all-target Clippy с обоими validation features/-D warnings passed.
Новый Windows execution этих diagnostics ещё впереди.

Следующий отдельный performance experiment: сравнить dev/test updater opt-level1
с прежним opt0 на том же readonly retained runtime, сохранив SHA/identity guards,
debug assertions, overflow checks и все deadlines. Это гипотеза об overhead
debug generics/validation, не установленная причина expiry. Сначала clean branch,
local checks и native paired hashes; только при полезном результате merge и один
новый Main32 с сохранённой диагностикой. Не урезать mandatory test selectors.
