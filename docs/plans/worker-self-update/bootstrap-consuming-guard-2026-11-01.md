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
