# Full bootstrap guard при потреблении Start

Source worker19/updater25; public install выключен. Продолжение
[Main32](main32-bounded-runtime-203-2026-10-31.md) и
[matched profile experiment](updater-profile-v3-203-2026-11-01.md).
Это source исправление, Windows outcome пока не получен.

## Основание и выбранная граница

Main32 run20261101-010233-d4f1fa54 сохранил known reservation/admission,
но истёк original3s capture до Start. Измерения runtime full hashes: bounded
parallel около260ms за весь набор. Matched updater opt0/opt1 не дал необходимого
выигрыша ни SQL suite, ни этому hash path. Cargo defaults остаются прежними.

`begin_launch` только читает immutable ancestry, вычисляет fixed ticket и endpoint
и создаёт in-memory Exchange. Он не посылает IPC, не пишет SQL, не создаёт процесс
и не отпускает owner. Однако он повторял full PreparedBootstrap.require_current
(включая helper SHA/Active/runtime SHA/authority) и ещё один full own-state check.
Затем send_start опять выполнял весь тот же набор непосредственно перед Start.
Два лишних runtime inspections расходовали тот же не продлеваемый capture.

Подготовка сохраняет capture physical checks до/после и original known reservation
под текущим authority, затем собирает metadata. Проверка всех изменяемых условий
для эффекта остаётся в consuming send_start. Нет cached SHA, metadata substitute,
нового probe, другого clock или увеличенного TTL. Новая metadata сама не grant;
её получение не делает start_attempted=true и не позволяет принять Created.

## Сохранённые условия

| Граница | Что проверяется |
| --- | --- |
| Original reservation COMMIT | Прежние files/capture/Active/current owner/source/selection checkpoints и retained known result; не менялись. |
| Подготовка Exchange | Тот же capture/actual process+Jobs, known reservation/current authority, immutable ancestry и fixed ticket. Нет effects. |
| Consuming Start | Full helper/config/output pins и SHA; actual sealed Active/Store/context; registration/config/runtime full SHA; original process/Jobs; current known reservation/authority/root; capture до/после. Только затем clock и one-shot Start. |
| Keeper CreateProcess | Прежний actual authenticated original worker peer, ticket/pins/predecessor/Job exclusion, одна creation attempt; не менялись. |
| Publish Spawned | Original created process/physical exclusion, files/Active, known reservation и exact SQL write; известный COMMIT удерживается при post-check failure. |
| Release owner | Known Spawned и current physical/SQL checks; writer закрывается до OS-lock release; original startup clock проверяется после close. |
| Unknown Start/reply | Только Observe того же resident attempt. Нет повторного Start, нового capture или восстановления grants из saved rows. |

`Exchange::checked_start` делает порядок consuming guard→clock→flag/request явным.
При любой ошибке guard clock не читается и Start не выдаётся. Duplicate после
реальной попытки не выполняет guard/clock и не отправляет сообщение. Clock после
долгой проверки не может использовать устаревшее значение начала проверки.
Остальные методы не обходят Start: accept требует start_attempted, publish требует
exact live Created, release требует original opaque Spawned commit.

Это изменение trusted Rust API без нового wire DTO/route/advertised capability.
WorkerBootstrap передаёт полную own-state closure в consuming Start как прежде;
constructor больше не принимает эту closure, чтобы не выдавать ложного обещания
проверки effect preconditions на стадии metadata. Исторический data lookup не
создаёт ни оригинальный PreparedBootstrap, ни capture, ни permission.

## Проверки и следующий gate

Новый regression строит metadata и forged Created reply до Start: физический
accept callback недостижим. Changed file/stale authority/inactive worker/expired
capture не выдают request и не читают clock; crossing original10s deadline
также отказывает. Первый valid Start устанавливает flag, повтор не вызывает guard
или clock. Fixture после deadline fault новая; тест не моделирует clock rewind
как разрешённое восстановление. Это portable модель порядка, не Windows custody.

Проверено:6 focused launch tests;1091 workspace tests/17 ignored/130 groups,
ошибок0. Linux/MSVC workspace all-target Clippy с обоими validation features и
-D warnings passed; fmt/scaffold и14 profile-reader Python tests passed.
После source review/clean distinct exports — один
actual Main32 на fixed runtime-test-204/actual.203:1144, original3s/10s/240s budgets,
полный прежний native набор и retained phase diagnostics. Старые terminal tasks
не replay. Только native outcome покажет, достаточно ли исключения повторов.
Если срок всё ещё истекает, читать новые original phase traces и исправлять
измеренный вклад; не расширять разрешение/TTL ради passing gate.

Установленный worker0.2.0/source48 не менялся; нужен для ordinary fenced test task.
Desktop не нужен, тестовых окон нет. Новый working worker понадобится позднее,
перед actual public update bridge/U4, а не для текущих isolated native gates.


## Native guard groups и исправление independent verifier

Перед следующим Main32 добавлены обязательные `bootstrap-launch-guards` и
`bootstrap-diagnostics-retention`. Старые selectors не удаляются. Independent
reader требует все6 consuming guard tests и1 diagnostics test; проверяет точные
Cargo args, одну полную execution summary, отсутствие failed/ignored, uniqueness
names/count и required names. Nocapture может разрывать name/status line; это не
считается пропуском. Новые tests внутри того же selector допускаются только при
совпадении running/passed/name counts и сохранении всех required tests.

Ревью actual сохранённых75 files run20261101-010233-d4f1fa54 выявило ещё одну
ошибку reader: Main32 использовал Main31 ожидаемые29 finalization tests/0 ignored,
тогда как source25 выполнил41/1. Теперь Main32 явно задаёт41/1; единственный
ignored обязан быть exact owned predecessor_wait_helper. Defaults Main30=24/0
и Main31=29/0 сохранены; historical profiles не переписаны. Retained positive
prefix проверен readonly новым41/1, frozen Main31 по-прежнему отказывает на этих
данных. Это не превращает failed pipeline в pass и не доказывает новые groups.
10 synthetic boundary tests (5 bootstrap+3 finalization+2 keeper) passed, включая
wrong helper/selector, missing test, повтор execution и неверный count.
Следующий full Main32 должен выполнить293 preliminary test executions перед
pipeline при прежнем source наборе. Ещё один full Rust test run не требовался:
после1091 pass изменились только PS/Python readers и документация.


## Accepted native gate

Run`20261101-110018-6ba73003`, task`13d26fd7-2d2d-404b-b7ff-0699cb672756`,
instance`main32-204-74bb6bdced4a`, auxiliary controller PID49057.
Source`93292b8622316a79db9a2b6666021ae6031fba42`, ZIP`winbridge-20261101T105636Z-93292b8-1f5a0640.zip`,
SHA`3dc5720b6828fcc7978bf9d50077d6a4d25af60604279519507d7fa0a58c472a`, manifest`0e47cfa1398c0bdc789467054cf1ed8b2f535f499500ce55cba3a7d8d457af8f`.
Target`af8ffea747a5e2e6fdff7192657d8d287432fa08`, ZIP`winbridge-20261101T105723Z-af8ffea-104ec8e9.zip`,
SHA`1e8515e365020a99ca5a00b4e00394ee7b8d97e5bfccadcfa3e0487a15a84723`, manifest`8e5e7030142d542b9cc156f5fc0996e1d89a20128560d61c5965b62a76573c7e`.
Rust/UI одинаковы; target отличается документацией. Не экспортировать другие
bytes под этими именами и не считать текущий HEAD frozen producer.

Run-info `.winbridge/update-preparation/main32-204-20261101-110018-6ba73003/run-info.json`,
shared `WinBridge/workflow-validation/20261101-110018-6ba73003`.
Observer session48458, log `.winbridge/review-2026-10-31/main32-consuming-guard-native.log`.
Отправлен один fenced request/key; неизвестный ACK/timeout требует наблюдения
того же task, не новой отправки. На момент записи health supervisor compilation
началась, результата нет. Fixed slot runtime-test-204, actual.203:1144;
installed source48/build1793126009319459400/genfa49 не меняется. Desktop не нужен,
окон нет. Перед запуском Debian available15,449,120,768/shared39,083,905,024bytes;
Windows повторяет своё измерение до сборки. Cache owner20261017-061527-f4639971,
retained worker17 SHA536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.

После terminal: positive owned Jobs/process cleanup/archive и independent
`verify-update-bootstrap-main-native.py --profile worker19-updater25 --run-info ...
--source-archive ... --target-archive ...`, затем identical readonly reread.
Если failed: сначала сохранить75+ files/partial logs и original phase diagnostics,
не менять TTL/не replay Start; source stamps/known facts/cleanup проверять отдельно.
При успехе next coordinator не выдавать за второй workflow: Main32 останавливает
его ещё при Requested. Следующий шаг остаётся actual second updater workflow/
retirement/max2, затем future SDK bridge/mixed-version/U2–U4. Public install off.


## Terminal native result: Start прошёл, child startup истёк

Run20261101-110018-6ba73003 завершён exit1. Все293 preliminary test executions/
57 groups прошли; единственный failed command — shutdown-main-pipeline.
First workflow/Confirmed/keeper прошли. Следующий bootstrap сохранил trace:
admission1808ms (remaining at entry2607ms), begin_launch31ms/0 hashes,
Start current checkpoint460ms/9 full hashes, exchange1639ms →Created PID1504,
Spawned1644ms →revision1, release405ms →writerClosed/ownerReleased.
Новая граница consuming guard устранила observed capture expiry без новых TTL.
Новый coordinator завершился до Ready; это НЕ успешный Main32/второй workflow.

77 ready files сверены дважды, report SHA
`9f00e8eaa5da894fc7190d7f811ebe4702e507a72efdc5f9feba7996f531cb06`.
Archive runtime-15735bc3-5ee1-43ed-b2fe-5398f6644a6f в shutdown-main-cases,
plan SHA`7ade95f5969567fd7d1ff3ee0c84cf8aa57626cc315d1b5589ea2063cfd10ae3`,10 entries.
Readonly task10572f40-2c99-4744-be47-7e115ab47320 succeeded0 проверил exact plan/
retirement/оба Job.empty/native exit/no slot processes/root directory identity/
free slot+cache leases. Затем прочёл только pinned B stderr/stdout с exact file
identity/length/SHA из archive plan. B stderr112bytes SHA
`0c8fb28c5cdf45f93093dcc77257823a0ffaf058450e5f95c4b4c2557d814543`:
`Original supervisor startup budget expired before listener/owner`.
B update8a687bbc-a493-4d07-bc58-baadabb319c2/launch1db23940-1f86-4597-b68e-e6cc366a1239,
PID1504 exited. Original paths не переписаны; никакого adoption/replay.
Evidence local `.winbridge/update-preparation/main32-startup-readonly-20261101T103957-08156e`.
Primary4326 жив/aux49057 exited. Installed source48/build1793126009319459400/
genfa49 прежний и idle0. Windows available37,676,007,424bytes после проверки.
Далее измерить current child validation, включая full source inventory; budget10s
не продлевать. Public install/U2–U4/second workflow всё ещё off.
