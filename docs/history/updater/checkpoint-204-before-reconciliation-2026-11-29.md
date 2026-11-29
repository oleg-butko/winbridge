# Архив промежуточных записей .204 до сверки 29 ноября 2026

Это исторический снимок прежних handoff и roadmap. Внутри сохранены промежуточные
статусы, которые позднее изменились; они не описывают текущий runtime.
Актуальное состояние — в [handoff](../../handoff.md) и
[итоговом отчёте](../../validation/updater-progress-204-2026-11-29.md).

## Прежний handoff

# WinBridge: текущая точка продолжения

29 ноября/.204: **TEST5a→26 ВЫПОЛНЯЕТСЯ**, не повторять Start.
Root **377ba214-4c31-428a-832e-8c75a409187b**, key
**reservation-install-4a09cf08-2acf-4bda-b474-272e26751ace**.
Target26db774da2692155bed741265c8af7375d5390a9/fullb7f34f11, normal/headless.
Source baseline5a/generation6cf25714-800e-40d4-be6b-dd39cc661f6a/contextd946.
Watch exec14851, reservation-install-watch.py/log/last-observation.json;
start reply reservation-install-start-reply.json. Все5 исходных complete histories
в reservation-install-history-before.json. Free Windows18135560192 / Debian10292785152.
TEST Desktop отсутствовал; production18452/launcher11748 остаются запущенными.
При подтверждённом успехе: actual Info+compare history/new fixture+track successor,
затем настоящий TEST save_and_exit из26. Новая ветка fix/desktop-reservation-recovery-204
ещё не слита в main:23 portable tests/MSVC Clippy passed, native pending.
Full ZIP WinBridge/updater-dev/desktop-reservation-full-sources-204/
winbridge-20261129T130746Z-26db774-ff7cedc6.zip, SHA
34ae032a8223ff51878bcdbb4456c3cfbaa5861eaeba1b90a578607fc152a15b;
manifestb7f34f11a8bc3f8f8c25ded9cfbe886738050c0a893625072daf06e0fb731eef.
UI exact4 verified files reused from5a: UI build inputs unchanged.

29 ноября/.204: **Production35 остановлен ДО cutover; Standard Save/Exit ещё не готов**.
Operator `.winbridge/installed-updates/46816b17-2dd6-4a63-9f18-b02f3db6c92a/state.json`,
key standard-c105e3e6-77e2-4eba-8a87-5af18640ce09, root
**35e2885f-1594-459d-a08d-c4836711328d**. Source/build/health/support прошли;
Desktop outbox только Prepared/rev0 (Save НЕ выдан). Reserve broker exchange
истёк через45s из120s оригинального окна. Runtime не заменялся.
Однократный update-abort через launcher6866409f записал failed_before_cutover.
Последующий native proof362a1dbe: supervisor stopped/physical unavailable, lease=null,
queue running/connected, errors null. Все1084 tasks/10747 rows/18567144 bytes
исходной истории совпали точно; текущих tasks1123 (39 operator/observer tasks). Production worker18452/source62/gen
c5f3aa86 и Desktop12936 прежние. Debian controller34085 прежний; НЕ активировать
подготовленный controller по failed operator. Повторный Start не отправлять.
Readonly history baseline15a69816:1084 tasks/10747 rows/18567144 bytes,
`...\staging\production-final5a-history-v2-204-20261129\work\baseline.json`.
Native inspection5e544f79 и read-only invalid broker probe626edc44 passed;
invalid-frame broker probe получил EOF за118ms; это не проверка Reserve. Нужна проверка live Desktop reservation,
а не сетевого firewall: обмен локальный IPC.
Recovery/diagnostic draft в отдельной fix/desktop-reservation-recovery-204:
после unknown Reserve только Observe same reservation, затем первый Save;
оригинальный deadline не продлевать. Windows MSVC Clippy и23 portable Desktop tests passed; native Save/Exit pending.
В main не принят.

**TEST79→5a/root22 полностью завершён**: root22a76ac0-67a7-4a93-b71e-5d10e97d5026,
key store-pin-runtime-d6a3c1e8-8297-4d99-b64c-0dbda59dd63e, historical/committed/error=null.
Actual gen6cf25714-800e-40d4-be6b-dd39cc661f6a, source5a/full3d2a7cee/contextd946
connected .204:1144, errors null. Все4 прежних task records/events/output совпали;
новая fixturea475b098-6c3f-41bc-abc3-54206d1d921e succeeded0.
Native packageb074f4e1 succeeded0, run23 tracks root22; initial child20872 исторический,
не использовать для cold stop/start. Store guard из79 реально исполнился до coordinator.
Новая on-demand timing в5a измеряет Store wait/hold после release; её log проверять
при последующих обновлениях ИЗ5a. 12 portable tests/MSVC Clippy passed.
Полный fault gate/Main33 этим не закрыт. [Validation](../../validation/updater-store-timing-204-2026-11-29.md).

29 ноября/.204: **root95 metadata recovery завершён без ручных команд**.
Apply130ad6cb-1214-4932-9cd8-6bb6d19afafa exited0, resultSHA
 da6af0f90306cc5d9f89fd3af17999e500a18599b9d8c178a275187eeaf7ab74,
`WinBridge/unstarted-retire-apply-v2-204-20261129/result.json` twice verified.
Все1083 tasks/10737 output rows/18514380bytes совпали полностью. Root95 теперь
failed_before_cutover, updater idle; TaskDB не восстанавливалась и runtime не
заменялся. Backup `...\archives\history-20261129T120754121596Z`, managed history
со snapshots обоих SQLite/guard/планом. Старый Job worker22004+conhost5332 empty,
keeper9384 exited. Completed guard53 архивирован существующим reconciler.
Desktop12936 не закрывался. Новый cold worker **18452**, gen
**c5f3aa86-5e22-4385-a20b-1f278d62fae0**, source62c27d27, connected .204:1143,
queue running, configdf72/context48f843d5 unchanged. Первый applydf8 отказал до
backups/queue mutation из-за sibling import под Python-I; v2 использует explicit
verified module loader. Никаких updater/task DB из старых копий не ставилось.

**Сейчас реальный MCP TEST update ВЫПОЛНЯЕТСЯ**, Start не повторять:
key **store-fix-dcfa421f-55d0-4b0b-985c-fda6c5c575af**,
root **d7b089f4-30e8-43a5-bb91-4ec8e43cabf4**, e1022a6c →79bfd54b/full6c0aba58.
Исходные3 complete task records/events/output сохранены в
`.winbridge/review-204-2026-11-23/store-fix-history-before.json`.
Caller `.winbridge/review-204-2026-11-23/store-fix-watch.py`, log counterpart,
exec44220; Observe original key/context/generation, no automatic Start retry.
Native TEST run23/root6de остаётся прежним until created successor; после успеха
track newest rootd7 и проверить actual Info+history. Production rollout ещё впереди.
Для фактической проверки admission именно в worker с fix нужен последующий
TEST update из79 (текущий переход начинает старый worker e102). Небольшая
on-demand Store wait/hold telemetry готовится на отдельной ветке
`feat/updater-store-timing-204`, не новый idle timer/не изменение deadlines.
[Recovery gate](../../validation/updater-unstarted-recovery-204-2026-11-29.md).

29 ноября/.204: **готовится/запускается metadata recovery root95 через внешний launcher**.
Feature `feat/updater-unstarted-recovery-204`, source79bfd54b:6 unit+2 CLI/40
runner tests, Linux/MSVC Clippy и8 native Windows tests passed. Actual live-worker
refusal: updater epoch19/sequence126/root Requested rev0 unchanged. Normal helper
`...\staging\unstarted-recovery-native-204-20261129\work\helper\winbridge-update.exe`,
SHA21fef6bb20dfd6cb9d4aa7b3eba59c7ca299ad9492b2dd78137522a42b5fd810.
Frozen native reportSHA f6d0da3b0498fbfc16a7ec024ef3b0668ca3a8253074447b359eafa7d8035bdd.

Read-only preparation79f4c349 succeeded0, planSHA
fd8b7d573b9e7f97e4d8bd41141c36a5cf9043cffacb542e6ca4dfe882a3d873,
`...\staging\unstarted-retire-prepare-v3-204-20261129\plan.json`.
Первый preflight ошибочно запретил любой guard (на деле завершённый53), второй
требовал Job count1 (реально worker22004 + его conhost5332). Условия исправлены;
ни один из них не менял runtime/journals. Job physical membership подтверждён,
Desktop12936 вне Job, не закрывать. UIA experiment2aaa2203 сохранён отдельно и
НЕ запускался: здесь он не нужен. Source62 runtime/TaskDB сохраняются.

Apply service operation **df8de603-2cd7-4165-88c7-ea8fcb276a35**, package
`WinBridge/unstarted-retire-apply-204-20261129`, observe tag
`unstarted-retire-apply-observe-204-20261129`. Сначала consistent snapshots обоих
журналов/guard в managed history archive, затем own admission pause, stop точного
Job worker+conhost и keeper9384 после empty proof; новый retire-unstarted для95,
существующий reconcile-completed-restart53, один cold worker62 и own resume.
Не повторять Run при неизвестном результате; наблюдать progress/result.json
с SHA в этом shared package. Базы из старой копии не восстанавливаются.
После успеха сверить все1083 текущие task/output fingerprints. Production ещё
не обновлён до нового API. TEST19544/run23/root6de оставлен, controller34085 прежний.
Full source79bfd54b для следующего обычного update: ZIP
`WinBridge/updater-dev/unstarted-recovery-full-sources-204/winbridge-20261129T071954Z-79bfd54-8dd1c568.zip`,
SHAdbee3e595d9733d50e1847db0d3a8e5f7dce2b8a913487df7fb256d91c7ab1c3,
manifest6c0aba582348e2f45add9eb1076e7fd80fd5c150fe2c567fb4c20a724a81565a.
UI bytes взяты из verified e102 ZIP; UI/build inputs не менялись.

29 ноября/.204: Store admission fix **de537b10**:12 Linux tests, Windows MSVC
Clippy и13 native Windows tests passed; reportSHA
5b45ad24be2742ec35243a52d3334ae315c4cc6e9a6c0865cd57bca2c8d7a39b,
`WinBridge/bootstrap-store-native-204-20261129/report.json` (files twice verified).
Ревью: guard Store взят до SQL, не пересекает await; prepared files потребляются
только после допуска. Сроки keeper/Start и checks не ослаблены. Actual workflow
с этим fix ещё впереди; пока только targeted regressions/компиляция native пути.
[Причина, исправление, границы](../../validation/updater-bootstrap-store-204-2026-11-29.md).

Readonly production proof e1315609 exited0: **все1068 прежних задач и10617 строк
вывода /17764203bytes неизменны**. Worker22004/gen66d36f2d на62c работает,
активных задач0, maintenance/recovery errors=null; новых задач наблюдения15.
Неудачный root95 остаётся Requested, его ресурсы/owner сохранены. Следующее —
подготовленный recovery этой попытки через внешний launcher с нынешней task DB,
проверка fix в полном TEST переходе и рабочий rollout. Production не объявлять
обновлённым; prepared Debian controller пока не запускать. Ничего вручную на
Windows не требуется; launcher11748/control4396 и worker оставить работающими.

29 ноября/.204: **production rollout остановился ДО замены runtime**.
Root **95dbfe53-01d8-4b36-9e22-da550c82da58**, key
**standard-8510fc4a-8eea-45f7-8365-45409470406c**, Requested/rev0;
operator `.winbridge/installed-updates/7bfc3dd5-5e02-4b20-8e44-42e3a2d567cd/state.json`
needs-inspection. Ошибка `Original bootstrap admission: Bootstrap Store busy`.
Independent diagnostic19f02e7d: admission checkpoints files_checked236ms /
capture_checked236ms, затем отказ до own_state_checked; knownOriginalCommit=false,
startAttempted=false. Active root retained, не повторять Start/не править SQL.
Production62c27d27/PID22004 продолжает работать; Desktop не закрывался,
контроллер34085 ещё прежний. TEST successor19544/run23/root6de работает.
Независимый control4396/native launcher11748 остаётся каналом восстановления.

Baseline534deba9 exited0: **1068 tasks /10617 output rows /17764203bytes**,
fingerprints в `K:\_proj-26\winbridge\.winbridge\updater\staging\agent-production-history-204-20261129\baseline.json`.
После recovery сверить все исходные task/output, не только счётчики.
Причина локализована: nonblocking Store checkpoint в bootstrap admission может
столкнуться с обычным scheduler/status RPC. Исправление прорабатывается отдельно
в `fix/updater-bootstrap-store-204`, worktree `.winbridge/worktrees/updater-bootstrap-store-204`.
Получать Store до updater SQL и проверять тот же guard внутри короткого sync
admission; не ждать Store под SQL, не обновлять grants и не держать guard через await.
Пока не объявлять fix/native gate или production rollout успешными.

Frozen production controller1166277e уже подготовлен (не запущен) в
`.winbridge/controller-runtime-updates/20261129T065200Z-agent-management-production`;
activation script откажет до Windows succeeded. После исходного recovery/исправления
и рабочего update — controller switch + actual MCP Inspect.

29 ноября/.204: **агентский вход updater проверен сквозным MCP update в TEST**.
Root **6de6fe9d-524a-43e2-b81e-f3bb5b695f3f**, исходный key
**agent-mcp-68ab1685-1e30-4058-9ebd-e7dae84db7c8**, b5dcab4f → e1022a6c.
MCP Observe вернул historical/committed/error=null; supervisor completed/error=null,
activeUpdateId=null. Actual worker **PID19544**, generation
**d404dd08-a6c9-47ac-aee1-89f0ac6277f8**, sourcee1022a6c, connected .204:1144,
maintenanceError/journalRecoveryRequired=null. Две исходные task records/events/
output chunks сравнены полностью и совпали; новая fixture5f9492f6 succeeded0.
Точный повтор старого Start вернул тот же root без новой попытки; изменённый
payload того же key получил rejected_before_dispatch. Переход не требовал
ручных Windows команд. [Gate и ограничения](../../validation/updater-agent-entry-204-2026-11-28.md).

Native launcher11748/control4396 оставлены работать. TEST **run23** удерживает
successor root6de после успешного track-successor package d05712e7;
`run.pid=20872/indeterminate` описывает исходный завершившийся процесс,
а не текущий PID19544. Слот занят этим successor: не делать cold start/reset.
TEST installation0aa46728-6c0b-479a-a581-221735f28b94, journal
 d9460640-3af1-428d-88c7-818fb62d221a сохранены. Старый TEST runtime целиком
сохранён в archive `runtime-test-204-before-agent-agent-mcp-test-reset-204-20261129T062345Z`.

Production62c27d27 пока не обновлялся этим входом. Следующий этап — проверенная
поставка в рабочий runtime через существующий Standard/launcher, затем обновление
Debian controller и actual MCP Inspect. Старый production worker не поддерживает
новый API: shell fallback не добавлять. Полную fault matrix/новый UI откладываем;
сохранение текущей истории, rollback и подтверждение рабочего режима обязательны.
Frozen full1467 Linux /884 Windows и late-close12 Windows passed; новый Main33
этим не заявлен. Ревью после gate: lock/close race исправлена b5, иных важных
ошибок в завершённом пути не найдено. Main report общего dispatch сохранён.

29 ноября06:25UTC/.204: Windows fullf77 PASSED:884/45,41 commands,85 files twice,
SHAc3d82911…; поздний fixb5 проверен native12 management tests task5a495c02,
SHA9a12d0b9… . [Числа/проверки](../../validation/updater-agent-entry-204-2026-11-28.md).
Следующий шаг — настоящий MCP update в TEST; готовность U2 ещё не отмечать.

Normal baselineB5 candidate built через external packagee85b1ed1:
`K:\_proj-26\winbridge\.winbridge\updater\staging\agent-mcp-baseline-build-204-20261129T061408Z\work\candidate`,
reportSHA11829ee27e27ce679753b26422e1a6cab4db8d61a0f6720f7133bbabbebec2e7.
Source raw `...\staging\agent-close-delta-204-20261129\winbridge`, manifest24c3c94d…,
commitb5dcab4f2a59d4b7724546274bf2130a0d6dbf38; ZIP269e5a6d… в
WinBridge/updater-dev/agent-management-close-sources-204.
Prepared offline repair ab50/plan9f148328 hash26beb2a2…, apply92755678
**refused before effects**: старый worker guard. Не менять guard/SQLite вручную.

Идёт разрешённый fresh TEST reset: external package **ee27ca9c-36bd-49d8-ba8c-9322660292e0**,
exec session88889, operator tagagent-mcp-test-reset-observe-20261129.
Shared/staging **agent-mcp-test-reset-204-20261129T062345Z**, work child.
Он проверяет native run22stopped/trackedUpdates[]/нет runtime processes,
переносит весь closed runtime (включая WAL) в
`K:\_proj-26\winbridge\.winbridge\updater\archives\runtime-test-204-before-agent-agent-mcp-test-reset-204-20261129T062345Z`,
затем вызывает штатный initialize-windows-updater.ps1. Old TaskDB/journals не
переписывает, архив содержит всю прежнюю TEST историю; новые cycle fixtures будут
проверяться отдельно. Не стартует worker. Сначала наблюдать ЭТУ операцию;
после успеха — native launcher start **run23**, connection .204:1144 и MCP Inspect.
Generated client `.winbridge/review-204-2026-11-23/agent-mcp-client.py` записывает
intent до одного MCP вызова; никакого Start retry. Test controller65971/source116
жив, savedimage SHA76dd3b… . Production source62c/gen66d36f2d unchanged/healthy.

29 ноября02:41UTC /28 ноября/.204: **Windows full ВЫПОЛНЯЕТСЯ**, не повторять.
Frozen source f77af3b162e569e1ab03153a8f2c7583b8454839, built-UI archive
`WinBridge/updater-dev/agent-management-full-sources-204/winbridge-20261129T022248Z-f77af3b-b5cbe6b3.zip`,
SHA9efcf4a3a816227bd4600822436a13fa69777645a8002870636910f4ab53a4e5,
manifestf73f3ca1a8ca20e2d88511847addfc8c03937fb7fb5cae6c2bf929ab0fdb3d39.
Task **3623ad23-52e7-4d07-8108-07a384b9448b**, exec session42646;
metadata `.winbridge/worktrees/updater-readiness-204/.winbridge/updater-dev/20261129-022307-8335b378/accepted-run-info.json`.
Observe через feature runner --observe SAME meta. Native full не устанавливает runtime
и не подтверждает Main33/реальный MCP update. Уже завершились compilation,
desktop/backend и management group; updater679 tests ещё выполняются.

При последующем ревью найден/исправлен queued-close race: adapter мог пройти
initial ready до ожидания command lock, затем войти после закрытия serving.
Добавлен повторный ready check под общей блокировкой и один Windows regression
для обоих adapters/удержания callback lease. **ЭТОГО исправления нет в frozenf77**;
после full нужны targeted native management tests актуального source, затем
настоящий MCP цикл. Не приписывать текущему full покрытие поздней правки.

Тестовый controller обновлён: PID65971, gen2985e70e-0a57-4712-b50b-55ca759b3e6f,
source1166277e85533c361dc1f2f795dc908940212947, SHA76dd3bbd14707ce5ff1e13881b65f1ff0189e2a4eaf9c7733610d66bbf392a12,
endpoint .204:1144, тот же test config. Saved executable/receipt в
`.winbridge/controller-runtime-updates/20261129T022554Z-agent-management-test/`.
Фактический MCP→Unix API test: offline worker даёт isError/"no command transmitted";
proof `.winbridge/review-204-2026-11-23/agent-mcp-test-controller-offline-proof.json`.
Основной controller34085 и production worker22004/source62c/gen66d36f2d connected/idle.

Через независимый launcher выполнено **только чтение** TEST runtime:
packagef087dac2-63d6-4551-a941-2a8fed2d9f97 exited0, run22stopped,trackedUpdates[].
Targetruntime source59feb386a4d2c31ae31d7720cc3f5e7924511d25, installed set valid,
installationa838d284-da41-4b69-8b9f-6f4be7cbc53d, updater27/activeUpdateIdnull,
Windows свободно21742112768bytes. Config .204:1144, sourceDirectory
`K:\_proj-26\winbridge\.winbridge\updater\staging\main15-gui-fixture-204-20261126\winbridge`,
packages `K:\VMs\shared\WinBridge\sources\launcher-slots-204-20261123`.
Saved response `.winbridge/review-204-2026-11-23/agent-test-runtime-preflight-observe-20261129/response.json`.
PID9144 в verification output — разовый readonly CLI, **не** запущенный worker.
Нормальный baseline нового code нужно собрать отдельно (full check использует
validation worker, который ordinary Start запрещает). Рассмотреть existing
repair-windows-runtime.ps1 для stoppedTEST с сохранением config/journals/taskDB;
owned run/Job stop уже подтверждён native, проверки при apply не обходить.
Native11748/control4396 оставить; ручные команды на Windows не нужны.

28 ноября/.204: новая реализация находится только в feat/updater-agent-management-204
(worktree .winbridge/worktrees/updater-readiness-204). Общий обработчик baf76874
отдельно принят на Windows: a925985c succeeded0,794 passed/44 ignored; в main он
сохранён как47c69cb7 с отчётом. Этот receipt НЕ относится к последующему MCP коду.

В feature добавлены agent_update request/response, typed controller API и MCP
winbridge_installed_update; один installed manager и общая сериализация, исходные
context/generation/key без rebind, no Start replay при timeout/connection loss,
общие RPC quotas и честные unknown/operation errors. Discovery regression
исправлена: capability+fingerprint публикуются вместе только installed manager.
23 controller lib +13 protocol +18 transport,7 MCP integration и5 worker network
проверок пройдены. Generated TypeScript добавлен; UI typecheck и Windows MSVC Clippy
worker/controller --all-targets passed. Linux full по1166277e passed:1467 tests/19 ignored, contracts, desktop-preparation,
typecheck/UI build. Native новых State-тестов/Windows full и реальный MCP цикл
ещё требуются. [Промежуточный отчёт](../../validation/updater-agent-entry-204-2026-11-28.md).

Следующее: Windows full checks по shared protocol/WebSocket/controller policy, затем один
настоящий MCP цикл в runtime-test-204 через независимый launcher. Рабочий worker
не обновлять до этих результатов; Main33 guards и full package не ослаблять.
Production22004/keeper9384, native11748/control4396 оставить работать.

28 ноября/.204: сверка U2 выявила настоящий пробел — agent MCP admission/observe
ещё не подключён, хотя установленный management CLI/IPC уже работает. Выбран
повторный вход в тот же менеджер, отдельный typed session contract; readonly
extension и frozen LocalRequest не превращать в управляющий канал. Промежуточный
план сохранён отдельно в review/updater-readiness-204.

При подготовительном ревью исправлен MCP JSON parsing: duplicate object fields
(включая вложенные/escaped taskId и idempotencyKey) отклоняются до dispatch, а не
схлопываются в serde_json::Value. Ограничения размера/глубины сохранены; следующий
корректный frame обрабатывается. 21 controller lib +6 MCP integration tests passed;
Clippy controller lib/MCP и fmt passed. Сборка59.30s, сами тесты3.21s,
свободно12GiB перед сборкой. Изменение касается
Debian MCP reader; Windows runtime не заменён и новый full/Main33 не требуется.

Independent control повторно ответил из Debian: request a4dadeeb-7357-409d-aa20-08b8256ea104,
client4396/native11748, operation041f58ea exited0, TEST run22 stopped,
trackedUpdates=[]; повторного Run не было. Launcher и рабочий worker оставить.

29 ноября01:20UTC /28 ноябряEST: PID/observation исправление **a7f86302** в main,
установленный client4396/SHA38954b50… совпадает с Git/delivered source.13 tests,
actual discovery/inspection/TEST stop и pending→actual readonly proof passed.
Оба pre-change backups и exact restore commands в validation report выше по ссылке.
Активных Windows операций нет; production22004/keeper9384, native11748 и скрытый
client4396 оставить. TEST run22 stopped, trackedUpdates=[]; CLI old observers закрыты.

Следующий этап — **сверка полноты updater плана**, не новый прогон того же кода.
В docs/plans/worker-self-update/README.md остаются U2–U4 unchecked пункты;
часть evidence уже есть (GUI drafts/cold, backup/recovery/report), поэтому сначала
сверить фактический код/квитанции, не повторять реализацию и не отмечать полную
fault matrix подтверждённой. Первый unchecked — отдельный MCP admission/observe
контракт. Предварительный rg update/maintenance по apps/controller/src/mcp* пуст;
перед выводом прочитать весь MCP route/SDK и существующий management contract.
Идеи/промежуточный анализ — отдельная ветка, как просил пользователь. Приоритет:
рабочий агентский updater без ручных Windows команд, сохранение данных/откат.
Rust/full/Main33 не менялись последним Python fix; не запускать широкий gate без
нового риска. Сам native server в PID discovery приёмке не перезапускался, не
утверждать проверку реального reboot; kernel API реальный, PID change unit-tested.


29 ноября01:18UTC (28 ноября/.204): **PID discovery + readonly retry установлены**.
Control-клиент **4396**, session **e137319c-20c1-4de9-bad9-1f5a9850892f**,
SHA **38954b50e5ce389a970b43ddd676349ff631c2090cef865b920a40a6543fd68d**,
script local staging **launcher-control-observation-204-20261129T011050Z**.
Native launcher11748/source4cd3 прежний. Shared startup CMD БЕЗ --launcher-pid,
helper больше не требует11748 и понимает observation_pending. Два pre-change
backups/точные restore commands в [отчёте](../../validation/launcher-control-discovery-204-2026-11-28.md).
13 Linux passed, actual kernel discovery3133, upgrades8c3/34 exited0,
actual observation proofb94 exited0, все frozen results/SHA twice verified.
New source больше не требует ручного ввода PID. Native server не перезапускался;
реальная kernel discovery проверена, смена server PID — unit1234→5678.

**TEST run22/root67 STOPPED**, service041f58ea exited0, native.trackedUpdates=[],
worker17592/keeper18240/owned Job exit подтверждён native stop. Первый status
поймал connect timeout; Run не повторяли, same-op readonly inspection подтвердила
успех. Это вызвало исправление pending/backoff, без нового runtime guard.
Нативные45s RPC прежние, Python CLI caller100s; updater lifetime budgets не менялись.
Main worker22004/keeper9384/gen66d36f2d connected/idle, no recovery/maintenance error.
Оставить native launcher11748 и рабочий worker; control4396 скрыт. Активных native
прогонов нет, slot204 free. Next: фиксация/ревью текущего исправления, затем сверка
оставшихся требований плана без нового широкого gate по неизменённому Rust.


28 ноября/.20421:45UTC: fast runner **закоммичен/отправлен в main41ec59da**,
8 production script files byte-equal tested source109. Private meter/5 tests
остались в perf ветке. Native792/44, default Cargo smoke, cleanup и main40+3
проверены. Worker22004/keeper9384 connected/idle/no errors; native11748 и client13772
оставлены работать. Широкий gate повторять без нового изменения не нужно.

**При финальном startup review найден реальный оставшийся пробел:**
`scripts/launcher-control.py` по умолчанию использует PID11748; Shared
`WinBridge/launcher-control-204/Start-launcher-control.cmd` тоже передаёт11748.
После перезапуска native launcher PID меняется, поэтому прежний Ready не даёт
работающий автоматический канал. Сейчас связь исправна, это задача следующего шага.
Исправить обнаружение текущего server PID по same-user slot204 named pipe и
проверять ожидаемый executable/hash; native peer checks не ослаблять. При
перезапуске native server клиент должен обновить адресацию без повторного Run;
durable intent/unknown effect правила сохранить. Endpoint transport:
\\.\pipe\WinBridge-<current-user-SID>-test-launcher-204. Open/close без request
безопасен: native read::<Request> error ведёт continue, не завершает launcher.
GetNamedPipeServerProcessId даёт actual PID; проверить image path/SHA перед выбором.
Native11748 пока НЕ останавливать: он tracks TEST run22/root67 с successor/keeper.
Достаточно обновить Python client и автоматически перезапустить его через тот же
native service-package механизм (как previous2e5c8c3d). Native EXE/рабочий worker
не требуют замены. Current native SHA4cd3bec5…/path test-launcher-204-service-main15,
client SHA88519c71…/PID13772, ready sessione75e168d… . Полные значения в earlier entry.
Перед изменением важного untracked Shared startup CMD и локального manually
maintained helper launcher-control-request.py выполнить codex-backup; это не
секреты. Generated delivered Python восстанавливается из Git. Убрать hardcoded
PID из startup и helper assertion, сохранив client/source SHA/session fences.
После изменения — Linux cases + actual readonly discovery/inspection via native,
обновление delivery/ready SHA и отчёт о backup/точных restore командах.


28 ноября/.20421:42UTC: **штатный --parallel-tests PASSED, рабочая опция добавлена в main**.
Task7fdd4f71 succeeded0, source10990e72,792 passed/44 ignored,21 commands,55 files
twice, reportSHA4711260d38cb63d095b71b7942f97b148c04eb84bdd429804f78eaef7c7b1f58.
Вся Windows task832161ms; command window808036ms, command sum979043ms включает
перекрытие. [Ревью/точные этапы](../../validation/prebuilt-test-pair-204-2026-11-28.md).
Две предыдущие пары30.38%/31.47% относятся к двум группам, не к полной matrix.

В main взяты только8 рабочих scripts (byte-equal frozen source109), без
experiment-test-pair.py/его tests/промежуточного perf plan. CLI explicit flag
--parallel-tests только Windows updater-dev; по умолчанию CLI serial, в AGENTS
быстрый вариант рекомендован для Windows. Full/Main33 прежние, runtime не менялся.
Main40+3 local tests passed, actual default Cargo smokea79226b9 passed1/702ms,
cleanup4e8f2a35 succeeded0: test processes empty, locks released,17.647GB free.
Финальная accepted receipt скопирована из worktree в main ignored evidence:
`.winbridge/review-204-2026-11-23/prebuilt-opt-in-native-receipt/accepted-run-info.json`.
Активных Windows прогонов нет. Worker22004/keeper9384/native launcher11748/client13772
оставлены работать; Desktop12936 background/sound off. Не переигрывать старые
accepted tasks. Следующее — финальное ревью/фиксация текущей итерации и сверка
готовности с roadmap; не запускать новый широкий gate без нового риска/изменения.


28 ноября/.20421:25UTC: **reversed pair PASSED**,611/622s serial→425/426s paired,
выигрыш30.38% и31.47%, все679 passed/44 ignored неизменны. Cleanup1fa042e5
succeeded0, cache locks released/test processes empty,17.990GB free. Source scripts
опционального runner в perf ветке10990e72; code ещё НЕ merge в main.

**Полный штатный updater-dev с --parallel-tests сейчас RUNNING**:
task **7fdd4f71-33b4-458e-ba1c-a9e95f069a00**, run **20261128-212429-158c4f6e**,
CLI exec64096. META (absolute):
`/home/user1/winbridge/.winbridge/worktrees/updater-test-timing-204/.winbridge/updater-dev/20261128-212429-158c4f6e/accepted-run-info.json`.
Наблюдать branch `scripts/check-updater.py --observe ABS-META`; original source
архив/source10990e72 сохранён в accepted meta. Не submit/replay, не запускать
Cargo в Windows validation caches. Новый native report ещё НЕ passed.
Report Shared `WinBridge/updater-dev/20261128-212429-158c4f6e/result`.
Прототип добавляет sequential --no-run compiles + prebuilt children/arrival и
проверку compile artifact→actual executable→полных --list/results. Actual helpers
native success/failure smoke прошли, но не подменяют этот gate. После terminal
проверить report/argv/artifacts/coverage/overlap/disk, исправить важные ошибки,
cleanup, затем решать merge. Default/full/Main33 пока прежние. Production source62,
worker22004/keeper9384/native launcher11748/client13772 оставлены работать.


28 ноября/.20421:17UTC: **reversed speed run активен**, task
**c26517ac-a1b9-4f9b-8e39-c67bce7de188**, stage
**prebuilt-test-pair-reverse-204-20261128T210626Z**. Те же frozen EXE SHA.
Paired updater426390ms/worker188156ms прошли; serial updater ещё выполняется.
Наблюдать `.winbridge/review-204-2026-11-23/run-main62-production-task.py observe prebuilt-test-pair-reverse-experiment-204`,
не submit/replay. Compile caches пока заняты этим task. После terminal запустить
`verify-prebuilt-pair-reverse.py`, затем новую readonly cleanup proof.

В perf ветке **10990e72** подготовлен opt-in --parallel-tests для Windows updater-dev,
не merge: actual sequential Cargo --no-run + concurrent prebuilt с общей arrival
telemetry и строгим compile→EXE→list/results verifier. Linux40+3+5 passed,
Windows parser/helper7ef9213d и parent success/failure f93f8552 smoke passed;
оба frozen result/SHA проверены дважды. Source10990 export готовится в Shared
updater-dev/prebuilt-pair-sources-204. Следующее после reversed terminal/cleanup —
полный штатный **updater-dev с --parallel-tests** на этом source, затем ревью,
только после actual native gate решать merge. Рабочий runtime source62 не меняется.
Прототип сохраняет default/full/Main33; report argv не имитируют старый Cargo.


28 ноября/.20421:06UTC: **первая speed pair PASSED**, task9deba0f4 succeeded0.
Serial611657ms → paired425813ms, экономия185844ms/**30.38%**. Updater642 passed/
37 ignored, worker37 passed/7 ignored в обоих режимах;22 files verified twice.
[Отчёт](../../validation/prebuilt-test-pair-204-2026-11-28.md). Cleanup taskdccca33b
succeeded0: test processes empty, cache locks released; можно использовать caches.
Production22004/gen66d36f2d прежний. Нет активного perf run/новых тестовых окон.
Branch **perf/updater-test-timing-204/811076c8**, source scripts только там.
Следующее — **новая** попытка paired→serial, plan.order=["paired","serial"],
на тех же binary SHA (см. verified summary), source generator
`/tmp/prepare-pair-experiment-204.py` даёт исходный template, его не запускать
без добавления order/фиксированных expected SHA/нового submit tag. Старый
run-prebuilt-pair.ps1/accepted task не replay. Task terminal; oldPID17356 не live.
Новый frozen driver поддерживает оба order; Linux5 tests passed. При повторном
выигрыше интегрировать opt-in sequential Cargo --no-run→prebuilt pair, не менять
full/Main33 и не подменять фактические argv в verifier. Default runner пока прежний.


28 ноября/.20420:47UTC: **speed experiment RUNNING**, отдельная ветка
perf/updater-test-timing-204/**65610797**. Task
**9deba0f4-bed1-4c8a-ac33-a0548ce11095**, owned PowerShell17356,
local observer `.winbridge/review-204-2026-11-23/run-main62-production-task.py observe prebuilt-test-pair-experiment-204`.
Не submit повторно. Stage/Shared **prebuilt-test-pair-204-20261128T204635Z**.
Порядок: serial updater679+worker44, затем оба concurrently/test-threads1;
полные names/statuses обязаны совпасть с verified native reference. Без сборки,
удерживаются tests/runtime cache locks и readonly EXE pins; не запускать Cargo
в этих caches до terminal task/проверки отчёта. Deadline task40min, observer
не управляет Windows lifetime. Нельзя выдавать текущий serial run за выигрыш.
Production22004/keeper9384 прежний, GUI окон опыт не открывает. Далее дождаться
той же task, проверить ready/files дважды, результаты каждого теста и wall time;
повторяемость не следует из единственной пары.


28 ноября/.20420:43UTC: **обычное рабочее обновление root53 PASSED**.
Source62c27d27, worker22004/birth134403711711148890/gen66d36f2d-eed9-43ed-ba1a-1595d934dcce,
keeper9384 alive, committed, .204 connected/queue running. Operatorfb96 state succeeded.
Final launcher proofe1a6 exited0: все1021 старые tasks/9966 rows/16005715bytes
неизменны, fixture3c675c47 succeeded0. Desktop12936 --background, sound=false.
CompleteReadonly11873ms в20s; fresh finalization3943ms в10s. Full Main33 не повторялся.
[Доказательства и ревью](../../validation/production-resident-update-204-2026-11-28.md).

Client11436 завершился, исправлена потеря канала при ошибке публикации HGFS:
retry/serve continues/completed after publish, Linux7 passed. Без manual commands
через native launcher запущен fixed client13772, sessione75e168d-94af-40be-9b37-e33622937d78,
SHA88519c71de3b8882f5cb6952d22841ce2d658d01a7e3849aeac2a3e97fad4448.
Именно он выполнил final proof. Оставить worker/keeper/native launcher11748/client13772.
Shared startup CMD обновлён. Observer3b exited0; слот service packages свободен.
TEST run22/root67 ещё tracked; не считать deadcold5880 остановкой successor.
Следующее — отдельный speed experiment ветки perf/updater-test-timing-204/64edd668;
использовать существующую telemetry, не добавлять ещё один meter.


28 ноября/.20420:14UTC: **20s bridge PASSED**, service2870a94f-1b61-4756-99c0-e6074abd7a34,
runner10620 exited0, frozen5 files twice verified; local resident-budget-bridge-verified.json.
Runtime source **bf0f61b3d11db4514b2d2856aae412b36cb5ebf4**, worker19340/
birth134403700416571791/gen1229d56b-94a8-40e4-a570-9fa691fcc0ab,
build0bdc2b644e29836f67051a21e2d8e0855fbf6b5d8483a72c57ce5036a8d896b1,
manifest ea1d2da8…, same F48/configdf72, actual.204 connected/queue running.
1019 старых tasks/9953 rows/15952896bytes неизменны; fixture9eeb3fec succeeded0.
Updater DB НЕ заменялся. Fresh history history-20261128T200629829759Z,
recovery recovery-20261128T162535816746Z. Это bridge, не ordinary success.

**Обычный Main update сейчас RUNNING**, operator
`.winbridge/installed-updates/fb96ead1-d21b-4b6e-a1c2-5e853311bf8f/state.json`,
key **standard-5a746ee3-e5e4-4a0b-87e4-4f4fa8f846e2**, root
**53aebc21-576c-4069-b816-0c9da4f13f5f**. CLI exec91307, timeout1800 observation
не меняет updater deadlines. Не Start/replay. Outside observer
**3b694f30-1155-4496-b0b9-531e98cb64de**, stage
**resident-normal-observer-204-20261128T201143Z**, helper exec56806; сохраняет
Shared current.json с full Probe + resident timings, может читать journal/log при
readonly worker. До Start вне очереди снят baseline **1021 tasks/9966 rows/16005715bytes**,
local/native history под observer stage/history. Завершение observer: создать в ЕГО
Shared каталоге stop-observation и дождаться native exited; launcher slot занят,
до этого другие service packages не отправлять. Independent client11436/e67 session
жив, управляет без worker. При необходимости сначала остановить ТОЛЬКО этот
readonly observer флагом, затем отправлять другие packages через тот же client.

Final main source **62c27d273a4e8165861b7bccb340d5b26f631950**,
ZIP WinBridge/resident-budget-main-204-20261128/full-sources/
winbridge-20261128T163126Z-62c27d2-995e210e.zip,
SHA2be07346c489467193d77e4dea60145a9f6457e17563cf675c3ea1c64d91e4b1,
manifest **f1731707a21f25f69d16149928bce69f8f806dccbd11e052cd258d77900727ac**.
Full native candidate taske6af6b54 succeeded0 (Windows started20:01:56UTC,
не16:32 stage tag), reportSHA **9da52886f931e6a509a8ee989eb30bc8ca4d1cecfc9287600722e0d000491625**,
stage resident-budget-main-candidate-204-20261128T163214Z. Rust14.86s/Desktop81s.
Rust/code runtime byte-equal BF20s; новые main differences — verified Python
retention/client scripts. UI4assets прежние; full Main33 повторно не заявлен.

Archive maintenance13cdb55a exited0: verified current recovery1/history3/diagnostic3.
Первыйe407 удалил часть старого и остановился на собственном empty-WAL fingerprint;
fixed immutable archive reads/ignore empty WAL; native second completed.14 Linux
retention tests passed (включая nonempty WAL capture и updater.sqlite detection).
Raw resident-rollback-20261128T162057994857Z уже rotated после verified diagnostics;
failed updater history сохранена как db-retired-updates.sqlite в diagnostics
 diagnostic-20261128T162840558487Z-25a9b8d258d2 (и предыдущем162535), current worker
DB всё время сохранялась, fresh complete recovery162535 проверен. Не обещать старый
raw archive path существующим. Client merged main, runtime restored и fixture passed.
Следующее — same root53 до actual worker_confirmed/keeper + history compare/new fixture,
background Desktop/sound false; диагностика20s timings и короткий отчёт. Speed
experiment остаётся отдельным, без новых широких проверок до рабочего updater.

28 ноября/.20416:23UTC: **рабочий runtime восстановлен**, service
**9bf104e7-4e75-4176-9218-848bfdab7658**, PID17976 exited0. Frozen result.json+SHA
дважды проверены: stage resident-rollback-204-20261128T161955Z, local
resident-rollback-9bf-result-verified.json. Все1016 tasks/9874 output rows сохранены;
логический SHA всех worker tables кроме ТОЛЬКО lease a108 unchanged
 a147b99dc502a173c77a37abb51be580b45dfe7114ed2654484199bcdcced075.
Текущая TASK DB не заменялась; lease a108 CAS released, оба нынешних journals и
failed root сохранены в archives/**resident-rollback-20261128T162057994857Z**.
Возвращён verified B524/set9cb/manifestc391, updater snapshotH145947 epoch16,
новый worker gen025340a9-9ca1-48c6-aaae-03c1289ff151 actual.204:1143 connected,
queue running/no readonly. Fixture **5b3cb291-70b7-42c2-a66a-d458416d21eb** succeeded0.
Artifact-query PID14120 НЕ рабочий PID (см. worker.process в frozen report).

**Независимый канал к launcher реально работает**, без сети/портов/служб:
Windows Python client11436, ready session **e67a2d96-69e8-4dee-b0c7-9573d6551a52**,
clientSHA **e829aef6df7ecad2b6c0d0121d081646d5db65d4f0c61ad03c5bb94e624f0d2f**,
Shared WinBridge/launcher-control-204. User запустил Start-launcher-control.cmd;
ОСТАВИТЬ ЭТО ОКНО И native launcher11748 открытыми. Worker может быть offline:
client requests/responses не используют его. Helper
`.winbridge/review-204-2026-11-23/launcher-control-request.py`:
`inspect TAG OPID`, `run TAG OPID SHARED-SOURCE-DIRECTORY`, `observe SAME_TAG`.
Перед Run публикуется local immutable request; client сохраняет intent before IPC,
unknown никогда не replay. Root/run tasks наблюдать тем же opID.
First inspect42 получил точный stderr; native probe **853cc096-06f3-4c7c-a4ef-11b9e8a8af9a**
exited0/outsideJob=true; затем actual recovery9bf прошёл через этот канал без
новых ручных команд. Branch feat/launcher-control-inbox-204/fe669a90, Linux5 passed.
Дальнейшие prepared операции отправлять этим клиентом, не просить manual Run cmd.

Причина preflight42: H145947 получил от readonly SQLite пустой updater.sqlite-wal
и32768-byte shm, а verify запрещал любые extras. Исправление retention сохраняет
hash/bytes основного snapshot, допускает лишь harmless SQLite aux (незаписанный
WAL), добавляет immutable=True для verified closed snapshot. Live backups по-прежнему
используют WAL-aware backup. Linux12 passed, native restore9bf доказал чтение H
и целостность CURRENT worker rows. Это не разрешение игнорировать nonempty WAL.
Следующее: сохранить проверенные fixes, собирать native20s candidate по
current-resident-budget-candidate-204.json, обслужить archives1/3/3 пока cold worker,
затем доставить whole set и проверить обычное обновление с20s supervisor.

28 ноября/.20415:57UTC: **recovery42b0d6a всё ещё НЕ принят**, Shared154913
нет acceptance/result. User-visible Run-recovery.cmd в154130 ведёт в НОВЫЙ154913;
это последнее запрошенное действие пользователя, не повторять старый003.
Рабочий5f остаётся readonly после a108, controller34085/34086 live.
Windows native build/установка зависят от этого запуска. Независимые проверки
исправления завершены: Linux1+6/fmt/Clippy и MSVC Rust all-targets Clippy passed
(51.80s, update-validation БЕЗ bundled-sqlite). С bundled-sqlite cross check не
прошёл из-за lib.exe, это toolchain limitation, не успешная native проверка.
Branch fix/resident-readonly-budget-204/**538c3bf9**, code/source commitbf0 прежний,
export/candidate proofs менять только при source change. Не наращивать проверки
в ожидании user action; после accepted наблюдать тот же op42 и resultSHA.
При успехе восстановить приём задач и подтвердить историю, затем native candidate
по current-resident-budget-candidate-204.json. Не повторять a108 Start.

28 ноября/.20415:51UTC: native diagnostic **b60f0d21 завершён**, frozen9 files
verified twice, local production-resident-diagnostic-verified.json. Resident probe:
pre4065ms + IPC4696ms + post3796ms =12558ms при10s. Ответ IPC получен, timeout
после post graph; updater coordinator indeterminate. Root a108 awaiting_controller16,
worker12888/birth134403525887657579/gen98753d7a/source5f, supervisor8176/
birth134403518073359980. Caller artifact-query PID5884 НЕ resident worker.
Оба Debian controller оказались завершены между turns; подняты прежними бинарниками
в detached session: production34085/test34086, restart20261128T153348Z logs.
Оба actual подключились; это не отменяет подтверждённую отдельную ошибку10s.

Recovery0037df4f (resident-rollback-204-20261128T154130Z) прошёл native4 tests и
Prepare, но FAILED ДО stop на чрезмерно строгом Job PID list count==1.
Runtime/DB/процессы им не менялись. User15:49 явно попросил убрать ненужные проверки,
мешающие рабочему продукту. Эта проверка убрана; IsProcessInJob, exact original
handles/birth, quiescence, whole Job empty и consistent backups сохранены.
Новый recovery **42b0d6a0-4d92-4cc3-8766-42fa5d7beb1b**, stage
**resident-rollback-204-20261128T154913Z**, native package готов, пока НЕ accepted.
Старый user-visible Run-recovery.cmd в каталоге154130 перенаправлен на этот НОВЫЙ
package; пользователю уже предложен повторный двойной щелчок. Старые manifest/script
003 неизменны, это не replay. Новая версия НЕ ждёт execute.json: автоматически
Prepare → fresh readonly check → exact stop8176 + own Job worker12888 → backup
CURRENT обеих DB/files → verified b524 files/source + согласованный updater snapshot
H145947(epoch16) → CAS release ТОЛЬКО lease a108 → cold once/connection.
Текущий worker DB/output НИКОГДА не заменяются. Исходный root будет архивирован,
а не назван успешным. Предыдущий reviewed snapshot:1016 tasks/9874 output rows,
F48 authority27, same worker/updater/desktop config hashes. Наблюдать Shared
result.json + result.json.sha256, не повторять запуск при неизвестном исходе.
Неиспользованные recovery153955/154049/154648/154719 НЕ submitted.

Fix branch **fix/resident-readonly-budget-204/80df1ff8** clean; push pending:
CompleteReadonly overall20s; actual IPC cap10s/finalization freshness10s unchanged.
Linux resident1 + finalization6 passed; fmt/all-targets validation Clippy passed.
Native Windows20s ещё не запускался. Full source export DONE exec29578: source bf0f61b3d11db4514b2d2856aae412b36cb5ebf4,
ZIP WinBridge/resident-readonly-budget-204-20261128/full-sources/
winbridge-20261128T155027Z-bf0f61b-e18b77d0.zip,
SHA40879670bc648791b4e1c9d921ba6b4a28f123522901c3d1fc50b18a79c2cd8d,
manifest ea1d2da8b36de301dcb347e70429c236d0307054d03ce4736280e73065078e45.
Docs commit80df не меняет source identity — ожидаемая оптимизация. Byte diff от5f
ТОЛЬКО activation_resident_observation.rs и manifest;4 built UI assets прежние.
Candidate script prepared, NOT submitted: resident-budget-candidate-204-20261128T155212Z,
local current-resident-budget-candidate-204.json. Ждать успешного recovery42.
Выполнение Windows старым неработающим readonly runtime не запускать.
После recovery: подтвердить task history/current DB/fixture; archive maintenance1/3/3;
Windows candidate/native targeted checks; TEST whole-set bridge fixed updater →
ordinary fixed-updater transition to distinct main snapshot with same fix. ВАЖНО:
обычный update старым updater10s в target с новым updater20s сам проблему не решает;
исправление должно сначала попасть в управляющий supervisor whole-set bridge.
Не повторять a108 Start и не объявлять рабочий updater/keeper готовым.

28 ноября/.20415:30UTC: **ordinary production НЕ прошёл**. Пользователь прислал
Screenshot2026-11-28 182635.png; exact reason:
`confirming-resident-connection stopped without the required original result;
Resident readonly observation timed out; no startup grant renewed; no replay`.
Это тот же root **a1088011-9291-4e4b-9992-8e8097da5fc8**, key26773ec2…;
root остаётся awaiting_controller16. New worker5f/gen98753d7a… actual connected,
но runtimeValidation ещё блокирует команды. Не объявлять committed/keeper/working.
CLI81415 продолжает readonly observation до1800s, Start не повторялся.

Outside readonly observer12788 остановлен своим Shared stop-observation (не kill,
не root abort) для освобождения package slot; последняя квитанция сохранена
production-final-observer-last.json. Новый read-only diagnostic package
**b60f0d21-12d0-4a94-bb53-b3730a618374**, stage
**production-resident-diagnostic-204-20261128T152843Z** подготовлен, НЕ принят пока.
Пользователю предложен один двойной щелчок
`K:\VMs\shared\WinBridge\production-resident-diagnostic-204-20261128T152843Z\Run-diagnostic.cmd`.
Trigger сначала дожидается terminal old observer; только потом launcher11748
выполнит journal/supervisor/Info/runtime/Probe и coordinator stderr tail в Shared
result с frozen marker. Никаких runtime/DB edits. После marker проверить все hashes
дважды, прочитать resident-readonly-probe checkpoint timings и process identities.
Далее подготовленный rollback разрешён пользователем без нового approval; current
TASK DB/output никогда не заменять старой копией, сохранить оба current journals.

В отдельной worktree/branch **fix/resident-readonly-budget-204** есть НЕзакоммиченный
кандидат: CompleteReadonly overall budget10→20s, actual per-IPC cap10s и
FinalizationTransaction/freshness10s без изменений. Code review: прежние10s включают
ДВА `activation_lifetime_owned_current` graph checkpoints вокруг IPC. Конкретную
задержку требуется подтвердить native timings; пока fix не проверен/не доставлен.
Speed experiment64edd668 отдельный; новые Windows builds остановлены до восстановления.

28 ноября/.20415:18UTC: **тот же production root a1088011 продолжается**.
Candidate verified10 → draining11 → quiesced12 → replacing14 → verifying_local15
(15:16:22UTC). Worker пока offline, outside observer12788 обновляет current.json;
CLI81415 жив и наблюдает, не Stop/не Start заново. Новые Probe requests во время
freeze отклонены ожидаемо; это не root failure. Observer Shared
production-update-observer-204-20261128T150436Z/stop-observation создать только
после подтверждённого terminal outcome; перед новым launcher package проверить
его exited. Подготовлен, НЕ submitted, history verify package
production-history-verify-204-20261128T151657Z (pointer current-production-history-gate.json),
исходный baseline984/9626/14286654. Native proof script production-final-native-proof.ps1
и pinned runner run-production-5f-task.py готовы для ПОСЛЕ committed/connected.

Speed investigation в отдельной **perf/updater-test-timing-204/64edd668** pushed:
Linux supervisor13 passed/2ignored/101.100s, longest crash interval39.990s.
Review обнаружил УЖЕ имеющийся testArrival в штатном native runner; дублирующий
standalone script удалён из итоговой ветки. Frozen Windows report39 files twice:
updater test body425.940s/build63s; worker-control191.300s/build34.240s.
Windows longest crash42.036s; worker longest9.048s, остальные многие5–7s.
Повторять Windows только для получения этих же timings НЕ нужно. Следующий
эксперимент — audit+paired two-process test binary run с serial внутри каждого;
это пока план, default/main без изменений. Native timing summary local
cold-supervisor-native-timings.json, план в experimental docs/plans/run-speed/.

28 ноября/.20415:03UTC: **production repair a34c863f PASSED**. Frozen5 files twice
verified, local production-repair-verified.json. Worker17308/birth134403516388806098,
gencd18914f/sourceb524/manifestc391, actual .204:1143 connected, same F48/configdf72;
981 прежних tasks/9611 output rows/14233104bytes неизменны, fixturefee126f7 succeeded0,
queue resumed running. Recovery recovery-20261127T094522974992Z проверен/reused;
fresh history history-20261128T145947989682Z. Ни одна DB не восстанавливалась.
Desktop штатно закрыт, production repair runner9976 exited0 подтверждён последующим
readonly package-status. После gate review новых важных дефектов не найдено.

**Обычный production update RUNNING**, новый operator
`.winbridge/installed-updates/f85ce3c9-07b1-40ae-ae09-4d0a20627a02/state.json`,
key **standard-26773ec2-b7f4-4e05-9c54-9afc9ce40987**, target5f/manifest313b11ff….
Не повторять Start. Root **a1088011-9291-4e4b-9992-8e8097da5fc8**, CLI exec81415,
observation1800s (не updater deadline). Native initial Ready прошёл;15:05UTC
source_applying6/preparing-source/error=null. Краткий WebSocket disconnect
восстановился сам, Start НЕ повторялся. Outside readonly observer
**6d1f3fc1-8d8c-49f6-ab5c-9ce196ac5b5c**, runner12788, stage
production-update-observer-204-20261128T150436Z, current.json с native journal.
После terminal root создать в ЕГО Shared каталоге stop-observation, дождаться
package exited (не kill); observer занимает launcher package slot.
Перед Start отдельный outside-queue capture:984 tasks/9626 output rows/14286654bytes,
shared production-history-capture-204-20261128T150206Z/result, verified twice.
Baseline native path из local production-final-history-baseline.json;
после outcome `/tmp/prepare-production-history-gate.py verify` создаст отдельный
readonly package сравнения всех старых rows/bytes. Не запускать verify, пока root
не terminal и accepted tasks не завершены. Repair/fixture success не считать ordinary
update success. Далее same-root keeper/worker confirmation, новая fixture/background
Desktop/sound, archives1/3/3 и отдельный speed experiment.

28 ноября/.20414:59UTC: продолжена рабочая поставка после штатного UI Save/Exit.
Desktop21568 завершился через UIA Invoke кнопки «Завершить интерфейс», без force;
task2043d853 succeeded0, retained process handle подтвердил exit (его ExitCode=null).
Предыдущий production package21f01312 отказал в preflight на живом Desktop,
до pause/stop/замены файлов. Новая, ОТДЕЛЬНАЯ попытка **a34c863f-88fc-48b2-9357-c316c06a31d5**
принята launcher11748, runner9976, stage **production-repair-204-20261128T145837Z**;
triggercd8620bf succeeded0. Результат пока НЕ подтверждён. Наблюдать тот же op,
Shared progress.json/result; не replay. Package имеет собственный prepared rollback
с CURRENT обоими consistent journals, сохранением task DB/output и own queue CAS.

Post-repair ordinary TEST root67e1cd07 **успешен**: frozen report verified,
6 старых tasks/18 chunks/497bytes неизменны, новый fixture4f5b01cf succeeded0;
update+keeper1022.709s. TEST run22 successor17592/keeper18240, source59,
committed17/worker_confirmed/keeper confirmed. Local post-repair-ordinary-verified.json.
Final full candidate main5f297e0 task3e9a0fa3 succeeded0, manifest313b11ff…,
reportSHA9819e36408d235565569447b6bf6391ece8973c8e904bddee67c6d689ecfc7a7;
stage main-repair-candidate-204-20261128T104210Z. Native all-applications refusal
regression passed (8 tests, taskf974cf41), no recent-list-only check.
Следующее: подтвердить production bridge b524/history/connection → ordinary update
в final5f через НОВЫЙ operator, затем archive maintenance и speed experiment.
Полный Main33 этим не заявлен.

28 ноября/.20410:30UTC: **offline repair component проверен и merged main55f2bc58**.
Комбинированный gate: first Apply → explicit Restore → fresh second Apply → cold
run22. First service3bf10c33 exited1 ТОЛЬКО на CRLF/LF marker comparison после
успешного cold/fixture; отдельный finish service **7d0c8b73-d26c-40a4-94cd-814ca46b61d0**
exited0, ничего не переустанавливал/не перезапускал, освободил только свои pins.
Не переписывать историю first service в success. Frozen5 files twice verified:
`WinBridge/finish-offline-repair-test-204-20261128T102223Z/result`, local
`offline-repair-test-verified.json`. DTO mismatch первой preparation исправлен:
public candidate_file_inspection/journalBound=false, seven regressions passed
Linux+native (task3344c0ff,5.683s), PS parser/Restore entry прошли.

Проверены все5 прежних tasks/15 chunks/414 bytes после Restore и Apply;
новый fixture **9c6edaf3-f803-42ec-878a-a6eebcea7174** succeeded0 (теперь6 tasks).
Весь updater journal byte-logical-equal:65 tables/496 rows/schema27,
SHA8d61de1c9ac295cc27fea299c55c4975a41a33e652bf2f207a1fe3368b63a645,
readonly native188c8dae. Task DB/updater DB не восстанавливались/не init.
TEST launcher11748/**run22**, worker **5880/birth134403348386964035**, sourceb524,
gened7dd270-11c7-4cee-aa06-71edaf0d0b75, journalf712/configc00 прежние.

**Обычное обновление после repair сейчас RUNNING**, не stop/replay:
service **80b936b0-35a1-40ff-b0de-092de6405d29**, runner4228,
stage **post-repair-ordinary-204-20261128T102604Z**, triggerc9bc8ccc succeeded0.
Root **67e1cd07-b8c4-4796-a1e5-9e49240305c3**, key
**standard-7c528e33-6236-4b7a-9ba5-6ad9135b7a82**, target59/manifestc725.
Initial cold coordinator20s прошёл Ready; last native5b4718c5 preparing5/
preparing_candidate/error=null. Следующее — наблюдать тот же Root, frozen result
и полную history6→7; это HEADLESS `-Mode full`, окон Desktop нет. Ordinary outcome
ещё НЕ proven. Production14292/de57 прежний. Main runtime apps/crates/modules/ui
byte-equal проверенномуb524; изменения repair — только3 scripts и docs.
Для production one-time delivery нужен drain/admission pause across controllers,
проверенный конкретный candidate и backup; текущие задачи другого агента не убивать.
После repair требуется обычный update, не объявлять bridge полноценным успехом.

28 ноября/.20410:19UTC: **actual TEST offline repair выполняется**, service package
**3bf10c33-8bb2-4638-aeb3-31b0fba20522**, runner7296, original launcher11748.
Stage **offline-repair-test-204-20261128T101633Z**, pointer current-offline-repair-test-204.json.
Trigger e05642dd succeeded0. Launcher подтвердил stop **run21**; больше TEST5976
не считать живым и НЕ start run22 вручную. Package сам выполнит first Apply,
explicit Restore, fresh second repair, cold run22/fixture/history. Сейчас first
Apply: Python13488/PS18516 были live при native observation6aae91c3; journal-before
и repair-intent сохранены, исход ещё НЕ подтверждён. Не replay/не переиспользовать
слот/не менять staged scripts. Production14292/de57 работает прежним.
Shared `<stage-tag>/progress.json`; finally `<stage-tag>/result/report.ready.json`.
Сначала прочитать frozen report и package-status того же operation.

Первая подготовка package0146b3ba (stage101421Z) завершилась1 ДО stop/замены.
Причина исправлена в repair branch **8c58f31a**: public CLI возвращает
`candidate_file_inspection`/journalBound=false, не внутренний journal-bound
`candidate_artifact_inspection`.7 disposable Linux tests passed, включая refusal
внутреннего формата. Public candidate preflight нового package уже прошёл.
Не ослаблялись hash/path contracts и не подменялись native reports.

Full candidate551638fa **succeeded0**. Candidate directory
`cold-startup-candidate-204-20261128T100547Z/candidate` под updater staging,
source `.../source/winbridge`, manifestc3915628…,
reportSHA **6f6b6da05ea750f0fdcd9fa1487bb5a880a9b3e4c675bb3ad85d72dc4595817d**.
Worker full buildId2b10474ee2972433aa3b4d7e384dd2fba02f9fe06412eb98931fe2458b05c302,
worker imageSHA9412a88a2f4a0ef68151a2e2ce717b74b8a9702c8d452c48f6fb91b03b0233f7.
Rust57.47s/Desktop99s; GUI не запускался. Это build/artifact proof, не install health.
Все4 source59 frontend assets byte-equal. Native updater-dev19 stages: updater
642passed/37ignored, worker-control37passed/7ignored; другие CLI stages отдельно,
не выдавать679 updater RESULTS за679passed. Native full Desktop suite не повторялась.

28 ноября/.20410:12UTC: **native updater-dev b524 прошёл**, task312fca06 succeeded0,
19 selected stages, frozen report verified; elapsed command sum983.121s.
Linux13/2ignored, Linux/MSVC all-targets Clippy passed. Timer fix merged into main.
Report local `cold-supervisor-native-verified.json`, metadata unchanged.
Candidate task551638fa **running**, source staged/verified, compiling full set;
stage `cold-startup-candidate-204-20261128T100547Z`. Наблюдать, не resubmit.
ZIP59→fullb524 byte review: менялись только supervisor.rs и manifest; frontend
полностью прежний. Main source code и проверенный b524 равны; не пересобирать
только из-за docs/merge, использовать уже frozen source/artifact proof.
Repair branch650ef400 НЕ merged/НЕ применена; TEST launcher11748/run21/worker5976
и production14292/de57 пока прежние. Следующее — actual TEST repair/restore gate
после подтверждённого candidate. Native `.keep` bookkeeping покрыть этим gate.

28 ноября/.20410:08UTC: **подготовлен отдельный путь offline whole-set repair**,
branch **feat/runtime-repair-204/650ef400** pushed, worktree
`.winbridge/worktrees/runtime-repair-204`. Это разовая доставка исправления старому
cold launcher, НЕ замена обычного updater success и НЕ fresh initialization.
Сохраняет существующие task DB/output, updater journal/installation/scope и
config bytes; отдельные Prepare/Apply/Restore, требует owner-stopped runtime,
внешний Job-free launcher и store/archive locks. Ни процессы, ни runtime пока
этим helper НЕ менялись. Native whole-set repair+restore ещё НЕ проверены.
После него обязателен настоящий ordinary updater cycle.

Review нашёл race копирования: staged source/images теперь повторно проверяются
по frozen hashes ДО первой замены installed files.6 disposable tests passed Linux;
native6 tests/parser/Restore entry passed task2f4bc98d-5a34-49e6-9ea0-6a64f0e47bdd.
Последняя поправка retention pins (создавать только свои .keep, не менять чужие)
ещё не повторена native; её проверить вместе с actual TEST repair.
План/ограничения: branch docs/plans/offline-runtime-repair-204.md.

Полный source b524 с НЕИЗМЕННЫМИ4 frontend assets из проверенного source59 готов:
`WinBridge/cold-supervisor-startup-204-20261128/full-sources/`
`winbridge-20261128T100451Z-b524156-aa9976f7.zip`, SHA36b73ad7…,
manifestc3915628c5c46824dae71e1604fdd7e77de0a7c7b251cd6c0847b6855cc30139.
**Candidate build queued** task **551638fa-d9ba-4d1c-91da-01dfc6cb76bb**,
exec44258, stage `cold-startup-candidate-204-20261128T100547Z`.
Запустится ПОСЛЕ текущего updater-dev в snapshot-fixture; cache installed-updates.
Desktop только компилируется, installed runtime/config/state не меняются.
При успехе Shared `<stage-tag>/candidate-proof.json`; проверить native report
и original source/path-bound proofs, не переносить/переписывать candidate proof.

Native updater-dev312fca06 ещё running: updater679 прошли (490.705s),
worker-control44 results прошли (226.708s, includes ignored); остальные CLI/lifetime
проверки ещё идут. MSVC Clippy запущен exec94822, log cold-supervisor-msvc-clippy.log;
Debian free13080178688 bytes recorded перед ним. НЕ объявлять всю suite finished.
Далее: frozen native report → main promotion timer fix; подтвердить candidate;
external TEST run21 stop/wholeJob → helper Prepare/Apply/Restore, полная history
сравнена → отдельный fresh repair intent, запускTESTrun22 того же journal,
actual connection/fixture. Только затем подготовленный production repair с полным
baseline942+новые задачи и рабочим recovery. Старый f170 не replay.

28 ноября/.20409:53UTC: cold startup fix **b5241565** pushed отдельно в
`fix/cold-supervisor-startup-budget-204`, в main ещё НЕ слит. First startup20s,
Ready observation22s; explicit bootstrap/freshness и Ready handoff12s неизменны.
При ревью исправлена только before-receipt ветка crash test (старый16s bound).
Linux coherent snapshot и вся группа supervisor прошли:13 passed/2 ignored,
104.58s. Linux updater all-targets Clippy -Dwarnings и fmt/diff-check passed.
Logs `cold-supervisor-linux-tests.log`, `cold-supervisor-linux-clippy.log`.

**Native updater-dev начат**, task **312fca06-9554-4ef9-a4b4-be5fd0c2cfed**,
exec29423; metadata `.winbridge/updater-dev/20261128-095243-f3a7d11d/accepted-run-info.json`.
ZIP `WinBridge/cold-supervisor-startup-204-20261128/sources/`
`winbridge-20261128T095229Z-b524156-cb1ce87b.zip`, SHA6aaf02cd…,
manifest6428ff87…, sourceb524156566a7726b9e081dafea518a5d476aef92/clean.
Без Desktop/установки runtime/новых network listeners. Наблюдать ту же задачу.
Этот ZIP без built UI предназначен для updater-dev, не для полной рабочей поставки.
После native green проверить способ доставки: old cold worker запускает OLD installed
updater. Fixed ZIP сам по себе не продлевает его первый startup. Не подменять
один EXE, не переписывать installed manifest и не объявлять prod исправленным.

28 ноября/.204, 09:49UTC: **рабочая попытка59 остановилась до cutover**.
Operator48f9cf94/key standard-a419d4c5-7291-4d1b-8eb0-7e4bfc746490,
root **f170191b-07da-49c6-aa84-7c70f5ac24b3**: failed_before_cutover1;
operation indeterminate, `Supervisor Ready timeout`. Start task772b6518 succeeded0,
наблюдатель завершился needs-inspection; не replay/resume Start этой попытки.
Supervisor7048 завершён (native process inventory без winbridge-update.exe).
Production14292/de57/gen626fe11f и config прежние, update-info.operation=null.
Причина по checkpoints: spawn receipt3.023s, source verified4.285s,
listener journal opened7.308s, owner acquired10.005s/remaining45ms.
Ready не подтверждён, эффектов source/runtime не было. Это другой этап,
не предыдущий resident d548. Новая cold startup allowance20s вместо10s
разрабатывается в **fix/cold-supervisor-startup-budget-204**, worktree
`.winbridge/worktrees/cold-supervisor-startup-budget-204`; bootstrap deadlines
и freshness не менять. Исправление ещё не native-verified/не поставлено.

Production history ПОЛНОСТЬЮ сверена после отказа:942 старых task rows,
9287 output rows/14065585 bytes неизменны,8 новых diagnostic/operator tasks.
Local `production-after-refusal-verified.json`; Shared
`WinBridge/production-after-refused-update-204-20261128T094741Z/result`.
Baseline `production-before-delivery-204-20261128T094404Z/history/baseline.json`
в updater staging; внешний launcher snapshot дождался пустой очереди.
Sound=false. Launcher11748/run21/TEST5976 остаются; readonly observer11328
остановлен по собственной image/command/birth (CIM microsecond precision),
новый package after-refusal завершил проверку. Не считать остановленный observer
доступным для новых команд. Перед дальнейшей поставкой проверить package-status.

28 ноября/.204, 09:43UTC: **два Active GUI перехода и последующий cold restart прошли**.
Этот срез заменяет исторические running/awaiting указания ниже.
59→canary a917: root45f4489b committed/worker_confirmed, package6bd900c7 exited0;
canary→59: rootaacb2950-b8c1-4e1c-89f9-a4cc730f663c, package9648b7c9 exited0.
History/output2→3→4 сохранены; обе GUI формы/Save/Exit/restore, tray/quit0, sound off.
Readonly resident probes4.715s/6.144s при прежнем10s budget;
finalization fresh probes1.754s/2.023s. Исходный отказd548 не воспроизведён,
его actual reason неизвестен; не объявлять причину найденной, тайм-ауты не менялись.
Полная component matrix59:875 passed results/45 ignored; это не полный Main33.

Cold package7b680331 exited0: launcher11748 подтвердил завершение run20/всех Jobs,
запустил **run21**, worker5976/birth134403320124324483/source59/e68c3c27,
genbbd23a73-42fe-4125-a9fe-83691abe7a0c. Те же image/config/journalf712,
все4 прежние task/output неизменны, fixturee193b333 succeeded0; теперь5 задач.
Stop8.438s, start+connection+fixture19.771s. Это cold process restart, не OS reboot.
Доказательства: local `resident-active-canary-verified.json`,
`resident-return-verified.json`, `cold-return-verified.json` в review-204-2026-11-23.

Production14292/de57 прежний. **Start ещё не отправлен**; новая подготовка
`.winbridge/installed-updates/48f9cf94-1115-43fa-b82e-47cf2a4af6f1/state.json`,
key standard-a419d4c5-7291-4d1b-8eb0-7e4bfc746490, target59/ZIP22bdb241….
Не запускать старую подготовку90949186 (target236). Следующее: внеочередной
полный fingerprint production history/output через внешний launcher, затем
обычный Standard Start этой подготовки, наблюдение того же root/key и сравнение
истории. Рабочий Desktop закрыт; notifyDesktopInTray=true запускает его фоном.

Retention09:36UTC завершён: recovery20261127T094522974992Z повторно проверен,
новая consistent history20261128T093624259243Z. Старый полный failed TEST archive
runtime-test-204-unconfirmed-d548… заменён проверенным diagnostic
**diagnostic-20261128T093624259243Z-d401697b3a15** и удалён политикой1/3/3.
Исторический путь full archive ниже больше не существует; recovery повторять нельзя.

27 ноября/.204, после02:09UTC28 ноября: **Active-origin diagnostic canary запущен**.
Package6bd900c7-39ef-4224-9fdf-91e57ce46726, runner1568, stage
`resident-active-canary-gui-204-20261128T020547Z`, launcher11748/run20.
Trigger task2366e51b succeeded0; watcher243ea9d7 (exec14453, readonly780s).
Root **45f4489b-5d61-4597-a2c0-ade7aa654913**, key
**standard-e9826a3c-22d7-4b2c-94b1-9326206a6e4f**, building-candidate на последнем read.
Исходный retained worker17392/birth134403045901349801/source59;
PreviousUpdateId00a9706a…, BeforeFixture3dd29bc4-8c7c-4f98-8303-0a2a896b0f02.
Наблюдать этот Root/key, не replay/Start/stop старого00 root во время перехода.
Pointer `.winbridge/review-204-2026-11-23/current-resident-active-canary-gui-204.json`.

Тестовая ветка **test/resident-active-canary-204/a917ccc4** pushed, worktree
`.winbridge/worktrees/resident-active-canary-204`. Единственный diff с проверенным
runtime source59 — EOF Rust comment в apps/update/src/main.rs; все остальные
ZIP entries (включая frontend) равны, кроме нового manifest. Matrix для canary
не повторялась: code/component proof59 (875/45), здесь настоящий `-Mode full`
candidate/GUI/keeper/history; это НЕ полный Main33 и НЕ release readiness.
ZIP `WinBridge/resident-active-canary-204-20261127/sources/`
`winbridge-20261128T020334Z-a917ccc-374a2d51.zip`, SHA fca06dab…,
manifest95f2d8a6…, sourcea917ccc44c4c6fb0adbf6bdba5f49c3e10720a73.

**Предыдущий cold-origin переход236→59 прошёл**, packageb7a64ea8 exited0,
root00a9706a committed17/worker_confirmed/keeper14588,
worker17392/gen5c76927c-5e22-4e31-8587-a93a07140a34, contextf712 unchanged.
Все6 frozen files twice verified; полное сравнение task/output1→2 прошло,
GUI21216 exited0, restore14092/tray/quit0, sound off. Update+keeper648.005s,
restore2.969s, tracking2.506s. After fixture3dd29bc4 succeeded0.
Metadata `.winbridge/review-204-2026-11-23/resident-diagnostic-gui-verified.json`.
Но resident-timings пуст: cold manager запускал установленный coordinator236,
а не целевой59. Это подтверждено кодом management.rs/supervisor.rs; диагностическое
исправление59 этим первым переходом не было испытано. Для Active нового теста
собирается fresh targeta917 с диагностикой. Объяснение добавлено в guide.
Production14292/de57 остался прежним. Все тестовые окна свёрнуты/без звука.

27 ноября/.204, после01:48UTC28 ноября: **новый diagnostic GUI переход запущен**,
236→59feb386. Original launcher11748 теперь **run20**, cold baseline worker1456/
birth134402911452651751, genf7180a2f-f52e-42bd-9ae5-072cd2938898,
journal **f712cbc3-6d83-4bd6-a8e1-06c1f5eefd29**, configc00c690e…;
before fixture5076d284-13e1-47bd-b0c9-4e4ca92575fd succeeded0.
Package **b7a64ea8-627e-4c0f-b71e-a23509205bef**, external runner10144, stage
`resident-diagnostic-gui-204-20261127T221521Z`. Trigger taskf37bdb0b succeeded0.
Root **00a9706a-9a39-4047-9bdc-3ac76e74880b**, key
**standard-b025c7f1-bc38-45ca-a6cc-f472a8987320**, preparing-source на первом read.
GUI21216 seeded/minimized/sound off. Наблюдать ЭТУ попытку, не Start/replay/cold
и не запускать ещё один package. Watcher taskf83c689b, exec44250 (readonly780s),
pointer `.winbridge/review-204-2026-11-23/current-resident-diagnostic-gui-204.json`.
После завершения собрать ready/length/SHA twice, ordinary.json и resident-timings.json;
проверить actual reason/remaining budget и полную history до дальнейших действий.

**Предыдущий failed TEST d548 УЖЕ закрыт/архивирован**, не recover повторно:
package157c3680-e014-4fe6-9765-7fbd711517fc exited0 через original11748/run19,
отчёт4 файла twice verified. Archive:
`K:\_proj-26\winbridge\.winbridge\updater\archives\runtime-test-204-unconfirmed-d5488daa-10a4-4d5f-a0cd-c9af9ad4aee0`.
Все7 task records/21 chunks/580 bytes сверены после move без изменений. Оба журнала
сохранены закрытыми, прежний исход unconfirmed не переписан в success.
Fresh TEST236/run20 намеренно имеет новый journalf712; новый fixture прошёл.
Metadata `.winbridge/review-204-2026-11-23/resident-original-recovery-verified.json`;
Shared `WinBridge/resident-original-recovery-204-20261127T221129Z/result`.
Production14292/de57 не менялся. Ручных команд/окон Desktop при recovery не было.

**Full Windows59 завершён и проверен:** task361f1460 succeeded0,
875 passed results/45 ignored,81 files twice verified,
reportSHA05995ff1a951c00e62934bc2fd050aaec04d8948afd04bdbd0fab9db2ecc6c10.
Command sum1080.340s; build370.940s/test bodies689.350s — scopes overlap, не складывать.
Native source59 runtime GUI outcome ещё НЕ подтверждён, полный Main33 не выполнялся.
Baseline builder200aba6a succeeded0: настоящий новый candidate вне runtime,
reportSHA0f27469a…, planSHA c2deba8d…; он использован recovery без переноса proof.

27 ноября/.204, после21:53UTC: diagnostic fix **59feb386** сохранён/pushed;
runtime refusal ещё НЕ исправлен/не подтверждён. Новый full Windows task
361f1460-c476-4196-a677-f82ad10a9678 **running/PID18540**, observer exec10342,
metadata `.winbridge/updater-dev/20261127-215003-185b98aa/accepted-run-info.json`.
Source ZIP в Shared `WinBridge/resident-probe-diagnostics-204-20261127/sources/`
`winbridge-20261127T214948Z-59feb38-d2068e5e.zip`, SHA22bdb241…,
manifestc725f0e1…, clean source59feb386a4d2c31ae31d7720cc3f5e7924511d25.
Не resubmit: initial build52.866s/12 rebuilt, warm1.886s/0 rebuilt;
дошёл до updater-unit-tests. Проверка runtime не устанавливает, окон нет.

Для TEST recovery **копия candidate была корректно отклонена** inspect-candidate-files:
artifact query proof привязан к исходным файлам/месту. Guards не ослаблять и
report не переписывать. Taskcc179853 failed1, только generated copies в staging
`resident-refusal-recovery-prep-204-20261127T215154Z`; runtime/processes не менялись.
Вместо неё поставлен **queued** baseline236 build task
200aba6a-d4e4-4e3d-8b8c-53de95898a3f, exec83021, tagbuild-resident-baseline-204-01,
script `.winbridge/review-204-2026-11-23/build-resident-baseline-204.ps1`.
Он выполнится ПОСЛЕ full в том же snapshot-fixture project, переиспользует
существующий compiler cache и создаст самостоятельный candidate с настоящим
query proof в staging `resident-baseline-rebuild-204-20261127T215328Z/candidate`.
Никакие процессы он не останавливает. При успехе рядом будет bootstrap-plan.json.
Наблюдать ЭТИ задачи. До confirmed candidate не делать recover/archive/init.
После него — reviewed external launcher package с versioned recovery script,
exact d548/run19/launcher11748, сохранить закрытый TEST runtime целиком,
fresh baseline236/run20, затем реальный diagnostic переход на source59.

27 ноября/.204, актуально после21:40UTC: **GUI chain остановилась на первом
переходе, рабочая поставка запрещена до устранения причины**. Package9b6a30ad
exited1, rootd5488daa-10a4-4d5f-a0cd-c9af9ad4aee0 остаётся awaiting_controller16;
coordinator indeterminate на confirming-resident-connection, без replay.
TEST worker20272 и original supervisor15284 были живы; original launcher11748/
run19 удерживает прежние links, newest tracked root81c9 не является новым worker.
НЕ stop81c9/Start20/cold-script/новая chain поверх этой попытки. Для подготовленного
TEST recovery нужен exact d548, original owner и confirmed whole Job exit.
Production14292/de57 не менялся. Prepared production keya70d8586 и operator
state90949186 **не запускать**: frozen236 не содержит нового diagnostic fix.
Следующая поставка требует нового verified source после исправления отказа.

Frozen partial result3 files twice verified в Shared
`WinBridge/gui-update-chain-204-20261127T211513Z/result`.
Readonly SQL taska560026e succeeded0: все7 исходных task records и21 output chunks/
580 bytes ТОЧНО сохранены, journal7d5b46d9, state `runtime-test-204/state`.
Save/Exit старого0f Desktop завершился0, примерно111s. Обратный GUI236 и cold
после этой попытки НЕ запускались. Current failed stage18.462s не раскрывал
resident.reason: coordinator заменял его generic text. В коде исправляется
передача actual reason и добавлены bounded checkpoint/IPC timings без payload,
изменения deadlines/authority/replay.11 coordinator tests и1 resident probe test,
updater all-targets Clippy Linux/MSVC и fmt passed. Recovery script принимает
versioned LauncherExecutable, как остальные launcher runners; native parser task
0addadda passed, действий recovery не выполнял. Native repro ещё нужен.
Конкретная причина runtime отказа НЕ доказана.
[Ревью и таблица времён](../../validation/gui-resident-refusal-204-2026-11-27.md).

Далее: завершить review/check диагностического исправления, сохранить/закрыть
failed TEST через original launcher, подготовить проверенный diagnostic candidate
и повторить реальный переход. Лимиты без причины не менять. Рабочий runtime
оставить; новая ручная команда пользователя сейчас не требуется.

27 ноября/.204: **native display polling принято в main** после full/CPU/GUI.
Frozen runtime source23669e09, manifest9a07a9b2…, built-UI ZIP52d31a4f… тот же;
Rust/UI runtime после проверок не менялся. Verifier-only исправление b26 согласовало
120s окно с protocol;7 data tests passed, guards/chronology сохранены.
Native GUI c180d238 succeeded0, повторное чтение42 файлов прошло без нового
Windows действия. Saved5.425s, physical Exit9.433s, Unicode forms restored,
original receipts/drain refusal/lost-ACK/abort/cleanup подтверждены. CPU и full ниже.
[Полное ревью/доказательства](../../validation/native-display-polling-204-2026-11-27.md).

Archive maintenance после Desktop stage task1ce2a8b8 succeeded0/completed:true:
recovery1/history3/diagnostic3, новый history-20261127T210745749927Z;
oldest history094845 удалён после проверки замены. Recovery094522 переиспользован.

**История запуска (исход отказа выше):** GUI update chain через original launcher11748/run19:
текущий retained Active12520/source0f/root81c9 → frozen236 → обратно0f.
Оба источника имеют full gates и retained query copies. Это проверит Save/Exit
именно нового GUI перед возвратом, затем можно делать рабочую поставку236.
Не делать cold Start/не чистить slot204: managed cycle принимает PreviousUpdateId81c9,
BeforeFixtureTaskId023e4371-7f13-420a-a5df-7b890f5708f3, LauncherExecutable service-main15.
Первый cycle KeepRunningForNextUpdate, второй управляет newest root; stop только
после подтверждённого исхода. Package9b6a30ad-636c-462f-a3e4-684080a80239,
external runner5768, stage `gui-update-chain-204-20261127T211513Z`.
Progress02 taskbae4e86c succeeded0: package running, cycle1 root
d5488daa-10a4-4d5f-a0cd-c9af9ad4aee0, key
standard-13f4f15c-b621-40f7-a0e3-df5e2c585d6c, root building.
Сохранены все7 исходных задач с paginated output для независимого сравнения.
Наблюдать ЭТУ package/root/key; не запускать новую chain при timeout наблюдения.
После обоих GUI cycles — cold restart через launcher stop newest root, затем
следующий run: code review start подтвердил запуск существующего slot image/config,
без копирования старого production runtime. Перед start подтвердить stop/empty Jobs.
Cold proof должен подтвердить ту же installation/task journal, всю history/output
и actual controller connection, затем рабочая поставка проверенного source236.
Local readonly reader `verify-gui-update-chain-204.py` в
`.winbridge/review-204-2026-11-23` проверяет frozen ready/length/SHA twice,
оба GUI cycles и полное равенство исходных task records/output.
Рядом `prepare-cold-after-gui-chain-204.py`: подготовка следующей launcher package
разрешена только после успеха этого reader; пока НЕ запускалась. Использует
существующий `test-windows-test-launcher.ps1`, run20 после confirmed stop19,
сохраняет image/config и проверяет history чтением каждого прежнего task ID.
Это обычный cold restart после остановки owned tree, не эмуляция перезагрузки ОС.
Историческая поставка236 **подготовлена, сейчас НЕ запускать**, Start НЕ отправлен: operator state
`.winbridge/installed-updates/90949186-c59e-499e-8bf3-9897d86d8f12/state.json`,
key standard-a70d8586-a0ab-4fee-95da-ee7a69d41a10, Prepare taska838ffc2 succeeded0.
После исправления нужна другая проверенная поставка. Перед Start нужны оба GUI cycles/cold proof,
согласованный recovery kit и полный baseline history/output вне очереди worker.
Readonly preflight taskc154ec82: production14292/birth134402436001659251,
setd6d34c4d, configdf72ab30…, updater active:null/epoch14/schema27,
Desktop отсутствует, notifyDesktopInTray:true. Обновление откроет только фоновой tray.
16 operator tests passed. Package watcher taskfd2adcd8 (до780s) readonly,
exec session4358; после observation budget наблюдать ту же package, не replay.
Worker/launcher оставить. Windows sound off, GUI minimized/background, без фокуса.
Production14292/de57/gen626fe11f и Debian controller349 остались прежними.

27 ноября/.204: **paired Desktop CPU236 прошёл** task342e78d3-e538-4843-85db-b933d8b3eb67.
19 files twice verified, все3 private Jobs empty. Baseline0f hidden27.91%→candidate236
16.76% ядра; visible21.02→20.53%; IPC worker hidden1.56→0.21%.
Candidate nativeVisible=false/documentHidden=false/displayPollCount1→1;
visible poll count17→37→56. Эффект подтверждён, residual16.8% отложен.
Metadata в perf worktree `.winbridge/desktop-idle/20261127-204845-3d4232d6`.
Native Clippy application taskae7bf9fa succeeded0 (6699ms,2 files verified twice),
`--bin winbridge-desktop -- -D warnings`. All-target9140 failed только на existing
items_after_test_module в unchanged installed_forms.rs; перестановка отложена,
all-target Clippy не объявлять passed. Рабочий runtime не менялся.

**GUI236 Save/Exit/restore завершён и проверен**, taskc180d238-9a22-4e40-a774-47a29fa22c78,
runner27114, metadata в perf worktree
`.winbridge/desktop-native/20261127-205259-98bf3cd1/accepted-run-info.json`.
Native readonly diagnostic7879bbc2 из production project fixture подтвердил
baseline/preimages/source phases и активную candidate compilation. GUI gate
включал подготовительную сборку; terminal и corrected-reader результат подтверждены выше.
Script `.winbridge/review-204-2026-11-23/desktop-236-gui-progress.ps1`, helper
`run-production-readonly-fixture-task-20261127.py`: другой разрешённый project
fixture допускает readonly diagnostic, пока snapshot-fixture занят long task.
Private nonce files не читать/не экспортировать. Наблюдать ту же GUI attempt.
Review/merge Desktop завершён; актуальная GUI update chain указана выше.

27 ноября/.204: **важная UI ошибка исправлена в perf/native-display-polling-main-204**,
commit23669e09. Native show не обязан давать DOM event; старые action controls
могли считаться fresh по hidden snapshot/старому in-flight ответу. Теперь
Workbench и scheduler используют один native/DOM signal; подтверждение связи
снимается при hide/show, возвращается только read текущего visibility revision.
Strict TS/UI build/scheduler и весь реальный Unix browser suite passed, включая
два задержанных Info ответа и Native hidden при document.hidden=false.
Generated screenshots и dependency/target symlinks убраны; source clean.
Fixed ZIP Shared `WinBridge/native-display-polling-main-204-20261127/fixed-sources/`
`winbridge-20261127T162056Z-23669e0-8ba60697.zip`, manifest9a07a9b2…,
SHA52d31a4ff68949b24b7db42f5acf9d3f7b48cc435fb058152048581e0e55da84.
Full e4466381/frozen889 завершён succeeded0,81 report files twice verified,
874 passed results/45 ignored, command elapsed961.833s. Это НЕ проверка fixed236.
**Full236 завершён succeeded0**, taskdbfcab41-e69b-4096-8731-57a6524f6324,
metadata `.winbridge/updater-dev/20261127-162642-914951df/accepted-run-info.json`.
874 passed results/45 ignored,81 report files twice verified; elapsed958.969s,
build263.46s/test bodies675.83s. Metadata та же, не resubmit.
После временной паузы actual production de57/gen626 и TEST0f/genc3c21 остались
connected/queue0/healthy. Native taskdb1afcfa подтвердил original launcher11748/
run19 и retained12520/birth134402685116742713/root81c9, Windows free28.28GB.
**Исторический native all-target Clippy failed style-only**, task9140d830-ebda-400d-9cc6-18aa5e64e095,
review pointer `current-desktop-native-clippy.json`, tagdesktop-native-clippy-20261127T204428Z,
runner84552 завершён. Результат application Clippy и GUI попытка указаны выше.
Cross Clippy на Debian остановился на missing llvm-rc; ошибок кода этим не доказано,
ничего системного не устанавливали. Temporary detached checkout удалён.
После native Clippy — paired CPU0f→236, затем GUI Save/Exit/restore.
Отдельный CPU/GUI889 пропускаем. Paired CPU baseline0f→fixed236 после full236,
затем GUI Save/Exit/restore. Desktop fix в main ещё НЕ слит, production прежний.

27 ноября/.204: **Desktop experiment перенесён поверх main92309455** в
`perf/native-display-polling-main-204`, worktree
`.winbridge/worktrees/native-display-polling-main-204`. Source889385d8,
manifest5a938d9f…, built-UI ZIP в Shared
`WinBridge/native-display-polling-main-204-20261127/sources`.
Local TS/UI/scheduler/preparation/save-queue tests passed; generated dependency
symlink удалён, real node_modules сохранён. В main UI ещё НЕ слит.
**Исторический full889 завершён**, taske4466381-968d-4511-a8bc-8daab3cc5b85; metadata:
`.winbridge/updater-dev/20261127-160849-e6b975d2/accepted-run-info.json`.
Исторически планировался paired CPU baseline full0f vs candidate889 через
`validate-desktop-idle-native.py`, затем GUI Save/Exit. CPU fixture IPC-only в
отдельных owned Jobs; живой TEST12520/run19 не заменять ради этого benchmark.
Перед видимой частью CPU сравнения предупредить о коротких TEST окнах без
фокуса/звука. Production worker/launcher оставить.
Archive maintenance8bd887c4 succeeded0/completed:true: recovery1/history3/diagnostic3,
новый history-20261127T160459444430Z проверен; oldest history094522 удалён.
Recovery094522 переиспользован, runtime/task DB/output не заменялись.

27 ноября/.204: **Active worker idle fix принят в main** после native/full и
настоящего managed update. Full taskae04f487 succeeded0:874 passed results/
45 ignored,81 report files ready/length/SHA twice verified. State checks64×:
607.2→73.7ms; actual retained Active CPU12.37/12.70→2.29/2.18% одного ядра.
Kernel теперь1.46/1.04%; hot activation-receiver281/266ms за15s вместо1578/1438ms.
Частота watchdog, deadlines и ownership guards сохранены. Residual~2% отложен.
[Доказательства, ревью и времена](../../validation/active-worker-state-pins-204-2026-11-27.md).

**Current TEST:** runtime-test-204, worker12520/birth134402685116742713,
generationc3c21d1b-e737-4c99-b265-55de2f4e5d8f, source0f879f80/builde417844a,
manifest901832d7…, journal7d5b46d9. Actual connected .204:1144, queue0,
maintenance/recovery errors none. Keeper7756/birth134402677332980328.
Root81c9ce43-7554-4cb9-b079-a7dd8517d85f committed17/worker_confirmed/keeper;
key standard-9d6457f4-5819-45d8-a52a-108f643170dc. Cycle1194.187s, tracking8.186s;
after fixture023e4371-7f13-420a-a5df-7b890f5708f3 succeeded, baseline anchor intact.
Launcher11748/run19 держит roots[a7c7ac10…,81c9ce43…]. Original cold PID20180 и
старый Active19476 исторические; НЕ Start/replay/package заново. Для следующего
managed cycle/stop использовать newest root81c9 и original launcher/run.
Package81b0a926-3b9c-4cc8-b569-cb6492800e9d exited0, progress21 task3a1ec170…
подтвердил terminal. Shared `WinBridge/fast-active-worker-update-20261127T153859Z/result`
4 files twice verified; same stage under `.winbridge/updater/staging`.
Pointer `.winbridge/review-204-2026-11-23/current-fast-active-update.json`, verified
JSON `fast-active-verified-result.json`, full timing summary `state-pin-full-timings.json`.
Production14292/de57 и controller349 не менялись.

**Следующее:** native Desktop display polling experiment7d60a9b8 надо перенести
на обновлённый main (не потерять state-pin fix), затем Windows full/CPU/GUI SaveExit.
Актуальный worktree/full attempt указан выше; старая ветка7d сохранена как история.
Новый GUI сценарий запускать minimized/background, sound off, без фокуса.
До этих gates production не обновлять. Headless успех не доказывает GUI preservation.

27 ноября/.204: **headless Standard→Active comparison завершён**.
Package60de9a28-cd9e-46be-acbc-bd660b187eb8 exited0; root
`a7c7ac10-11c3-4a9a-a29e-2429e24a532a` committed17/worker_confirmed/keeper.
Slot204/run19, launcher11748 retains trackedUpdates[a7c7ac10…]. Cold worker20180
завершён, Active worker **19476/birth134402512093717063**, generationcb76d1c5…,
sourcea62de856/build7f4f6d96 жив, keeper19260. НЕ Start/package/update повторно.
Legacy run.phase indeterminate относится к вышедшему cold PID20180; current
successor удерживается по tracked root и actual process pins. Не считать его lost.
Production14292/de57 не менялся. Test controller349 на1144 остаётся запущенным.
Cold CPU0.00/0.52%→Active12.37/12.70%, same journal7d5b46d9. Frame/connection,
original history и after-fixture подтверждены. Ещё один outside-queue profile
того же19476 дал11.65/10.51%, hot TID15388 `activation-receiver`.
Shared `WinBridge/active-worker-idle-20261127T105323Z/result`:5 files/ready twice
verified, commandLine--activate-update подтверждён. Profile packageac7526f5…,
Shared `WinBridge/external-worker-idle-active-profile-20261127T144852Z/result`.

**Сейчас perf/active-worker-idle-204:** baseline readonly native benchmark90558319
прошёл task78124f44-5d68-4b87-88f8-237efa492ee6:64 state revalidations607ms,
kernel562.5/user46.875ms, capture32.9ms. Reader НЕ открывает SQLite writer/lock.
Stage/ready `WinBridge/state-pin-baseline-20261127T145645Z`.
Рабочая гипотеза: повторные state pathname/local-disk opens в watchdog/store.
В ветке подготовлен Windows held-directory-chain fast check с проверкой drive
root name и held file identities, полноценные capture checks сохранены. Unix
остался с pathname revalidation. Candidate0f879f80 native task4905f4a9 прошёл:
64 checks73.7ms вместо607.2ms (8.24×); capture49.9ms вместо32.9ms.
Platform6/state9/benchmark1 =16 passed; ready/length/SHA дважды проверены.
Linux2 platform/8 state tests и Linux/MSVC all-target Clippy passed.
Full Windows taskae04f487-51a2-41d9-9d94-bce5fe973364 завершён успешно,
accepted metadata `.winbridge/updater-dev/20261127-151633-8d2961cf/accepted-run-info.json`.
Не resubmit. Built-UI source manifest901832d7…,
Shared `WinBridge/active-state-pin-benchmark-204-20261127/full-sources`.
После full gate нужен следующий managed update из run19/roota7 без cold restart
и actual new Active CPU; primitive benchmark не доказывает общий CPU выигрыш.
В main runtime-оптимизацию пока НЕ сливать/не устанавливать.
Продолжение: `.winbridge/review-204-2026-11-23/current-active-idle.json`, original
run19/roota7. До stop/export/reuse проверять те же launcher/worker/keeper pins.
В cycle/chain optional LauncherExecutable native headless cycle уже прошёл.

27 ноября/.204: **продолжение CPU после reboot завершило первый полезный fix**.
Controller349fb7c установлен только в Debian из immutable path
`.winbridge/controller-runtime-updates/20261127T101627Z-projection-snapshot/winbridge-controller-0.2.0`.
Worker14292/de57/gen626fe11f/context48f843d5 не менялся; actual connected,
новая controller sessiond9a24e71. Внешний launcher observer: ordinary idle
29.73/36.31% ядра →4.68/4.16%; без controller чистый interval0.10%.
Убран N+1 Info в readiness publication (10 views, до11 RPC→1/cycle).
Direct readiness сохраняет fresh RPC и прежние guards. Linux18/Clippy passed,
actual native tasks и output через новый controller прошли. Финальная queue0,
maintenance/recovery errors none. Ротация37085161 completed:true: recovery1,
history3, diagnostics3, тот же recovery kit переиспользован. Старый controller48c
сохранён для возврата; config не редактировали.
Подготовленная cache cleanup защита проверена расходуемым Windows fixture f8fbc8cb:
state/config в target запрещают весь Apply до удаления, realCachesChanged=false.
[Результаты, доказательства и ограничения](../../validation/native-visibility-and-controller-idle-204-2026-11-27.md).

**Следующее:** измерить Active-origin worker с новым controller отдельно от
ordinary cold startup; не приписывать этим замерам исправление всех прежних90%.
Desktop CPU pair a62 прошёл: native hidden, но documentHidden=false и polls идут.
Новая ветка `perf/native-display-polling-204`/7d60a9b8 готова локально; Windows
compile/full/CPU gain/GUI SaveExit pending, в main НЕ сливать/не устанавливать.
Измерительные утилиты используют внешний launcher, не держать CPU observer
как принятую worker task. Обычный diagnose-worker-idle полезен для census, но
сам влияет на исполнителя. Worker и launcher11748 оставить, TEST run18 stopped.
Старые archive/restore ZIP paths ниже исторические: удалены новой retention;
для следующих TEST готовить свежие fixtures, не восстанавливать уже истёкшие пути.


27 ноября/.204: **ограниченная ротация archives выполнена** по новому разрешению
пользователя:12.377GiB→234.2MiB,36 полных старых entries удалены после проверки
замен. Один recovery-20261127T094522974992Z, два history snapshots (лимит3),
три diagnostic kits. Все840 завершённых TaskRecords/7648 output rows контрольного
сравнения неизменны. Worker/launcher не перезапускались, actual connected/healthy.
Правило закреплено в AGENTS; после законченных этапов запускать maintenance через
worker из проверенной локальной копии. Утилита имеет preview и Apply, сохраняет
active refs/.keep, при незавершённом update/ошибке backup старые архивы не удаляет.
[Политика/команды](../../guides/updater-archive-retention.md),
[результат и доказательства](../../validation/updater-archive-retention-204-2026-11-27.md).
Первоначальная [inventory](../../analysis/updater-archives-204-2026-11-27.md) описывает
состав ДО ротации. Текущие задачи/output не очищать и не восстанавливать старой DB.

27 ноября/.204 после reboot: **worker и launcher проверены**. Current worker14292
`runtime/winbridge-worker.exe`, source de57aa4e/buildbb714336/manifest889c2db2,
gen626fe11f-d26a-4e2d-bcee-efffcadc8083, context48f843d5 сохранён.
Controller .204:1143 заново запущен из immutable controller-runtime-updates image;
actual connection43be43d6…, queue idle, maintenance/recovery ошибок нет.
Launcher11748/birth2026-11-27T09:02:31.6027959Z, service-main15, source de57,
SHA4cd3bec5… совпал, slot204/outsideJob. Actual status: packageVersion1,
recoveryVersion2, trackedUpdates[], run18 stopped. Нативная task659536af succeeded0.
Старые8300/18572/17736/19772 ниже — исторические PID ДО reboot, их не использовать.
Full sourcea62 observer завершился succeeded0 перед reboot; автоматические CPU/GUI
после него не запускались. Source-preflight и cleanup частные tasks не повторять.
Uncommitted clear-validation-compiler-cache.ps1 и новый test-compiler-cache-cleanup.ps1
— наша подготовленная защита state/config, native disposable fixture ещё НЕ запускалась.

26 ноября/.204: **sealed keeper827→main de57aa4e полностью прошёл**.
Root132ed189-7754-4164-ba34-26a6e352d3d0 committed17/worker_confirmed/keeper;
state `.winbridge/installed-updates/fb255cd9-5757-4fdb-a41f-146f5e89b3f3/state.json`
succeeded. Observer67267 завершился; НЕ повторять Start/resume. Независимый TEST
runner сохранил наблюдение при отключении рабочего worker.
Все763 baseline TaskRecords/6859 output rows идентичны (task6b80c416 succeeded).
Реальный keeper bootstrap/Handoff и полный install→confirm пройдены.
Actual worker8300/birth134401936841720646,
gen1b61b23a-b268-4d86-ab74-62b4618d0dba, source de57aa4e/buildbb714336,
manifest889c2db2, actual connected .204:1143, authority24, queue running.
Keeper18572, новый Desktop17736/background. Конфиги не менялись, БД не откатывались.
Новая task5064799f-8c57-4618-808c-a5b5ec6282af succeeded после обновления;
полные record/output/SHA в `store15-production-data-baseline.json` review dir.
Shared `desktop-restart-binding-204-20261126/store15-keeper-return-proof.json`
и `store15-keeper-return-timing.json`.
Accepted→release1206,358s; activation341,275/480s; GUI Save/Exit105,788/120s.
Store15s теперь установлен; native12/0ignored, Linux11/MSVC Clippy passed.
Исходный827 запускался с2s, initial capture прошла с независимым runner;
это не доказательство живой contention15s при следующем sealed update.

**Full GUI chain завершён:** точные production de57 binaries → canaryd6cf2fb4
→ de57 в изолированном `runtime-test-204`, без cold restart между обновлениями.
Roots7ad347ef/787d87ae committed/worker confirmed/keeper; package35bed536 exited/0,
run17 stopped, trackedUpdates пуст. Настоящие непустые формы/Unicode/preferences
сохранены; оба Desktop Save/Exit/restore/quit прошли, звук off, foreground0.
После chain cold run18 также прошёл: worker28604 connected, fixture38203093 succeeded,
duplicate Start сохранил PID, stop подтверждён. TEST сейчас остановлен, слот свободен.
[Квитанции, время и ревью](../../validation/updater-gui-chain-204-2026-11-26.md).

Launcher19772/birth134402086535545176, de57,
`.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe`,
SHA4cd3bec5e77be0cfb27efd4772fd4485e7e7e32f5cf20f50fdffb31116541e12,
вне Job, свёрнутая отдельная консоль. Namespace по-прежнему test-launcher-204.
Он автоматически заменил81b13e38, который не понимал startup480s; old27368 завершён.
Cold harness теперь принимает `-LauncherExecutable`; receipt слота остаётся на месте.

Shared `desktop-restart-binding-204-20261126/gui17-completed`:14 файлов/ready,
Debian SHA reader и сравнение всего state прошли. Cold proof `cold18-completed.json`.
Runtime/source/config для TEST: de57, incarnation7d5b46d9-4264-4d1d-b7ab-69ab00890c70,
DirectCommands=false, NotifyDesktopInTray=false. Старый TEST полностью архивирован в
`.winbridge/updater/archives/test15-before-gui-full-204-20261126T2304530399214Z`.
Не использовать run-migration-task.py с incarnation7032; production helper
`run-store15-production-task.py` закреплён на de57/context48f843d5.
Не повторять Start/package/chain17 или cold18. Первый package2f5ade25 exited/1
до update из-за раннего IPC;35bed536 продолжил тот же worker без второго Start.
Cold18 wrapper упал только на экспорте; экспортирован тот же успешный harness result.

**Далее — CPU:** исправленный `diagnose-worker-idle-native.py` использует V2/context
и сохраняет acceptance без replay. После остановки TEST и без compiler три snapshot
прошли; report `.winbridge/idle-diagnostics/20261126-234800-beeda2d1/report.json`.
Worker8300:94,31%/90,08% одного ядра, renderer19648:37,29%/37,96%, keeper18572:0%.
Очередь idle на границах, compiler0,10 процессов/0 skipped/нет смены процессов.
Видимость основного окна в этом замере unknown — не называть его доказанно hidden.
Причина CPU пока не установлена. Не ослаблять ownership/guards; начать с фоновых
UI polls и измерения стоимости state pins. [Замеры](../../analysis/updater-idle-cadence-203-2026-11-18.md).
Рабочий runtime не менять ради экспериментов; отдельная ветка и TEST.

Эксперимент подготовлен в `perf/hidden-data-polling-204`/5f53a74d, worktree
`.winbridge/worktrees/hidden-data-polling-204`. Main код не менялся. Только display
polls приостанавливаются по document.hidden; формы сохраняются в памяти,
Save/Exit/tray control работают, возврат требует свежего info/tasks подтверждения.
Strict TS, UI build, scheduler/control tests и полный Unix UI integration прошли.
Измерено17 display RPC/2.2s visible→0/2.2s hidden при живых control polls.
Это DOM simulation, не Windows CPU/visibility proof; в main пока не сливать.

Windows full baseline05c42217 принят: taskf4edecb1-e30f-4914-b74d-498fb12f7774,
metadata `.winbridge/updater-dev/20261127-001012-a17f21ce/accepted-run-info.json`.
Baseline завершён succeeded/exit0, frozen report/выбор проверок верифицированы;
query EXE copies сохранены. Initial build91.799s/20 artifacts, warm2.327s/0.
Всего commands1326.066s, из них Cargo build630.950s и reported test body673.120s
(агрегаты не считать автоматически непересекающимися). Updater640 passed/36 ignored (676 найдено),
body393.700s; worker update-control body180.660s. Подробности в
`.winbridge/review-204-2026-11-23/hidden-polling-baseline-timings.json`.
Candidate full принят: task7350207c-4a9b-4368-89a3-9a71e43a1506, metadata
`.winbridge/updater-dev/20261127-035520-0bc4bae9/accepted-run-info.json`.
Candidate завершён succeeded/exit0; frozen report и выбор full проверок сверены.
Initial build12.595s/10 artifacts, warm1.681s/0; updater640 passed/36 ignored; worker-control37 passed/7 ignored (44 найдено).
Commands946.388s, test body669.360s; Desktop warm20.745s/rebuilt1 (причина пока
не установлена, не заявлять нулевую пересборку Desktop). Подробности в
`.winbridge/review-204-2026-11-23/hidden-polling-candidate-timings.json`.
Candidate ZIP5f53a74d чистый, built UI:
`hidden-ui-polling-204-20261126/candidate-sources/winbridge-20261127T001315Z-5f53a74-29a7f29c.zip`,
SHA71f9b184a568375b26da65f67cbcae9c8905811df3672bd47912b5717f0c31dd,
manifest89014724b26f9d20c18c33b8c524c6e1a7e5702aed4b5a1692c4997ef99ea5f3.
**Native CPU pair завершён:** taska8f42573-f066-4065-b0d5-b7086de4151d succeeded0,
17 файлов/ready сверены. Baseline hidden29.17%/visible18.88%, candidate
hidden33.98%/visible19.79% одного ядра Desktop Job. Выигрыш не подтверждён:
**perf/hidden-data-polling-204 НЕ сливать и НЕ устанавливать**. Это не доказательство
регрессии по одной короткой паре. Worker Job1–2%, production90% не воспроизведены.
Исправление самого измерителя слито отдельно: stable worker+conhost вместо
ошибочного требования1 PID; partial evidence/census и dead/count verifier checks.
Все3 owned Jobs empty, TEST окон больше нет. Production worker/launcher оставить.
[Результаты и ревью](../../validation/hidden-desktop-polling-204-2026-11-26.md).
Далее отдельный эксперимент native window visibility/minimization против renderer
visibility. Не утверждать, что document.hidden не менялся: этого ещё не измерили.
GUI Save/Exit gate для5f не запускать без решения продолжить этот кандидат;
для нового кандидата full/GUI обязательны. Runtime de57 остаётся прежним.

Следующий diagnostic experiment сохранён в `perf/native-visibility-probe-204`/
a62de856 (worktree native-visibility-probe-204). Heartbeat добавляет только
bool documentHidden/nativeVisible/nativeMinimized и count display polls;
Windows native использует IsWindowVisible/IsIconic собственного HWND (не Tao cache).
CPU samples22s, UTC границы и экспорт собственного desktop.jsonl для корреляции.
Локальные TS/build/polling/preparation/Python checks passed; Windows ещё pending.
Clean built-UI ZIP в `WinBridge/native-visibility-204-20261126/sources/`
`winbridge-20261127T043851Z-a62de85-bd3352fc.zip`, SHA
b47930bb67157db21b5e94ddc2970be39a619a6481c41467f176521c7a798e66.
Windows free6.05GiB/cargo0: новую full сборку пока не запускали.
Подготовлен разрешённый archive26 generated EXE copies (~488MiB) только внутри
остановленного runtime-test-204/update двух committed roots7ad/787. Current
EXE/config/SQLite/output/reports не затрагиваются. Own locks + empty execution
Jobs + launcher run18/stopped/trackedUpdates[] проверяются перед архивом.
Archive task8420155b-b614-4428-946d-35abf5f11e4b succeeded0:26 copies
архивированы/сверены/удалены из старых TEST update payloads, не current EXE.
ZIP `.winbridge/updater/archives/visibility-test204-binaries-20261126.zip`,
SHAe2eab26f394a842ca2856ae2c8f8506ef7f2cb57292051982771874b95249f59,
149133480 bytes; соседний JSON содержит inventory/hashes/deleted26/completed.
Restore при необходимости (только остановленный test slot):
`Expand-Archive -LiteralPath K:\_proj-26\winbridge\.winbridge\updater\archives\visibility-test204-binaries-20261126.zip -DestinationPath K:\_proj-26\winbridge\runtime-test-204`.
Free до6500442112/после6984749056 bytes (не считать всю разницу эффектом архива).
Старые TEST update paths требуют восстановления из ZIP для reuse/recovery;
следующие новые тесты используют свежую подготовку. Production не менялся.

**Full diagnostic a62 taskf269c4f4 failed:** updater640 passed/36 ignored,
worker-control36 passed/1 failed/7 ignored. Preflight gate15s timeout раньше
mailbox2s; итоговый free6369546240 bytes (<6GiB). Failed fixture.tmp43wiAv сохранён,
read-only root30dd338c failed_before_cutover/supervisor stopped/lease released.
После очистки только compiler `cache/validation-v1/targets/runtime` (7.025GB logical),
free9.29GiB. Tests/Desktop caches сохранены. Body4db45387 applied=true, wrapper
failed из-за LASTEXITCODE; read-only f3cba8f2 подтвердил target пуст, НЕ Apply повторно.
Тот же sourcea62 test EXE затем прошёл exact1/0/0 за8.566s без сборки/изменения
тайм-аутов (task5baac260, verified shared source-preflight-recheck-v3).
Первые два recheck остановились до теста на source-output/hash/hardlink checks;
V3 использует independent query copies и проверяет actual compiled source/manifest.
Старый конкретный driverError не сохранён: low disk — сильная гипотеза, не факт.

**Новый full a62 принят после disk correction:** taskb7bd5516-5793-4cd8-85b4-8b45a1766be7,
metadata `.winbridge/updater-dev/20261127-050914-ccf3bc52/accepted-run-info.json`.
Full завершён succeeded0 до reboot; initial11.386s/2, warm1.757s/0.
Reference/report повторно проверены перед новым CPU pair10b17d43 (описан в начале
handoff); повторять full не требуется. Baseline metadata001012, candidate050914.

Main idle diagnostic с GetThreadDescription проверен на Windows: source de57
worker97.27%/103.08%, renderer43.27%/38.86%, keeper0%;10 processes/0 skipped/
нет смены процессов, очереди idle. Hot TID3280 activation-receiver, затем Tokio;
подробности `.winbridge/idle-diagnostics/20261127-045554-379a3b6a/report.json`.
Два Tauri окна main+popup объясняют прежний selector unknown; новый main-caption
classifier в main и четыре tests passed, native selector check после full/CPU.
[Доказательства, ограничения и следующие действия](../../analysis/worker-hot-threads-204-2026-11-27.md).
Ветка fix/source-preflight-diagnostics-204/1065e502 только добавляет driver/phase
в ошибку подготовки, deadlines не меняет; fmt passed/native compile pending, НЕ merged.
Slot203 не менять: его old receipt run4 всё ещё started (сегодня только read-only census).
Working runtime de57/worker8300/keeper18572/Desktop17736/launcher19772 не менялся.

26 ноября/.204: **первый ordinaryfc→82741191 полностью прошёл**.
Roota4a060d4-9d99-41ce-a39d-b9ecf186dd8a committed17/worker_confirmed/keeper;
state `.winbridge/installed-updates/b17fa67c-27e2-4010-abe5-e3654dcb579a/state.json`
succeeded. Auto Save/Exit ТОГО ЖЕ GUI20356 после worker restart прошёл за79,976s;
запись состояния50ms. Все720 baseline TaskRecords/6524 output rows идентичны.
Proof `desktop-restart-binding-204-20261126/gui-fixed-forward-proof.json`.
Текущий worker7508/birth134401913469528910, gen9a96ad60-cc2c-4103-b3ab-9626f76bdd73,
source82741191906605342db1e187cb2a4db141e648a4/buildf1c5eb49/sourcec0a006b6,
actual connected1143, authority23; keeper22432, Desktop18244/background.
Новая taskaff15bba succeeded,155bytes/SHA0aa9702a0f3892fe347807ae1b8cb28451e2a6abc3823a8e0489c387e573a580;
full local proof `gui-canary-production-data-baseline.json` в review dir.
Точный timing: accepted→release1040,839s, activation→release295,606s при480s.
[Этапы и ограничения](../../validation/gui-worker-restart-204-2026-11-26.md).

**Return пока НЕ прошёл.** Key standard-23c90f01-e2cc-4e83-bf10-b5dba5db6a71
отказал через2343ms с Bootstrap Store busy ещё до helper build/root/reservation.
State `.winbridge/installed-updates/410af7f5-0338-4a79-87f8-d8cce9aad6b0/state.json`
needs-inspection — не Start/resume. Native проверил no root/no active update/no
bootstrap successor для keeper launchb56ec7b3-9f25-45cc-908e-9c4028a5579c.
Same-key штатно aborted, task632b9239 succeeded; worker/GUI не перезапускали,
keeper delegation не использовано. Receipt `keeper-store-preflight-aborted.json`
в shared desktop-restart-binding folder. Source/runtime остались согласованы827.
Fresh pre-return backup760 tasks/6835 rows — staging `gui-fixed-return-start-204-20261126`;
после отказа появились новые служебные task rows, перед новым Start снять свежий baseline.

Main follow-up: staging Store budget2→15s ТОЛЬКО вне SQL, префиксы ошибок capture/
request/final checkpoint. SQL callbacks остаются nonblocking, исходные keeper/
activation deadlines не продлеваются. Linux Active bootstrap11 passed2,53s,
включая Store hold2200ms; MSVC Clippy lib/tests passed14,68s (без bundled C cross-build).
Windows native12 уже passed (см. текущую попытку выше); установка follow-up ЕЩЁ нужна.
Рабочий827 пока с2s.
**Следующий ordinary готовить с независимым TEST runner:** существующий
`scripts/update-installed.py prepare --controller-config .winbridge/review-204-2026-11-23/controller-test-204-v2.json --project fixture --runtime K:\_proj-26\winbridge\runtime ...`.
Проверено по коду: runnerContext относится к TEST, target binding берётся независимо
из prepared.before/CLI и сравнивается по full scope. CLI прямо разрешает target!=runner.
Это сохраняет наблюдение при отключении target и не пишет output самого Start
в Store обновляемого worker. Не менять/подменять старые operator states.
После native gate: fresh full main source ZIP, новый prepare/key, sealed keeper
827→newmain с auto Save/Exit, затем проверка данных и повторный keeper переход.
TEST25236/run15/launcher27368 оставить. После этой отмены нового root ещё не было;
текущее выполнение описано в начале документа.

26 ноября/.204: **fixedfc962759 установлен; cold restart с живым GUI прошёл**.
Windows full candidate built/четыре roles и exact files checked; native Clippy9,10s.
Старый Desktop пользователь штатно завершил через tray. Preparec6fab9d3 отказал
ДО Start: после abort185 managed src оставалсяf7, runtimeC2. Guards не ослабляли.
Подготовленная first delivery через launcher18a0c138-f1e2-4900-984e-c714d74004e0
согласовала source/runtime наfc, сохранив обе текущие DB. Все719 tasks/6522 rows и
все updater rows совпали. Archive
`K:\_proj-26\winbridge\.winbridge\updater\archives\desktop-restart-first-delivery-204-20261126T180850787440Z`.
Receipt `desktop-restart-binding-204-20261126/desktop-fixed-delivery-completed.json`.
Это первая доставка, НЕ ordinary commit; failed preparec6fab не Start/resume.

Затем launcher7d1a8679-a513-417a-abd2-35d564a9bf7a запустил GUI20356/
birth134401903918919730 с --background, дождался prepare.ready/hidden tray и
перезапустил только worker17624. **Тот же GUI сохранён**, worker20752/
birth134401903956094289, gen90280e9d-105d-4401-9e42-d56854ea3db5,
fc962759/build64ff2bbf/sourceb18fcdf9, actual connected1143, authority22.
Все719 tasks/6522 rows и updater rows совпали, формы/preferences fingerprint
не изменился, sound false. В пользовательском GUI drafts/delivery/profiles сейчас0;
это не проверка восстановления непустых форм. Receipt
`desktop-restart-binding-204-20261126/restart-with-gui-completed.json`.
Save/Exit после restart ЕЩЁ не вызван: следующий ordinary проверяет это.

Fix branchfc проверена ревью и native compile/lint, интегрируется в main.
**Далее:** свежая canary с тем же code, ordinaryfc→canary (auto Save/Exit GUI20356),
затем sealed keeper-canary→main codefc. Оба перехода и data preservation нужны.
Current source ZIPfc b18/587... указан ниже; docs-only merge может сохранить
code_revisionfc, поэтому для реального forward нужен отдельный fixture comment.
Не возвращаться на старые164d/C2/f7: они не содержат GUI restart fix.
Рабочий20752 и TEST25236/launcher27368 оставить. Старые roots не replay.

26 ноября/.204, screenshot153900 и новая попытка: **root185 штатно отменён до
замены runtime**. Screenshot153900 относится к старому root2eba/os32; его откат
и исправление уже подтверждены. Новый root1855606b-7d75-4395-b311-dd213b981773
дошёл до candidate_verified10, но Desktop17872 отказал Save/Exit: `Worker binding
differs from original configured GUI scope`. GUI пережил cold restart worker
и сохранил старую process/generation привязку. Observer завершился needs-inspection;
не повторять Start/resume старого operator state как способ восстановления.

Через исходный management выдан **один update-abort**, task9f4bc7ce succeeded:
operation aborted/root failed_before_cutover, active update отсутствует/source
lease освобождена. Native proof taskcc8c6aef succeeded: worker26552/genfa1c8b24
того же C2 source actual connected .204:1143, queue running, authority20;
все690 baseline TaskRecords/6296 output rows полностью совпали, current718 tasks.
Runtime/task DB не восстанавливались, Desktop не убивали. Receipt shared
`desktop-restart-binding-204-20261126/aborted-185-preservation-proof.json`.
Abort stage `K:\_proj-26\winbridge\.winbridge\updater\staging\abort-desktop-rejection-185-204-20261126`.

**Исправление пока отдельно:** `fix/desktop-worker-restart-binding-204`,
fc96275954c09d82d284c2aaddfc4b201a5ad349 (включает1a59b6b2).
GUI независимо захватывает configured worker при каждом control exchange,
проверяет pinned image/config/manifest и полный binding. Existing attempts
сохраняют исходные request/process handles, новый worker их не наследует.
Также исправлены два существующих ptr_eq warnings в GUI validation.
Ревью: пакет не задаёт доверенный PID, actual IPC capture и authorization остаются;
перезапуск посреди уже начатой операции по-прежнему не даёт её переиграть.
Native Windows Clippy **passed**, task58c398d4,9,10s/0 GUI windows;
free12,44→12,36GB. Linux cross Desktop check не заменяет native gate: отсутствует
llvm-rc. Форматирование и diff check passed. Это compile/lint, не GUI regression.
Full source ZIP `desktop-restart-binding-204-20261126/sources/winbridge-20261126T175848Z-fc96275-c436de0f.zip`,
SHA587ef40dfbab8bf9f32323bf13dfbe98988906ebe5a5a5ad6af6bae8ca00f48d,
manifestb18fcdf922155a994f932cb38869e66fca56ca44019e9963924bb2dff72bc802.

**Далее:** безопасно доставить новый Desktop, сохранив данные живого GUI;
проверить реальный worker restart→Save/Exit, затем вернуться к paired keeper
update с handoff fix501. Не обходить сохранение/не kill GUI ради установки.
Launcher27368/TEST25236 run15 оставить; Windows рабочий worker26552 оставить.
Предыдущий план185 ниже — история, активного обновления больше нет.

26 ноября/.204: **coldC2→fixed canaryf7 ordinary update выполняется**.
Root1855606b-7d75-4395-b311-dd213b981773,
key standard-b2c2daab-4c05-4ef7-9cc3-4500513c5859,
state `.winbridge/installed-updates/8ae3d872-7aae-4d4e-8ee6-a1527b5025c1/state.json`.
Start уже выдан; только resume/readonly того же root. Initial worker26552/genfa1c8b24,
sourceC2; actual текущий PID сверять по этой попытке после cutover.
Desktop auto фактически выбрал save_and_exit; Desktop17872/background до обновления.
Fresh baseline690 tasks/6296 rows/authority20 в Windows staging
`handoff-roundtrip-start-204-20261126`. Targetf7d25e89 содержит handoff fix501 и
единственный canary comment, full manifest87b9e363.../ZIPad091134...
Windows native taskedc192df **passed3/0 ignored**, staging2=1,23s/nonblocking1=0,68s,
сборка79s, working runtime не менялся; Windows free14,12→14,05GB.
После этого update начат: installation сейчас ещё не подтверждена.
После успеха: сверить все690 rows и новую task, потом keeper-f7→main501 ZIP69e08923...
Так keeper путь выполнит fixed handoff callback. Другие старые keys не resume.
Launcher27368/TEST25236 run15 оставить для независимого наблюдения.

## История cold recovery и подготовки handoff fix

26 ноября/.204: **cold restart C2 завершён без замены runtime/DB.**
Worker26552/birth134401884385815049, generationfa1c8b24-cbb4-4853-9b8c-fa687466223c,
sourcec2a8348d/build692475ba/manifest80d61cef..., actual connected .204:1143,
queue running/outside Job. Все690 TaskRecords/6296 output rows полностью совпали,
authority19→20 штатно. Native startup сам архивировал completed guardrootabcb.
Обе DB остались текущими, failed385/history сохранены. Desktop17872/background
сохранён тем же процессом вне worker Job; окно не разворачивали/звук не включали.
Receipt `startup-budget-204-20261126/cold-c2-completed.json`, archive
`K:\_proj-26\winbridge\.winbridge\updater\archives\cold-c2-after-385-204-20261126T174037628769Z`.
Operation467399ad/taskdf8d68a1 succeeded; не повторять cold spawn.

Main50176340 содержит только точечный handoff Store wait fix. Windows task
edc192df-ba0d-4309-aaa3-f0a3197c8905 проверяет staging2/nonblocking1, пока running.
Source: `handoff-store-204-20261126/sources/winbridge-20261126T174138Z-5017634-25d9d02c.zip`,
SHAbd027cf87087edaa1a38477e73f0dc27fb550b67de3029328aebff0237a265a4,
manifest69e089236ef438cef2062f85492b199b5bade724ac75dcd18ec13ec33ae7f002.
Следующая fixture generation `fixture/handoff-store-standard-204`/f7d25e89577740df96fdc1c2cceb00204b352d51
содержит тот же fix и только canary comment в fixture bin; не merge в main.
Full ZIP `handoff-store-204-20261126/canary-sources/winbridge-20261126T174222Z-f7d25e8-abe14233.zip`,
SHAad091134f8e002aeaeaffdf44b2975d31b0599440cf8ad22009092a0b3e52c8b,
manifest87b9e3635c20f822102b49bdafbdf47bb2b8eae1b8685f56310b898643eff59c.
**Далее:** после native gate ordinary coldC2→f7, затем keeper-f7→main501.
Так второй переход проверит исправленный callback, а в runtime останется main.
Desktop сейчас жив; `--desktop auto` должен выбрать Save/Exit, все GUI старты
background и sound off. Не заменять EXE под живым Desktop вручную.
Launcher27368/TEST25236 run15 оставить. Нет нового update Start после cold.
Исторические root385/2eba/99421 не resume/Start.

## История предыдущего paired run

26 ноября/.204: forward164d→c2a8348 **прошёл обычным self-hosted Standard**.
Rootabcb8b98-7901-4cac-a801-6e1905a15e5a committed17/worker_confirmed/keeper;
все644 baseline tasks/5932 output rows совпали. Новая task22f6e525 succeeded,
145 bytes/SHA7f5200c7c98737fb45de4404c335cf5a151f7c6a6f07b2ff7210566a35b22c5e.
Native startup480s подтверждён: admission→maintenance release233,53s.
Full chronology `startup-budget-204-20261126/owned-forward-timing.json`, proof
`owned-standard-forward-proof.json`. Linux observer прервался и resumed без Start.

Returnc2→164d остановился **до Handoff/source/runtime effects**:
root38553719-ed71-4b4a-9405-45b6e6df8828 failed_before_cutover1,
supervisor26824 Ready→Stopped3, actual process уже отсутствует; reservation1
сохранена. Key standard-76ad3686-9bfe-403d-a19f-f2dcfe4c54fc,
state `.winbridge/installed-updates/994b1162-6835-4047-9c40-a038b01ca847/state.json`
needs-inspection, **не resume/Start**. Bootstrap failure phaseoriginal_session,
startAttempted=true, admission/start/publish/release_owner прошли. Ошибка
`Bootstrap Store busy` в последнем own_state checkpoint перед Handoff.
Callback уже вне SQL: main теперь использует существующее bounded staging wait2s
только здесь. SQL callbacks по-прежнему неблокирующие, дедлайны не продлеваются.
Linux staging2 +nonblocking1 passed, MSVC Clippy lib/tests passed15,40s;
actual Windows retry gate/поставка нового fix ещё нужны.

Для освобождения использованного keeper launch slot выполняется cold restart
**без замены файлов/DB** через launcher package467399ad-a9e4-4716-8533-7a66d07d53da,
TEST taskdf8d68a1-4ef8-4384-b78d-bc9ed57aa549. Stage
`cold-c2-after-385-204-20261126`, report `cold-c2-completed.json` в shared group.
До эффекта: worker21488/birth134401843354092158, keeper11292/birth134401837247385811,
jobGlobal\WinBridge-Activation-083a302f146d958833dc67ca74558ef0975072ff54825d7f889a9450ae5c3f72.
690 tasks/6296 output rows, authority19, нет unfinished/tasks/resource/update leases.
Desktop17872/background=true остаётся живым; package проверяет, что он вне worker Job.
Наблюдать тот же package, не повторять cold spawn после неизвестного результата.
После cold должен сработать native completed guard reconciliation старого committed
rootabcb, без ручного SQL/восстановления DB. Далее — native test нового handoff fix,
поставка через обычный cold-worker путь и повтор перехода из-под keeper.

## История установленного sharing fix и первого полного цикла

26 ноября/.204: **обычный self-hosted164d→c2a8348 выполняется; Start не повторять.**
Rootabcb8b98-7901-4cac-a801-6e1905a15e5a,
key standard-293fe2a5-9c1b-4a83-b1f4-4d3b55f15f0b,
state `.winbridge/installed-updates/07b9674a-abad-4808-8771-fa69f1e8857e/state.json`.
Исходный worker27424/source164d; actual текущий PID проверять по этой попытке,
не считать его живым после cutover. Target — отдельная fixture branch
`fixture/owned-budget-standard-204`, c2a8348d34db2f0b069e80336ea6ad2cd1fedcbc:
единственная executable-source разница с164d — комментарий в fixture bin,
behavior/runtime code тот же fixed. Не merge эту canary branch в main.
Full archive `startup-budget-204-20261126/owned-standard-canary/winbridge-20261126T130849Z-c2a8348-3b1d5b1a.zip`,
SHAb24498cfd9393f258ea7bfcfddf8b7e956ecb2e082cb1a1fd727d353282976b6,
manifest80d61cef9a435f1bab2d5083e8d055724424daecf46322b28c5fc5e07807383f.
Fresh pre-update backups current DB: Windows staging
`ordinary-owned-baseline-204-20261126`,644 tasks/5932 output rows, authority18,
updater epoch4/no active root. Windows free15,29GB, Debian15GiB.
Root проходит candidate preparation, ошибок пока нет. Наблюдать тот же operator
через resume; при frozen/offline использовать TEST25236/context7032e8c9.
Readonly progress helper `.winbridge/review-204-2026-11-23/inspect-ordinary-owned-progress.ps1`
привязан к этому root. После forward нужны сравнение всех644 baseline rows,
новая task, затем ordinary return к full164d/a1e33b... и cold restart.
Не восстанавливать старую task DB и не продолжать исторические root2eba/99421.

26 ноября/.204: **исправление sharing164d2b89 установлено, worker работает.**
Worker27424/birth134401718529632782, generation2d586a2b-a1e6-41a8-9ce0-5d60dda9f5b5,
source164d2b890f643a86dd4335d69588de11159a6423, build0565692ba5638e64db460019cc38d75dbbf801dd8cd26df895ba8111225afc11,
manifesta1e33b826c48d717db7477f1e91cff602bc50b1dba4a722cb8cb7c55811c3bed,
worker SHAabfc4bbf36e62de18cb945e0616d7bf2868d6a09549afb188474fb5d4291b454.
Actual .204:1143 connected, queue running, maintenanceError=null, вне Job.
Config/installation/context48f843d5 прежние, worker authority18.

**Все643 исходных TaskRecords/5930 output rows сверены целиком.** Обе DB оставлены
текущими; все строки updater DB также совпали с backup, owner epoch4/no active root.
Новая task7442484f-7260-4a08-b4d1-5a4df0ab61d0 succeeded,138 bytes,
SHAf02a5f7cd8d9cb31e5fb83cd30fefac3dbabdde38123da523b92cf0dbf3f0d7a;
полный baseline `.winbridge/review-204-2026-11-23/owned-fixed-production-data-baseline.json`.
Теперь текущих задач644; будущие backup/proof должны учитывать и её.

First delivery через launcherce3a99a5-f577-4a20-b6a9-d6f8dce2d61d exited0,
TEST task7b18efde succeeded. Архив9f8d и consistent current DB backups:
`K:\_proj-26\winbridge\.winbridge\updater\archives\first-owned-budget-delivery-204-20261126T130329037046Z`.
Shared receipt `startup-budget-204-20261126/owned-delivery-completed.json`.
Кандидат: Rust55,65s/Desktop101s; после сборки15,57GB свободно. Это full package,
не updater-dev. До поставки native3 moved-handle/window gates passed, Linux233 и
MSVC Clippy lib/tests прошли. Source equivalence1230 files подтверждена отдельно.

**Следующее:** ordinary self-hosted full цикл из установленного164d, затем
совместимый возврат/cold restart. Для второго source поколения использовать тот же
fixed runtime code (например, отдельную fixture branch с canary identity), а не
9f8d/a89: у них startup-budget file sharing bug. Их установка не проверит нормальный
следующий self-update. Нет нового Start после first delivery; root2eba исторический,
не resume/Start его key. Успешный cold start не считать приёмкой480s activation.
Launcher27368/TEST25236 run15 оставить запущенными для независимого наблюдения.
Temporary direct config TEST сохранить до owned stop15, затем вернуть original
backupc00c690e. Main содержит только product fix/docs, one-off delivery/recovery
sources — в отдельной feat/launcher-reviewed-operations-204; целиком не merge.
[Разбор](../../analysis/activation-sharing-2eba-204-2026-11-26.md).

## История2eba и первой поставки startup budget

26 ноября/.204: **откат2eba через launcher завершён, рабочий9f8d восстановлен.**
Worker27172/birth134401709095977571, generationdf151bc5-a1c7-456a-bb58-1ab5567627ea,
source9f8d10e6/buildb8d1cdae/manifest59e60ad5..., actual connected .204:1143,
queue running/outside Job, config прежний, journal48f843d5/authority17.
**643 TaskRecords и5930 output rows сверены целиком**; worker DB не заменялась.
Updater control возвращён к settled epoch4/двум committed roots; новая история
сохранена в `K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-2eba-204-20261126T124751949521Z`.
Shared proof `startup-budget-204-20261126/rollback-2eba-completed.json`.
Package operationd8700988-ac9d-4d65-98c1-22a8b3d10d03 exited0, taskb26a1951
succeeded; native3 release/backup tests passed. Original b217 package refused
до stop из-за console childconhost; v2 учитывает console host и не повторяет
никакие выполненные file/DB effects. Подготовленный откат выполнен без вопроса.

Ordinary self-hosted9f8d→a89b7280 остановился **до activation admission**:
root2eba67a5-57aa-47bb-86f2-abb06a27d502 verifying_local15,
key standard-c6268c93-7429-4396-83a5-b668a2e7d5cf, ошибка os32 в prepare_activation.
Новая capability проверка открывала artifact::pin с no-delete sharing, тогда как
RuntimeReplacementGuard ещё удерживает DELETE handle на перемещённом worker.
Это настоящий конфликт file sharing, не firewall и не исчерпание480s.
Скриншот пользователя2026-11-26 153900 подтвердил ту же попытку.
Supervisor11568 завершён exact retained handle при rollback; не оживлять его.
Activation records отсутствуют, новый worker этой попытки не запускался.
Operator `.winbridge/installed-updates/d8a69746-ffd9-402f-82f6-d5036a8f3626/state.json`
остаётся историческим, observer остановлен без отмены/replay. **Не resume/Start
старого ключа**; текущий control уже другой, вся попытка в rollback archive.

**Следующее:** native Windows regression чтения capability через original owned
moved handle, затем поставка исправленных worker/updater и новый ordinary цикл.
Не начинать новый Standard из текущего9f8d/a89: они содержат sharing bug.
Исправление в main использует bounded verified read существующего OwnedRuntimeFile,
сохраняет DELETE custody и сопоставляет bytes SHA с manifest до SQL.
Нативный тест теперь удерживает moved DELETE handle, воспроизводит отказ прежнего
artifact::pin и проверяет запрет writer/delete после успешного budget read.
MSVC Clippy lib/tests passed50,59s; Linux233 activation tests passed/0 ignored,
17,21s. Native task10b0c1d5:3 tests passed/0 ignored, включая moved DELETE handle,
legacy fallback и frozen480s writer. Сборка110s, tests0,10/0,26/0,24s.
Рабочий runtime не менялся; Windows free15,86→15,77GB.
Полный source164d с UI: `startup-budget-204-20261126/owned-budget-full-sources/
winbridge-20261126T125454Z-164d2b8-a65ffd9b.zip`, SHAace9774fed80679fc4646dff337d474fdbd3787ecb5cd7944e775c5b5b771c82,
manifesta1e33b826c48d717db7477f1e91cff602bc50b1dba4a722cb8cb7c55811c3bed.
Native-tested partial manifest1e27f7b0...; executable source bytes identical.
Windows candidate build taskb471cc7b-7ebd-471d-8915-45d1663da910 выполняется,
stage production-owned-budget-164d-204-20261126. Пока никаких installation/Start.
Launcher27368/TEST25236 run15 остаются независимым runner на1144. Temporary direct
policy не возвращать до owned stop15; original backupc00c690e сохранён.
[Разбор](../../analysis/activation-sharing-2eba-204-2026-11-26.md).

26 ноября/.204: **исправленные worker и updater9f8d10e6 установлены через launcher.**
First delivery завершена, рабочий worker12276/birth134401692270618613,
generationacad2122-7fe0-4665-879e-579167b647a8, buildb8d1cdae...,
manifest59e60ad5dd41916038628ff47eeb07cf1ac26fe45957d841e446263d4306c86d.
Actual connected .204:1143, queue running, maintenanceError=null, вне Windows Job.
Config/installation/journal incarnation48f843d5 сохранены; worker authority16.
**Все612 TaskRecords и5682 output rows сверены целиком**. Обе текущие базы
сохранены на месте; все строки updater DB также совпали с backup.
Никакой старый worker/updater DB поверх нынешних не восстанавливался.

First delivery не является обычным обновлением: launcher остановил exact idle B48
по retained process handle, проверил оба OS locks, архивировал согласованные DB,
прежние файлы и manifest-owned source, заменил4 роли+installed set+source,
выполнил native verify-runtime/verify-source и cold start один раз.
Архив: `K:\_proj-26\winbridge\.winbridge\updater\archives\first-budget-delivery-204-20261126T121942236273Z`.
Launcher operation7095f4ef-44ac-4223-8670-c13f9ad59d0c exited0;
TEST taskbfcd8e51-4659-42be-9542-b638156911df succeeded.
Windows preservation3 tests, SQLite close/move/reopen и outside-Job guard passed.
Shared proof: `startup-budget-204-20261126/delivery-completed.json`.

**Следующее:** ordinary Standard из исправленного supervisor, затем совместимый
возврат. Fresh capable windows480s, legacy300s, max600s; старые окна не продлеваются.
Native3 budget gates и readonly marker прошли; первый установленный worker marker
также подтверждён. Это ещё не доказательство нового обычного installed цикла.
Full source9f8d package и проверенный candidate остаются в
`startup-budget-204-20261126/full-sources` и Windows staging
`production-budget-9f8d-204-20261126`; prepared report SHA5fcce22f...
Rust build50,96s, Desktop77s, после сборки свободно16,97GB.

Предыдущая попытка main57b99421d13-d0dd-4d99-aac9-b88e89279e33 не завершилась:
240s startup window истекло в10:33:27.520UTC, lifetime failure+453ms.
Её operatorc16328fe остаётся историческим needs-inspection; **не resume/Start
старого ключа**. Подготовленный rollback B48 успешно сохранил611 задач/5680 rows;
более новая updater history в archive rollback-99421-204-20261126-20261126T114316871260Z.
После rollback новая task6d9d0066 прошла и вошла в текущие612; baseline сохранён.

Launcher27368/code81b13e38, TEST run15/worker25236 остаются независимым observer
на1144/context7032e8c9. Temporary generated direct policy сохранить до окончания
owned run15; original backup SHA c00c690e... вернуть после его штатного stop.
User разрешил подготовленные откаты без новых вопросов (AGENTS.md).
Active worktree main; исторические one-off helpers остаются в отдельной
feat/launcher-reviewed-operations-204/frozen Windows staging, не merge целиком.
[Разбор](../../analysis/activation-timeout-99421-204-2026-11-26.md).

25 ноября2026, .204. **Исправленный worker работает в production и подключён.**
Fixed native update в тестовом runtime прошёл с сохранением2MiB output;
первая доставка исправления в legacy production выполнена отдельно, автоматически
после уже сделанного пользователем Explorer запуска. Новых ручных команд не требуется.

## История bootstrap9038 до восстановления 26 ноября

Ordinary Standard226d→b48f16e1 **прошёл**, root2295a578-7f86-4ca5-9645-8d78bf23dcb0.
State `.winbridge/installed-updates/feff859a-4f4b-49db-9f86-bc7dc722bb87/state.json`
завершён succeeded: committed/worker_confirmed, keeper22452, actual1143 connected.
Worker5068, generation71ef4aba-9f69-4dee-a30d-5953ee097d4d,
build e897096640dd2de11d65d9420f6855cacb435f1e50456df9bfda219b07cf1254,
manifest488daa2c1324907c887fc052d4ed2085f620600dde7bbfc2b8e1d27ad427e21b.
Исходный journal48f843d5, installation/config сохранены. Все588 исходных задач,
5532 output rows/4,894,598 bytes сверены; новая задача4ad95faf целиком совпала
с baseline TaskRecord и126 bytes/SHAa9a2e66a... (не только статус).

Первую доставку выполнял независимый TEST runner: старый226d ещё содержит
ошибку staging mutex. На bootstrap читался только updater journal, затем тот же
operator resume. Desktop12700 штатно прошёл Save/Exit. Новых ручных команд не было.
Это **не** приёмка self-hosted запуска исправленного actor.

Self-hosted b48→226d отказал до cutover: root9038f0f0-4134-4e7d-8592-ae0c4e7dccbd
Requested0, state `.winbridge/installed-updates/3c2da7e9-38b4-446f-8f63-53819e63a2c7/state.json`,
key standard-8ff52d48-d384-46a0-bcb2-1ac8507bd871, `Bootstrap execution domain busy`.
Runtime остаётся b48/worker5068. Native abort taskbd3f694d отказал:
`No acknowledged original supervisor; preserve bootstrap/helper custody`.
**Не считать отменённым, не повторять Start/abort и не начинать новый key.**
Независимый observer14 использовался для диагностики; теперь штатно stopped перед перезапуском launcher (см. верх документа). Readonly SQL task4b877d60/ec84ba66
подтвердил **reservation=1, supervisor intent=1, только intent receipt**.
Следующее — проверить actual исходную keeper attempt/процессы и восстановить
эту попытку; Requested0 не доказывает отсутствия process creation.

В ревью найдены дополнительные nonblocking checkpoints в observe_keeper до/после
readonly discovery (оба вне updater SQL). Добавлен тот же bounded2s staging retry
и явные pre-probe/post-probe error labels. SQL callbacks/keeper capture expiry
не менялись. Linux11 focused и198 worker tests прошли/3 ignored; Windows MSVC all-targets
Clippy и fmt прошли.
Это follow-up **ещё не установлен и не проверен в native self-hosted цикле**.
Он сам по себе не доказывает устранение текущего отказа: reservation уже создана.
Management теперь сохраняет redacted bounded bootstrap-failure.json с phase,
startAttempted и существующими admission traces; ошибки admission/publish-spawned/
release-owner получили разные префиксы. Readonly process census taskccb6ecbd
видит только production5068/keeper22452 и TEST2672; процесса нового supervisor
на момент census нет, но это не доказательство отсутствия более раннего запуска.
По одному старому тексту нельзя уверенно
отличить post-COMMIT checkpoint от publish-spawned до записи SQL.

Рефакторинг domain: ветка `fix/immutable-execution-domain-204`, source57b1c8d0.
ExecutionDomain назначается один раз через OnceLock, без read mutex во время
CreateProcess/observations. Original identity/Job/Store checks сохранены.
Linux198 tests/3 ignored, MSVC Clippy, actual bundled Windows12 tests passed,
task5db248fd; сборка53,03s/tests1,62s. В production **ещё не установлен**.
[Ревью и proof](../../analysis/immutable-execution-domain-204-2026-11-25.md).
Следующий шаг — native восстановление исходного9038, затем доставка fixed57b
и повтор обычного update/возврата. Не путать unit gate со сквозной приёмкой.

Перед recovery readonly census task745d77af подтвердил606 terminal tasks,
imports/workflows/applications пусты, все5 worker update leases released/inactive.
**Production Desktop5308 жив** (создан01:53:30UTC). Не останавливать keeper/его
Job до сохранения Desktop: он мог унаследовать этот Job. Обновление9038 ещё
не дошло до Save/Exit. Production worker5068 подключён. TEST2672/run14 позднее штатно остановлен для замены launcher (см. верх документа).

Следующий практический этап: узкий recovery Requested0+supervisor Intent без
Spawned receipt, с архивом через SQLite backup API и сохранением TaskRecord/output.
Нужны native proof завершения исходных процессов/отсутствия candidate child и
освобождения locks; затем атомарно отметить именно неудачу root и retire Intent,
сохранив immutable reservation/receipts. Это не commit и не откат worker DB.
Существующий cold completed-restart guard требует activeUpdateId=null, поэтому
просто перезапустить worker сейчас нельзя. Работающий test launcher умеет только
тестовый слот: не подменять его config на production и не обходить Job restrictions.
Сначала подготовить/проверить recovery package; только затем, если необходим
внешний запуск вне Job, объяснить точную причину и дать один готовый launcher.
Не тратить следующий этап на повторное расследование старого PID/CPU.

Native archive57b в `immutable-domain-source` имеет includesBuiltUi=false,
предназначен только для unit gate. Для installed update нужен новый проверенный
full source archive `--include-built-ui`; cache/native test binary не является
проверенным installed-set candidate.

Code review fix: Busy отличается от poison; bounded2s retry только вне updater SQL,
SQL callbacks сохраняют nonblocking try_lock и проверку исходного Active owner.
Linux198 passed/3 ignored; actual bundled Windows12 passed; MSVC Clippy passed
без bundled (для bundled cross в Debian отсутствует lib.exe).
Ранние неудачные keys323e9a3f/8e665eac штатно aborted до cutover, не повторять.
Prepared-only headless stateeb94ffb7 superseded, Start не отправлялся.

Высокая CPU worker226d74,816% одного ядра воспроизведена; пробник не снимал
Desktop census на границах, поэтому изолированный idle не доказан. Позднее найден
Desktop12700, автоматически запущенный failure presentation. Причина CPU ещё
не установлена; сначала закончить self-hosted приёмку, затем измерять отдельно.

Независимый observer: launcher2948/run14, test worker2672, context7032e8c9,1144.
Generated fixture direct=true временно; после подтверждённого owned stop run14
вернуть exact original SHA c00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0
из `.winbridge/updater/staging/production-standard-runner-204-20261125/original-generated-fixture.json`.
Не использовать старый run13 cleanup. Перед stop дать маленький fixture-success,
чтобы старый launcher не переполнил свой64KiB Info probe; историю не удалять.

Ниже — исходный подтверждённый checkpoint до ordinary Standard; PID4828/2de/run13
**уже исторические**, актуальные процессы и операция указаны выше.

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
[Сценарий, ревью и доказательства](../../validation/production-fixed-migration-204-2026-11-25.md).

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
   запуск локального сервиса19,397s. [Измерения и пределы](../../validation/activation-normal-ipc-204-2026-11-25.md).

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

[Исторические checkpoints](../../handoff-history-204-2026-11-25.md).


## Прежний roadmap

# Roadmap WinBridge

29 ноября/.204: offline retirement root95 выполнен на Windows без восстановления
старой task DB;1083 tasks/output сохранены. TEST79→5a завершён, guard реально
исполнен, все4 records/output сохранены, новая fixture succeeded0. Production
Standard Save/Exit остановился до cutover на broker Reserve; root35 отменён,
supervisor stopped/lease released и вся исходная история verified. Далее исправить/проверить Save reservation;
production controller остаётся прежним. [Gate](../../validation/updater-store-timing-204-2026-11-29.md).

29 ноября/.204: узкий offline retire незапущенного Requested/rev0 подготовлен
для root95 без отката runtime/task DB;6 unit+2 CLI/40 runner tests и Clippy
Linux/MSVC passed. Native/application pending. [Решение](../../validation/updater-unstarted-recovery-204-2026-11-29.md).

29 ноября/.204: при production rollout обнаружен Store contention ДО cutover.
Сохранность всех1068 tasks/10617 output rows подтверждена. Guard fix прошёл
12 Linux/13 Windows tests и MSVC Clippy; полный workflow/recovery root95 ещё
впереди. [Ревью и scope](../../validation/updater-bootstrap-store-204-2026-11-29.md).

29 ноября/.204: typed updater MCP Inspect/Start/Observe проверен настоящим
headless TEST обновлением, сохранением task/events/output, новой командой и
exact/changed duplicate. Full Linux1467 и Windows884 плюс late-close12 passed.
Далее production rollout этого API; Main33/fault matrix этим не закрыты.
[Gate](../../validation/updater-agent-entry-204-2026-11-28.md).

2026-11-28/.204: исправлены PID-bound launcher client и ложный terminal status
после временного timeout.13 tests/actual discovery+service requests passed,
новый control4396 установлен без ручных команд. TEST run22 stopped; production
прежний/connected. [Ревью и backups](../../validation/launcher-control-discovery-204-2026-11-28.md).

2026-11-28/.204: штатный Windows updater-dev --parallel-tests прошёл792 tests/
44 ignored за13:52 всей task. Verifier/cleanup/default-Cargo smoke passed.
В main добавлена рабочая опция, лабораторный meter остаётся в perf ветке.
Full/Main33 и установленный runtime не меняются. [Ревью](../../validation/prebuilt-test-pair-204-2026-11-28.md).

2026-11-28/.204: повтор paired→serial подтвердил31.47% экономии тех же групп,
все результаты совпали. Опциональная интеграция из perf ветки/source10990e72
проверяется настоящим updater-dev task7fdd4f71. До terminal/verified report
успех интеграции и merge не заявлять. Details — верх docs/handoff.md.

2026-11-28/.204: первый Windows serial/prebuilt-paired опыт дал30.38%
для двух тестовых групп (611.657→425.813s), все679 passed/44 ignored неизменны.
Эксперимент/ревью5 local tests сохранены отдельно. Следующее — reversed-order
повтор, затем opt-in интеграция в runner при подтверждении выигрыша. Default/full/
Main33 не менялись. [Доказательства](../../validation/prebuilt-test-pair-204-2026-11-28.md).

2026-11-28/.204: ordinary production root53 завершён на source62c27d27.
Все1021 прежние задачи и16005715bytes вывода сохранены, новая fixture succeeded0.
CompleteReadonly20s подтверждён actual11873ms; fresh finalization3943ms/10s.
Независимый launcher channel восстановлен автоматически, исправлена потеря клиента
при ошибке публикации HGFS. Desktop --background/sound false. Следующее — измеренный
speed experiment на отдельной ветке. [Отчёт](../../validation/production-resident-update-204-2026-11-28.md).

2026-11-28/.204: production bridge доставлен,981 прежних tasks сохранены.
Последующий ordinary root a1088011 отказал на resident readonly timeout; new5f
connected, но validation mode/awaiting_controller16, рабочий успех НЕ подтверждён.
Следующее — native checkpoint diagnostic через launcher, восстановление текущих
данных и проверка bounded readonly budget отдельно от IPC/freshness. Windows
perf прогон отложен; существующая telemetry уже разобрана без новых прогонов.

2026-11-28/.204: post-repair ordinary TEST прошёл (1022.709s), вся прежняя
история6 tasks сохранена, новая задача успешна. Final main5f full candidate готов;
production repair a34c863f выполняется через launcher после штатного Save/Exit
Desktop. Production outcome ещё не подтверждён; далее ordinary рабочий update
и измеренный speed experiment. Детали/тот же operation — docs/handoff.md.

2026-11-28/.204: offline whole-set repair принят в main после actual TEST
apply/restore/apply/cold restart и7 native regressions. Все прежние task/output
и65 таблиц/496 строк updater journal сохранены. First package имел CRLF bookkeep
error; отдельный finish0 исправил только pins, без повторных runtime actions.
Обычный post-repair root67e1cd07 выполняется, начальный Ready20s прошёл.
Далее ordinary outcome → подготовленная рабочая поставка с drain/rollback;
production остаётся de57. Успех полного updater/Main33 ещё не заявлен.

2026-11-28/.204: initial supervisor startup20s/Ready observation22s принят в main
после Linux13/Clippy Linux+MSVC и native updater-dev19 stages (983.121s).
Explicit bootstrap deadlines/freshness/handoff не менялись. Full candidate
собирается; отдельный offline whole-set repair сохраняет оба журнала и ещё
требует actual TEST apply/restore/restart gate. Production остаётся de57.

2026-11-28/.20409:49UTC: production Standard59 отказал ДО cutover на initial
supervisor Ready; checkpoint ownership10.005s/45ms remaining. Все942 прежние
task rows/9287 output rows/14065585bytes неизменны, production de57 прежний.
Следующее — bounded cold startup20s (отдельная ветка), native проверка и
доставка через проверенный путь; keeper/bootstrap freshness не увеличивать.

2026-11-28/.204: source59 прошёл cold GUI переход, два Active GUI перехода
59→canary→59 и cold restart той же установки с сохранением всей task/output history.
Исходный resident отказ не воспроизведён; новые probes4.715s/6.144s в прежнем10s.
Далее штатная рабочая поставка59 с recovery и полным сравнением production history,
затем измеренный эксперимент ускорения тестов. Production пока de57.

2026-11-27/.204: actual GUI chain0f→236 остановилась после Save/Exit и запуска
нового worker: readonly resident connection не подтверждён, root awaiting_controller,
coordinator indeterminate. Все7 задач/21 chunks/580 bytes подтверждены неизменными
через consistent readonly SQL; production прежний. Исправляется потеря actual
resident.reason в ошибке coordinator, добавлены checkpoint/IPC timings.
Следующее — native repro с диагностикой и исправление причины, затем оба GUI
перехода/cold recovery и рабочая поставка. Предыдущие component gates остаются
valid; они не подтверждают успех этой цепочки.

2026-11-27/.204: native display polling принят после полного Windows874,
paired CPU и настоящего GUI Save/Exit/restore. Desktop hidden27.91→16.76%,
visible21.02→20.53%; worker от UI в hidden1.56→0.21%. Скрытый display poll1→1.
Stale actions при native show исправлены, whole real-Unix browser suite passed.
GUI reader согласован с protocol120s, native42 files twice verified без replay.
Далее actual GUI keeper chain0f→236→0f и рабочая поставка; residualCPU отложен.
[Ревью и ограничения](../../validation/native-display-polling-204-2026-11-27.md).

2026-11-27/.204: Active idle CPU fix принят в main. Native16, Linux/MSVC Clippy,
Windows full874 passed results и keeper→Active через launcher прошли.
CPU12–13%→2.2–2.3% одного ядра; тот же journal, anchor/new fixture подтверждены.
TEST12520/keeper7756 retained by11748/run19/root81c9; production de57 прежний.
Далее native Desktop visibility/CPU/GUI, затем итоговая рабочая поставка.
Остаточные~2% отложены ради завершения продукта.
[Ревью и доказательства](../../validation/active-worker-state-pins-204-2026-11-27.md).

2026-11-27/.204: первый CPU fix установлен без обновления worker: controller
использует один свежий Info на readiness publication вместо N+1.
External idle30–36%→4.2–4.7%, Linux18/Clippy/native commands passed.
Далее Active-origin CPU; native display polling остаётся отдельным экспериментом
до Windows full/CPU/GUI. [Проверка](../../validation/native-visibility-and-controller-idle-204-2026-11-27.md).

2026-11-27/.204: завершена ограниченная ротация updater archives1/3/3 с verified
recovery kit и consistent SQLite snapshots.12.377GiB→234.2MiB, повторное
обслуживание не дублирует recovery,840 tasks/7648 output rows неизменны.
Правило последующего обслуживания закреплено в AGENTS;
[проверка](../../validation/updater-archive-retention-204-2026-11-27.md).

2026-11-26/.204: full baseline05c и candidate5f passed, но native CPU pair не
подтвердил пользу document.hidden display polling: hidden29→34%, visible19→20%
одного ядра Desktop. Perf ветка остаётся экспериментом, production не менялся.
Исправлен измеритель Job (штатный conhost, partial evidence), Windows passed,
все owned Jobs empty. Далее — сопоставление native/renderer visibility;
[результаты и ограничения](../../validation/hidden-desktop-polling-204-2026-11-26.md).

2026-11-26/.204: sealed keeper return в production и full GUI chain на точных
main15 binaries подтверждены. Два обычных обновления с непустыми формами,
keeper tracking и финальным stop прошли; последующий cold run18 также прошёл.
Production8300/keeper18572 остаются рабочими, TEST остановлен, launcher19772 готов.
Следующее — CPU: без TEST/компилятора worker90–94% ядра, renderer37–38%, keeper0%.
[Результаты, время и ограничения](../../validation/updater-gui-chain-204-2026-11-26.md).

2026-11-26/.204: ordinaryfc→827 с автоматическим Save/Exit после restart прошёл;
все720 tasks/6524 rows сохранены, activation296/480s. Return отказал до root из-за
2s Store budget, штатно aborted/keeper slot unused. Outside-SQL budget15s и
checkpoint diagnostics готовы, Linux11/MSVC Clippy passed; native Windows и
sealed keeper return ещё нужны. Далее использовать независимый TEST runner.

2026-11-26/.204: fixedfc доставлен через launcher; все719 tasks/6522 rows и обе
текущие DB сохранены. Worker cold restart с тем же background GUI прошёл,
source/runtime согласованы; sound off. Далее ordinary Save/Exit этого GUI после
restart, затем keeper переход обратно. Эти acceptance gates ещё не пройдены.

2026-11-26/.204: root185 проверил candidate, но живой Desktop отказал Save/Exit
после cold restart worker из-за устаревшей привязки. Штатная отмена завершена;
worker connected/running, все690 tasks/6296 rows сохранены, lease освобождена.
Fix в `fix/desktop-worker-restart-binding-204`/fc962759: native Windows Clippy passed,
реальные restart→Save/Exit и последующий paired keeper transition ещё нужны.

2026-11-26/.204: обычный self-hosted164d→canaryc2 прошёл, startup480s/release234s,
644 tasks/5932 output rows сохранены. Return отказал на Store mutex перед Handoff;
новый supervisor сам stopped/failed_before_cutover, старый runtime сохранён.
Точечный outside-SQL staging wait исправлен, Linux3/MSVC Clippy passed;
Windows gate, cold restart и повтор keeper transition ещё нужны.
[Разбор](../../analysis/bootstrap-handoff-store-385-204-2026-11-26.md).

2026-11-26/.204: sharing fix164d установлен через launcher; все643 tasks/5930
output rows и обе DB сохранены. Новый worker actual connected/running, новая
task7442484f succeeded. Linux233/MSVC Clippy/native Windows3 gates passed.
Следующее — ordinary self-hosted цикл между fixed generations, возврат/cold restart;
этот full сценарий ещё не подтверждён. [Разбор](../../analysis/activation-sharing-2eba-204-2026-11-26.md).

2026-11-26/.204: first delivery9f8d прошла, ordinary2eba выявил sharing violation
до activation. Rollback launcher восстановил9f8d и сохранил643 tasks/5930 rows.
Capability read переводится на original moved DELETE handle, без ослабления
file sharing; native regression и повтор ordinary ещё нужны.
[Разбор](../../analysis/activation-sharing-2eba-204-2026-11-26.md).

2026-11-26/.204: ordinary main57b99421 дошёл до actual controller session,
но не до resident lifetime:240s window истекло (failure+453ms). Выполнен
подготовленный offline rollback B48 через launcher,611 tasks/5680 output rows
сохранены; recent updater history архивирована, current worker healthy.
Новые capable startup windows480s, legacy300s; Windows3 native gates/readonly
query passed. Исправленные worker/updater9f8d установлены через launcher;
612 tasks/5682 output rows и обе текущие DB сохранены, actual connected.
Повторный ordinary installed сценарий ещё нужен. [Разбор](../../analysis/activation-timeout-99421-204-2026-11-26.md).

2026-11-26/.204: actual launcher packages приняты; recovery9038 завершён с611
TaskRecords/5680 output rows без изменений. Cold b48/21444 connected, queue running,
rootFailed1/supervisorStopped1/epoch11. Helper EOF hang исправлен без replay:
Windows4 gates passed. Далее ordinary b48→main57b и совместимый возврат.
[Доказательства](../../validation/launcher-service-packages-204-2026-11-26.md).

2026-11-26/.204: launcher получил reviewed service packages вне TEST Job:
Linux10/Windows15 tests и MSVC Clippy passed. Run14 штатно stopped; новый EXE
доставлен рядом со старым. Один ручной restart launcher, actual package probe и
production recovery9038 ещё ожидаются; не считать эту функцию сквозным recovery
proof. [Приёмка](../../validation/launcher-service-packages-204-2026-11-26.md).

2026-11-25/.204: domain mutex заменён неизменяемым OnceLock owner (57b1c8d0):
Linux198/3 ignored, MSVC Clippy и actual Windows12 tests passed. Это устраняет
конкуренцию при чтении domain во время process creation без ослабления Job checks.
Production остаётся b48, bootstrap9038 не восстановлен; новый код не установлен.
[Ревью](../../analysis/immutable-execution-domain-204-2026-11-25.md).

2026-11-25/.204: contention fix b48 установлен обычным Standard через независимый
runner; committed/worker_confirmed/keeper, все588 исходных tasks и новый4ad output
сохранены. Self-hosted b48→226d затем отказал до cutover на keeper-checkpoint contention;
root9038 Requested0, native abort отказал без supervisor. Follow-up добавляет
bounded retry до/после readonly keeper discovery; восстановление исходной попытки
и native приёмка ещё нужны. Не повторять Start и не объявлять rollback успешным.
[Состояние](../../handoff.md).

2026-11-25/.204: ordinary production2de→main code226d прошёл;
все588 tasks/5532 output rows/4,894,598 bytes сохранены. Следующий self-hosted
возврат отказал **до root/helper/runtime changes** на transient domain mutex;
исходный key штатно aborted. Исправление staging contention в отдельной ветке,
Linux198 worker tests passed/3 ignored; actual Windows и self-hosted proof pending.
[Состояние и времена](../../validation/production-standard-204-2026-11-25.md).

2026-11-25/.204: fixed Standard D1024→2de прошёл с2MiB сохранённого output,
committed/worker_confirmed/keeper и новой успешной задачей. Затем исправление
доставлено в legacy production:2de, actual1143 connected, PID4828 вне Job,
обе исходные базы/config/installation сохранены. Тестовые цепочки штатно stopped,
launcher ready, временная direct policy возвращена. Connect-budget/idle follow-up
прошёл Windows5 tests/MSVC Clippy. Это не новая Main33/GUI приёмка.
Далее — ordinary production Standard fixed2de→main, возврат и cold restart;
разовую legacy доставку повторять не нужно.
[Точное состояние](../../handoff.md#рабочая-установка),
[рабочая миграция](../../validation/production-fixed-migration-204-2026-11-25.md).

2026-11-25/.204: Debian оператор prepare/Start/observe/resume прошёл реальное
обновление отдельного runtime и восстановление наблюдения после SIGTERM;
native engine не менялся. Следующее — self-hosted прогон при установке рабочего
runtime с cold restart fix. Fixture direct-command policy остаётся запрещающей.
[Результат и пределы](../../validation/installed-update-operator-204-2026-11-25.md).

2026-11-25/.204: Windows helper failure→abort→GUI update→возврат прежнего snapshot
прошли с сохранением новых задач и форм. Cold restart упрощён до matching journals,
held store locks и пустого activation Job, проверен отдельно. Следующий практический
шаг — переиспользуемый Debian оператор Start/observe/resume. Общий recovery framework
и отдельный rollback engine отложены. [Доказательства](../../validation/helper-build-recovery-204-2026-11-25.md).

**Два последовательных ordinary update одной тестовой установки без cold restart
прошли на .204:**4da→ce→3c, тот же launcher run5, затем подтверждён stop всей цепочки.
[Подтверждения, ревью и времена](../../validation/successive-installed-updates-204-2026-11-24.md).
Следующие этапы: production recovery с сохранением config/history, общий production
operator, затем оптимизация по измерениям. Эти этапы ещё не завершены.

24 ноября: **полный installed GUI update на .204 прошёл** (50440aba→9475fc0b),
включая всё состояние формы, историю, tray/quit и остановку successor через
тот же launcher. [Квитанции и измерения](../../validation/installed-gui-update-204-2026-11-24.md).
Рабочий runtime не менялся. Settings rejection/abort и сквозной protocol2
recover также прошли: [отказ](../../validation/installed-update-refusal-204-2026-11-24.md),
[восстановление и времена](../../validation/test-launcher-recovery-204-2026-11-24.md).
Актуальный main/ce прошёл full Linux/Windows и обычный installed GUI cycle:
[приёмка](../../validation/installed-main-ce59138-204-2026-11-24.md).
**Рабочий переход523→ce на .204 прошёл**: committed/worker_confirmed/keeper,
конфиг и история сохранены, новая задача успешна.
[Подтверждения и времена](../../validation/production-update-204-2026-11-24.md).
Следующие улучшения — скорость замены и более общий production recovery;
неизвестные исходы не перезапускать автоматически.

Текущая установка, принятые Windows-задачи и точки продолжения описаны
в [handoff](../../handoff.md). Квитанции прошлых прогонов и исходные критерии
этапов сохранены в [истории roadmap](../../history/updater/roadmap-through-2026-11-21.md).

## Текущий приоритет — самообновление

23 ноября: первая версия test launcher готова и проверена на .204.
Один ручной запуск, затем cold cycle, Standard→stop successor/keeper и ещё
один cold cycle обновлённой версии выполнены из Debian. Слот свободен;
работающий launcher оставлен для следующих updater проверок.
[Квитанции и ревью](../../validation/test-launcher-204-2026-11-23.md).

Рабочий sealed Standard-переход827→de57 сохранил все763 исходных TaskRecords
и6859 output rows и выполнил новую задачу. Изолированный full GUI chain
на точных production binaries проверил Save/Exit, весь state непустых форм,
keeper→новый supervisor и холодное открытие после финального stop.
[Текущее состояние](../../handoff.md) и [детали](../../validation/updater-gui-chain-204-2026-11-26.md).

Порядок работы в режиме без ручных команд на Windows:

1. Save/Exit, восстановление форм и остановка TEST подтверждены на de57
   двумя последовательными full GUI-переходами и cold run18. Повторять этот gate
   после изменений соответствующих путей, не после каждой правки документации.
2. Измерить CPU Active worker и Desktop по отдельности. Проверить эффект
   изменений при пустой очереди, открытом окне и в tray.
   [Замеры и изменения](../../analysis/updater-idle-cadence-203-2026-11-18.md).
3. Выбрать самые долгие нативные тесты по фактическому времени.
   Сокращать повторную подготовку при сохранении проверок владения,
   восстановления и совместимости. [Профили](../../guides/updater-development.md).
4. Следить за местом перед сборками. Убирать воспроизводимые кэши завершённых
   прогонов после проверки, что их больше не используют.
   [Хранение и отчёты](../../validation/validation-storage.md).

Полный сценарий замены runtime проверяется отдельно от full и GUI-гейта.
Основания, этапы U0–U4 и предыдущие проверки находятся в
[плане самообновления](../../plans/worker-self-update/README.md).
Команды оператора собраны в [руководстве](../../guides/installed-updates.md).

## Завершено — первая версия launcher тестового worker

Один раз запустить launcher в сеансе Windows, затем из Debian запускать и
останавливать тестовый worker на 1144 между прогонами апдейтера. Первая версия
обеспечивает холодный старт в одном `runtime-test` и подтверждает завершение
перед повторным запуском. [План и проверка готовности](../../plans/worker-self-update/test-launcher.md).

Проверено явное восстановление неудавшегося тестового обновления:
launcher `recover` → архив всего закрытого runtime → существующий initializer
→ следующий start. Это отказ от тестовой попытки с сохранением журналов,
а не возобновление транзакции. Native unit tests и сквозная Windows приёмка
protocol2 прошли, включая missing successor/empty Job после startup deadline.
Run8 архивирован; новый launcher запущен и провёл два цикла без нового ручного запуска. [Контракт](../../plans/worker-self-update/test-launcher.md#восстановление-незавершённого-теста-проверено-24-ноября).

## Остальные направления

- Этапы 0–7 завершены. Проверки по каждому этапу доступны в
  [архиве этапов](../../done/stage0-7/README.md), а возможности повседневной работы
  описаны в [руководстве пользователя](../../user-friendly-guide-v1/README.md).
- Долгосрочный переход A0–A9 отложен до возврата к архитектурному плану.
  В нём сохранены последовательность внедрения и результаты этапов.
  [План Actor Model и FSM](../../plans/architecture-transition/README.md).
- Устройство системы, границы компонентов и контракты остаются в
  [архитектуре](../../architecture.md).
