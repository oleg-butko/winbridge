# История handoff .204 до 25 ноября 2026

Исторические checkpoints; [текущая точка продолжения](handoff.md).
Старые PID и инструкции запуска ниже не описывают текущий runtime.

# WinBridge: текущая точка продолжения

**25 ноября, run7 завершён: rollback c21→d5 прошёл, вся test цепочка stopped.**
Task7417a957-4b55-423f-a809-7c3b68406f82/exit0, root82d85363-0c27-477d-9e14-700a3e7fb418,
key standard-87a7b0e8-df3b-499c-b9ee-30356e2c82a4. Cycle940,189s +stop8,355s.
eb4448b5 (создана после GUI update) сохранена; новая f5841c7a прошла после rollback.
Launcher6084/run7 phase stopped/trackedUpdates=[]; повторно stop/reset не вызывать.
[Результаты и замеры](validation/helper-build-recovery-204-2026-11-25.md).
Новая маленькая правка cold restart убирает только два lookup исторических PID
из completed_restart: authoritative worker/updater locks и пустой activation Job
уже исключают прежних владельцев. Общие process APIs не меняются. Windows Clippy
--lib --tests прошёл; далее native helper: отрицательные busy worker/updater locks,
положительная сверка committed guard82..., cold start/run8 и окончательный stop.
Не включать experiment/restart-protected-pid-204: native snapshot там отложен.
Production18720/sourcece и launcher6084 оставить; новых GUI окон не будет.


**25 ноября: GUI valid retry прошёл; сейчас идёт rollback run7.**
Rootce8a64be-abbe-4534-9df2-e041354573d1 committed/worker_confirmed,
key standard-12ef8707-23f5-47b4-92ee-592c95018419. Candidate c21fcf42 activated.
Cycle passed/running-successor-tracked; ordinary update1016,294s, seed3,801s,
restore3,077s, track4,880s. Original GUI16148 и restored4940 exited0;
реальные формы/весь Desktop state сохранены, minimized/soundoff/tray passed.
After-update task eb4448b5-661d-42bf-a6a7-949e4cdbed85 succeeded.
Новый worker20448/birth134400781090559571, generationba8390c2-776b-4012-8df0-db20e47f2f82;
context test incarnation1d8424f8-1705-4be2-84a7-80529fa67bb0 прежний.
**Наблюдать** `run-task-ce.py observe helper-persistent-rollback-run7-20261125`.
Это обычный headless c21→d5 через тот же updater, без новой rollback подсистемы.
Anchor eb4448b5 создан ПОСЛЕ GUI update: проверяем сохранение новых данных при возврате.
Успешное admission rollback в новом worker одновременно проверяет durable helper
abort после замены процесса; дополнительный compile_error повтор НЕ запускать.
Rollback cycle по умолчанию завершится owned stop всей test цепочки launcher6084/run7.
До подтверждения final stop не переиспользовать runtime-test-204.
Production18720/sourcece и launcher6084 оставить; Desktop тестовые окна уже закрылись.


**25 ноября, run7: headless activation и helper recovery прошли.**
Activation task da1dc3ca exit0:4da→d5c058ef, update94c428cd-4710-4ede-af52-1597c7b79f23,
launcher6084/run7, keeper20192/birth134400762962994297,
worker16048/birth134400769187182416/generationd2ddeae3-9cef-483e-a7b9-b647e0e5be56.
Context test:incarnation1d8424f8-1705-4be2-84a7-80529fa67bb0; config SHA79737a8a...
Cycle748,791s + track2,578s, history preserved, new task99b044b5 exit0;
no Desktop, no forms claim. Source/package d5 and original clean candidate unchanged.
Helper failure task ed901567 exit0: keystandard-b94b1cee-67e4-463e-b3f8-81f7a6763a31,
compiler exit101,77,293s; total preparation101,769s; root exited/Job empty/readers joined.
Explicit abort archived exact helper-start file intact; config/history/output intact,
same worker/generation; new fixture52b22063 exit0. Driver recovery-v4 uses unique
fixture key per management attempt, avoiding false reuse after process replacement.
Reports shared `WinBridge/helper-recovery-204-20261125/{activation-run7-retry,failure-run7}`.
**Сейчас наблюдать** `run-task-ce.py observe helper-persistent-valid-retry-run7-20261125`.
Это ordinary GUI update d5→c21 с новым120s deadline, same launcher/run7, KeepRunning.
Не повторять Start/reset. Тестовый Desktop свёрнут, sound off; дать Save/Exit завершиться.
GUI update принят: task/node context сохранены в его run directory,
key standard-12ef8707-23f5-47b4-92ee-592c95018419, rootce8a64be-abbe-4534-9df2-e041354573d1.
Оригинальный GUI16148 прошёл Save/Exit: admission→exit31,579s; write68ms,
authorize4,807s + before4,594s + after5,017s, freeze0ms. Rust85,124s/Desktop146,258s.
Теперь **после GUI успеха выполнять только** `run-helper-persistent-rollback-run7.ps1`:
обычное headless обновление c21→d5, anchor=новая задача после GUI update,
финальный owned stop. Этот новый запрос после смены процесса одновременно
проверяет отсутствие блокировки от старого helper failure; повторная намеренная
ошибка избыточна. `run-helper-persistent-after-replacement-run7.ps1` НЕ submit.
Это rollback к прежнему source snapshot при совместимых форматах данных,
через существующий updater; отдельный rollback engine не добавлен.
Рабочий production18720/sourcece/generationdad5... и launcher6084 не менять.


**25 ноября: активен test run7, рабочая установка восстановлена.**
Старый остановленный test runtime сохранён целиком в
`.winbridge/updater/archives/runtime-test-204-before-helper-persistent-run7`;
fresh4da bootstrap из прежнего verified candidate прошёл task e99d5422.
Launcher6084/run7 запустил baseline worker8944 (birth134400761776288502),
actual connection1144, fixture f867508e-4f6a-463b-8a81-d06ad052fc6e/exit0.
Первая попытка task75e71d39 остановилась ДО Start: новый тест ошибочно требовал
explicit notifyDesktopInTray=false; по Rust contract отсутствие поля = false.
Исходный key standard-eb6b127a-a108-4091-9e34-34cf8f386a3e сначала проверить
через update-status; только operation=null/error=null допускает новый запрос.
Runner исправлен с учётом default; Full cycle получил явный -Headless, который
не запускает GUI и честно не заявляет проверку форм. Driver-v3 передан отдельно
от verified candidate source, Windows AST проверяется до вызова.
**Сейчас наблюдать** `run-task-ce.py observe helper-persistent-activation-run7-retry-20261125`.
Не повторять cold start или reset слота. Task da1dc3ca-73a2-47e5-a4ab-1c9ee2972195,
accepted key standard-cddaea49-216d-4e3e-9573-482a2c3ed8a5, update
94c428cd-4710-4ede-af52-1597c7b79f23. Target d5c058ef (paired120s+durable
helper abort+Save timings); root requested/starting_supervisor, observing same attempt.
После успеха: helper failure→abort (Attempts1), обычный GUI update d5→c21,
затем короткий повтор helper failure в заменённом процессе и final owned stop.
Это минимальная проверка сохранения истории и durable retirement helper barrier;
общий native process observer и cold/lost-owner recovery framework отложены.


**25 ноября, приоритет пользователя — простой запуск, сохранение данных и откат.**
После reboot production worker не стартует из-за guard committed update
`d6e48074-f995-422a-9ef0-b86e42d47de6`. PID9052 отсутствует; бывший keeper PID2624
теперь svchost, WMI CreationDate2026-11-25T09:23:46.675057Z против original birth
134400287150920178. Guard SHA5018fe203bdce0e1b2a694de924be43783f86bfd8d74db0ff1528174a587cb6b.
Первый helper8b932138 прошёл3 native tests/build, но отказал на keeper2624:
Windows запрещает и SYNCHRONIZE, и limited query. Runtime/config/DB не изменены.
Native system-process snapshot variant0da9b689 сохранён отдельно в
`experiment/restart-protected-pid-204`; **не сливать автоматически**: пользователь
попросил остановить усложнение. Сначала разовое восстановление установки.
Подготовлен shared `WinBridge/restore-worker-204.ps1`: offline копии двух SQLite
stores с WAL/SHM при закрытых owner locks; штатный verifier проверяет runtime,
обе базы и Job, а конкретный reused keeper подтверждается CreationDate через WMI.
Только этот известный отказ разрешает перенос неизменённого guard в локальный
`.winbridge/updater/archives/restart-204-20261125`; затем запуск прежнего EXE
и проверка подключения. Не сбрасывать базы/lease, не заменять рабочие EXE.
**Восстановление прошло.** Shared `WinBridge/restore-worker-204-result.json`:
phase connected, passed=true. Readonly `WinBridge/restored-production-204-inspection.json`
подтвердил прежние worker SHA1bc8a534... и config SHAdf72ab306..., set7f833ac7,
sourcece59138b, journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94.
Worker сейчасPID18720, generationdad5be23-5046-4e98-85f2-59751eb30926,
actual connection `.204:1143`, idle0, maintenance/recovery errors отсутствуют.
Задачи7fd3f765 и2638ece8 доступны succeeded/exit0; bases не сбрасывались.
Архив содержит6 SQLite files (DB+WAL+SHM обеих баз, суммарно≈10,7MiB)
и исходный guard с прежним SHA. При восстановлении SQLite нужен полный комплект,
не смешивать его WAL с текущей базой. SQL/конфиг/EXE вручную не менялись.
Текущий worker и launcher6084 оставить запущенными. Прежние PID ниже не актуальны.
Вернуться к минимальному сквозному recovery→valid update; не расширять работу
на общий native process observer или универсальный recovery framework.


**Актуально после ревью recovery (вечер24 ноября): ветка НЕ готова к слиянию.**
Valid retry task3c599f8f завершилась failed: update7fabc32d-002a-4e31-a3f5-3e507774e85b,
key standard-aef736c8-53c1-49a8-b750-fe2b4f4aa726, Save deadline60s истёк до ACK.
Исходный failed report сохранён. Диагностика task8670ead9-5fd3-43c0-b4f7-9457dc5f5f6e:
24,092s от admission до save_issued, ещё12,115s от received до authorization,
осталось23,683s. Внутреннее время save старым Desktop не логировалось;
точная блокирующая стадия не доказана. Original GUI18948 после parent test Job exited.
**Штатный abort того же ключа прошёл** taskf7bd79f2-bec5-46df-8562-230677ec6450:
root failed_before_cutover/revision12, worker lease released, runtime не заменён.
**Run6 stopped** task2638ece8-8ba8-458f-b948-90fc69ffd3c9: launcher16676 подтвердил
выход worker22260/keeper17296/Job; trackedUpdates=[], старые PID не использовать.
Orchestrator PID26461 завершился с ошибкой; не запускать его повторно.
Рабочие9052/2624/sourcece и launcher16676 оставить запущенными.

При ревью найдена критичная ошибка предыдущего варианта: разрешение новых key
после helper abort жило только в памяти, а замена процесса снова блокировала бы
следующие обновления. Новая правка удерживает OwnedRuntimeFile helper-start.json
с момента создания; только после verified abort переносит тот же файл в
helper-start.aborted.json. Request/error/abort history сохраняются; старый key
не replay. In-memory bypass из require_resolved_history удалён. Это durable
retirement барьера, без восстановления PID grants, SQL edits или schema bump.
Native приёмка именно этого изменения ещё предстоит; прежние12+два failures
проверили старую live-only версию и НЕ доказывают новую устойчивую архивацию.

Новые Save/Exit получают120s; старые30/60s intents остаются исходными, не renew.
Добавлены native.updater.save.checkpoint/work_finished для authority-before,
freeze-started/queue-frozen, state-file-write, authority-after, state-verified.
Пока это разработка, working runtime прежний. Windows worker Clippy прошёл;
Linux14 desktop_exit tests и JS desktop-preparation/scaffold прошли (исправлена
старая относительная ссылка quiet-desktop). Debian Desktop cross-check требует
отсутствующий llvm-rc; инструмент/системные настройки не менять, проверить новый
Desktop на настоящей Windows.

**Продолжение:** сохранить исходный run6 целиком в test archive после повторной
проверки lease/locks/no processes, fresh4da bootstrap из прежнего verified candidate
(immutable installed-recovery-4da source + recovery-baseline-built-4da report).
Затем headless ordinary4da→новый код для установки парного120s worker/Desktop;
2 compiler failures→abort с проверкой intact archived markers; обычный GUI update
на следующую чистую ревизию с тем же Rust fix; ещё1 helper failure после замены
процесса, чтобы доказать, что история не блокирует обновления; final owned stop.
Нужен Attempts parameter в helper recovery runner для последней короткой проверки.
Не заменять исходные failed reports успешными. Всё это только test runtime204;
production cold/lost-owner recovery остаётся отдельным незавершённым объёмом.

Ниже — история этой разработки; текущий checkpoint выше.

**Следующий этап в разработке:** `feat/updater-helper-recovery-204` закрывает
helper-only failure до updater root/keeper launch. Оригинальный build invocation
возвращает memory-only no-live-compiler observation: no process created либо
confirmed root exit/Job empty/joined readers. Unknown spawn и panic не разрешают
cleanup. Явный update-abort через retained original worker/session/config pins
завершает такую попытку без изменения runtime/config/task journal. Новый key
может пройти только после законченного resident abort; один saved abort-result
не разблокирует историю после restart. Cold/lost-owner recovery этим не реализован.
**Текущий actual checkpoint:** activation run6 3c→bb прошла; worker22260/
birth134400461495217351, keeper17296/birth134400454658151720, connected1144.
Update7f7abb2a-fa0c-4ab7-8a34-d2ffe39e15a1 закреплён launcher16676/run6.
Нативные12 tests source7907 прошли taske6fca143-4b95-47e4-ac76-4ffc3db87787,
54,773s включая сборку. **Два compiler failure→abort прошли** task3dd7ce76-8102-4335-b939-ed680f170ee3:
keys standard-ae773b36-3b26-4aab-9299-a6fab3b6e8c7 и standard-58ed731c-314d-49e7-bb49-f250354619d6,
оба exit101 намеренного compile_error, original compiler/Job/readers cleanup подтверждены.
Worker22260 и generation76394c04-4928-46b0-9d62-6762d6794e38 сохранены,
config/history/output совпали; новые fixturesc1ea9c40 и4a0a2569 прошли.
Report `WinBridge/helper-recovery-204-20261124/failures-run6/helper-recovery-result.json`.
**Теперь активна valid retry bb→7907**, task3c599f8f-91bd-4c7f-bd95-efcbb3765d8c.
Наблюдать `run-task-ce.py observe helper-recovery-valid-retry-run6-204-1`;
повторно не submit. Local orchestrator `.winbridge/review-204-2026-11-23/continue-helper-recovery.py`
уже запущен (PID26461, exec session7076); НЕ запускать второй экземпляр. Он
последовательно выполнил unit7907 и failures-v2 и наблюдает valid retry. После
успешного retry тот же launcher должен остановить всю test цепочку. Пока не
считать весь recovery+valid retry принятым и не сливать ветку в main.
Fixed target archive: winbridge-20261125T020555Z-7907e26-8a9e6505.zip в packages slots,
SHAf8d0f85929f24b7c69786f6d8eaebe23912986ae93967985a1f76add8f3b6dff,
manifest8948eabdf4cf856214a4756bde9c600ce221a004c1e14ae4a58d378560af82e7,
source7907e26f211afa9fe6404c76c4f4ef2b68943d65. Reports valid-retry-run6.
Ниже — предшествующие детали этой разработки; текущее состояние выше.
Ревью обнаружило дополнительную границу: после compiler cleanup выполняются
отдельные descriptor/bootstrap probes. Перед ними quiescent сбрасывается;
их неизвестный исход не разрешает helper-only abort. Windows Clippy --lib --tests
после этой правки прошёл, native ещё предстоят. Activation targetbb ниже был
создан ДО этой правки; не считать его проверкой позднего probe failure.
Codebb0a0a92: Windows check/Clippy --lib --tests прошли. Native task
3464e52f-d55b-47a1-9e1b-adb83b898129 прошла:12 management tests,54,613s со сборкой,
Windows free19,39→19,30GB. Shared `WinBridge/helper-recovery-204-20261124/native`.
**Активна activation run6**, taske5f815f0-e4c2-488a-b627-1486410a5b60:
test3c→bb, update7f7abb2a-fa0c-4ab7-8a34-d2ffe39e15a1,
key standard-6fba9ecf-ad70-466e-a032-f7c713bc65ea. Наблюдать ту же попытку:
`python3 -u .winbridge/review-204-2026-11-23/run-task-ce.py observe helper-recovery-activation-run6-204-1`.
После успеха новый worker/keeper остаются запущенными и pinned launcher16676.
Следующий test-windows-installed-helper-recovery.ps1 должен проверить два
compiler failure→explicit abort→новый key в том же worker, исходную history/output,
новую fixture после каждого abort. Использовать KeepRunningForNextUpdate, затем
выполнить полноценный successful ordinary update bb→исправленная версия, после
которого launcher подтвердит final stop. Это проверит actual valid retry после abort.
Сценарий ещё не проверен Windows parser/сквозным исполнением; не считать recovery готовым.
Рабочие9052/2624 не менялись. Desktop test свёрнут/без звука; launcher оставить.

Fixture branch `fixture/helper-build-failure-204`/e58811f6 содержит намеренный
compile_error!("WinBridge intentional helper build failure fixture 204") только
в updater main. **Не сливать fixture в main.** Worktree `.winbridge/worktrees/helper-build-failure-204`.
Target good archive в `sources/launcher-slots-204-20261123`:
winbridge-20261125T015258Z-bb0a0a9-57fbbcaf.zip, SHA1fb5fecc6a82e53d08f211393f98cbd46fbf938930c6887735bb86f31b038665,
manifestff2558857e04b1f9de0cee64691b54eec4ad1f997a1595c8cddb25038b204f32.
Fault archive там же: winbridge-20261125T015320Z-e58811f-f8b551a2.zip,
SHA822590dc0cc6245315f81bb2a1fe1395414b6fa7886272c6f91c59453c3f10d6,
manifestfafca15752c6959df9afbf9f67319cb820ccb1198b20a5a8d2c5129615cec350.
Полный fault commit e58811f6b8ae7e9fc30c83485bbe882c3987da13.
Ниже — принятый предыдущий этап.

**24 ноября: два последовательных ordinary update без cold restart прошли.**
`4da773c9 → ce59138b → 3c3144cc`, launcher16676/run5,
task9a4fe84f-2a13-4448-aca4-5480c58848c6, exit0.
[Подтверждения, ревью, времена и артефакты](validation/successive-installed-updates-204-2026-11-24.md).
Первый update d3b66937-10db-4937-8f5b-e38787668029, второй40420536-3e9d-483d-9b87-fcfbadc6f85c.
Native chain: worker19520 →19764/birth134400342172701460 →17808/birth134400351180335802;
keeper11232 →5696. Второй update связан с первым successor по полному stamp,
а не только PID. Journal incarnationecf46380-c4ae-4b65-8e12-307696febdfa и config79737a8a
сохранены; исходная fixture876b0183 и новая после каждого update прошли.
Реальные GUI формы сохранены целиком, звук выключен, окна свёрнуты, все GUI вышли0.

Тот же launcher подтвердил exit предыдущих worker/keeper/Job, затем финальный
stop нового keeper/worker/Job. Run5 stopped, trackedUpdates=[], test slot свободен.
Post-run proof task8b21d51d-55c3-49b6-b118-e2ec38c71248 прошла: процессов test runtime
нет, locks свободны, оба journal root committed, конечный set
`e0e3cf70-4481-4e93-a9db-287d7c15d97e`/source3c, config неизменён.
Рабочие worker9052/keeper2624/sourcece/generation75b5f12e остались прежними,
actual .204:1143 подтверждён. Оставить рабочие процессы и launcher16676 запущенными;
тестовые GUI/worker/keeper уже закрыты. Ручных действий для этого прогона нет.

Code:3c3144cc (memory-only successor pins/capability1), bec141eb (общий chain runner).
Linux6 tests, Windows check/Clippy, native9+3 tests, parser/два negative cases прошли.
Driver sourcebec141eb, target source3c; новый Main33/workspace full заново не выполнялся.
Branch feat/updater-successive-204 проверена, слита fast-forward в main и опубликована;
приёмка8c986a5b. Origin/main до слияния не содержал новых сторонних изменений.
Время циклов637,816s+947,005s=26m24,821s; ordinary update/keeper619,181s/919,998s.
Windows free20,11→18,25GiB. Детальные интервалы стадий и scope проверки — по ссылке выше.

Reports: `WinBridge/launcher-successive-204-20261124/run5`, `post-run-proof.json`.
Local Windows `.winbridge/updater/staging/successive-run5-204`; полный driver source
`.winbridge/updater/staging/successive-driver-bec141eb-204/winbridge`.
Original stopped runtime сохранён целиком в
`.winbridge/updater/archives/runtime-test-204-before-successive-3c3144cc`.
Directory.Move отказал Access denied до переноса; проверенный перенос содержимого
и штатный bootstrap4da завершены task660a954c-167e-442d-a594-7eb00b044450.
Не повторять старые bootstrap/submit/Start scripts; run5 receipt не сбрасывать.

**Следующие этапы согласованного плана:** production recovery с сохранением
config/history после сбоя; общий production operator вместо одноразовых pinned
скриптов; затем ускорение по измерениям. Проверка двух обновлений завершена,
весь этот последующий объём ещё не реализован. Ниже — история предыдущих этапов.

## Текущая задача — рабочий updater, проверки отказа/восстановления

**Рабочий updater .204 установлен и проверен:52323c42→ce59138b.**
[Итог, исправление наблюдателя и времена](validation/production-update-204-2026-11-24.md).
Update d6e48074-f995-422a-9ef0-b86e42d47de6, key standard-84401376-5e1a-4098-8ce4-a5ebae442cc7.
Worker9052/ce, keeper2624 вне Job, connected .204:1143, root committed /
worker_confirmed / phasekeeper / activeUpdateId=null. Worker config SHA df72…,
journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94 сохранены.
История9855b6ad совпала по метаданным и9501 bytes вывода; новая fixturee89790e1 прошла.
Окно operator можно закрыть, worker9052/keeper2624 оставить работать. Test slot204
остановлен; launcher17848 можно оставить для будущих проверок. Новых Windows
действий от пользователя для этой операции не требуется.

Исходный operator950d/c58 дал ложный failed на transient committed/waiting.
Старый report НЕ переписан. Успех: verification-after-observer-stop.json,
process-lifetime-proof.json, history-byte-proof.json в
`WinBridge/production-ce59138-204-20261124`. Исправления/реальная native regression
04ffda7c сохранены в отдельной ветке feat/production-transition-204/d9eee9fd:
wait committed confirmation, ready requireskeeper, первый connected probe.
Update не повторялся. App sourcece не менялся при исправлении operator.
Generated run-task-ce.py использует подтверждённые instance/node/incarnation;
старый run-task.py с assert523 больше не использовать. Controllers1143/9108,
1144/9120; runtime_test204 не занят. Дальнейшее ускорение hash/file replacement,
общий production recovery и общий operator helper — отдельные следующие этапы;
не переиспользовать одноразовый startup пакет с pins523 для текущего ce.

Ниже — история подготовки и старые точки продолжения; актуальное состояние выше.


**Актуальное продолжение:** проверенная ветка уже в main/ee786232 и origin/main.
Кодовая identity остаётся ce59138b (следующие commits только документация).
Пользователь разрешил необходимые обновления рабочего WinBridge без отдельного
согласования, после проверки пакета/установки и наблюдения той же попытки.
После прерывания Debian controllers отсутствовали; восстановлены1143/PID9108
и1144/PID9120 с прежними configs, рабочий worker52323c42 подключён/idle.
Прежние Debian PID4155/34071 больше не использовать.

Полные проверки текущего main:
- Linux `full-main-ee786232-local-space-recovered` **прошёл**:1438 workspace tests,
  19 ignored; Rust/UI contracts, desktop-preparation, typecheck, build:ui прошли.
  Проверено побайтное совпадение4 UI assets экспортированного архива с новой сборкой.
  Первый прогон оборван сессией; второй остановлен SIGINT при <6GiB.
  Все его compilers завершились;255 неиспользуемых старых test binaries из
  target/debug/deps (до18 ноября) удалены, освобождено13,1GiB. Current cache,
  runtime/config/journal/reports сохранены. Аудит `debian-stale-test-binaries-cleanup.json`.
- Windows full task243a2456-da64-4530-bc3e-2aebfc593c73 **прошла**:857 successful
  test executions/44 ignored (выбранные наборы пересекаются),39 commands exit0.
  Native updater unit set674 завершился без ошибок за478702ms. Full Main33 не запускался.
  Наблюдать через `python3 scripts/check-updater.py --observe .winbridge/updater-dev/20261124-202106-fa6fdeb8/accepted-run-info.json`.
  Shared report `WinBridge/updater-dev/20261124-202106-fa6fdeb8/result`.
  Перед сборкой Windows свободно22,6GiB; новых GUI/сетевых listeners нет.
- Source archive `WinBridge/sources/main-ee786232-full-204-20261124/winbridge-20261124T201942Z-ce59138-e2fd6a97.zip`,
  SHA bcbbd76efa4962b5c484bba22958414d81a3a14b695e17aae89fa06221b7a613,
  manifest e8cdc93301166f0d06c9fa414396a6c9465d5dd88a76ffe208e7c56aced7f1ed.
  UI равен проверенному4da (UI source diff отсутствует).
**Обычный GUI Standard4da→ce прошёл**, task9855b6ad-e0e6-4b13-aad8-8ff68328767b,
update0d2306b1-16d6-4ba0-80f4-ce67a67b3647. Commit/worker_confirmed/keeper,
реальный TCP .204:1144, history, новая fixture803cd9b2, whole-state GUI restore,
tray/quit и stop successor/Job подтверждены. Original GUI3816 и restored22496
вышли0. Тестовый worker остановлен, launcher17848 оставлен.
[Результаты и времена](validation/installed-main-ce59138-204-2026-11-24.md).
Далее — подготовка рабочего перехода523→ce. Рабочая установка пока прежняя.

Read-only production readiness61f14984: worker2460/52323c42, config SHA
`df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4`,
sourceDirectory `K:\_proj-26\winbridge\src`, packages `K:\VMs\shared\WinBridge\sources`,
cache `K:\_proj-26\winbridge\cache\installed-updates`, schema4, timeout1800000.
Read-only job probe e2a9ff33 подтвердил inJob=true, parent18460/WindowsTerminal.exe.
Для первого рабочего update нужен обычный запуск worker вне унаследованного Job;
не обходить через COM/Terminal/parent spoofing, не расширять test slot на production.
Подготовлен Debian-generated `start-production-worker-standalone.ps1` в review dir:
неизменённые worker/config закреплены хешами, проверяются unlinked paths/вне Job,
любой уже работающий production worker вызывает отказ; процессы не останавливает,
конфиг не меняет. Gate проверен реальным Windows inherited Job (taskbfe58f78),
production worker остался прежним. Целевой GUI-case теперь прошёл. Готовится операторский запуск с внешним
наблюдателем: исходный worker надо запустить вне Terminal Job, затем выдать update
один раз и наблюдать его из того же внешнего процесса. Это позволяет не занимать
задачу самого обновляемого worker ожиданием его завершения. В Windows staging
пакет/ярлык ещё НЕ установлен, действие пользователя пока не задавалось.
Авторизация обновлять рабочий WinBridge без дополнительного согласования уже дана;
первый запуск вне Job, если нужен, является действием пользователя, не новым approval.

24 ноября, после ручного запуска нового launcher: **launcher17848/ce59138b жив**,
birth134400212436949491; protocol2. Cold run1 worker11088 вне Job подключился
к controller30608/.204:1144 за4391ms, duplicate start сохранил PID,
fixture2406ab50 прошла exit0. Рабочий worker2460/.204:1143 не менялся.
Full negative GUI-case4da→2b **прошёл**, задачаb6aeb5eb-52c0-4fef-a982-7bbb937e097c,
updatec9186a00-16a5-41e5-9b08-9243459f6d55. Отказ до cutover, штатный abort,
весь Desktop state/config/runtime сохранён, исходный worker физически остановлен.
[Подтверждения и времена](validation/installed-update-refusal-204-2026-11-24.md).
Reconcile source4da прошёл штатным verified publish; target2b source архивирован.
Cold run2 worker11268/launcher17848 стартовал и подключился за2306ms,
fixturef5d74ddf прошла. Recovery source4da и pinned bootstrap plan сохранены
в `.winbridge/updater/staging/launcher-v2-run2-recovery-source`.
Headless controller-loss и **сквозной protocol2 recover прошли**:
updatef86971ed-6672-445d-9b6d-d57c288c5165; taskd84af246 установила ожидаемый
indeterminate connecting-controller. Worker8132 вышел, Job empty, quiescent=true.
Controller1144 восстановлен как34071. Recover task7b6e98bd за24,2s архивировала
целый runtime без переписывания журналов и запустила fresh4da run3/worker18592.
Health taskd6d8609e: connected, verify-runtime, fixture succeeded, штатный stop.
Final proofffdd409d: архив сохранён, тестовых процессов нет; оставлены рабочий
worker2460 и launcher17848. Повторных ручных команд на Windows не требовалось.
[Подтверждения и времена](validation/test-launcher-recovery-204-2026-11-24.md).
Linux updater-dev прошёл739 tests/8 ignored; native launcher8/store3 прошли.
После ревью важных новых ошибок не найдено. Далее — свести проверенную ветку
в main и подготовить актуальный полный candidate; production runtime не менять
до отдельного подготовленного перехода. Full Main33 этим не подтверждён.

### История предыдущих попыток 24 ноября

Ниже сохранены состояния на момент этих попыток; актуальная точка продолжения выше.

24 ноября: headless run6,9475→4da773c9, update63d8736c-0fae-4d87-9590-31435df790e8,
key standard-60e89ee3-2450-41e6-9cf4-31f2e9a5cae9 завершился отказом connecting-controller
(`Private activation read expired; no replay`). Root awaiting_controller, supervisor18504
записан Active, новый worker завершился по deadline. Original worker12436 вышел,
launcher11916/protocol1 удерживает run6. Не выполнять update повторно и не менять SQL.
Полный observer10487f44 завершился failed на временно отсутствующем EXE при swap;
readonly continuation782f23df подтвердил реальный исход; материалы
`observe-recovery-run6.log`, `inspect-recovery-run6-processes.log`.
Test controller7487 остановлен в replacing, listener был закрыт. После исхода
controller1144 восстановлен как PID30608, log `controller-test-restarted-after-run6.log`;
7487 больше не использовать. Рабочий controller4155/worker1143 не менялись.

Обнаружена недостающая ветка protocol1: recover требовал live successor, хотя
startup failure его завершает. Исправление1db17081/protocol2: известный missing/exited
process допускается только при Empty Job/свободных locks/совпадающей lease и
отсутствии accepted work. Недоступность/identity mismatch не означают exit.
Новый readonly inspect-recovery не выдаёт authority и не выводит secrets.
Linux5 launcher tests и Windows MSVC Clippy прошли. Native ce59138b:
8 launcher tests и3 store tests прошли, EXE собран; legacy capability guard
отказал до recovery RPC. Отчёт:
`WinBridge/launcher-recovery-v2-quiescence-204-20261124/native/report.json`.
Readonly preflight подтвердил empty Job, missing successor, quiescent=true;
Сквозной protocol2 recover ещё не подтверждён. Независимый Standard baseline4da
собран вне runtime и прошёл inspect-candidate-files:
`WinBridge/recovery-baseline-built-204-20261124/`.
Scoped migration526e4b49 завершилась успешно после readonly preflight:
точные supervisor18504 и launcher11916 остановлены, Job пуст, оба store/lock
освобождены. Старый runtime целиком перенесён в
`K:\_proj-26\winbridge\.winbridge\updater\archives\runtime-test-204-unconfirmed-63d8736c-0fae-4d87-9590-31435df790e8`.
Оригинальный run6 receipt сохранён в `.winbridge/updater/recovery-legacy-run6-204`;
незавершённый outcome не переписан. Fresh baseline4da/verify-runtime прошёл,
stable launcher заменён на ce59138b (SHA6950913a…). Launcher ещё НЕ запущен;
нужен один запуск вне Job через проверенный Explorer shortcut.
Рабочий runtime/worker2460 не менялись.
После миграции readonly verificationf202e762 подтвердила archive/receipt,
новый launcher ce59138b и исходный shortcut conhost→cmd→EXE --slot204 serve.
Проверка процессов e83afbb8: launcher пока НЕ запущен; вопрос пользователю
с путём ярлыка отправлен. Не запускать его из рабочего Worker Job.
Подготовлен эксперимент `recovery-controller-loss-v2.ps1` в review/shared:
4da→2b, launcher recoveryVersion2, параметры original run/PID, без replay.
Read helper переживает кратковременно отсутствующий EXE при swap только
для optional readonly observation; native diagnostic b0697a6d подтвердил
этот случай и обязательный отказ без AllowUnavailable. Сам fault/recover
сценарий ещё не запускался, его успех не заявляется.
Копирование готового candidate отвергнуто: proof закрепляет path/FileID,
поэтому отчёт не переписывается и identity checks не ослабляются.
Живой protocol1 в памяти обновить нельзя; после готового scoped восстановления
и замены EXE понадобится один запуск обновлённого launcher вне Job.
Архив unconfirmed run6 и оба журнала сохранять; исходную попытку не повторять.

Отрицательные run3/4/5: updater правильно отказал до cutover и штатно aborted;
runtime/config не менялись, все исходные workers остановлены, source восстановлен
на9475 перед run6. Общие GUI-case результаты failed: run3 — OEM decoding;
run4 — короткий15s observer; run5 — fixture воспроизводил LF из DOM вместо CRLF.
Config действительно содержит38 CRLF; Chromium подтвердил нормализацию textarea.
Исправленный fixture4da773c9 нажимает настоящую кнопку Settings discard.
После recover надо повторить negative GUI-case уже на этом Desktop. Тестовый
workflow/volume37 в state сохранены; рабочий runtime не менялся.

**Full installed GUI cycle50440aba→9475fc0b прошёл.**
[Результат, исправление tray и времена](validation/installed-gui-update-204-2026-11-24.md).
Run2/update4cb8afb4-2667-4853-98b0-1297959dae52, taskc79e4c4d-31af-4d76-8d9e-ea02c124b52f:
succeeded/exit0. Committed + Keeper подтверждены, история и весь Desktop state
сохранились, новая задача после обновления прошла. Оба GUI exit0; tray hide/quit
и launcher successor stop с выходом всего Job подтверждены.
Тестовый runtime установлен на9475fc0b и остановлен. Оставлены launcher11916
(source13427e43) и рабочий worker1143/source52323c42. Ручных команд для run2
не требовалось. Вся task13мин51с, ordinary update13мин12с; restore/tray/quit3с.
Далее — settings rejection/abort и отдельный сквозной случай новой recover-команды;
не повторять успешные updates под теми же keys и не применять старые resets.

24 ноября выполнено простое восстановление незавершённого run8: остановлены
точные supervisor22204/worker4384 и весь activation Job (включая conhost5140),
подтверждены exit/empty и освобождение worker/updater locks и обоих DB files.
Весь прежний runtime перенесён без SQL-правок в
`K:\_proj-26\winbridge\.winbridge\updater\archives\runtime-test-204-uncommitted-run8-3de3dc5b`.
Исход updater остаётся **unconfirmed**, run8 не считается успешным.
Из уже проверенного candidate создана чистая baseline3de3dc5b в runtime-test-204.
Рабочий worker1143/source52323c42 не менялся.

Ветка `feat/test-launcher-recover-204`, код13427e43:
launcher `recover PID RUN UPDATE_ID`, capability `recoveryVersion=1`, квитанция
`recovered` с UUID; сценарий `scripts/recover-windows-test-runtime.ps1`
(recover → archive → initialize → start). Native Windows прошли6 launcher tests,
3 store tests и сборка EXE; также проверен отказ старому launcher ДО отправки
recover. Linux targeted tests, Windows MSVC Clippy и Windows PowerShell AST прошли.
Native исполнение самой новой recover-команды ещё не подтверждено: текущий run8
принадлежал старому launcher и восстановлен отдельным строго закреплённым reset.
Новый EXE установлен по прежнему фиксированному пути. Пользователь запустил
launcher: PID11916/source13427e43. Cold run1 создал worker15552
(createdAt2026-11-24T11:26:50.7212591Z), outside-Job подтверждён, actual .204:1144 connected.
Повтор start сохранил PID, fixture9aafdc62-b9d9-4657-9113-0dbdd3b3ae0b succeeded.
Start/repeat280ms, connection4508ms, fixture644ms.
**Старые reset v3/v4 повторно не выполнять.** Новый launcher оставить живым.

Full ordinary GUI cycle3de→50440aba завершил **сам updater успешно**:
update1075ec65-c633-4ce1-a24a-8f2b236c2156,
key standard-edc9e990-ffcf-4fa6-ac23-90c2935d3bc1,
runner taskf453bdd9-6d92-4c9a-88fe-25e755c9dcdf завершена failed из-за Desktop.
Подтверждены committed + original Keeper8328, новая generation
`e9aaac4b-5940-479b-b201-03f12b8eeb16`, .204:1144 session
`00de93ec-56ec-41e1-83cc-71da8bc0b402`, история fixture сохранена,
после обновления fixturea3937290-9d98-4f35-98d1-a85c372bd6f8 succeeded.
Save/Exit Desktop21584: exit0, preparation notice подтверждён.
`ordinary-update/result.json`: passed=true, keeperReadiness.confirmed=true.

Цикл целиком НЕ прошёл: restore Desktop1636 exit1,
`Native validation deadline: restored Desktop hidden in tray`.
Restored DOM/state уже проверились; ошибка на последующем скрытии окна.
Причина по коду: SW_SHOWMINNOACTIVE обходит cached visibility Tao, и hide()
может оказаться no-op (как ранее у attention-popup). Исправление: обычный hide
для синхронизации Tao + native SW_HIDE и проверка IsWindowVisible.
После исправления выполнен новый full cycle (успешный run2 ниже). Launcher11916 выполнил
обычный stop run1 с UUID committed update; Keeper/worker/весь Job завершены.
Linux Desktop check/Clippy и UI build прошли. Исправление9475fc0b.
Cold run2 через launcher11916 прошёл (worker17052, fixturee4af5f76-2a1d-4a21-9ff4-27e6d71b878c).
Full GUI run2 успешно завершён: update4cb8afb4-2667-4853-98b0-1297959dae52,
key standard-9dd5f272-1a0a-44f8-8860-9406ada49c20,
runner taskc79e4c4d-31af-4d76-8d9e-ea02c124b52f (timeout2400000ms).
Source5044→9475fc0b; Desktop8488. Лог `native-hide-run2-cycle.log`, shared
`WinBridge/desktop-native-hide-204-20261124/run2/`. Результат passed/stopped; эту попытку не переотправлять.
ZIP `sources/desktop-native-hide-204-20261124/winbridge-20261124T114808Z-9475fc0-2f6a64d9.zip`,
SHA2965ebb43cfb59690136add9b055f35a111a257b03515277e4f7b90efbaed107,
manifest2532fbfda516bc041f3d5b6e45541f85918ca5ca82eb2df1f44c45eb942b464f.
Worker1143 и launcher11916 оставить запущенными; Desktop процессов теста нет.
Для будущих циклов внешний budget минимум2400000ms (внутренний1920s+setup).

Квитанции: `WinBridge/test-launcher-recovery-204-20261124/native/` и
`.../recovery-result/` в shared; локально review directory23 ноября,
`build-launcher-recovery.log`, `execute-launcher-recovery-v4.log`,
`verify-launcher-recovery-v4.log`. Подготовленный новый GUI target50440aba
(Rust как3de, PS добавляет readonly journal progress при пропаже worker IPC).
Archive pins: `.winbridge/review-204-2026-11-23/updater-cutover-progress-export.json`.
Wrappers `fresh-observation-gui-run1-start.ps1` (proof v4) прошёл,
`fresh-observation-gui-run1-cycle.ps1` завершён с ошибкой только restore/tray; logs в review directory.

Ветка `fix/activation-read-observation-budget-204` поверх
`fix/desktop-preparation-budget-204` (caps60s, quiet/minimized GUI).
[Квитанции тихого Desktop](analysis/updater-quiet-desktop-204-2026-11-23.md),
[порядок завершения](plans/worker-self-update/installed-gui-cycle-2026-11-23.md).

**История run8: НЕ прошёл; 24 ноября архивирован, слот восстановлен, см. выше.**
Update1204bdcd-44fe-459f-a119-b552be72d630,
key standard-70836ddb-0651-4c03-b161-776a5fddd231.
До восстановления runtime/source3417cd88 был installed/connected, но root `awaiting_controller`:
coordinator остановился с `Original lifetime observation window expired`.
Native trace: entry fact confirmed, затем composite readonly observation13.5s
превысило отдельный10s budget. Это НЕ Save/Exit deadline.

До восстановления: supervisor22204/birth134399670390939633, worker4384,
original worker6156 exited, launcher18968 сохранял run8. Все завершены, Job empty:

`Global\WinBridge-Activation-f4c5c3540db56383e281fbfde194294ac31b8518b8b12596bd4ed745d3ee55ed`.
Рабочий worker2460/source52323c42 не изменялся.

Внешний observer taskfd3757c5-2f5c-40a9-bf99-b75b12d94271 cancelled с подтверждённым
завершением его дерева; это не остановило supervisor/worker вне его Job.
Локальные материалы `.winbridge/review-204-2026-11-23/`:

- `inspect-origin-run8-supervisor.log`: исходная ошибка и timings.
- `run8-observe-original-lifetime.log`: readonly позднее наблюдение тем же
  supervisor успешно, lifetime observed. Никакого повторного V6/start не было.
- `run8-finish-original-lifetime.log`: readonly resident observed; первый
  FinalizeActivation отклонён ДО исполнения: `Original automatic continuation
  owns this attempt; effects cannot be interleaved`. НЕ повторять и не обходить.
- `read-run8-finalization-refusal.log`: сохранённый отказ. Ни commit, ни cleanup
  не подтверждены; текущий update нельзя считать normal success.

Исправление: отдельный30s composite readonly budget в lifetime/finalization
observation, отдельный IPC request по-прежнему10s. Startup/admission/Save/Exit
сроки НЕ продлеваются. Linux88 activation tests и cross Windows MSVC Clippy
update/lib прошли. Actual Windows нового исправления ещё не проверена.
Ранее3417 Windows full passed39 команд, origin boundary8 passed;
metadata `.winbridge/updater-dev/20261124-035055-8c2755de/accepted-run-info.json`.

Далее:

1. Candidate3de3dc5b собран/проверен, свежая baseline установлена.
2. Run8 архивирован с подтверждением процессов/Job/locks; новый launcher13427e43
   установлен и запущен пользователем; cold run1 и updater/stop прошли,
   повторный full GUI9475fc0b прошёл (см. начало).
   Автоматический breakaway через Terminal/COM не использовать.
3. На исправленной базовой версии выполнить обычный GUI update: real DOM,
   whole-state equality, Save/Exit, tray/normal quit и подтверждённый stop.
   Все старые run9/run10 wrappers с source3417/8d2fae05 теперь УСТАРЕЛИ.
4. Полный timely settings rejection, неизменённый runtime/config, abort,
   normal GUI quit/owned cleanup; source reconcile только verified publish.
5. Ревью и готовый production update. Рабочий worker в Terminal Job; его
   установку не менять автоматически. Goal остаётся active.

Звук выключен по умолчанию. Save/Exit окна hidden→minimized без focus;
явные сохранённые preferences не переписываются. Изолированные native Save/Exit,
restore и late Exit cff3f8b9 прошли; полный installed GUI9475fc0b тоже прошёл.

## Launcher .204 готов — 23 ноября 2026

Main подтянут до2d28fefd, код launcher проверен и доведён до1c24c155.
Реализованы явные слоты203/204/205; .204 использует runtime-test-204,
отдельный IPC/receipt и .204:1144. Без --slot сохраняется прежний203.
Устранена потеря Child/PID при частичном start и зависимость первого запуска
от существующих state/worker.lock. Есть console timing/error logs и
`scripts/test-windows-test-launcher.ps1`; policy/binding тесты входят в daily profiles.

На одном запущенном пользователем outside-Job launcher18968 прошли:

1. Run1: cold start/repeat PID16336, actual connection, fixture0, штатный stop.
2. Run2: cold start/repeat PID7052, fixture0, Standard ddc716b3→1c24c155,
   прежняя история/incarnation, новая fixture0, stop нового worker10444 и
   keeper17732, подтверждён пустой Job. Key standard-eaa34108-d6f2-4fb8-91a2-1def9afdd1f3,
   update fbb2f02c-eb0c-48fd-a1e9-93d5a4d09c91.
3. Run3: холодный запуск уже обновлённой версии, repeat PID19464, connection,
   fixture0, stop. Итоговый OS-аудит: процессов test runtime нет, worker.lock
   свободен, installed set проверен, active update отсутствует, receipt3 stopped.

Ревью каждого этапа завершено. Наблюдение Standard пережило окно отсутствия
EXE без повторного Start. Важно: committed предшествует keeper retirement;
перед stop successor дождаться record.phase=keeper. Первый stop был отвергнут
до accept_stop, после подтверждения keeper тот же run остановлен. Проверки
идентичности и владения не ослаблялись. Автозапуск/tray/cold adoption отложены.

[Квитанции, времена и границы проверки](validation/test-launcher-204-2026-11-23.md).
Основной результат: `.204` теперь может выполнять тесты updater без новых
ручных Windows-команд, пока это окно launcher и рабочий worker открыты.
Следующий свободный run4. После завершения неизвестного run его не переписывать
как stopped на основании одного исторического PID.

Старый runtime204 архивирован с ownership/lease/state-lock/OS проверками в
`.winbridge/updater/archives/runtime-test-204-before-launcher-20261123`; прежний
внешний state сохранён. Пользователь вручную завершил старый test203/run4,
его started receipt не изменялся. Windows свободно13.66GiB; Debian около18GiB.

Локальные логи: `.winbridge/review-204-2026-11-23/`. Native отчёты:
`/mnt/hgfs/shared/WinBridge/launcher-slots-204-20261123/`.

Последняя сверка 22 ноября 2026, 21:28 EST. Обычные проверки отправляются
из Debian через подключённый worker. Ручной запуск на Windows снова
доступен для операций, которым нужна отдельная пользовательская сессия.
Подтверждённые возможности установщика и примеры
команд собраны в [руководстве](guides/installed-updates.md).

## Что сейчас запущено (.204, 23 ноября)

| Компонент | Состояние последней проверки |
| --- | --- |
| Рабочий controller .204 | `192.168.44.204:1143`, PID4155 |
| Рабочий Windows worker | `52323c42`, PID2460; Windows Terminal; подключён на1143 |
| Тестовый controller .204 | `192.168.44.204:1144`, PID7487; test worker остановлен |
| Тестовый worker .204 | 1c24c155; run3 stopped, процессов в runtime-test-204 нет |
| Launcher .204 | 1c24c155, PID18968, вне Job; новый shortcut содержит --slot204 |
| Старый test .203 | Пользователь остановил; receipt4started сохранён как история неизвестного stop |
| Desktop для launcher | Не нужен; новые окна Desktop не запускались |

Состояние прежних сессий .203 ниже — история; оно не подтверждает нынешние PID.

Рабочий worker уже обновлялся штатным Standard-переходом
`14a8f679 → 67d33425`. Подтверждены прежний журнал и вывод задачи,
новая задача с exit 0, новое подключение, фоновый Desktop в tray.
[Квитанции рабочего перехода](history/updater/handoff-main203-through-2026-11-21.md#рабочий-экземпляр-успешно-обновился-14a8f679--67d33425).

## Рабочая попытка `67d33425 → 796e09c2`

| Идентификатор | Значение |
| --- | --- |
| Ключ management | `standard-fc83b107-0db3-4bad-a898-07f088b532a4` |
| Update ID | `02ff3f32-f5db-4eeb-ad5f-d7d1c55b8495` |
| Последний исход management | `indeterminate` после Save/Exit |
| Последняя фаза root | `candidate_verified`, ревизия 10 |
| Текущие исходники и runtime | Исходники `796e09c2`, worker в runtime `67d33425` |

Кандидат собран. Desktop сохранил состояние, Exit был записан с запасом
3582 мс, затем подтверждение выхода истекло. Исходный worker сохранил
соединение. Применение нового runtime и drain ещё впереди. Последний
readonly task `8c62f5f5-cf91-4b48-abcb-0a8f0360b06a` подтвердил тот же
ключ, поколение, `indeterminate`, `candidate_verified` rev10 и отсутствие
PID 12292 в момент наблюдения. Outbox по-прежнему заканчивается
`exit_uncertain`. Для физического Exit нужно подтверждение исходного
владельца. Квитанция в
`.winbridge/installed-update-preflight-203/read-working-796-desktop-after-idle-203/result.json`.
[Квитанции Save/Exit и исходного пакета](history/updater/handoff-main203-through-2026-11-21.md#рабочая-попытка-67d33425--796e09c2).

22 ноября повторное чтение `8f9a0d3a-5d5e-4e7c-968b-91836adef63a`
подтвердило тот же ключ, поколение и активный ID. Штатная команда
`update-abort` была отправлена один раз. Задача
`d9c73e74-4da7-4915-ab81-a2cf95dbe7af` прочитала итог
`InstallationBusy: Desktop save/exit remains pending or abandoned`.
Корень остался `candidate_verified` rev10, worker обслуживает задачи.
Квитанция в `.winbridge/installed-update-preflight-203/abort-original-update-20261122-092021-820644f2/result.json`.

В исходниках добавлено согласование перед `update-abort`. При
`exit_issued` или `exit_uncertain` worker один раз просит исходный
supervisor наблюдать уже выданный Exit. Abort продолжается после
подтверждения `exited` и удержания блокировки запуска Desktop тем же
владельцем. При потере ACK идут чтения исходного статуса в пределах бюджета
наблюдения. Исходная команда Exit и её дедлайн сохраняются.
Изолированный GUI cleanup использует ту же функцию.
На Debian прошли три теста `management_status` с потерей ACK и
отказом при отсутствии живого владения. MSVC all-targets и проверки
документации прошли. Для проверки реального сценария нужен новый
Windows-комплект. Full для `6f8c8797` прошёл как задача
`74d023b6-385d-4f4b-8fae-3443af9d0715`. Квитанция для
`check-updater.py --observe` находится в
`.winbridge/updater-dev/20261122-092800-140f35e5/accepted-run-info.json`.
Сверены 73 файла отчёта, 35 команд, 840 passed, 44 ignored.
Следующее ревью добавило предварительное чтение outbox из журнала.
Если зафиксированного Exit ещё нет, штатная отмена может пройти без
подключения к Desktop mailbox. MSVC all-targets прошёл для этой правки.
Повторное обращение по тому же ключу допустимо, пока статус новой сборки
явно сообщает «Отмена ещё не отправлена». После первой команды отмены
остаётся только наблюдение исходной операции. Это позволяет закрыть
задержавшийся Desktop и затем повторно проверить тот же Exit, сохранив
защиту от повторной отмены.

Рабочий `67d33425` был собран до этой правки. Следующая проверка —
новый Windows пакет в тестовом слоте либо изолированная фикстура с
реальным поздним подтверждением Exit. Для рабочего экземпляра подготовить
отдельный проверенный архивный путь восстановления, если исходную
попытку нельзя закрыть средствами установленной сборки.

Последний снимок с повторной проверкой перед отменой:
`WinBridge/updater-dev/sources/winbridge-20261122T093448Z-6472091-6bbc9172.zip`,
SHA-256 `f113bb214a47557c0139bc50340fa3b749fea9f5c23b2e3f731bd1d23c2b28d0`.
Windows full `c4a85d56-bd2d-4c7c-b887-b591c32990ab` прошёл.
Сверены 73 файла, 35 команд, 841 passed, 44 ignored. Подтверждён тест
`refused_abort_preflight_leaves_the_same_key_available`. Квитанция в
`.winbridge/updater-dev/20261122-094708-9612ce40/accepted-run-info.json`.

Сборка и размещение Standard `c6d2c1c2-cc52-49ae-959e-bb29a7f86050`
прошли с exit 0. В `runtime-test` сверены четыре EXE и комплект
`1ff589f6-3106-4d1d-9a36-63233ae055b3`. Отдельный тестовый экземпляр
`installed-update-test-203` настроен на 1144. SHA-256 candidate report
`88f0a3a527859cd8f67a44946f0c0a632acd8becfc0de033855fedc60a5e7a57`.
Локальный сценарий `.winbridge/installed-update-preflight-203/stage-standard-6472091b-203.ps1`,
SHA-256 `dc338bbb09937aa1060e90c8b4e139ad3308c20ecbac8ff895e297062576cf45`.
Результат в `.winbridge/installed-update-preflight-203/standard-6472091b-203/result.json`,
SHA-256 `3294260de83cc80239dcffd3970ca349b534a6d11d1468cbc58f3f04bce0bf55`.
Холодный запуск из Win+R подтверждён задачей
`f5049f32-20d1-428d-b827-5a21f8431ca0`. Она связала комплект,
build ID, PID 3948 и FILETIME с запуском вне Job и доступным management.
Сценарий проверки лежит в
`.winbridge/installed-update-preflight-203/verify-standard-cold-6472091b-203.ps1`.
Первый handshake отклонялся из-за разных node ID. В
`.winbridge/installed-update-preflight-203/controller-1144.local.json`
поле `controller.workerNodeId` изменено на `win203-updater-test`.
Перезапущен тестовый controller, прежний процесс test worker сохранён.
Рабочий controller на 1143 сохранил PID 4014.

На 1144 тестовый worker подключился с generation
`e3a9e1d8-5739-4cee-a3eb-6849e0eed8ab` и session
`28739d93-1038-4e12-a6a4-19880619064a`. Инкарнация
`1ff287d2-8010-4b5e-9ff0-ce9c7b800dba`. `fixture-success`
`04d15b67-1614-4b2d-85f0-e62da86d66c0` завершился с exit 0.
Результат в `.winbridge/installed-update-preflight-203/standard-6472091b-203-smoke/result.json`,
SHA-256 `3ffd6c0294e6a01c9e01df13a6e2fddd835c54d0ccec2c6d367402314d0ecca8`.
Оставить рабочий и тестовый workers подключёнными для следующей проверки.

Изолированный Save/Exit на проверенных EXE `6472091b` прошёл,
task `787945c9-4419-4013-a226-05be69bdb9e6`. Сверены 42 файла отчёта,
SHA-256 `cb0dda9721145ac2d76da18ed53fc427f2ec67c775c8b923e1dcb7be416510c6`.
Квитанция в `.winbridge/desktop-native/20261122-102823-5be2afe4/accepted-run-info.json`.
Подтверждены `exited` с удержанием launch custody, завершённый abort и
остановка тестового Job. Окна TEST закрыты. Рабочий и тестовый workers
подключены, активных задач нет.

Для нативной проверки позднего Exit оставить исходный тестовый
supervisor живым. Сначала получить `exit_issued` или `exit_uncertain`
и увидеть «Отмена ещё не отправлена» при живом исходном Desktop.
После закрытия этого Desktop повторить тот же ключ, сверить
`exited` для исходного процесса до перехода root в `aborting` и
подтвердить освобождение worker lease. Завершить проверкой новой
тестовой задачи. В этой ветке подтверждены Windows unit-тест и
сборка Standard, сквозное позднее подтверждение ещё предстоит.
Использовать отдельную фикстуру с точным исходным Desktop.
Записи журнала и сроки исходного Save/Exit сохраняются.

Режим `validate-desktop-prepare-native.py --late-exit` добавлен в ту же
нативную фикстуру. Он удерживает только окно TEST после штатного Exit
и проверяет отказ общей функции согласования, пока исходный процесс жив.
После его позднего выхода та же функция подтверждает исходную запись,
затем supervisor принимает отмену в `candidate_verified`. Проверки
отчёта требуют неизменных root, lease и outbox после первого отказа.
Проверки Python и MSVC worker all-targets прошли. Для запуска этого
режима требуется Windows full того же снимка с `--keep-query-copies`.

Ревью нашло ещё одну ветку того же сбоя. После чтения `exit_issued` или
`exit_uncertain` worker раньше мог пропустить согласование из-за пустого
ответа supervisor. Теперь ожидается подтверждённый `exited` с исходной
блокировкой запуска и завершённым наблюдением. При неполном ответе команда
отмены остаётся неотправленной. Тот же критерий действует перед обычным drain.
Четыре Debian-теста `management_status` и MSVC worker all-targets с
`update-validation` прошли. Windows full для `df84eead` принят как задача
`0d776463-91ab-4623-bd44-a7dac1f415e5`, исходники
`winbridge-20261122T161455Z-df84eea-1573664e.zip` в `WinBridge/updater-dev/sources`,
SHA-256 `1a3d7c0247922255fbb5f3a006c64ed492d5502cfaf31e90692cc9adca424a3c`.
Перед сборкой в Windows было доступно 23 083 581 440 байт.
Квитанция этого прогона
`.winbridge/updater-dev/20261122-161515-9c256bd5/accepted-run-info.json`.
Прогон дошёл до `worker-installed-management` и остановился с exit 1.
Один тест из пяти ожидал готовность Save/Exit при `historicalDataOnly`, хотя
новый критерий требует `delivery.state = exited`. Фикстура теперь проверяет
отказ для произвольных данных и успех при `exited` с исходным владением.
Windows full запускает обе группы management до длительных unit-тестов
апдейтера. Для `--late-exit` требуется новый завершённый full того же снимка
с `--keep-query-copies`. Рабочий worker остаётся на `6f83b4ad`.

Следующее ревью обнаружило неограниченное ожидание `PreparingDesktop`, если
исходный supervisor остаётся жив, а его mailbox перестаёт отвечать. Worker
ограничивает своё ожидание 120 секундами, рассчитанными из двух существующих
RPC timeout и исходного окна GUI. Несогласованный исход записывается в
`attempt-result.json` как `indeterminate` под прежним ключом. Supervisor
сохраняет исходные дескрипторы и срок Save/Exit. Перед первой отправкой отмены
worker дополнительно читает статус работающего supervisor, если подготовка
Desktop так и не подтвердилась. При активном обработчике отмена ещё не
отправляется. Пять Debian-тестов группы наблюдения и MSVC all-targets с
`update-validation` прошли. Изменение входит в следующий снимок. Уже принятый
Windows full проверял `df84eead`, следующая сборка включает оба исправления.

Повторный Windows full принят как `e1b8b2eb-bb91-4bb0-86f5-60a96d4386e3`.
Снимок `winbridge-20261122T163129Z-52323c4-40a345a7.zip` опубликован в
`WinBridge/updater-dev/sources`, SHA-256
`a3f17eee794215700e3f9ac0cfab6eb9079924a7e296a8912388ddd17c31198e`,
манифест `277fa690551eada3ab5b019564262825b7c2a0457daac2916a46ccf9939e01ef`.
В начале Windows сообщил 23 080 366 080 свободных байт. Обе перенесённые группы,
`worker-installed-management` и `worker-desktop-exit-observation`, прошли по
пять тестов. Второй вызов Cargo использовал готовый test binary, rebuilt=0.
Полный прогон завершился с exit 0. Сверены 36 команд, 846 passed, 44 ignored
и 75 файлов. SHA-256 `report.json`
`51d2c86f21cb4f594659c5135076c40b32d7838dbb2a39812a19b0b85577b0ec`.
Квитанция в
`.winbridge/updater-dev/20261122-163148-74116c3d/accepted-run-info.json`.
Копии проверенных EXE сохранены. Нативный `--late-exit` того же снимка
`bd1ae546-8f01-4066-9492-45807468f52b` завершился с exit 0. Подтверждены
отказ отмены при живом исходном Desktop, сохранение root и lease, затем
выход спустя 2652 мс после исходного срока и завершённая отмена. Все тестовые
процессы закрыты. Сверены 42 файла, SHA-256 `report.json`
`394525bf3e5ac3de4710b310358ddb46dbdc073bab90a177edce6ee3684ef398`.
Квитанция в
`.winbridge/desktop-native/20261122-164840-f0ee4acd/accepted-run-info.json`.

Подготовлен следующий Standard `6f83b4ad → 52323c42` в `runtime-test`.
Привязаны существующий set `386ebffe-1d1e-4122-a870-4bcc35ca5d22`, прежняя
сессия 1144 и записи двух задач `04d15b67-1614-4b2d-85f0-e62da86d66c0` и
`a372b750-fd13-4030-97db-9443b146d4a2` со всеми байтами вывода.
Read-only проверка `a19a7dd3-b1a6-439e-9b8e-6dc9d56899b8` подтвердила на
Windows worker PID 16520, его keeper PID 13696, закрытый тестовый Desktop,
хэш ZIP из настроенного каталога пакетов и 19 550 646 272 свободных байта.
Квитанция `.winbridge/installed-update-preflight-203/preflight-save-exit-6f83-to-52323-203/result.json`,
SHA-256 `83ed3358be701d334db4ddb1abb5fda18bd4e11f49a2d588ac5b7a66ec22cfe8`.

После успешного `--late-exit` запустить из Debian
`.winbridge/installed-update-preflight-203/observe-save-exit-52323c42.py --late-receipt PATH`,
передав `accepted-run-info.json` нативной GUI-проверки того же снимка.
Сценарий сверяет её сохранённый результат, исходную сессию и историю перед
одной отправкой. Для принятой установки использовать только `--observe`.
Windows-проверка ждёт видимое тестовое предупреждение без захвата фокуса,
Save/Exit, фактическую замену, завершение старого keeper и пустой Job.
Debian подтверждает новое соединение, совпадение истории и одну новую задачу.
Подготовленный `.ps1` имеет SHA-256
`fcfac3ed630fd42b1695a7436bbb8427dd140a4b0298a8049fd49df4323fc038`.
Установка принята как `014f84ed-c939-4f2d-9954-21e538ba6af6`, квитанция
`.winbridge/installed-update-preflight-203/save-exit-6f83-to-52323-203/acceptance.json`.
Наблюдатель завершился с exit 1, когда прочитал `update.phase` до создания
записи update. Исходный запрос был принят по ключу
`standard-0c8358d5-7369-4963-9050-2e76efb3de44`. Тестовый Desktop PID 13864
закрылся вместе с Job наблюдателя. Рабочая установка не затронута. Чтения
`d0e2049b-81ed-4706-85e0-0209ad8ee1d6` и `6014cfae-3066-4100-ae83-97e40e2996d1`
подтвердили тот же ключ, живой worker и фазу `building_fresh_updater`.
Следующее чтение `8e11c0aa-e447-42fc-a6b6-eac14dc6108a` подтвердило исходный
update ID `cc25357e-66de-4f4c-a5b1-91218be309fd` в `building`, ревизия 7.
Запись наблюдения в `.winbridge/installed-update-preflight-203/watch-original-52323-standard-203/result.json`.
Наблюдать тот же ключ. Новый запрос не отправлять до подтверждения исхода
и, если потребуется, безопасной отмены. Сценарий чтения статуса теперь
обрабатывает ранние фазы с `update: null` и `coordinator: null`. Нативная
проверка форматирования под StrictMode прошла в задаче `6014cfae`.

Исходная попытка `cc25357e-66de-4f4c-a5b1-91218be309fd` дошла до
`candidate_verified` rev 10 и остановилась на отсутствии сессии Desktop.
`update-abort` по тому же ключу подтверждён задачей
`fc593dde-f20c-43ab-8923-d937baed62d3`: `aborted`, `failed_before_cutover`
rev 12, worker lease освобождена. Задача `1162eab5-4238-4da6-9df5-a22bcaffeefa`
подтвердила `activeUpdateId: null` и несовпадение исходников с установленным
`6f83b4ad`. Задача `9695a275-9442-4fd9-b612-241b441e69e4` восстановила
манифест `a6b32badd5cb3299052e35c9c29f3f6f913dd386a31c03fa8379e4cb57218211`.
Исходники кандидата сохранены в `.winbridge\updater\archives\test-source-52323c42-cc25357e-203`.

Для следующей попытки готов `restart-test-worker-after-abort-203.ps1` в
`WinBridge/updater-dev/working-recovery-6f83-203` с SHA-256
`aeab22f52f420dba18bcaeeef5acc0c8984fe96451850fb2438992e5ba556a72`.
Native preflight `59e27319-fa18-4407-9795-d2c995216025` прошёл. Пользователю
передан запуск с `-Apply` из Win+R, он останавливает только test worker
и его keeper, сохраняет runtime и запускает тот же worker вне внешнего Job.
Дождаться нового поколения на 1144 и сверить прежнюю инкарнацию, историю,
пустую очередь и фактический запуск вне Job. Затем использовать
`.winbridge/installed-update-preflight-203/retry-save-exit-6f83-to-52323-203.ps1`
с подставленной новой `$generation`. Этот сценарий использует уже проверенный
кандидат `52323c42` и отдельно закреплённый исправленный наблюдатель
из `81f542cf`. Перед запуском сообщить пользователю о новом окне TEST.

Пользователь запустил тестовый worker. Задача `dbd19351-a20d-4873-a231-d8f4e5cd5450`
подтвердила PID 10820 вне Job, поколение `478e950a-05ac-4aae-b058-20124752bdb6`,
сессию `9d55250c-b6fb-435d-a96d-fc83abb3f060` и прежнюю инкарнацию журнала.
Повторный Standard принят как `05ed37b7-0fbc-441f-81cb-e4aede68717f`, ключ
`standard-3cfd9cde-51ad-49b8-803a-f490c1deb40c`, update ID
`0beb0deb-fa14-4e91-824b-14c57714629b`. Окно TEST PID 21412. Исправленный
наблюдатель прошёл ранние фазы и получил `preparing_candidate`. Для чтения
того же прогона использовать `.winbridge/installed-update-preflight-203/native-test-task.py`
с меткой `retry-save-exit-6f83-to-52323-203`, без `--script`. После exit 0
использовать `verify-retry-save-exit-52323-203.py` в том же каталоге для
сверки notice, новой сессии, прежних задач и одной новой `fixture-success`.

Повторный Standard завершился с exit 0. Root `committed` rev 17, проекция
`worker_confirmed` rev 1. Desktop PID 21412 вышел с кодом 0. Предупреждение
зафиксировано в 129 видимых замерах, ни один не показал захвата фокуса.
Новый worker PID 8508, поколение `187c7e66-0618-44ae-8b58-ebf109ea2c61`,
сессия `df60cc34-3c86-48e8-bf34-3e4eb8e915c9`, комплект
`52083d40-6f07-43f8-97f0-10eaa8240bbc`. Две прежние задачи совпали вместе
с выводом. Новая `fixture-success` `9c1374bf-9528-4db1-aea9-b0c32387053a`
прошла с exit 0. SHA-256 `verified-transition.json` под `retry-save-exit-6f83-to-52323-203`
`ef37a5185ef1c4cf288409f120e5496300682d163e6bed94c20eaa2f1434f366`.
В первом запуске рабочего preflight ZIP отсутствовал в каталоге пакетов,
указанном в рабочем конфиге. Байты проверенного архива скопированы туда без
перезаписи. Рабочий `headless` запрос подготовлен задачей
`c516fb2d-15c9-4c1c-9107-4d66994d3129`, он ещё не отправлен.
Путь `.winbridge\updater\staging\working-6f83-to-52323-203\request.json`,
SHA-256 `cc8e591015c43276aa4350c7aeba860c4ebcdcde6ac3a6269d4eb391b56c7b06`,
ключ `standard-d8fc0506-52f8-4832-a367-70e384dce452`. На K: оставалось
18 017 071 104 байта. В рабочей конфигурации включено уведомление в трее.
Дальше сверить свежую работоспособность, историю и исходный комплект 1143,
сообщить о паузе рабочего worker и отправить этот ключ короткой задачей.
Наблюдение должно пережить остановку самого рабочего worker.

Перед рабочим переходом сверены пустая очередь и прежняя `fixture-success`
`b237d6b3-0a17-4f1c-aea6-2db458d9c624` со всем выводом. Снимок истории в
`.winbridge/installed-update-preflight-203/working-6f83-to-52323-before.json`.
Независимый `observe-working-52323-203.ps1` опубликован в
`WinBridge/updater-dev/working-recovery-6f83-203`, SHA-256
`82202cd0021acff43696aad9bccca317c796ab70b08f5acf415d94afd4c168fa`.
Windows preflight `dfc29249-1f10-4a04-aa4f-43bad61c4046` подтвердил синтаксис,
чтение рабочего журнала через EXE тестового runtime, пустой `activeUpdateId`
и хэш запроса. Наблюдатель работает вне Job, пишет изменения только для
подготовленного ключа в `working-52323-status.jsonl` на shared. Пользователю
передан его запуск из Win+R. Запрос ожидает подтверждения `ready` от живого
наблюдателя. Затем выполнить `dispatch-prepared-working-52323-203.ps1`
короткой задачей через рабочий worker. Скрипт перепроверяет идентичность
запроса, состояние установки, PID наблюдателя и доступное место. После
переключения сверить `committed`, `worker_confirmed`, фактический reconnect
1143, прежнюю историю, новую `fixture-success` и запись запуска Desktop в трее.

Наблюдатель PID 3324 подтвердил `ready` вне Job. Рабочий запрос принят в
задаче `c3dee7bc-e062-48ab-9087-bd25c5f82d86`, update ID
`0aa9c33c-b7ca-438a-9e3f-e4556a3f37a8`. Квитанция в
`.winbridge/installed-update-preflight-203/dispatch-prepared-working-52323-203/`.
Независимая квитанция подтверждает `replacing` rev 14 после отключения 1143.
Наблюдать ту же попытку через `watch-working-6f83-to-52323-203.py` в каталоге
`installed-update-preflight-203`. Он читает shared и контроллер, затем
проверяет tray, историю и один smoke по сохранённым ID. Запрос повторно
не отправлять.

Рабочий Standard `6f83b4ad → 52323c42` завершился успешно. Независимый
наблюдатель зафиксировал `awaiting_controller` rev 16, `committed` rev 17
и `worker_confirmed` rev 1. Новый set `f39f7fbe-eb89-49df-85f4-3efed276e424`,
сессия 1143 `4555cc1a-e395-4fd6-b954-48cedcb29663`. Прежняя инкарнация
`48f843d5-a748-457f-bd7b-a4cb9da56a94` сохранена. Совпали запись и весь
вывод задачи `b237d6b3-0a17-4f1c-aea6-2db458d9c624`, новая `fixture-success`
`65720bfb-9675-466b-b82b-ea9fbf1447a3` прошла с exit 0. Отдельная проверка
`8f517d2f-761b-4e9a-95b9-36c8c8cd8102` подтвердила фоновый Desktop PID 13260 и
трей для того же update ID. Основное окно скрыто. 1144 остался подключён.
Квитанция `.winbridge/installed-update-preflight-203/working-6f83-to-52323-verified.json`,
SHA-256 `125752b409fa5fa256fac13a37560b7c2fa697ae740773f29767b261bbde4f25`.
Shared `working-52323-status.jsonl` SHA-256
`aa5ae0824060cee1c74bd202d2ae9a59b5f63cc4b891fb05f519736dc5495f0c`.
Консоль наблюдателя можно закрыть. Рабочий и тестовый workers оставить
запущенными. Следующий практический приоритет — сократить ручные холодные
запуски `runtime-test` между проверками.

Снимок `winbridge-20261122T104144Z-6f83b4a-3ceb4ef4.zip`
опубликован под `WinBridge/updater-dev/sources`. Windows full
`35051c33-1f70-4bfc-a417-36fe5fd5474f` прошёл с exit 0.
Сверены 35 команд, 841 passed, 44 ignored и 73 файла. Квитанция
`.winbridge/updater-dev/20261122-104159-2cb217cc/accepted-run-info.json`.

Режим `--late-exit` прошёл в задаче
`1c5ffd4b-2a54-4c68-b306-aea18bf606bb`. Сверены 42 файла из
`WinBridge/desktop-native/20261122-105802-35bd9cbd/result`.
SHA-256 отчёта `b0ad656d21c03066f3adb9c5aacbfe41fba83062573c036ee845f658cebed912`.
При живом Desktop остался `exit_issued`, без перехода root, изменения lease
или записи abort. Тот же процесс подтверждён через 2869 мс после исходного
дедлайна. Abort принят из `candidate_verified`, lease освобождена, исходный
Job закрыт, сохранённые формы восстановлены. Фикстура вызывает общую
функцию согласования через живой mailbox исходного supervisor.
Рабочий и тестовый worker остаются доступны. Далее сквозной Standard-переход
`6472091b → 6f83b4ad` на 1144 с проверкой сохранения истории.

Сквозной Standard `6472091b → 6f83b4ad` завершился с exit 0 в задаче
`6c8e8f68-a1be-440c-9c27-b4b7b3c525b4`. Ключ
`standard-84f0f3db-1a5e-40ae-894d-59d5957b9f50`, update ID
`24dafa44-5693-45cf-899d-cb5d5afcc07a`. Root `committed` rev 17,
проекция `worker_confirmed` rev 1. Окно TEST PID 11512 вышло с кодом 0.
Комплект `386ebffe-1d1e-4122-a870-4bcc35ca5d22`, worker generation
`bd1d8f86-68aa-4ca2-b405-653eb7d699b8`, session
`557da4da-99fd-4aed-b254-f91190dba63c` на 1144. Инкарнация журнала
`1ff287d2-8010-4b5e-9ff0-ce9c7b800dba` сохранилась. Совпали запись и все
82 байта вывода задачи `04d15b67-1614-4b2d-85f0-e62da86d66c0`.
Новая `fixture-success` `a372b750-fd13-4030-97db-9443b146d4a2` дала exit 0.
Квитанции в `.winbridge/installed-update-preflight-203/save-exit-647-to-6f83-203/`.
SHA-256 `verified-transition.json` равен
`c2710a4fd435750973c437961a49762f7519daba5cfac7951e31b39862a9cc73`.
В журнале 1144 после подключения `6f83b4ad` в 10:47 EST повторных отказов
handshake на момент сверки не было. Рабочая пара продолжает работать на 1143.

Инвентаризация `45f9dadd-52a8-49ba-943a-88c056b63838` подтвердила
пустой `runtime-test`, 19,30 ГиБ на K:, живой coordinator PID 17260 той
же попытки и keeper PID 17256. Рабочий Desktop в момент проверки отсутствовал.
Под Windows `src` остался манифест `796e09c2`, а проверенный архив
исходников рабочего `67d33425` есть в `WinBridge/sources` с нужным
манифестом `b909669e970f1d6110f6110fb38e8f6447a8260bf1b1921e130e5aefa2889281`.

Перед любой новой установкой прочитать состояние этой попытки по прежнему
ключу. `exit_uncertain` требует наблюдения исходного процесса и разбора
владения. Для последующей установки нужны завершённое разрешение этой
попытки и точный исходный baseline `src`, совпадающий с manifest
запущенного worker. Использовать порядок из
[руководства оператора](guides/installed-updates.md#первые-действия-при-сбое).

### Подготовка восстановления рабочей установки

Read-only preflight `4e055e9f-b726-4f96-afce-1f0862bab05f` завершился
с exit 0. Он проверил, что все четыре EXE кандидата совпадают по размеру и
SHA-256 с комплектом успешного Standard на 1144, и сверил архив и манифест
`6f83b4ad`. Пакет кандидата в Windows лежит в
`runtime-test\update\24dafa44-5693-45cf-899d-cb5d5afcc07a\candidate`.
Квитанция `.winbridge/installed-update-preflight-203/preflight-working-recovery-6f83-203/result.json`
имеет SHA-256 `88b17513c781f206256404fed7e124ef1a20cb4dc83e5307c005a717b389f03a`.
На Windows результат сохранён в
`.winbridge\updater\staging\working-recovery-6f83-203\inputs.json`.
Проверка зафиксировала 20 039 356 416 свободных байт, хэши конфигов и
идентичность рабочего worker PID 4744, keeper PID 17256 и supervisor PID
17260. Исходный root `02ff3f32-f5db-4eeb-ad5f-d7d1c55b8495` остаётся
в `candidate_verified` rev 10, состояние Exit `exit_uncertain`. Архивирование
и переключение рабочей установки ещё предстоят.

Изолированная репетиция проекта внутри `runtime` прошла в задаче
`dcd25341-281e-4acc-8fba-c6a787d1e213`. Bootstrap требует пустой `runtime`,
а проверка конфигурации требует существующий каталог проекта. Поэтому временный
шаблон указывает на архивный каталог. После bootstrap копия проекта возвращается
в новый runtime, затем проверяется и атомарно публикуется финальный конфиг.
Только после этого запускается worker. В репетиции старый guard и архивная копия
файла сохранились, новая копия совпала по SHA-256. Worker PID 6228 открыл
свежий журнал `92bdb330-14d2-438c-ab85-3e2d2fd7dfc2`, выполнил локальный
`fixture-success` `14a62652-4840-4e46-9d79-97243cf12ba4` с exit 0 и завершился.
Рабочий root повторно проверен. Квитанция
`.winbridge/installed-update-preflight-203/rehearse-working-recovery-6f83-203/result.json`,
SHA-256 `72eeffaf20cc00de03a894c0c4a6c2a09495e77df96aae0e47bf0afd58ab88b0`.
Сценарий лежит в том же каталоге `installed-update-preflight-203`, файл
`rehearse-working-recovery-6f83-203.ps1`. Windows-отчёт лежит в
`.winbridge\updater\staging\working-recovery-6f83-203\nested-project-rehearsal\result.json`.
Репетиция покрывает порядок работы с проектом и конфигом. В ней использовались
тестовые данные и локальный IPC.

Согласованные копии обеих рабочих SQLite БД созданы через online backup API
в `.winbridge\updater\archives\working-67d33425-exit-02ff3f32-203\db-snapshots`
на Windows. Исходные процессы продолжили работу. Повторная проверка
`21d9f122-880c-405e-a8a2-e064a47453e0` открыла те же файлы отдельно от WAL,
получила `integrity_check = ok` и сохранила `backup-verified.json` в архиве.
Первая проверка ошибочно сравнивала JSON-строку `updates.phase` как обычный
текст. Сравнение исправлено через `json_extract`, снимки не пересоздавались.

- `journal.sqlite` (schema 19, 141 задача) содержит старую инкарнацию и все
  83 байта вывода исторической задачи `4bb90ed9-bd8c-44db-875f-c63f9c64a334`.
  SHA-256 `cfcbd9c16346c85b32a916cdf32575fb1c5ca69a3dc258f77037593e907ede86`.
- `updates.sqlite` (schema 27) содержит прежнее `committed` и текущую запись
  `candidate_verified` rev 10 с `exit_uncertain`.
  SHA-256 `dc33acddbb7aa9356469d9406bd8c72bcc56960f932476b248d349e8ba1eed25`.
- Квитанция `.winbridge/installed-update-preflight-203/verify-working-backup-6f83-203/result.json`,
  SHA-256 `9ebe5d789172d70b67a8c381b40b98dc4b5116cf411ba4701db574bee081f1e4`.
  В ней также зафиксированы хэши guard, конфигов, установленного набора
  и исходного манифеста. Единственный рабочий проект внутри runtime — `fixture`.

Задача `2686bb22-e221-4c4b-98b2-29006ada32cb` подготовила проверенные исходники
`6f83b4ad` в `publication` и один файл проекта (353 байта) в `project-restore`
под `.winbridge\updater\staging\working-recovery-6f83-203`. Рабочая установка
сохранила прежнее состояние. SHA-256 `cutover-plan.json`
`7475c69d4576c83f057bc39b2436595da50f328250abcf62e737ee3e39a4301e`.
В `inputs.json` по-прежнему зафиксированы исходные PID 4744, 17256 и 17260.

PowerShell-сценарий `cutover-working-6f83-203.ps1` доставлен в тот же staging.
Его SHA-256 `d54711796ea7a9b0ecd85abe566f88ebe55a64e740ca319c972b05461748e8d1`.
Задача `1261e766-c14d-4d97-8294-0de30a7b2916` проверила парсер PowerShell,
выбранный комплект, архивы БД, точный набор процессов, состояние root и копию
проекта. Применение запускается в независимой консоли за пределами Windows Job.
Сценарий завершает только зафиксированные рабочие процессы и оставляет новый
worker в этой же консоли. Тестовая пара на 1144 остаётся запущенной.
Оператору передана команда Win+R. До подтверждения запуска наблюдать текущую
сессию на 1143 и ту же попытку переключения. Если создан `cutover-intent.json`,
при сбое сначала сверить рабочие и архивные пути и записи этапов,
без повторного запуска `-Apply`.

Первый `-Apply` остановил исходные процессы, затем Windows отклонила
`Directory.Move` для `K:\_proj-26\winbridge\runtime` с `Access is denied`.
1143 офлайн, 1144 подключён. Определить владельца блокировки по этому сообщению
невозможно. Такой же отказ ранее снимался отдельным переносом после остановки
процессов и без повторного открытия старых файлов перед переносом.
[Предыдущий случай](history/updater/handoff-main203-through-2026-11-21.md).
Сценарий `resume-working-6f83-203.ps1` в `WinBridge/updater-dev/working-recovery-6f83-203`
на shared читает исходный intent и прежний план, подтверждает отсутствие рабочих
процессов, выходит из бывшего runtime перед переносом и сверяет архив после
переноса. SHA-256 `229d8a96054fde4d2dd753c93b68f3da5f9011186fee4a07a0a1d097a443dfff`.

Пользователь запустил продолжение из Win+R. Перенос прошёл, рабочий runtime
получил `6f83b4ad`, комплект `4c99427a-2ddd-4108-9d40-a479a7751b2f`,
новую инкарнацию `48f843d5-a748-457f-bd7b-a4cb9da56a94` и session
`529b3e07-9a72-4259-b8d2-9b5e6551f595` на 1143.
`fixture-success` `b237d6b3-0a17-4f1c-aea6-2db458d9c624` завершилась с exit 0.
Проверка `50f58825-5af8-4614-aaea-187f7b57d26b` подтвердила настоящий PID 19808
вне Job, установленный комплект, прежние конфиги, отсутствие незавершённого
обновления в новом журнале и обе исходные БД в архиве. Исходный worker journal
открылся с 145 задачами и 83 байтами вывода прежней fixture. В архивной updater
БД сохранён прежний `candidate_verified` rev 10. Восстановленный `runs.log`
совпал с архивным байт в байт до единственной записи о новом smoke PID 6420.
Первый verifier ошибочно ожидал неизменный `runs.log` после smoke.
Исправленный verifier доказал точное добавление этой записи. Повторный запуск
fixture для исправления проверки не потребовался.

Архив `.winbridge\updater\archives\working-67d33425-exit-02ff3f32-203`
содержит `runtime-67d33425`, `src-796e09c2`, копии `db-snapshots`,
`cutover-intent.json`, `runtime-archived.json` и `recovery-ready.json`.
Квитанция `.winbridge/installed-update-preflight-203/verify-working-cutover-6f83-203-v2/result.json`,
SHA-256 `1b8365c89222a569ae21cd730eeee5f7ad9779d8f82917cfe1f60d8e194b047f`.
Следующий этап — native full и проверка новой сборки на уже подключённой
тестовой установке. Рабочий 1143 подключён и служит runner. Сначала проверить
поведение после неполного наблюдения исходного Exit и обычный Standard на 1144.

## Небольшие улучшения проверок и производительности

1. CPU. `d6a05505` уменьшил частоту проверки пустой очереди при обычном
   запуске worker. `9c26b73f` разделил CPU по процессам на Windows.
   Ранее измерены 71–73% одного ядра у Active worker и 70–76% у WebView2.
   Новый замер на том же worker без процесса Desktop дал 39–41% одного
   ядра, очередь была пуста. [Отчёт](analysis/updater-idle-cadence-203-2026-11-18.md#замер-без-процесса-desktop--2026-11-21).
2. Диск. `e4518b94` добавил общий отчёт. На K: свободно 21,97 ГиБ,
   69,65 ГиБ в workflow-validation и 16,23 ГиБ в отдельном cache.
   Позже из завершённого companion-прогона удалено 5,17 ГиБ логических
   данных компилятора. После последнего `updater-dev` свободно 20,85 ГиБ.
   [Отчёт](validation/validation-storage.md#общий-отчёт-для-рабочей-установки-203--2026-11-21).
3. Диагностика. `e4246415` добавил `journal desktop-timing UPDATE_ID`
   и корреляцию событий Desktop. Прошли 13 тестов журнала и MSVC check
   updater. Windows full `fc4f5009-a01c-48ac-aaf5-e6671baa61eb` прошёл
   36 команд, 838 тестов, 44 ignored. В режиме чтения по рабочему ID
   получена [хронология](guides/installed-updates.md#результат-на-рабочей-установке-203).
4. Исторические квитанции перенесены из текущего handoff в архив.
   Убрана повторная линковка `winbridge-worker --lib` из Windows full.
   Прежний JSONL подтвердил один и тот же EXE уже в стадии unit-тестов.
   Принятый full продолжает проверяться по неизменному профилю своего архива.

Верифицированная квитанция full находится в
`.winbridge/updater-dev/20261121-234405-e4223fc1/accepted-run-info.json`.
Full собирает все компоненты и запускает свой набор тестов. Сквозная замена
runtime проверяется отдельным сценарием. [Профили](guides/updater-development.md).

## Следующий список небольших улучшений

1. Убрано повторное чтение stdout/stderr у выбранной завершённой задачи.
   Статус по-прежнему показывает удаление вывода по retention. Измерить
   эффект при открытом Windows Desktop и в tray. Опрос состояния подготовки
   Desktop в простое теперь раз в секунду при подтверждённой подписке.
   Событие Save начинает подготовку сразу и возвращает опрос каждые 250 мс.
   [Детали](analysis/updater-idle-cadence-203-2026-11-18.md#выбранная-завершённая-задача-в-desktop).
2. В `5cd333ac` убран повторный обход трёх путей состояния Active worker.
   Планировщик переиспользует итоговый список workflows под той же
   блокировкой, а в пустой очереди выполняет один запрос вместо трёх.
   CPU-пробник теперь сохраняет состояние основного окна Desktop на
   обеих границах измерения. Пустая очередь, отсутствие Desktop и резерв
   `source_held` подтверждены в новом замере. `c5c9b4fb` добавил опциональные
   тайминги планировщика, watchdog и сверки файлов, прошли 32 проверки
   lifetime и MSVC all-targets. `686c461f` убрал опрос heartbeat каждые
   100 мс. Прошли шесть тестов сети/IPC и проверка сессии, тайм-аута
   и переподключения на реальном loopback controller. Следующий замер
   сравнит стабильные окна Active.
   [Детали](analysis/updater-idle-cadence-203-2026-11-18.md#повторная-сверка-файлов-active-worker).
3. Для цепочки проверок добавлен `--keep-query-copies`. Выбор сохраняется
   в квитанции задачи, а отчёт проверяется на сохранение копий. Под lease
   очищен один подтверждённо завершённый legacy cache. Дальше сверять
   устаревшие кэши по отчётам и использовать этот же порядок. Точные EXE
   Desktop из `08477394` и `875ca1f1` нужны для парного замера CPU.
   Сценарий `scripts/validate-desktop-idle-native.py` использует эти EXE
   с одним локальным worker и проверяет видимость окна и завершение
   каждого тестового дерева. Команды пользователя для прогона не требуются.
4. Хронология и лог выделили 9,15 с до подтверждения Desktop reservation и
   4,94 с между отправкой Save и ответом. Следующий шаг по Save/Exit —
   отдельно измерить проверку полномочий и IPC в этих двух участках.
   В `08477394` live-проверка использует уже хешированный и удерживаемый
   EXE Desktop, проверяя имя и файловую идентичность. В журнале supervisor
   теперь виден запас времени до и после первой проверки полномочий Save.
   27 целевых тестов Debian и MSVC all-targets прошли.
5. Читатель длительностей поддерживает раздельные `stdout` и `stderr` Windows
   full. В прогоне `e4246415` две самые длительные группы заняли 621 с тестов.
   Новые отчёты в этих группах фиксируют интервалы между строками результата
   последовательных тестов. После получения первого такого отчёта выбрать
   долгие повторы подготовки для точечного замера и оптимизации.

### Windows full и проверка Save/Exit для `08477394`

Task `347f6620-4333-4fa0-b400-1b737bcf2f74` завершился с exit 0.
Сверены 73 файла отчёта, 35 команд, 839 тестов прошли, 44 ignored.
Пройден Windows-тест
`artifact::tests::held_process_image_name_matches_the_original_object_only`.
Проверенные EXE из снимка `winbridge-20261122T001705Z-0847739-e8558d53.zip`
сохранены через `--keep-query-copies`. Квитанция full находится в
`.winbridge/updater-dev/20261122-001715-0f175be0/accepted-run-info.json`.
Свободное место на K: после full составило 27,17 ГиБ.

Изолированный GUI-прогон Save/Exit на этих EXE, task
`da12a3c1-0f7b-4475-8009-95cdde4b402c`, завершился с exit 0. Сверены
42 файла. Подтверждены Save, физический Exit, запрет открытия до Release,
восстановление сохранённой формы при повторном запуске, работа worker после
закрытия окна и завершение всех тестовых Jobs. От записи admission до
подтверждения Save прошло 4815 мс, от Save до физического Exit 2613 мс.
На момент Exit оставалось 22572 мс исходного срока. После прогона на K:
свободно 23,91 ГиБ. Тестовые окна закрылись. Повторная сверка той же квитанции
выполняется с Debian:

```bash
python3 scripts/validate-desktop-prepare-native.py --observe \
  .winbridge/desktop-native/20261122-023448-8fd0556b/accepted-run-info.json
```

### Windows full и Save/Exit для `875ca1f1`

Full `fc7c9386-4f96-4264-a3cf-660d18eb3b69` завершился с exit 0.
Сверены 73 файла, 35 команд, 839 тестов прошли, 44 ignored. Снимок
`winbridge-20261122T024231Z-875ca1f-5d4af408.zip`, квитанция в
`.winbridge/updater-dev/20261122-024254-89ec6726/accepted-run-info.json`.
После full на K: свободно 22,57 ГиБ.

Замеры результатов сверены с stdout для 673 тестов updater и 44 тестов
worker update control, включая ignored. Самый длинный интервал updater
составил 31,47 с у `crashes_before_receipt_or_handoff_never_start_effects_or_replay`.
У read-only `reentry_sql_snapshot_refuses_changed_closed_receipts_owner_and_parent`
интервал 19,28 с. В Worker самая длинная строка заняла 8,73 с у
`source_preparation_actor_stays_responsive_and_never_replays_dispatch`.
Это интервалы поступления строк, включая задержку вывода.

GUI task `431819d9-f542-4e40-b7da-808a3c465bfc` завершился с exit 0.
Сверены 42 файла, сохранение и повторное открытие формы подтверждены.
От admission до Save прошло 4668 мс, от Save до физического Exit
3173 мс. До срока оставалось 22159 мс. Тестовые процессы завершились,
на K: свободно 21,75 ГиБ. Повторно сверить ту же квитанцию:

```bash
python3 scripts/validate-desktop-prepare-native.py --observe \
  .winbridge/desktop-native/20261122-025938-ad874ecb/accepted-run-info.json
```

После GUI прошёл CPU-замер на пустой очереди без процесса Desktop.
Второй по времени SQL-тест теперь использует один исходный read-only журнал
для десяти ошибок входных данных. Все десять отказов, проверка закрытия
транзакций и успешное чтение исходного состояния прошли в целевой группе
Debian. Windows `updater-dev` для снимка
`winbridge-20261122T030426Z-9069042-2fe0036b.zip`, task
`515fd4c0-a2a7-4064-a007-82f0fbe42018`, завершился с exit 0. Квитанция
`.winbridge/updater-dev/20261122-030458-1fb5163a/accepted-run-info.json`.
Сверен 31 файл отчёта, 15 команд, 753 теста прошли, 43 ignored.
Интервал результата SQL-теста уменьшился с 19,28 с до 1,93 с.
Автоматическая очистка удалила три копии EXE объёмом 58,08 МиБ.
После прогона свободно 20,85 ГиБ на K:. Изменение запросов workflows
включено в снимок. Следующий замер сравнит эффект этой правки на CPU.

### Windows-проверка счётчиков resident worker

`updater-dev` для `f5f0ed3c` завершился с exit 0, task
`bbc33546-1f02-4fd6-a084-c09c00867adf`. Сверен 31 файл отчёта, 15 команд,
754 теста прошли, 43 ignored. Свободно 20,27 ГиБ на K:. Снимок
`winbridge-20261122T032415Z-f5f0ed3-14d3b87a.zip`, квитанция
`.winbridge/updater-dev/20261122-032424-146e4eb1/accepted-run-info.json`.
Тест `active_scheduler_watchdog_and_state_pins_sample_native_thread_cpu`
прошёл в группе `worker-activation-lifetime`. Подтверждено чтение реальных
Windows-счётчиков на планировщике, watchdog и сверке файлов в локальной
службе с тестовым keeper. Та же фикстура прошла на Debian без CPU-счётчиков.
Замер фактической нагрузки установленного Active остаётся отдельной задачей.

### Windows full для нативного монитора Desktop

Прошёл task `63174626-26bf-4c0f-8506-4a70ec993b51` из снимка
`winbridge-20261122T033233Z-7d128ac-c7a8fa4a.zip`. Квитанция
`.winbridge/updater-dev/20261122-033948-9171be3f/accepted-run-info.json`.
Сверены 73 файла, 35 команд, 840 passed, 44 ignored. На K: после
проверки 18,45 ГиБ. Копии EXE сохранены через `--keep-query-copies`.

На этих же EXE прошёл нативный Save/Exit через
`validate-desktop-prepare-native.py`, task
`e329e132-8945-4704-b249-ef9999e20b16`. Сверены 42 файла из
`WinBridge/desktop-native/20261122-035752-924a747b/result`. Квитанция
`.winbridge/desktop-native/20261122-035752-924a747b/accepted-run-info.json`.
Подтверждены сохранённое состояние, физический Exit исходного Desktop,
drain и завершение тестовых процессов. Рабочий worker остался доступен.

Сквозная замена runtime и рабочая попытка с `exit_uncertain` остаются за рамками
изолированных прогонов.

## История и контекст

- [Рабочие и тестовые прогоны updater 11–21 ноября](history/updater/handoff-main203-through-2026-11-21.md).
- [Прежние квитанции .203 до 10 ноября](history/updater/handoff-main203-through-2026-11-10.md).
- [Общий план U0–U4](plans/worker-self-update/README.md) и [roadmap](roadmap.md).
- [Архитектура](architecture.md), [UX](ux.md) и [оглавление](README.md).

## Launcher тестового worker (.203)

Первый этап добавил отдельный `winbridge-test-launcher.exe`. Он принимает
`serve`, `start LAUNCHER_PID RUN` и `status LAUNCHER_PID RUN`. Канал локальный
и доступен текущему пользователю. Launcher запускается вне Windows Job и
управляет только установленным тестовым worker в `runtime-test` с портом
1144. Квитанция лежит в `.winbridge/updater/test-launcher-203/run.json`.
Она резервирует номер до запуска процесса. Повтор текущего номера возвращает
состояние того же запуска, а неизвестный исход оставляет каталог занятым.

На Debian прошёл тест переходов квитанции. Windows-бинарник прошёл
`cargo check` для `x86_64-pc-windows-msvc`. Следующий этап добавит штатную
остановку с подтверждением владения процессом, а затем проверку остановки
после перехода на keeper. Два сквозных прогона на Windows ещё предстоят.

Второй этап добавил `stop LAUNCHER_PID RUN` для холодного worker. Launcher
запускает новый worker в отдельной консольной группе через
`serve-test-launcher`. Этот режим доступен только выделенному Windows
экземпляру на 1144. Перед штатной остановкой launcher сверяет владельца
локального канала с исходным процессом и читает незавершённую работу в журнале.
После выхода проверяет код завершения, журнал и освобождение `worker.lock`.
Если подтверждения расходятся, квитанция остаётся `indeterminate`.
Проверку надо выполнять после завершения отправки задач на тестовый экземпляр.

Тест квитанции и MSVC `cargo check --bins` прошли. Для первого живого прогона
собрать launcher и установить совместимый тестовый worker через штатный
пакет. Текущий `52323c42` не поддерживает `serve-test-launcher` и уже работает
под keeper. Его остановку и установку следующей сборки проводить отдельным
подтверждённым тестовым переходом. После этого один раз запустить launcher
в отдельной консоли вне Job. Следующая реализация должна связать
переход Standard с исходным run и подтверждать освобождение именно его
keeper и Job. На Windows ещё надо проверить штатную остановку, повтор
`start` с тем же PID и второй цикл с переходом Standard.

Третий этап реализовал `stop LAUNCHER_PID RUN UPDATE_ID` после Standard.
Использовать UUID подтверждённого обновления. Launcher сверяет сохранённую
привязку обновления с исходным процессом, проверяет текущий контекст
журнала тестового worker и живое членство преемника в его Job. Он завершает
только подтверждённый тестовый keeper и ждёт выхода обоих процессов,
освобождения Job и блокировки журнала. При неизвестном исходе повтор
остановки не выполняется. Рабочий runtime и Desktop в этот сценарий не входят.
MSVC `cargo check --bins` прошёл. Подтверждение на Windows остаётся открытым.

Для чтения полного графа Standard launcher использует тот же размер стека
8 МиБ, что и основная команда worker. Проверки теста квитанции, форматирования
и MSVC `--bins` повторены после этой правки. Инструкция с одним запуском
консоли находится в [руководстве по разработке](guides/updater-development.md#launcher-тестового-worker-на-1144).

Windows `updater-dev` для снимка `4c0d6486` принят рабочим worker как
`f45acf69-f1a9-406f-b89f-32c420fdd354`. Квитанция
`.winbridge/updater-dev/20261122-222626-1989ed4a/accepted-run-info.json`.
Снимок предшествует правке стека. Для приёмки использовать launcher с
последней правкой. Этот прогон не меняет ни одну установку. Для проверки на
1144 есть рецепт проекта `fixture` с именем `fixture-success`.

Для первой установки в тестовый слот опубликован пакет со свежей правкой
и собранным UI:
`WinBridge/updater-dev/sources/winbridge-20261122T222934Z-385ff3a-add82c82.zip`.
Commit `385ff3ac6bba33f769fa34a206e9453173c346ee`, SHA-256 архива
`78444f59b5ee3cb911b193c1c025209013c23a9d788dc9b12993e50a83e92fd7`,
SHA-256 манифеста
`f715c1a0c12f7b34d5939c5e4e6d0ace5edb868fb85d5aee1802af3569df016f`.
Подготовить headless Standard для 1144 по руководству
[установленных обновлений](guides/installed-updates.md#подготовка-запроса-из-опубликованного-zip).
Разместить launcher из сборки этой ревизии вне заменяемого runtime.
После установки освободить только подтверждённый тестовый cohort.
Затем понадобится однократный ручной запуск launcher. Тестовый Desktop
держать закрытым, рабочий worker оставить запущенным для локальных команд.

Headless запрос на установку `52323c42 → 385ff3ac` в 1144 подготовлен
командой `prepare-windows-installed-update.ps1`. Task
`6f2232a9-42f9-459b-9dcc-6f52fc755211` завершился с exit 0.
Ключ `standard-3869be7f-8681-4201-954e-b16345106b5a`. Файл
`K:\_proj-26\winbridge\.winbridge\updater\staging\test-launcher-385ff3ac\request.json`.
Локальная квитанция
`.winbridge/installed-update-preflight-203/prepare-test-launcher-385ff3ac/result.json`.
Подготовка не запускает обновление. Фиксированный вызов сохранён в локальном
`.winbridge/installed-update-preflight-203/apply-test-launcher-385ff3ac.ps1`.
Перед отправкой проверьте текущую сборку 1144, состояние journal по этому же
ключу и завершение нативной задачи `f45acf69-f1a9-406f-b89f-32c420fdd354`.
Если запрос уже принят, продолжайте читать исходный ключ, сохранив прогон.

Windows `updater-dev` для `4c0d6486` завершился с exit 0. Проверены
16 команд, включая нативную сборку всех worker-бинарников. Свободно
15,98 ГиБ на K: после прогона. Отчёт
`WinBridge/updater-dev/20261122-222626-1989ed4a/result/report.json`.
Это проверка сборки и существующих тестов, отдельные два запуска launcher
на Windows ещё впереди.

Запрос Standard для 1144 **отправлен один раз**, task
`bc228c42-f058-45df-ab05-ada61773b735` завершён с exit 0.
Исходный PID 8508 вернул `admitting` для подготовленного ключа.
Квитанция `.winbridge/installed-update-preflight-203/apply-test-launcher-385ff3ac/result.json`.
Наблюдатель этого же ключа принят как
`49a94f9f-0c71-45d7-98f9-2e1ec48659e1`. Возобновить чтение результата:
`python3 .winbridge/installed-update-preflight-203/native-test-task.py observe-test-launcher-385ff3ac`.
Установка и первый запуск launcher подтверждаются отдельно.

Для второго цикла подготовлен отдельный Standard пакет
`WinBridge/updater-dev/sources/winbridge-20261122T224509Z-f331314-a385a6d9.zip`.
Он добавляет `winbridge-test-launcher.exe --version`. Commit
`f331314295e39c919be2aa66885ff3026806922d`, SHA-256 архива
`62d774bd52de3360640dfe8db7c13b0ffd1609fc57cf2b6c54a2e9de2e35df40`,
SHA-256 манифеста
`221d7d54503e98a223b833fe3e7f79cb91f3edfb391a6a56248c49e0e82c6c2f`.
Не подавать запрос на этот пакет до первого цикла и запуска второго run.

Наблюдатель установки `385ff3ac` исчерпал 10 минут после `quiesced`.
Последующее независимое чтение `fc8f05a1-3071-48bf-b809-f78772d23316`
подтвердило `verifying_local` rev15 для ID
`2a9c2157-8be1-4ef2-b90b-f8603c352ac1`, замену пяти файлов и активного
supervisor PID 12800. Повторное обновление не отправлялось.

Установка `385ff3ac` подтверждена. На 1144 подключён PID 4064,
birth `134398616735290926`, generation
`d218fba7-f9d7-40ee-b440-d4a7c8d5c329`, session
`c6adff9b-1444-423b-92e4-13886356ade4`. Incarnation сохранился
`1ff287d2-8010-4b5e-9ff0-ce9c7b800dba`, операция committed, maintenance
доступен. Keeper PID 12800. Рабочий 1143 продолжает обслуживать задачи.
Квитанция `.winbridge/installed-update-preflight-203/stage-test-launcher-copy-385ff3ac/result.json`,
task `0ba1315e-34f5-473e-9372-e24994c19799`.

Launcher скопирован из проверенной сборки в
`K:\_proj-26\winbridge\.winbridge\updater\test-launcher-203\winbridge-test-launcher.exe`,
SHA-256 `5dd1fe69868a10487b077214237e4a9e1be44c444003bcbff032d8e7b956de86`.
Первый сценарий копирования остановился до записи из-за преобразования
даты в PowerShell. В повторе дата сравнивалась как `DateTime` в UTC.
Запрос на одноразовый Win+R отправлен пользователю. Пока окно launcher
не подтвердило готовность, начальный test worker под keeper оставлен
запущенным. После готовности подтвердить пустую квитанцию launcher и
освободить именно bootstrap keeper/worker. Затем два цикла из руководства.

### Первый холодный цикл launcher

Windows launcher PID 7088 принял run 1 и запустил worker PID 9952.
Повтор `start 7088 1` вернул ту же квитанцию. Старая пара keeper/worker
завершена штатной тестовой процедурой. Квитанция запуска
`.winbridge/installed-update-preflight-203/first-test-launcher-cold-385ff3ac/result.json`,
task `62ce9cc3-5fa6-4288-ae5a-cc90a54fdc7d`. Контроллер на 1144 подтвердил
новое поколение `af90a414-ce22-448a-81e1-bcdb1602a5ca` и прежнюю incarnation.
`fixture-success` task `5251cede-d26c-48ca-a33c-b3f7dc97c6e5` завершился
с exit 0 и ожидаемым stdout/stderr.

Первый `stop` task `650bf1b4-4c61-494b-8cfd-50f04b2f5ee0` вернул отказ
до остановки. Read-only SQLite был передан методу, защищённому writable
guard. Launcher оставил run 1 в `started`, PID 9952 не тронут. Исправление
использует одну read-only транзакцию для существующих счётчиков блокировок
и активной update lease. Регрессионный тест проверяет пустой журнал и
отказ с принятой задачей. Тест и MSVC `cargo check --bins` прошли. Нужны
нативная сборка launcher и повтор двух циклов.

Нативный `--version` первого исправленного EXE показал `unbound-library`.
В `364148cd` CLI переведён на executable-owned build identity. Повторный
целевой Windows-сборочный task `96987790-ffeb-436b-a433-d0aec1ed8a6c`
завершён с exit 0. Нативный `--version` показал правильный commit. Тест
read-only SQLite ранее прошёл на Debian, MSVC bins с исправлением также прошёл.

Тестовый PID 9952 выведен из работы. При переключении старого launcher
PowerShell после `FreeConsole` отказался вызывать новый процесс из-за
недействительного консольного handle. Отдельная команда
`afeaebdd-fd07-46f9-bc12-f229d4c45c21` подтвердила отсутствие процессов
в `runtime-test` и доступность `worker.lock`, остановила старый launcher
PID 7088 и установила исправленный EXE. Предыдущая квитанция run 1 и EXE
в `.winbridge\updater\archives\test-launcher-385ff3ac-run1`.
Новый EXE по прежнему пути, SHA-256
`7f1ba410543dbc28107fa23b97412b47fb7c9103279b7087eb12aba0992d4a05`.
Windows ждёт нового ручного запуска launcher вне Job. 1144 сейчас offline,
1143 подключён. Worker в `runtime-test` пока `385ff3ac`, совместим
с исправленным launcher. Следующие run использовать номера 2 и 3.

Для Standard во втором цикле использовать пакет с обоими исправлениями
`WinBridge/updater-dev/sources/winbridge-20261123T020531Z-364148c-548c4d64.zip`.
Commit `364148cd0016d8fda2d868717c3cb38ceb6e40c3`, SHA-256 архива
`39efa76a1d19e15d147b38dad04fe715bb6fd1ba711eebc47c5fd8994df437f8`,
SHA-256 манифеста
`efbd460b0f90d30aad5b5009ce341f01820b2a1cb0cfccbe8cf5283659e2e01e`.

Исправленный launcher PID 10772 прошёл холодный цикл run 2. Старт и его
повтор вернули PID 15180. Fixture task
`0d8c9b74-9129-4ff7-833f-2c84490b791b` завершён с exit 0 и ожидаемым
stdout/stderr. Stop task `9ba28000-4925-45c7-b737-ca21de834e86` вернул
`stopped` с тем же PID. Контроллер подтвердил разрыв этого подключения.
Квитанции в `.winbridge/installed-update-preflight-203/test-launcher-run2-*`.

### Второй нативный цикл с Standard

Run 3 на том же launcher PID 10772 получил исходный worker PID 13696,
birth `134398734174457083`. Повторный start вернул этот же PID. Fixture
task `27f3ff06-7abc-459e-aadd-c5dbdc69f552` прошёл после подключения 1144.
Headless Standard `385ff3ac → 364148cd` отправлен ровно один раз.
Ключ `standard-ca339940-6660-4119-9a40-03d1a486e9ff`, task
`f79d888c-fb4c-4dea-8446-aa3e7b79c6d1` вернул `admitting`.
Путь запроса
`K:\_proj-26\winbridge\.winbridge\updater\staging\test-launcher-standard-364148cd\request.json`.
Наблюдатель task `b1f9f132-76ef-490a-a447-3e9c01109321`.
Квитанции и наблюдение в `.winbridge/installed-update-preflight-203`
под именами `apply-test-launcher-run3-364148cd` и
`observe-test-launcher-run3-364148cd`. После committed и готовности 1144
вызвать `stop 10772 3 UPDATE_ID`, сверить сохранённую историю и выход
преемника с keeper. Рабочий worker остаётся на 1143, GUI для теста не нужен.

Второй цикл завершён. Update ID `900d7231-b86d-4974-ac21-30f594229304`
перешёл в `committed`. Новый worker PID 11932 подключился к 1144 с session
`68f74770-ebc1-47a7-8d09-c79129b55a68`. На новом worker доступны maintenance
и тот же journal incarnation. Обе задачи до обновления сохранили записи и
вывод. Новый fixture task `9a69bb0b-16a8-4043-9e2e-1a797c87968b` прошёл
с exit 0. Исторический ответ management сохранил сообщение об ожидании
подтверждения. Фактический запуск и готовность проверены по новому
соединению, maintenance и fixture.

`stop 10772 3 900d7231-b86d-4974-ac21-30f594229304` вернул
`stopped` для исходного PID 13696. Launcher подтвердил выход преемника
11932 и keeper 6052 и освобождение их Job. Независимая проверка показала
ноль процессов из `runtime-test` и свободный `worker.lock`. Task
`da5cc385-1b15-4d79-8f3b-dc7e01a516e0`, квитанция
`.winbridge/installed-update-preflight-203/test-launcher-run3-stop-364148cd/result.json`.
Контроллер 1144 слушает, тестовое соединение завершено. Рабочий 1143
подключён и обслуживает задачи. Можно закрыть консоль launcher.
При следующем запуске launcher продолжить с номера 4 или выше.


## Checkpoint до завершения fixed production migration

Состояния ниже исторические; актуальный результат — в handoff.

# WinBridge: текущая точка продолжения

Актуально25 ноября2026, .204. Апдейтер: проверены сбой helper → отмена →
успешное GUI обновление → возврат предыдущей версии с сохранением новых данных.
Простое исправление cold restart также прошло Windows-проверку.
[Результаты и времена](validation/helper-build-recovery-204-2026-11-25.md).

## Текущая работа: восстановление и normal IPC

**Production после offline rollback работал CE; сейчас идёт fixed migration.**
Возвращён прежний worker/source `ce59138b`, generation
`ad6c572f-444d-42ea-ba11-4778a58f9f39`, incarnation48f843d5 прежняя.
Текущие374 tasks/4576 output rows сохранены; контрольный task54e6e45a после
старта вернул прежние786 bytes/SHA21bd6cb3... Через восстановленный worker также
прошла новая задача21741aba (остановка recovery runner/возврат policy).

Неудачная попытка `e964b28d-4995-4361-9cdd-7dad77143718` не объявлена committed.
Архив текущих данных/файлов/source, guard и management attempt:
`K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-e964-204-20261125T184049370732Z`.
Возвращён **только updater control** snapshot restart-204-20261125: schema27,
два committed root; текущий worker journal19 и authority8 до нового старта
сохранены, matching lease e964 quiesced4→released5. Нельзя восстанавливать старый
worker DB. Пользователь отдельно разрешил rollback и временный recovery runner.
Initial apply остановился из-за незакрытого Python SQLite connection; отдельное
продолжение подтвердило закрытие файлов на Windows и завершило тот же откат.

Recovery завершён. Launcher6084/run10 штатно stopped, trackedUpdates=[], locks
освобождены; generated fixture config восстановлен **байт в байт**, SHA79737a8a...
`allowDirectCommands=false`. Test worker9244 остановлен; launcher6084 оставить
ready для будущего run11. Bootstrap завершил однократный старт CE вне Job;
его окно можно закрыть, рабочую консоль worker оставить открытой.
Production Start e05 НЕ повторять; рядом со state сохранён `external-recovery.json`:
`.winbridge/installed-updates/e05dade5-665b-4ef8-9e7e-110e6b735399/`.
Исходный state/ошибка сохранены как история, не возобновлять старую операцию.

**Причина e964 и исправление.** На starting-local-service normal IPC response189083
bytes прочитан supervisor client с64KiB limit вместо штатного1MiB. Новый writer
уже открыл DB, но до controller/Active не дошёл. Supervisor12652 остановлен по
проверенному original handle/birth/image; activation Job был пуст.
Ветка `fix/activation-normal-ipc-204`, commitd1024cc4: normal pinned client с прежними
PID/same-user проверками и deadlines; private supervisor framing не изменён.
После ревью переведён и V8 delivery в runtime_replacement/activation_finalization.
[Доказательства и пределы проверки](validation/activation-normal-ipc-204-2026-11-25.md).

- Локально740 Rust executions updater-dev прежнего17-command profile,
  15 transport tests,38 profile runner tests; fmt/scaffold484 и MSVC Clippy прошли.
- Новый profile добавляет3 regression tests worker-normal-ipc (18 commands).
- На Windows actual3 tests passed: большой output192KiB raw без усечения,
  wrong PID до отправки, >1MiB reply без retry. Build77,137s, tests0,14s.
  Source d1024cc4, native task19b17650; report
  `WinBridge/recovery-e964-204/normal-ipc-native-report.json`.
- Первая native сборка остановилась на rustup network check; повтор использовал
  установленный direct toolchain rustc1.97.1, без firewall/global config изменений.
- V8 follow-up проверен компиляцией Windows MSVC, не новым native full update.
  Исправленные worker/updater **ещё не установлены**. Main33 не повторялся.

Далее: подготовить полный clean source package с исправлением, проверить actual
обновление в тестовом runtime до новой production попытки. Учесть, что cold CE
запускает установленный CE updater, а не автоматически incoming helper; нельзя
считать первую cold migration исправленной одним лишь новым ZIP. Не удалять
историю/вывод ради прохождения проверки. Рабочий runtime пока оставить CE.

## Bootstrap выполнен: fixed native update run12 прошёл

**Пользователь запустил пакет; повторно Execute не вызывать.**
Shared `activation-normal-ipc-204-20261125/reset-cycle11-completed.json`:
старый run11 целиком архивирован, launcher2948/run12 запустил fresh D1024 worker17464;
actual .204:1144 connected, новый incarnation7032e8c9-3d22-4319-954d-159b65e2b754.
Рабочий CE runtime не менялся. Launcher и bootstrap18624 оставить работающими.
Bootstrap ждёт проверенную поставку production; production-start-ready.json
**ещё не публиковать**, установка исправления ещё не выполнена.

Run12 D1024→2de запущен **один раз**, root40542a83-461f-40e7-8e11-53031e65ed64.
Operator state `.winbridge/installed-updates/8601dfdd-4750-498a-afaf-dd7584618a6e/state.json`;
наблюдать ту же попытку, Start не повторять. До Start создан fixture-flood task
49539eaf-388d-4cc8-a4f7-01baa751948a:2,097,181 bytes, SHA256
1e5da44b00557c8c6fb879cadd42b4547ae7c0412e2adf5cda7a9e3e3a05b3ef.
Весь TaskRecord/output сверены: без изменений; новая задача2bb9f52e прошла.
Operator подтвердил committed/worker_confirmed/keeper, новый generation09847485
actual1144 connected. Successor tracked, затем owned stop всей цепочки run12 и
reconcile completed guard прошли. Время стадий587,715s, сборка175,191s,
замена файлов131,042s; `run12-stage-times.json` в shared.

**Идёт первая рабочая fixed-files migration**, Start не повторять:
независимый test launcher2948/run13 worker13204, тот же7032 journal.
Generated fixture policy временно direct=true для legacy migration; вернуть
байт в байт `production-fixed-migration-runner-204-20261125/original-generated-fixture.json`
(SHAc00c690e...) после owned stop run13. Обе Windows rehearsal3 проверки сохранения
данных/collision/image refusal и readonly preflight прошли.
Apply task042a59f3-7396-485a-a381-8e6b876ce268 штатно остановил CE по original
handle, но PowerShell native запуск Python после FreeConsole получил invalid
console handle до создания installer process. Runtime/data ещё не менялись.
Отдельное продолжение task6d056790-ec00-4a63-ad5e-1b93320b73e9 использует
ProcessStartInfo с явными redirected streams, без повторной остановки или Apply;
проверяет отсутствие files-install-intent до первого installer invocation.
контекст `.winbridge/review-204-2026-11-23/execute-production-fixed-migration-204-20261125`.
Локальный stage `.winbridge/updater/staging/production-fixed-first-migration-204-20261125`.
До результата **не повторять Apply**, смотреть его task/intent/receipt.
Сценарий штатно останавливает exact CE worker2932, архивирует текущие файлы/source
и consistent SQLite backups, сохраняет обе исходные DB, installation/scope/config,
заменяет только verified binaries/manifest-owned source. После native verify-runtime
публикует сигнал уже ожидающему bootstrap18624 для однократного старта вне Job.
Это явный разовый перенос старого actor; updater roots/commit не подделываются.

Ревью normal client обнаружило оставшийся скрытый3s connect budget busy pipe;
исправлено наследование полного caller budget без повторения запроса. Launcher
idle-query тоже переведён на normal client (private control framing прежний).
Linux4 normal IPC tests, Windows MSVC Clippy и actual Windows5 tests прошли
(source226d943a, normal-connection-budget-v3-report.json). Running launcher7da не заменялся.

Локальный план/script:
`.winbridge/updater/staging/reset-cycle11-fixed-launcher-204-20261125` на Windows.
Plan SHAb9e8f84d59c915a95fd25d586e448d8d45e489afaba5ca1500dc15f0945dd4c0,
script SHAaca3f1c6b1f0f6b2ccbde16751ccb4d3c04645733f0dd61a807903793e5e5d9a.
**После доставки пользователю эти файлы не изменять/не повторять Execute.**
Default inspect и PowerShell parser прошли (taskaa528f3e); actual Job empty,
quiescent, exact owner/launcher stamps/images и candidate verified. Script извне
Job сохранит весь run11 runtime/неизменённую старую квитанцию, остановив только
owner11636 и launcher6084 по retained exact handles. Обычный Root commit/recovered
не подделывается. Затем fresh D1024 baseline и новый launcher/run12. Старый
launcher не умеет VerifyingLocal, поэтому требуется один новый запуск вне Job.

Новый launcher **собран и проверен** из7da12a3f:
image `K:\_proj-26\winbridge\.winbridge\updater\staging\early-recovery-launcher-7da12-204-20261125\winbridge-test-launcher.exe`,
SHAd6a7b846bf7696fe0f74fa5aa1accec845271122494bf139dea36078f800ca41.
Actual Windows10 launcher tests +4 transport tests passed; slow normal reply4s
новый client принимает, старый3s отказывает. Legacy capability refusal до send
подтверждён; receipt старого server не изменился. Новый server запущен; actual ранний Recover ещё не подтверждён. Обычный stop/ownership guards не ослаблены.
Новый optional recoveryRootPhases исключает отправку неподдерживаемого Recover.

Квитанцию user запуска читать в shared
`WinBridge/activation-normal-ipc-204-20261125/reset-cycle11-completed.json`, затем
проверять actual1144/PID/sourceD1024. **Fresh journal context будет новым**: helper
normal-ipc-fixture.py обновлён на live baseline7032e8c9; старый1d context
не использовать для новых submit. Старые task
proofs лежат в архиве, не считать их частью новой базы.
Bootstrap окно остаётся ждать production-start-ready.json до8h; не закрывать его
и новый TEST launcher. Это одноразовый starter **только** фиксированного production
source2de5d672/manifestbc026b1c после отдельной проверенной legacy установки;
сам bootstrap production files/DB не меняет. Пока этот signal **не создавать**:
сначала actual fixed-baseline update с большим output, ревью и проверенная
подготовка first production migration с сохранением нынешней worker DB/identity,
всех прежних roots и config. Source2de полный архив уже подготовлен ниже.

## Native run11: отказ старого actor, восстановление требуется

Launcher6084/run11 indeterminate; original worker15500 exited. Test update
C21→d1024 остановился на starting-local-service: **Supervisor IPC timeout**.
Old C21 actor использует supervisor3s для normal IPC; small fixture устраняет
большой output, но не timeout. Worker нового поколения завершён, supervisor11636
жив и сохраняет root. Production CE/1143 не затронут и работает.

State `.winbridge/installed-updates/e5b9ca5f-48f7-48d7-99ba-8c54e4182956/state.json`,
key standard-16df4b26-5667-4919-bab3-431da6305015,
root982614f0-f963-494c-b879-db69ac355022/verifying_local, revision15.
Start5244ba46 issued ONCE. Debian observerPID28870 остановлен SIGTERM после
подтверждённого coordinator indeterminate; Windows update не отменялась.
Не повторять Start и не возобновлять этот observer для нового обновления.
История теста остаётся в runtime; tiny taskd6c6e6ae succeeded/82bytes/SHA47612d7f.
Configc00c690e... содержит только добавленный recipe fixture-flood, direct=false;
исходный config797... сохранён в recovery-e964-runner-204/config-backup.json.

Подготовлен fresh fixed baseline d1024 ВНЕ runtime, с cache reuse Rust0,86s /
desktop1,83s. Bootstrap plan:
`K:\_proj-26\winbridge\.winbridge\updater\staging\fixed-cycle12-baseline-204-20261125\bootstrap-plan.json`.
Candidate report SHAd20dde7aa106ce87c2f2414a799097a1e99e98ab511ba71c4404e866a4b01b4e.
Original compiler/Job completed/succeeded/cleanupVerified/empty подтверждены.
Но `recover-windows-test-runtime` (task02f4c259) получил отказ command004:
**Standard update is not the eligible successor**. Старый launcher разрешает
recover только AwaitingController, а текущий root VerifyingLocal. Файлы и журналы
не переносились, recover оставил original run11 indeterminate. Не менять root
на AwaitingController/committed ради обхода. Нужны честный offline archive после
physical exit proof и обновлённый launcher для будущих таких сбоев. Новый launcher
потребует один запуск из Explorer вне Job; подготовить всё до запроса пользователю.

В `feat/operator-journal-observation-204` и `feat/operator-journal-failure-204`
добавлен readonly journal fallback для новых state.16 Python tests passed; actual Windows copy Probe прочла тот же root
при отсутствующем IPC, Python проверил request/install/scope и оставил waiting.
Journal commit не подтверждает успех; старые staged scripts не получают новых args.
Latched coordinator failure также читается из bounded redacted log того же root;
actual Windows task3696d61f вернул needs-inspection/точную Supervisor IPC timeout,
а не ожидание отсутствующего pipe (report journal-observer-failure-native-cycle11.txt).
Нативный тестtask6f71e87f, report
`WinBridge/activation-normal-ipc-204-20261125/journal-observer-native-cycle11.txt`.

Два clean full-UI ZIP в `WinBridge/activation-normal-ipc-204-20261125/sources`:
- stage1 winbridge-20261125T185323Z-d1024cc-80f1f478.zip,
  SHA5189cfc79220e0093079075298a4ab67694626ee7b2590186f0ec04806996e1f,
  manifest45f4aef7892070d2b469b69edcf413a9916e3848ee9fa1912a83b236247b309a.
- stage2 winbridge-20261125T185326Z-2de5d67-8d1256b9.zip,
  SHA1b751dff4636125d3eace9f57c1223934c0fe89e029b095054e95d64325b8dc0,
  manifestbc026b1cae6c21ae743a203c07680bf948d371214a15d6b90045e2ff4967f0b8.
После fresh fixed startup проверить actual update с fixture-flood2MiB. Legacy
production не обновлять старым cold actor вслепую:3s timeout не исправить incoming
ZIP. Нужен разовый проверенный manual bootstrap с сохранением текущей базы,
затем обычный updater будет выполнять уже исправленная версия.

## Оператор Debian: подтверждённая база

Ветка `feat/installed-update-operator-204` (родитель fix): resumable оператор
`scripts/update-installed.py` prepare/update/start/resume/status.
[Команды и ограничения](guides/installed-update-operator.md).
Отдельный runner→test target прошёл d5→c21: root6400b0c8,
state `.winbridge/installed-updates/67a601f0-05ab-47c9-be2d-c1a62e0ccb02/state.json`.
Prepare15,131s; Start→worker-confirmed/keeper1012,398s. SIGTERM/resume и бюджет45s
не повторили Start; прежняя история и новая fixturee0dcad67 прошли. Run9 stopped.
[Native результат](validation/installed-update-operator-204-2026-11-25.md).
Полное production self-hosted обновление не прошло (e964 выше); не заявлять успех.
До e964 ключce4f5933 получил определённый отказ external Job до создания root;
тот Start также не повторять. Контроллеры1143/1144 живы, не перезапускать без нужды.

## Рабочая установка

- Windows: `K:\_proj-26\winbridge\runtime`, worker0.2.0/sourcece59138b.
- Generationad6c572f-444d-42ea-ba11-4778a58f9f39 после offline rollback;
  journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94.
- Actual connection `.204:1143`, Debian controllerPID4086; конфиг
  `.winbridge/controller-snapshot.local.json`. EXE/controller-runtime-updates
  20261027T211517.857967Z не подменять во время работы.
- Production worker восстановлен к прежнему SHA1bc8a534...; config не менялся, SHAdf72ab306....
  Эти проверки новую версию в production не устанавливали.
- После reboot прежний keeper PID2624 оказался svchost; разовое восстановление
  выполнено без замены EXE/config и без сброса баз. Offline копии DB+WAL+SHM и
  прежний guard: `.winbridge/updater/archives/restart-204-20261125` на Windows.
  Shared отчёты `WinBridge/restore-worker-204-result.json` и
  `WinBridge/restored-production-204-inspection.json` подтверждают результат.

## Проверенная новая функциональность

- Compiler failure до запуска helper: abort разрешён после подтверждения
  завершения исходного compiler/Job/readers. Исходная история сохранена;
  собственный helper-start.json архивируется как helper-start.aborted.json.
  Новые попытки работают после замены процесса; старый key не replay.
- Новые Save/Exit intents получают120s; прежние30/60s не продлеваются.
  Диагностика native Save показала68ms записи и≈14,4s проверок полномочий.
- Cold restart завершённого обновления использует свободные original worker/
  updater locks, matching committed journals/runtime и пустой activation Job.
  Исторические PID не запрашиваются. Native busy-lock отказы и холодный запуск
  проверены на Windows; большой process-snapshot эксперимент отложен.
- Test cycle поддерживает явный `-Headless` с отключённым tray notification,
  соблюдая Rust defaultfalse при отсутствующем поле. Проверки GUI-форм
  выполняются без этого флага. Source/candidate ownership guards сохранены.

## Состояние тестового слота

До текущего operator run9: `runtime-test-204` содержалd5c058ef;
run8 **stopped**, trackedUpdates=[]; worker21232 exited, оба locks свободны.
Debian test controller1144/PID6261 работает. Текущее состояние run9 описано выше;
не повторять run7/run8/run9 Start или их мутации.

Run7:4da→d5 (root94c428cd), helper failure/abort, GUI d5→c21 (rootce8a64be),
headless c21→d5 (root82d85363). Задачаeb4448b5, созданная после GUI update,
сохранилась после rollback и cold restart; новые задачиf5841c7a/708fafcd прошли.
Context test:incarnation1d8424f8-1705-4be2-84a7-80529fa67bb0; configSHA79737a8a...

Cold fix проверялся helper из commit5a101e53 в отдельном staging. Первый
сценарий после успешного переноса guard остановился на PowerShell wildcard
обработке `\\?\` path. Продолжение подтвердило SHA архива и запустило/остановило
run8 **без повторного reconcile**. Исходный failed report сохранён.

Shared evidence: `WinBridge/helper-recovery-204-20261125/` — activation-run7-retry,
failure-run7, valid-retry-run7, rollback-run7, cold-restart-run8,
cold-restart-resume-run8, post-run8.json. Local task contexts/scripts:
`.winbridge/review-204-2026-11-23/`. Все перечисленные задачи завершены.

## Продолжение

1. `updater-dev-helper-recovery-fixed-20261125` завершён:740 test executions,
   17 commands,248,224s, passed=true. Первый run с прежним тестовым лимитом60s
   сохранён как failed; тест границы исправлен (без изменения runtime поведения).
   Windows Clippy, native12+14/desktop check и реальные installed/recovery/rollback/
   cold сценарии пройдены. Main33/workspace целиком заново не запускались.
2. Ветка `feat/updater-helper-recovery-204` слита fast-forward и опубликована
   в main (d53cc959); последняя code revision482cbfee. Рабочая установка остаётсяce.
   Experimental native snapshot не перенесён. Следующие промежуточные изменения
   оператора выполнять в отдельной feature ветке.
3. Следующая задача — один переиспользуемый оператор обновления из Debian:
   подготовка → короткий Start → наблюдение того же key → проверка нового worker;
   сохранять контекст для resume, без повторного Start при неизвестном исходе.
   Возврат версии для совместимых схем выполняется тем же механизмом из старого
   архива, с текущей базой задач. Универсальный downgrade схем не обещан.
4. Скорость улучшать по замерам после рабочего сценария. Общий native process
   observer, cold/lost-owner framework и новые службы/системные настройки
   не добавлять. Default checks — updater-dev; full/GUI только при необходимости.

[История и прежние checkpoints](handoff-history-204-2026-11-25.md).
