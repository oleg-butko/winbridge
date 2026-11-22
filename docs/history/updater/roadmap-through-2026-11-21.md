# История roadmap WinBridge до 21 ноября 2026

Хронология и первоначальные критерии этапов. Состояния запусков и команды здесь исторические. Текущие действия указаны в [roadmap](../../roadmap.md) и [handoff](../../handoff.md).

Текущая точка .203 описана в [handoff](../../handoff.md).
2026-11-20: в тестовом слоте подтверждены Save/Exit с popup, запуск
нового Desktop в tray, `committed`, холодный запуск после архивации guard
и сохранённая история. Рабочий экземпляр .203 переведён с legacy на
Standard `78474180`. Подтверждены действующий controller, прежняя
инкарнация и новая задача после установки.

Подготовка отдельного Standard-запроса из проверенного ZIP прошла на рабочем
worker. Пакет `8188b25e` прошёл полный Windows-профиль. Согласованный рабочий
переход остановился после подключения новой версии в режиме чтения.
[Квитанции и продолжение](handoff-main203-through-2026-11-21.md#2026-11-20-восстановление-рабочей-установки-после-перехода-на-8188b25e)

Рабочий `14a8f679` запущен из независимой консоли и подключён к 1143.
Сверены архив прежней истории, новый журнал и первая успешная задача.
Изолированный пакет `b3936b65` прошёл полный Windows-профиль и
`candidate_verified`. Save/Exit остановился до замены runtime и штатно
отменён. Следующий headless-прогон заменил тестовый комплект и подключил
`b3936b65` в режиме чтения. Финализация исчерпала окно свежего V7 до
коммита. Оба журнала и исходная попытка сохранены для восстановления.
Повторные проверки runtime-файлов убраны из окон V7 и V8 в `78c53043`.
Полный профиль Windows и сквозной переход `78c53043 → 5779e34a` прошли.
Подтверждены `committed`, `worker_confirmed`, фоновый Desktop и сохранение
журнала. После свежего V7 коммит оставил 7423 мс до дедлайна и выполнил
0 операций хеширования артефактов. Следующий переход `5779e34a → 67d33425`
прошёл из того же Active worker. Подтверждены новый keeper, выход прежнего,
сохранённая история, новый tray и 6725 мс запаса на коммите без хеширования.
Отдельный холодный переход `14a8f679 → 67d33425` прошёл на 1144 с точным
рабочим комплектом EXE. Подтверждены `committed`, `worker_confirmed`,
сохранённая история, новая задача и 4449 мс запаса у исходного supervisor.
Тот же переход прошёл на рабочем 1143. Подтверждены сохранение прежней
задачи и её вывода, новая задача, фоновый Desktop и 5008 мс запаса на
коммите. Дальнейшие рабочие обновления разрешены пользователем.
Изолированный отказ после остановки worker воспроизведён через отключение 1144.
Исходный supervisor `c43cac08` записал предупреждение с тем же ключом и ID.
Нативный Desktop `73751fff` прошёл редактирование настроек, фоновый
запуск, офлайн-предупреждение с точным ID и штатный выход.
Тестовый `runtime-test` прошёл холодный переход `67d33425 → ad9fac5a`,
сохранение истории, новую задачу и скрытый фоновый Desktop. При остановке
1144 исходный supervisor `b785a80b` зарегистрировал отдельный значок Shell.
Видимых окон не появилось, офлайн-журнал и значок связаны одним update ID.
1144 восстановлен. Рабочая попытка `67d33425 → b785a80b` остановилась ещё
на захвате Store. Исходная попытка штатно завершена как `aborted`, рабочий
`67d33425` подключён. Увеличено ожидание Store для начального захвата Active
session в blocking pool. Проверка доставки исправления остаётся открыта.
Полный Windows-профиль `796e09c2` прошёл. Запрос из независимой PowerShell
принят и дошёл до `candidate_verified`, затем Save/Exit остановился на
неподтверждённом выходе Desktop. Замена рабочего runtime не началась.
[Рабочий переход и доказательства](handoff-main203-through-2026-11-21.md#рабочий-экземпляр-успешно-обновился-14a8f679--67d33425)

В режиме без ручных команд работа началась с простоя worker. Обычный
`serve` теперь использует пробуждение планировщика после записи работы
и редкий проход при пустой очереди. [Приоритеты и границы проверки](../../analysis/updater-idle-cadence-203-2026-11-18.md#обычный-запуск-worker--2026-11-21).

Обычный Standard management вошёл в `main` после сквозных Windows-проверок.
На .204 прошли два последовательных обновления.
На .203 обычные 706575a→1ae8349 и два последовательных aed8eb0→d4a0919→3d62683
прошли в `runtime-test`.
Подтверждены committed и новый worker, исходная история и новая задача.
Между циклами сохранён тестовый слот с незавершённой GUI-попыткой. Первые
замеры снизили idle с 87.21% до 20.52–21.40% одного ядра. Проверена отмена
задачи, стартовавшей через153ms после приёма в последней версии.
Первый переход с `48c834c` на Standard, с `state` внутри runtime, прошёл
в локальной Windows-копии. Полная прежняя задача и её вывод сохранены,
management и новая задача работают, отказ при живом worker проверен.
После этой локальной проверки прошла первая рабочая поставка с сетевой конфигурацией пользователя.
Обычный GUI gate дошёл до записи Save и исчерпал дедлайн. Та же попытка штатно
отменена до замены runtime. Повтор с исправлением порядка IPC встретил занятый
слот keeper. Добавлен ранний отказ до новой сборки. Новый cold запуск подтвердил
сохранение формы, выявил конкурирующий `ObserveExit` и затем прошёл полный
headless цикл с исправлением. После сокращения повторного хеширования
и проверки готовности обычный Save/Exit `57263d8 → 8fe7ad1` прошёл на .203.
Подтверждены код 0 исходного Desktop, 10,7 секунды до записи `exited`,
совпадение формы, committed, новый worker на 1144 и сохранение прежних задач.
Отдельный Windows `updater-dev` подтвердил освобождение слота после сбоя
привязки Desktop и проверенной отмены. Следом были подтверждены уведомление
в tray и первая поставка в рабочую конфигурацию.
Измерение остаточной idle-нагрузки остаётся отдельным этапом.

2026-11-15/.204: original headless preparation→два update cycles→keeper прошли
actual Windows task9bc1ff5f.151 files twice/384 executions, archive12 и unchanged
installed worker подтверждены. SDK27 named peer-suite reader исправлен и прошёл
readonly full audit102+15+10+7 negatives на неизменённом raw reporta77b1df3;
первый wrapper audit failure сохранён. Normal entry/genuine Standard positive
ещё впереди; continuation WIP отдельно в feat/updater-production-coordinator-204,
full Linux1398/19ignored passed, public install off.
[Результат, оговорки и время](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204: первый full headless Main33 task8d207c36 FAILED до replacement:
fixture перепутала application refusal с transport error. Decoder/диагностика
исправлены, Clippy Linux/MSVC и19 reader+3 wiring tests passed. Native actor6+SQL1
прошли в failed full; физический headless cutover ещё pending. Original slot
по разрешению пользователя архивирован taskb438df79:12 entries,FileIDs/hash
сохранены; новый full запускать с чистым source. Public install off.
[Разбор и доказательства](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 latest WIP: подготовлен worker19-updater27-headless Main33:
real original-parent PrepareHeadless→blocked actual GUI launches→native replacement,
separate headless archive/reader. MSVC/Linux Clippy,3 new reader/16 graph/3 wiring
и23 actual Windows archive checks passed. Full headless пока НЕ запускался;
public install/Standard positive pending. Source worktree
/home/user1/winbridge-headless-disposition-204, branch feat/updater-headless-disposition-204.
[Scope/proof](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 latest WIP: headless actor c120dc7 прошёл672 Linux tests,
strict Linux/MSVC Clippy и5 actual Windows actor/SQL checks (report02b7501d).
Follow-up добавляет private PrepareHeadless с exact-request dedup, без GUI Save/Exit,
передачу original guard в v13/v19; Clippy Linux/MSVC и contracts passed. Новый7-test
subset и actual headless cutover пока pending; full/standard production не доказаны.
Main6207252 остаётся проверенным GUI isolated execution, public install off.
[Evidence и следующий native шаг](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204 WIP в feat/updater-headless-disposition-204: headless original
custody подключена к production admission→drain→replacement, пустая/переданная
custody не даёт legacy fallback или GUI Start. Linux/MSVC all-target Clippy passed;
native5 actor/SQL и настоящий headless/standard-production gate ещё pending.
Public install и advertised driver capabilities сохранены. Main6207252 ниже
подтверждает GUI isolated execution, не готовность этого нового headless пути.
[Текущая граница](../../analysis/updater-headless-disposition-204-2026-11-15.md).

2026-11-15/.204: original Desktop cohort→replacement→activation→keeper доказан
actual Windows source969ca77: два последовательных workflow/377 tests, original GUI
Save/Exit, full5/5 replacements, real controller sessions и очередь сохранены.
Execution reader:102 corruption/15 original-session/10 marker audits passed.
Linux updater-dev671/8ignored passed. Full wrapper report остаётся FAILED на
последующем архивировании (verbatim-path comparison); native20 archive checks
исправления и отдельное разрешённое сохранение всех исходных файлов прошли.
Не выдавать восстановленный execution audit за successful full wrapper run.
[Evidence и timing](../../analysis/updater-desktop-cohort-204-2026-11-14.md).

Ближайший обязательный блок — production compatible-drain + явный headless
admission, WIP отдельно в feat/updater-headless-disposition-204; original guard/
replacement factory добавлен, MSVC/1 SQL regression passed, actor/native pending.
Public installation и genuine SDK25/26 coverage ещё не завершены. Automatic GUI
reopen, дополнительные fault permutations и общий рефакторинг отложены.

2026-11-13/.205: mapping fix882def1 **Windows full passed** (71 files twice,
14 runtime_files tests); исходные mapped-view bytes подтверждают corrected
owner error32 и original cleanup. Два Linux full reports failed на fixtures,
не объявлены passed. Follow-up8ce9dc4 (test/desktop-drain-lost-ack-205) исправляет
только fixture inputs и добавляет потерю ACK-body; сейчас выполняются новые
full gates, native original task04023915. GUI fault пока не исполнен.
[Текущие метаданные и дальнейшие шаги](../../plans/worker-self-update/desktop-continuation-205-2026-11-13.md).

2026-11-13/.205: после main hotfix продолжается SDK27 в отдельных ветках.
**Actual GUI Save/Exit→drain→abort→reopen прошёл** для963990d:42 files twice,
full component71 files twice; original custody пережила Quiesced, новые GUI
отказали, duplicate drain no-op. Затем isolated SEC_IMAGE experiment выявил,
что старый READ+DELETE owner не исключал уже существующий image mapping.
Исправление882def1 проходит новые full gates; native original task03512fa6
ещё pending, не повторять. Main code остаётся SDK26, GUI replacement/keeper
не объявлены готовыми. Обычные worker48 и controller3896 оставлены работать.
[Точные ветки, proof и текущая попытка](../../plans/worker-self-update/desktop-continuation-205-2026-11-13.md).

2026-11-13/.205: **исправление Windows directory sharing завершено и проверено**.
Metadata-only handles не блокировали rename/delete. Общий Rust directory pin и
оба C# helper теперь используют FILE_LIST_DIRECTORY|FILE_READ_ATTRIBUTES с
запретом DELETE sharing. Исправлены ancestor/runtime/state/backup pins, архиватор
тестового runtime и compiler source mirror. Результат подтверждён реальными
Windows rename/DELETE проверками; child writes/listing остаются доступны.

SDK26 source5a5c6e4: full Linux1333/18ignored/140groups + contracts/TS/UI,
MSVC all-target Clippy; full Windows31 files twice, report8bb0114b.
Archive935c963: native15 checks passed; compiler87468cd: native3 checks passed.
Combined87468cd: fresh Windows full31 files twice, report228ff995; same709 Rust
inputs as the Linux-validated source. Public install remains disabled.

**Main33 SDK26 passed**: task7d33f6c4-7f05-43ff-bc2b-469fb31b6dcf,
run20261113-202021-691f3af0, fixed runtime-test-205, A87468cd/B935c963/C5a5c6e4.
Both real5/5 replacements, Ready/StateOwned, actual controller connections,
lifetime/finalization/keeper, second-generation bootstrap and queue conservation
passed.144 report files verified twice;102 graph,15 original-session,10 marker
and7 desktop-publication negative audits passed. ReportSHA
0d52c82f47c4a1de7ff6f1d7599983dca5148ba2894adcb13fa4010c2547c113.
Four original Jobs retired;10-entry runtime archive retained, planSHA6b3a7094.
Windows24572514304→17353924608 bytes; Debian7414202368→7408316416.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged. Aux281877
stopped cleanly; ordinary controller3896/.205:1143 stays running. No test windows.
Old204 contexts untouched; no Windows validation directory cleanup or system /
firewall change. Genuine SDK25/26 guards unchanged, no source metadata override.

This closes the directory-sharing review fix, not the entire updater. Production
admission remains false. SDK27 GUI/desktop image exclusion/keeper/launcher work
stays on its separate branches; mandatory headless disposition and original typed
custody handoff still need implementation and genuine compatibility coverage.
[Полный отчёт](../../plans/worker-self-update/directory-sharing-review-proof-205-2026-11-13.md).

2026-11-13/.205: review fix WIP отдельно от GUI/SDK27:
fix/windows-directory-pin-main-205. Metadata-only Windows directory handles
не обеспечивали заявленный no-delete/rename sharing. Общий directory pin теперь
использует FILE_LIST_DIRECTORY; добавлены реальные Windows регрессии и full
selectors для source_files/runtime_files. Собственный полный прогон этого main-
снимка ещё нужен; ранние результаты SDK27 не подменяют его. Public install off.
[План](../../plans/worker-self-update/directory-pin-main-205-2026-11-13.md).

2026-11-13/.205: independent renderer save race fix: close синхронно запрещает
новые queue admissions до await всех scopes. Late callback больше не создаёт
запись после snapshot pending saves. Failed scope сохраняется до явной новой
записи той же scope; timeout не отменяет/не повторяет исходную запись.
Это только UI queue fix: IPC companion_close/backend и SDK26 сохранены.
npm run test:desktop-save-queue, TypeScript и build:ui прошли; проверены late
admission, failed scopes, stale release и unknown write без повторного dispatch. GUI receiver/SQL27 эксперименты остаются вне main.

2026-11-13/.205: WIP **Desktop drain ACK-body loss** в отдельной ветке
test/desktop-drain-lost-ack-205. Private actual GUI fixture посылает один original
frame, читает только bounded response header и закрывает body, затем наблюдает
ту же попытку до Quiesced без повторной отправки. Reader связывает byte counts
и exact original parent/server с root/outbox/3 receipts.2 data-only tests и38
negative cases passed; new MSVC/full/native fault validation pending.
Base882def1 mapping fix gates отдельно pending; ничего не объявлено production-ready.
[Scope и исходная попытка](../../plans/worker-self-update/desktop-drain-lost-ack-205-2026-11-13.md).

2026-11-13/.205: **review found preexisting image-mapping gap**, isolated
native experiment0f0c9ca/taskb152dc6f succeeded0,10 files twice. Existing actual
OwnedDesktopImage READ+DELETE opened while SEC_IMAGE view remained mapped with
file handles closed. WRITE_DATA refused native32; after original Unmap owner
acquired and denied loader. Fix WIP in fix/desktop-mapped-image-custody-205 adds
WRITE_DATA only to typed Desktop exclusion; no byte writes, generic move unchanged.
New regression compares legacy control and actual corrected type. New full gates
pending; no replacement/keeper/install permission enabled.
[Experiment and evidence](../../plans/worker-self-update/desktop-write-owner-experiment-205-2026-11-13.md).

2026-11-13/.205: **Desktop Exit → drain → abort → reopen native proof passed**
для963990d, отдельная feat/updater-desktop-quiescence-205. Native full task
2162c96a/run20261113-214352-a35cd1a3 succeeded0,71 files twice,
report40ed3cd5e33ad3caf89997a168925120b43acee9d461b82b5e6735fddf27cb67.
Actual GUI task7ad7e605/run20261114-001829-ba69acf8 succeeded0,42 files twice,
report21c78fa0a60ba32208f9b9aa0e7bdbb4d49501925466413c7ee6b9fba7fd30c2.
Оба early drain отказали до SQL/worker mutation; original GUI kernel Exited,
resident process/state/launch/image custody пережила root10→12/Quiesced,
3 original receipts и duplicate no-op проверены. Gate отказал foreground/background;
original abort из Quiesced подтвердил Released/Stopped; reopen восстановил формы.
Local1391/19ignored/143groups+contracts/TS/UI, strict MSVC Clippy passed.
Все owned GUI/worker Jobs retired, обычный worker48/gen24c3972c active0 здоров,
controller3896 продолжает работать. Windows GUI16979894272→16261308416 bytes.
ReplaceRuntime/keeper для Desktop всё ещё закрыты, headless/launcher/SDK
compatibility/public install не завершены. Эксперимент существующего SEC_IMAGE
mapping сохранён отдельно в experiment/desktop-write-owner-205, native ещё pending.
[Proof и ограничения](../../plans/worker-self-update/desktop-quiescence-205-2026-11-13.md).

2026-11-13/.205: **Desktop Exit → drain custody WIP**, отдельная ветка
feat/updater-desktop-quiescence-205. Ранний drain блокируется до SQL/worker
mutation; исходный driver после физического Exit потребляется в resident
quiescence, сохраняющий process/state/launch/image handles при смене root.
Compatible drain с Desktop пока закрыт. ReplaceRuntime/keeper по-прежнему закрыты.
MSVC strict all-target Clippy и reader regressions passed; full/native GUI pending.
Main ad093c3 имеет завершённый SDK26 directory-sharing hotfix и Main33 proof.
[План и ограничения](../../plans/worker-self-update/desktop-quiescence-205-2026-11-13.md).

2026-11-13/.205: **b86d6a6 directory pin full gate passed**.
Native task89c55689-b3e4-457c-bc93-692f00be87b1/run20261113-193302-d6d40f8d
succeeded0;71 files verified twice, reportSHA16169a3864cd59f69ba99e790f9b1573e2d79ed10c6aac056e834c0c0f8ae663.
Windows directory5 and runtime move13 tests passed, updater604, publication20,
worker-control36 and every selected component/GUI-link/build check passed.
Metadata-only control allowed rename, corrected pins denied actual DELETE and
rename at each tested ancestor. No GUI/network/install. Ordinary worker48/
gen24c3972c active0 healthy connected unchanged. Windows26066313216→25541279744.
Local1391/19ignored/143groups+contracts/TS/UI passed;
Debian7462670336→7263432704. MSVC all-target platform/updater/worker Clippy passed.
Independent main-baseline core fix5a5c6e4 now has own full task4b8dc8e9/
run20261113-194905-45f6d02f pending. Related C# archive PinDirectory metadata-only
bug fixed separately935c963, native policy/Main33 proof still pending. Main remains
23eb932; no desktop/keeper/launcher handoff or public installation claim.

2026-11-13/.205: review found metadata-only directory handles did not enforce
claimed no-delete/rename sharing. fix/windows-directory-pin-sharing-205 requests
FILE_LIST_DIRECTORY for actual sharing participation in common ancestor/runtime,
shutdown and backup-parent pins. Native regressions and full selector added;
new validation pending, no old proof credited to this fix. Rejected metadata-only
read-transfer prototype remains only on experiment/desktop-metadata-transfer-205.
[Plan](../../plans/worker-self-update/directory-pin-sharing-205-2026-11-13.md).

2026-11-13/.205: new file-custody primitive WIP in
feat/updater-desktop-move-exclusion-205: OwnedDesktopImage excludes new data/loader
opens and performs the one original-handle rename, with same-handle hashing and
attributes-only name/ID revalidation. Generic read handoff refuses to drop that
exclusion. New real loader/move/rebind tests added to full profile; final checks
pending. Replacement/keeper still blocked; no new runtime/GUI/install claim.
[Plan](../../plans/worker-self-update/desktop-move-exclusion-205-2026-11-13.md).


2026-11-13/.205: **actual GUI Save/Exit/reopen gate passed for ffdae15**.
Task391a7787-f0f1-47ef-9aa1-cfe1a9b5a92f/run20261113-184502-47aec425
succeeded0.39 public report files verified twice, independent original-chain
verifier passed; reportSHA62710f1811588d8177139284eef765556e60df619e267ae3044526cadda34f06.
Correct-nonce wrong OS parent refused before SQL; actual Unicode command,
delivery, named/raw workflow and preferences queued behind held first save ACK;
visible WaitingFrontend/closed admission and visible actual Saved confirmed.
Separate original-parent Exit reached original kernel Exited +held exclusive
launch gate. Foreground/background launches refused while gate held. Original
abort confirmed Released worker lease and supervisor exit; reopened actual DOM
and scoped state restored; normal quit left worker generation/task count intact.
Original GUI/worker Jobs empty confirmed. Windows27453235200→26747748352 bytes.
Ordinary worker48/gen24c3972c active0 healthy connected unchanged; no test windows
remain. No network/installation/genuine SDK25/26 compatibility claim. Public
install and prepareExitContract remain disabled/null. GUI reload/lost-ACK faults,
mandatory headless disposition, continuous old/new image exclusions through
cutover and typed keeper/launcher custody handoff remain unfinished.


2026-11-13/.205: **ffdae15 full component gate passed**. Native task
494445c0/run20261113-182935-9b22e3b7 succeeded0;67 files verified twice,
reportSHAe61b73c5d023061d47ae454380dbac8573ed4e68e410f161477b7b117516e169.
Frozen archive/profile, role provenance and query effects passed; all selected
tests/builds passed, no GUI/network/install. Local1391/19ignored/143groups plus
contracts/TS/UI passed. Debian7843053568→7842201600; Windows27683356672→27546112000.
Ordinary gen24c3972c active0 healthy unchanged after full. Browser regression
executes the exact included native selection JS and passed separately.
Fresh GUI task391a7787/run20261113-184502-47aec425 is RUNNING; only its future
terminal/native report may establish actual Save/Exit/reopen. Product source
stays exact ffdae15; independently hashed PS harness77ea2a55 is retained in
original request metadata. No component result substitutes for this GUI gate.


2026-11-13/.205: actual GUI f41e58d attempt9768ae93/run20261113-180409-8743ffaa
reached real queues/admission closure/visible backend Saved, then refused exact
form validation: deliveryDrafts was empty. GUI exited1; original abort/Released
worker lease/supervisor Stopped and whole owned root Job cleanup confirmed.
25 failed-report files verified twice, reportSHA058329e55554b720ed1edb879e4e394af5ca69b96f4f03919c15ef3b1dcb4367.
No updater Exit/install/network claim; ordinary worker/controller unchanged.
Read-only byte/Base64 diagnostics confirmed Unicode intact; native state log
showed command/workflow/preferences writes but no delivery handler invocation.
Browser reproduction with full UI and a held save ACK selected a hidden foreign
Mantine option. Scrolling +visible aria-controls-owned list fixed it and produced
the real delivery write. Native test helper now uses the same checked expression
and verifies actual controlled input value before admitting updater Save.
Corrected source in fix/updater-desktop-select-probe-205 still needs full/native
and a fresh GUI scenario. No persistence/root/lease/ownership guard is weakened.


2026-11-13/.205: **f41e58d full component gate passed**: native task
4e695da6/run20261113-174305-1619b70f succeeded0;67 files twice, report
1ad998714db22d780b4ca86ea634ee92ea8445787c82746befcb2c5fc2aa769c.
Local1391/19ignored/143groups+contracts/TS/UI passed. Debian8062955520→8058363904;
Windows30923132928→30452080640. Ordinary gen24c3972c active0 healthy unchanged.
Actual GUI attemptb1b05f15/run20261113-175910-d4a7ec04 failed BEFORE copied
worker/GUI start: mutable Cargo cache image changed after full-gate queries.
Its one failed report verified twice, SHAf87c6c75; no owned GUI/worker launched.
Follow-up fix/updater-desktop-harness-copy-205 copies the stable original full-
gate query images instead. Product baseline/candidate remain exact f41e58d;
independent harness/library delivery is separated from unchanged source inputs,
with executed PS bytes SHA256 recorded in original task metadata and report.
No root/lease/ownership/profile guard is relaxed. New actual GUI proof pending.


2026-11-13/.205: **0cb5082 full component gate passed**, actual GUI not run.
Native9db5ae4e/run20261113-172453-0a2b8d4c succeeded0;67 report files verified
twice, reportSHAf97f723d7d474ab036ec28a8c33e307b501132b45b0830143a5349d60a533b30.
All frozen-profile selections/provenance/query effects passed, including native
GUI fixture link and Tauri builds; no GUI/network/install. Local1391/19ignored/
143groups plus contracts/TS/UI passed. Debian8242884608→8059654144 bytes;
Windows31634829312→31021916160. Ordinary gen24c3972c active0 healthy unchanged.
Pre-GUI review found missing Executable selector and invalid fixture Stop with
outstanding source lease. Follow-up in fix/updater-desktop-native-proof-205 adds
actual selector/readiness, original abort+Released lease teardown, and stricter
independent report lineage checks. This corrected source still needs full/native
and actual GUI execution. Main23eb932 remains unchanged.


2026-11-13/.205: actual GUI save/exit fixture source WIP in separate
feat/updater-desktop-native-205. Real DOM queues/held ACK/wrong parent,
Save→visible Saved→separate Exit→held gate→reopen. Uses real clean candidate
build/helpers without installation/network. New full and actual GUI execution
still pending; previous47c6934 component proof does not cover this source.
[Plan](../../plans/worker-self-update/desktop-native-205-2026-11-13.md).


2026-11-13/.205: **47c6934 full component gate passed**. Native task
1f5325db-eede-4296-b862-75534d85f2d8/run20261113-113106-74795770 succeeded0;
65 файлов проверены дважды, report SHA256
0b2d9821b3e5e0557841e767fbae2362cf986f1f0c16d6c6c1f90188b24e9868.
Frozen archive/profile, all role provenance and query effects independently checked.
Updater602, worker-control36, desktop core12/file7/coupled3, parent protocol1,
Tauri session2 and all selected tests/builds passed. GUI/network/install false;
prepareExitContract=null. Ordinary worker gen24c3972c active0 unchanged.
Actual GUI scenario is separate WIP in feat/updater-desktop-native-205; this
component proof does not cover its new hooks or real Save/Exit/reopen behavior.


2026-11-13/.205: feat/updater-desktop-driver-205 добавляет original supervisor
Save/Exit driver +physical Exited writer через borrowed kernel/file/gate guard,
отдельный authenticated parent mailbox. No replay/renewal/cold grant; opted-in
ReplaceRuntime/keeper retirement пока блокируются до typed custody transfer.
Protocol1, Linux/MSVC all-target Clippy, TS/UI passed; новый native full и actual
GUI workflow ещё нужны. GUI receiver basea0d40e9 full63 закрыт отдельно; main23eb932
не содержит driver/schema27. [План](../../plans/worker-self-update/desktop-driver-205-2026-11-13.md).


2026-11-13/.205: **a0d40e9 full Windows component gate passed**:
5946ecc4/run20261113-104327-5ac94e40 succeeded0,63 файлов дважды,
report0e1f6770; updater602/control36/origin8, GUI build и все selectors passed.
Local747eb70 full1390/19ignored/142groups+contracts/TS/UI passed; две последующие
правки Windows-only проверены native. Query prepareExitContract=null,
GUI/network/install false. Ordinary worker48c834c/gen24c3972c active0 healthy.
Далее feat/updater-desktop-driver-205: original kernel/file/gate driver и parent
mailbox source WIP, ещё без native/actual GUI proof. Эти изменения НЕ входят в
validated a0d40e9; main23eb932 содержит только независимый renderer queue fix.


2026-11-13/.205: native9b60caf/21184576 (run20261113-103416-1d30e3fd) прошёл
workspace/Tauri compile +session/protocol/control tests, затем updater lib-test
compile failed: Windows-only native_revalidation потерял parent Serialize import
после DTO move. В тесте добавлен явный импорт, selectors/guards сохранены.
Новый full ещё нужен; предыдущие failures сохранены. Source fix остаётся вне main.


2026-11-13/.205: fix в отдельной `fix/updater-desktop-worker-binding-205`, checkout
`/home/user1/winbridge-desktop-binding-205`, основа747eb70. Его native full
2b9fd94c/run20261113-102752-f237710f failed при initial workspace compile:
E0063, независимый ConfiguredWorkerObservation не заполнил update-control endpoint.
3 failed-report файла дважды проверены, report b5d2b1b1; GUI/install не запускались.
Endpoint теперь выводится из pinned physical worker config/stateDirectory и actual
normal server generation; caller endpoint не принимается. Normal endpoint/instance
сверяются с тем же config. Новый native full ещё не запускался; исправление не
объявлять проверенным по старому51e6c0a. Linux full747eb70 продолжает original run.


2026-11-13/.205: source WIP GUI receiver/frontend в feat/updater-desktop-prepare-auth-205.
Базовый51e6c0a full local1387 и Windows97ecc0bc/61 файлов дважды прошёл отдельно.
Новые auth/receiver изменения ещё не имеют Windows/GUI proof. prepareExitContract
null; parent original-owner route, physical Exited/gates/cutover/launcher и genuine
SDK compatibility остаются открытыми. [План](../../plans/worker-self-update/desktop-prepare-auth-205-2026-11-13.md).


2026-11-13/.205: SDK27 component full native1e9b7c4 завершён успешно
(task616d5d30,57 файлов дважды); прежний timeout2cb6c637 — отдельный failed run.
Продолжение GUI save/freeze изолировано в feat/updater-desktop-prepare-205:
renderer admission barrier + retained materialized state file + pre-exit abort.
Новый source ещё не прошёл полный native gate. Prepare receiver/parent route,
физический exit/cutover, launcher и genuine SDK compatibility остаются открытыми.
[План](../../plans/worker-self-update/desktop-prepare-205-2026-11-13.md).


**Текущая точка входа — [краткий handoff](../../handoff.md), не исторические ACTIVE ниже.**

2026-11-13: SDK27 component full1e9b7c4/task616d5d30 PASSED0,57 files twice,
600 updater/36control/allCLI/desktop. Local1374 иLinux/MSVC Clippy passed.
Prototype остаётся отдельно; actual GUI pipeline/physical gates/launcher и
mixed-SDK integration не подтверждены. Next feat/updater-desktop-prepare-205.

Main db26a09 добавляет protocol workspace cache watch; actual main26→prototype27
same-target compile/query passed. Source SDK27/outbox остаётся отдельно7d3368f;
full local и Windows task2cb6c637/run20261112-231911-49ad582e running. Не replay.

Main8bb16cb закрывает stale BuildIdentity после commit: actual Cargo baseline/
fix regression, tests/Clippy passed; compiled main schema26/source8bb/dirty=false.
Experimental schema27/outbox00c73e1+c3a56e9+d3ce932 отдельно: lib586 и source47
passed, новый full/Windows27/genuine compatibility/GUI integration ещё pending.


2026-11-13: SDK27 full local1374/19ignored/141 groups+contracts/TS/UI passed,
Linux Clippy passed. Native2cb6c637 terminal timeout20m (partial600 updater/36
control passed); original cleanup/leases confirmed. Новый full будет сouter30m;
GUI/compatibility/physical exit и launcher остаются открытыми.

7d3368f SDK27: same-target main26→27 compile/query proof passed; local full running.
Native full2cb6c637/run20261112-231911-49ad582e принят, observe SAME task.
GUI/native/genuine SDK readiness по этому pending run не утверждается.


В этом checkout экспериментальный SDK27 desktop outbox/migration/strict reader
реализован,9 data/SQLite tests +1 history test и compiled schema27 прошли.
Полный Debian updater lib:586 passed/5 ignored. Full workspace/native/genuine SDK compatibility pending; actual save/exit/launch не готовы.
[Текущий план](../../plans/worker-self-update/desktop-exit-ledger-205-2026-11-12.md).
Broker schema26 fix17c4e79 full56e04042 passed57 files twice, это отдельный gate.
Main33 SDK26 guards сохранены; SDK27 требует собственного integration scenario.


.205 desktop control prototype: session23a597e native full dffe8fe1 закрыт,
51 files twice/actual Tauri server2. Source broker reservation/callback и fix
source-vs-runtime baseline добавлены;10 Linux tests/Clippy/profile checks passed,
new native broker tests pending. [План](../../plans/worker-self-update/desktop-control-205-2026-11-12.md).
Parent forwarding/ledger/UI save/physical exit/cutover/launcher всё ещё открыты;
support prepareExitContract=null, public install выключен.
Opening regression f137467 также завершён: d225d884/run20261111-043951-446115f4,
SQL26/owner7,193 files twice/13+25 mutations,4 Jobs retired. Owner5/owner7 pre-SQL
проверки пройдены отдельно. Lost Attest/expiry `7d5df66` ещё source-only.
[Пины и результаты](../../plans/worker-self-update/pre-sql-native-preparation-203-2026-11-10.md).

В U3 ветке11fb2cd исправлен native verifier скрытого окна: MainWindowHandle
указывал на framework helper, Tauri был скрыт. Полный UI task b0c8915b,
run20261111-005205-9c4a4e64, succeeded0. Проверены background, offline DOM,
invalid-file clearing/recovery, quit/cleanup;24 файла дважды. Readerccf1141
исправил DateTime trailing zeros, Windows повтор не потребовался.

2026-11-12/.205: Main33 task96b97604/run20261111-055951-6705aab3 interrupted
при остановке worker, полного publication/retirement proof нет. В старом stable
слоте остался partial runtime, его не очищать/не переиспользовать вслепую.
Controller.205 запущен, обычный worker подключён. U3 reviewed separately in
review/updater-desktop-205-20261112; найден stale desktop result после empty
journal/restore, fix7ffa1bf full local/Windows и native UI passed. Новая Main33
task0f63baba/run20261112-111915-a970e29c прошёл в explicit fixed slot205;
не повторять.144 files twice,102+15+10+7 negative audits,4 Jobs retired,
automatic original-owner publication C7ffa1bf совпала с архивом/root/finalization.
Initial host refusal на legacy .204 constant исправленd07f661; только readonly
audit повторён, Windows не переисполнялась. Background/проекция/publication проверены;
save/exit/launch integration и доставка уведомления остаются открыты.
Next shared/exclusive desktop lease primitive d047609 изолирован в
feat/updater-desktop-gate-205:5 Linux tests/Clippy, MSVC Clippy passed;
Prototypece295a6: full Windows6bbc51b9 прошёл5 lifetime lease cases.
Следующий source204c607/full Windowsf79a1b65/run20261112-164623-d3da334a прошёл
3 Windows loader exclusion +5 lease cases,31 files twice; no UI/network/install.
[Image guard evidence](../../analysis/desktop-image-exclusion-205-2026-11-12.md).
Current prototype89e5965 включает раннюю регистрацию desktop и freeze state
после frontend save до выхода;11 core/4 desktop Linux tests/Clippy/UI passed.
Frozen89 full02889d73 failed на transient sharing conflict после original
baseline exit; readonly inspection подтвердил retirement и позже доступный guard.
Test-only bounded same-image waitc3b0336 не перезапускает процесс/не меняет production
acquire. Full3a5e31b7/run20261112-171816-3dbd7f14 succeeded0:35 files twice,
4 image/5 lease/11 state/3 desktop startup. Actual native UI2fab1a7b/
run20261112-123756-e4c21968 на том жеc3b passed,24 files twice/5 captures retired.
Следующий readonly query551b648 прошёл3 lib/2 CLI +actual Linux stateless desktop,
Clippy/UI/20 Python checks; Windows parser/snapshot тоже passed. Full e04471ca/
run20261112-175258-b5912126 succeeded0:39 files twice,589 updater +2 CLI, actual
Windows query/OS process binding/7 unchanged files; legacy c3b PE отказ без probe
bf7af7e3 также passed. Следующий codecf877d8 добавляет client pipe OS peer и held
process image NAME observations; MSVC Clippy/2 Linux adapters/21 Python passed.
Его full b5df7c0b/run20261112-183613-15b46a93 succeeded0:43 files twice,
2 pipe +1 process-name native tests passed; all old full/query groups passed.
New original updater admission84823af:6 Linux/Windows-target all-target Clippy/
22 Python checks passed; Windows updater-dev9c47995a/run20261112-210809-4b494230
succeeded0,21 files twice/6 origin tests. Current code23a597e добавляет primary
session endpoint и exact original updater/desktop binding; Linux/MSVC worker
checks/TS/UI/23 Python passed, full dffe8fe1/run20261112-212611-d4e9c729
succeeded0,51 files twice/actual Tauri server2. New290f9bc reservation broker +
source-vs-runtime baseline fix:10 Linux tests/Clippy/24 Python/TS/UI passed;
daily b6bcdf47 failed fixture cleanup; fix17c4e79 full Windows56e04042 passed,
57 files twice,control36/origin7/book3. New schema27/model/SQL WIP изолирован
в feat/updater-desktop-exit-205; его native/migration gate ещё не выполнен.
Actual supervisor route/ledger/save/exit ещё нет. PrepareExitContract=null:
worker broker/desktop receiver/durable intent/receipt/exact exit/replacement
integration ещё не готовы, schema26 не расширялась. Prototype и дальнейший save/exit/launch план остаются вне main.
Main33 second workflow получил start/complete/elapsed markers для семи стадий;
Windows-target integration harness Clippy и fmt passed, native rerun не выполнялся.
Точные observations и следующий запуск — в handoff. Public install/U2–U4 открыты.

**Current source checkpoint999f609: pre-SQL own-worker read/closing observer wired.**
Experimental main26 branch feat/update-pre-sql-cleanup-203/worktree
/home/user1/winbridge-pre-sql-203, commits4f07dd6→981e74d→821b2a5→999f609.
Retained producer/client/native zero-SQL guard + opaque actual worker grant,
readonly own-journal confirmation and after-child-exit original keeper observer.
Shared physical identity/Active capture independent of cleanup families; explicit
instance/incarnation checks added. Final15 worker bridge +10 updater models and
MSVC updater/worker lib/tests Clippy-D warnings passed32.34s. Native pre-SQL
execution/after-exit/fault behavior NOT yet proved; production support off.
[Source review/paths/exact next actions](../../plans/worker-self-update/pre-sql-cleanup-203-2026-11-10.md).
Next: stateless pre-SQL capability query (old queries unchanged), selective SDK25
consumer/driver backport WITHOUT main26 journal, NEW helper26/three clean SDK25
sources, genuine current5/current7 +expiry/lost-ACK/initial-failure/old-opening gates.
Public install/committedV2/Handoff/succession/providers/U2–U4 still incomplete.

Admitted c803794e gate is FINAL PASSED:194 files twice/53 audits/4Jobs retired,
slot base only, installed15084/source48/gen47 unchanged/idle0, free19514224640bytes
in latest Windows inspection. Primary13783:1143 left; aux/runner exited0. No
pending Windows tasks/windows. Worker stays; desktop unnecessary. Old active-run
notes below are history, not replay instructions. SDK25 foundation stays separate.

**FINAL admitted gate PASSED: c803794e/run20261110-182414-6cb2d99f.**
Actual V1 admitted root7/abort before Source → SAME V2 claim8/no admission,
75 commands/346 prerequisites + full scenario. Independent194 files twice and
28+25 negative audits; old roots/tasks/output unchanged plus one V1 failed root.
Four actual Jobs empty/archive11 entries; slot inspection e298f2a6 confirmed only
base markers, installed15084/source48/gen47 unchanged/idle0; free19514224640bytes.
Aux47840 and runner47839 exited0, primary13783 remains1143. No pending Windows
run/windows. Worker stays, desktop unnecessary. Earlier active-run text below
is historical; do NOT repeat it.
[Exact result/review/pins/continuation](../../plans/worker-self-update/original-admitted-verified-203-2026-11-10.md)
(SDK25 docs8e02810). Next main26 branch821b2a5 has reviewed pre-SQL client/native
view (10 models/MSVC pass), still needs own-worker grant/readonly confirmation,
after-exit keeper observer/capability/native gates. Current old f81 proof does
not certify new source. SDK25 remains isolated; public install/U2–U4 incomplete.

**Source continuation checkpoint: pre-SQL branch981e74d (after4f07dd6).**
Reviewed additive contract + retained actor/early receiver/FSM. Fixed late entry
pin failure dropping attested creator. New7 + ClosingV2 regression6/MSVC Clippy
pass. Worker Client/opaque own-journal confirmation/after-exit observer/native
fault gates remain; public support off. Main contains docs only for these
experiments. [Code/review/ordered next work](../../plans/worker-self-update/pre-sql-cleanup-203-2026-11-10.md).
Admitted c803794e BELOW remains active (same runner47839/aux47840 confirmed live),
346 prerequisites and first generation passed, second generation in progress.
No fresh task on observation timeout. Installed worker stays; no desktop/windows.

**Current live gate: admitted7→8 taskc803794e, run20261110-182414-6cb2d99f.**
Runner47839/aux47840:1144 confirmed alive; primary13783:1143. Source dfc214f,
three new frozen A/B/C, explicit admitted input, stable runtime-test-204.
Original5→7 below is PASSED; admitted7→8 is not yet proved. Observe same task,
no replay on polling timeout. Worker stays running, desktop unnecessary/no windows.
[Exact handles/source pins/next steps](../../plans/worker-self-update/admitted-native-203-2026-11-10.md).

**2026-11-10/.203: genuine original parent5 gate PASSED; next admitted7→8 pending.**
Taskb2d3b220/run20261110-151654-f05d5db7 terminal succeeded0. Real A→B→C,
original keeper5: V1 no-SQL/own-worker cleanup/direct normal closing, SAME session
V2 migration25→26/claim5→7/no-admission/direct closing proved. Four actual Jobs
empty, archive11 entries. Reader-only array bug fixed in SDK25 commit64e0d0a;
193 files twice/original13+prefix25 negative audits passed without Windows replay.
Release helper SQL opening4922ms within unchanged startup20s; no latency guarantee.
Installed15084/source48/gen47 unchanged; test slot empty, primary13783 running1143,
aux1144 stopped. Worker stays running; desktop unnecessary, no windows remain.
[Exact evidence, review and next-agent instructions](../../plans/worker-self-update/original-parent5-verified-203-2026-11-10.md).

Next admitted-before-source scenario source529b9c6 in separate
feat/original-session-admitted-203; native7→8 NOT RUN. Freeze new A/B/C and prove
real V1 added root7/abort before Handoff/Source, SAME V2 current7→8, preserved old
history and full cleanup. SDK25 foundation stays off main26. NoOwnerWrite/initial
cleanup/committedV2/Handoff/succession/providers/U2–U4/public install remain.

## Previous checkpoint (superseded by result above)

**2026-11-10/.203: reviewed resident fix bcd320c; fresh full5→7 gate ACTIVE.**
b4a66d6f failed before V1/V2 on second resident readonly timeout with SAME live
custody.342 prerequisite tests passed;4 Jobs retired/archived;99 files twice;
installed48/gen47 unchanged. Parent now retries only that scoped readonly timeout,
max2 within SAME60s/RPC remaining budget. Records every retry; two fresh Observed
results/state+history equality remain mandatory. Success export still requires2
SDK25 snapshots/all57 files; failed export can preserve incomplete diagnostics.
Rust policy2/MSVC/resident reader7(+8 faults)/old-prefix/PS25 export cases passed.

Task **b2d3b220-9a87-4845-880f-903ac17d9edd**, run20261110-151654-f05d5db7 is ACTIVE:
A bcd320c/B20d/C46c/retained release helper26 f81. Runner46409/aux46411:1144;
primary13783:1143. Observe SAME handle, no replay on timeout. Worker stays running;
desktop unnecessary, no windows. SDK25 foundation stays off main26.

Next admitted7→8 source is separately prepared in feat/original-session-admitted-203
/d63fc35: strict enum, exact parent/CLI/PS, real V1 COMMIT barrier, readonly root/
abort/history/admission audit, independent28+prefix25 mutation checks. Post-merge
MSVC/Python/PS passed. Native5→7/release SQL timing, native7→8, NoOwnerWrite/Handoff/
succession/providers/U2–U4 and public install remain unproved.
[Authoritative current run and exact next actions](../../plans/worker-self-update/resident-readonly-retry-203-2026-11-10.md).

## История предыдущих попыток (не текущее состояние)


**2026-11-10/.203: V1 genuine keeper5 closing proved; release-helper retry ACTIVE.**
Taskf1311a7b failed only later: V2 acknowledged25→26/5→6, then original20s expired
before claim7. Opener11.173s in unoptimized helper. No deadline/guard was loosened.
341 prerequisites passed;4 Jobs retired/archive complete;181 files twice; installed
source48/gen47 unchanged. Source fixdca6455 reports retained opening failure promptly
(portable4/MSVC pass). SAME f81 helper rebuilt release/verified, SHAacd45952….
New A dca6455/B20d/C46c taskb4a66d6f/run20261110-140038-f38cae0a is ACTIVE:
runner42943/aux42945:1144, primary13783:1143. Observe SAME task; no replay on timeout.
Desktop unnecessary, no windows. SDK25 remains separate; native full5→7 proof,
V1-admitted7→8 and public install still pending.
[Authoritative run, artifacts, exact next actions](../../plans/worker-self-update/original-session-parent5-203-2026-11-10.md).


**2026-11-10/.203: parent5 fixture phase-filter fixed81db60e; fresh attempt active.**
First taskb7a70c67 passed337 prerequisites/actual two-generation prefix, then parent
missed renamed original-trigger phase and withheld guardian barrier. No SQL opened;
all four Jobs retired/archive complete;165 files twice, installed48/gen47 unchanged.
Fix uses actual trigger stem with portable2/MSVC/CLI3/PS5 checks. Fresh A81db/B20d/C46c
run20261110-130204-c7895594/taskf1311a7b is active; observe same handle, no duplicate.
SDK25 remains isolated, no native original closing/V2 success claimed yet.
[Failure, exact continuation and active run](../../plans/worker-self-update/original-session-parent5-203-2026-11-10.md).


**2026-11-10/.203: genuine parent5 source wired, full Windows gate running.**
Branch feat/original-session-parent5-203 through46c88bc; A2472/B20d/C46c, retained
helper26 f81. Real second generation preserves selected owner5 without claim6;
explicit selector/four-Job archive/live-prefix audit25, legacy defaults unchanged.
Linux555/MSVC Clippy/portable policies passed. Taskb7a70c67/run20261110-101940-9faa57c2
is active; do not duplicate it or claim native success. Worker48/gen47 and primary
controller13783 remain; desktop unnecessary. SDK25 foundation MUST NOT merge into main26.
[Current run, checks and continuation](../../plans/worker-self-update/original-session-parent5-203-2026-11-10.md).


**2026-11-10/.203: genuine parent5 prefix preparation.**
Actual V1 no-SQL confirmation reached; failed closing-observation FSM fixed130dd67.
Task72733347 safely retired, no native full-chain success. A/B prefix gives keeper2;
planned5→7 requires real second SDK25 generation and final owner preservation.
New fixture branch feat/original-session-parent5-203 /0bdb990 adds a dormant
OS-lock-only probe (portable4/MSVC Clippy passed), not yet wired/native-proved.
Main26/public install readiness unchanged. Next wire real A/B/C prefix, safe trigger
dispatch, original four-Job cleanup and independent reader, then run native gate.
[Evidence and implementation order](../../plans/worker-self-update/original-session-parent5-203-2026-11-10.md).


**2026-11-09/.203: main pulled887f25f, review fix and SDK25 continuation.**
Controller.203:1143 started; installed source48/gen47 connected/idle0/errors null.
Review fixed V1 authorization: actual peer before frame; original remaining startup
budget bounds its read as in V2. Local updater-dev636/8ignored/schema26 and Windows
Clippy passed. Frozen f81 Windows updater-dev641/42ignored passed, taskbe852709;
17 files twice, installed unchanged/idle0. SDK25 resident hook is being
implemented in separate feat/original-session-native-203 from9925667; NEVER merge
its SQL25 foundation into main26. Three input-policy regressions passed; no genuine
original-session/full workflow proof yet. Public update remains off.
[Review and continuation](../../analysis/updater-review-203-2026-11-09.md).


**2026-11-09/.204: frozen d835 actual Windows CLI9 PASSED; original authorization parking primitive added.**
Task1cd256a2/run20261109-140755-ca3e70be terminal0:normal6/fixture3,3 files twice,
source/schema26/image binding checked. Installed source48/gen47 unchanged/connected/
idle0/errors null, no windows/network, leave ordinary worker/controller. SDK25 client
code40469d7/daily555 remains separate. After this archive, validation-only parking
retains SAME accepted frame/context without reply/grant and blocks ordinary grant;
main+SDK25 MSVC validation/standard checks passed. Parking has not run in a genuine
session. Next resident hook/exact full native first scenario; all other updater
paths/mixed proof remain incomplete. No public enable; no external blocker.
[Exact evidence and next implementation](../../plans/worker-self-update/original-session-fixture-2026-11-09.md).

**2026-11-09/.204: SDK25 original-session client and SDK26 explicit validation image in source.**
SDK25 fixture branch retains SQL25/worker19; V2 client moves SAME session/registration/
closed predecessor, no future SQL reader. Selected48 client/11 own-worker tests and
MSVC43.72s passed; daily555/schema25 and Linux34.74s passed. Main adds a separate validation-only
bridge image with stubbed discovery, actual owner runtime, schema26, no public install;
normal updater support stays null. Actual local CLI3 fixture+6 normal, Linux35.63s/
MSVC52.51s Clippy/runner12 passed. Native hook/exact joined scenario still pending;
no genuine OriginalUpdaterSession/mixed proof claimed. Installed source48/gen47 healthy/
connected/idle0 unchanged before native work. [Scope and concrete next path](../../plans/worker-self-update/original-session-fixture-2026-11-09.md).

**2026-11-08/.204: shared keeper argv fix7b5857b PASSED actual Windows CLI6.**
Task13f9c126/run20261109-034933-a3a09679 terminal0/body7.32s/Cargo53.242s;
exact6 tests and schema26/source/manifest/probe cleanup checked,2 files twice.
Local CLI6/Linux34.07s/MSVC47.00s Clippy passed. Frozen8ca full Windows637
is separate; SDK25 receiver2892 native1/3.11s is separate synthetic-role/SQL fixture.
All tasks terminal; installed source48/gen47 unchanged/connected/idle0/errors null,
no GUI/network, leave ordinary worker/controller. No public enable or mixed proof.
Next: SDK25 original-worker V2 Rust client/driver and joined native chain;
NoOwnerWrite/committed abort/Handoff/current-owner/providers/mixed still incomplete.
No external blocker. [Exact evidence and continuation](../../plans/worker-self-update/bridge-reentry-entry-2026-11-08.md).

**2026-11-08/.204: SDK25 receiver frozen2892 passed actual Windows, main schema26 preserved.**
Fixture branch feat/sdk25-parent-prefix-204 (docs37385b1) keeps worker19/updater25;
1219 local tests, final34 keeper/4 CLI, Linux/MSVC Clippy passed. Native task9a600273
passed1/3.11s/16 files twice: actual IPC/normal0/Jobs drain, synthetic role/SQL/
worker confirmation. Main receives documentation only; never merge old SQL25 back.
Original worker-session/client/joined native/mixed proof remains to be connected.
[Exact source, results and next work](../../plans/worker-self-update/sdk25-v2-receiver-fixture-2026-11-08.md).

**2026-11-08/.204: V2 entry8ca full Windows637 PASSED; keeper argv bug found.**
Frozen task9eeae6ec/run20261109-031908-4904e160 succeeded0;23 files verified
twice/24 selector mutations. Installed source48/gen47 unchanged, connected/idle0.
Review found keeper V2 spawned unsupported bridge-reentry-internal. Source fix
uses shared bridge-internal argv builder plus actual CLI dispatch regression;
6 actual CLI cases/Linux34.07s/MSVC47.00s Clippy passed after fix; separate
Windows CLI6/7.32s passed (task13f9c126); V2 creator stays distinct; no query/
installation enable. Genuine original session/native Start/mixed still pending.
[Results, argv fix and limits](../../plans/worker-self-update/bridge-reentry-entry-2026-11-08.md).

**2026-11-08/.204:240 full Windows635 PASSED; distinct V2 internal entry source added.**
Taskd5d2825f/run20261109-024605-008a2014 terminal0; independent23 files twice/
24 selector mutations, actual local IPC included. Installed source48/gen47
unchanged/connected/idle0/errors null, no GUI, leave ordinary worker/controller.
New Entry enum/generic pinned input keeps strict V1/V2 decoders on SAME raw bytes;
V2 uses only actual V2 creator constructor. Same owner thread/failed preparation/
SQL attempt retained, Ready within original window, abort/cleanup afterwards,
normal0 only after known SQL retirement and final entry-pin check/drop. Five
reader cases passed incl12 V2 negatives; full local1320/18 ignored/138 groups/
contracts/UI/Linux Clippy37.08s passed; joined native scenario still pending. Handoff/committed-abort/initial-no-write/current-owner/providers/
mixed still required; future=None/query2=null/install off. No external blocker.
[Entry scope, completed240 gate and continuation](../../plans/worker-self-update/bridge-reentry-entry-2026-11-08.md).

**2026-11-08/.204:240 endpoint regression fixed and full local1318 passed; Windows d5d2825f running.**
Source2404470 (following050fec9) uses valid UUID cleanup endpoint; actual local
bind/call case added. Full local1318/18 ignored/138 groups/contracts/UI passed;
Linux59.14s/MSVC1m14s all-target Clippy after fix. Three cleanup cases cover actual local IPC
and pure correlation; worker3 covers own journal/guard only, fixture native grant.
Actual whole OriginalUpdaterSession/CLI still pending, not a mixed proof.
Full Windows taskd5d2825f-34a3-46d2-a2b8-075a81712c9f/
run20261109-024605-008a2014 accepted; build80.889s/warm1.451s, updater running.
Observe SAME context, never resubmit after timeout; archive/profile frozen.
Installed source48/gen47 unchanged/healthy/idle before acceptance; no GUI/network,
leave ordinary worker/controller. Next: V2 CLI/actual original session, then
initial/no-write/committed cleanup, bounded current-owner succession, all providers
and mixed U2–U4. Future=None/query2=null/install off. No external blocker.
[Exact archive, context and auditor](../../plans/worker-self-update/bridge-opening-confirmation-2026-11-08.md).

**2026-11-08/.204: endpoint review fix before Windows submission.**
050fec9 connects V2 original opening cleanup handlers; final review caught an
invalid prefixed IPC ID. Fixed with existing UUID derivation and actual local
bind/call test (3 cleanup tests passed0.06s; MSVC Clippy1m14s). 050 archive was
never submitted to Windows. Full local rerun and frozen Windows gate pending;
actual joined native scenario/CLI/initial-no-write/current-owner/providers/mixed
remain, future=None/query2=null/install off.
[Current scope and evidence](../../plans/worker-self-update/bridge-opening-confirmation-2026-11-08.md).

**2026-11-08/.204: bb4 full Windows629 PASSED; V2 no-admission worker/child cleanup handlers connected in source.**
Task82d7a8a3/run20261108-222416-74eacadb terminal0, independent21 files twice/
16 selector audits; installed source48/gen47 unchanged/connected/idle0/errors null.
No windows, leave ordinary worker/controller. New separate V2 cleanup challenge,
opaque original-worker grant/read-only Store/guard confirmation, first-result
memory, actual child/worker IPC handlers, direct keeper ACK/SAME SQL retirement
and original-worker closing observer are connected as Rust APIs. Abort listener
remains serviced during cleanup. Linux full1317/18 ignored/138 groups/contracts/UI,
Linux59.54s/MSVC49.23s Clippy/JSONschema/scaffold408, selected3 real worker-store and2 pure correlation
cases/runner12 passed. Actual joined native scenario and V2 CLI still unproved;
initial/no-owner-write/current-owner succession/all providers/mixed remain.
New group included in updater-dev; frozen archive profile used when observing
accepted runs. Future=None/query2=null/install off. No external blocker.
[Scope and continuation](../../plans/worker-self-update/bridge-opening-confirmation-2026-11-08.md).

**2026-11-08/.204: bb4 original opening SQL retirement passed actual Windows; full gate pending.**
Main bb4b8b7 keeps SAME successful/failed opener through actual SQLITE_BUSY,
checks typed original no-admission/full-history receipt and exclusive authority,
closes SQLite before DB pin/OS lease. Actual taskc8261725/run20261108-221954-67621766
PASSED3 cases/133.13s (Cargo196.406s): unchanged7, migrated5→6, claimed5→7,
successful7→8, outside lease/BUSY retention and changed report/history/transaction
refusal. Five report files twice; genuine SDK25 prefix, no owner rewriting.
Local full1312/18 ignored/138 groups/contracts/UI, Linux36.03s/MSVC49.61s Clippy,
407-doc scaffold/fmt passed. Installed source48/gen47 unchanged/connected/idle0
before the next gate; no GUI, leave ordinary worker/controller.

SAME frozen bb4 archive full task82d7a8a3-32f8-48b8-9466-ba3530994357/
run20261108-222416-74eacadb is accepted and pending. Observe SAME context;
no resubmission after observation timeout. d357 previous full628 separately PASSED.
SQL retirement remains a lower-level mechanism: actual SAME-session worker
confirmation/direct V2 ACK/native caller/current-owner succession still need
connection; no mixed workflow claim. Future=None/query2=null/install off.
[Evidence, pending task and continuation commands](../../plans/worker-self-update/bridge-opening-retirement-2026-11-08.md).

**2026-11-08/.204: d357 V2 closing receiver passed actual Windows IPC/Job/normal-child-exit; full gate pending.**
Main d357ca0 adds separate strict V2 closing namespace and native keeper receiver,
flat original/current owner receipts and direct created-child binding; V1 meaning
unchanged. Five data tests/full local1311/18 ignored/138 groups/contracts/UI,
jsonschema and workspace Linux/MSVC Clippy passed. Actual task878faefc/
run20261108-214632-45224107 PASSED3.65s: worker relay rejected, one child Report
ACK lost, SAME child Observe, original worker observes held Child normal0,
Jobs drain/invalid SQL sentinel unchanged. Sixteen files twice, canonical digest/
source/peer trace verified. Role/SQL/worker-confirmation remain synthetic, so no
actual original worker authorization/SQL retirement/reentry/mixed claim.

Same archive full task616f248f-b38c-40c1-8bd7-95c57d7c614f/
run20261108-215138-b498fbda is accepted and pending. Observe existing context,
never resubmit; exact commands/auditor in guide. Installed source48/gen47d2d8e3
unchanged after peer test, no GUI/network, leave ordinary worker/controller.
Future=None/query2=null/install off. Next after full gate: actual SAME-session
worker cleanup confirmation, typed original no-row SQL proof, one direct report/
ACK and exclusive writer/pin/owner/lease retirement, then bounded V2 current-owner
succession/entry/all providers/mixed U2–U4. No external blocker.
[Native proof, current task and exact continuation](../../plans/worker-self-update/bridge-closing-v2-receiver-2026-11-08.md).

**2026-11-08/.204: 123d full Windows623 PASSED; separate V2 closing receiver source in progress.**
Task8040a52f/run20261108-205135-a91569ee finished0, updater572/29 ignored +
control34/7 ignored +abort8/startup4/CLI5. Independent21 files twice/16 negative
selectors, all7 opening/7 Ready tests required; no full Main33/mixed claim.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors null, no windows,
leave ordinary worker/controller. Earlier genuine seven-case and5→7→abort→8
SQL gates remain separately scoped to123d. No native runs pending from them.

Separate V2 wire/keeper receiver now represents own migration/claim without
admission, preserving frozen V1 NoSqlAttempt. Actual Actor binds Report to held
created child/slot/custody and creator lineage; worker Observe cannot relay
Report. First report before ACK, conflicting versions refuse, actual try_wait0
alone marks normal exit. Report does NOT retire SQL/Job/slot; current-owner
reentry still refuses V2-only closing until its real transition is implemented.
Five synthetic tests, full local1311/18 ignored/138 groups/contracts/UI,
jsonschema and workspace Linux/MSVC Clippy passed; TS regenerated. Real V2
IPC/held-child/Job fixture is prepared; actual execution pending. Future=None/query2=null/
install off. Next: actual peer regression, SAME worker cleanup confirmation,
typed original SQL proof, direct ACK/exclusive retirement, bounded current-owner
V2 succession; then entry/all providers/mixed U2–U4. No external blocker.
[123d evidence](../../plans/worker-self-update/bridge-opening-history-2026-11-08.md),
[V2 receiver and remaining native work](../../plans/worker-self-update/bridge-closing-v2-receiver-2026-11-08.md).

**2026-11-08/.204: 123d full-history SQL proofs PASSED; full Windows gate currently RUNNING.**
Main123d4a2 retains successful/failed original opening receipts and complete
pre-effect SQL state, with no extra strong owner. Full local1306/18 ignored/
138 groups/contracts/UI and workspace Linux/MSVC Clippy passed. Genuine SDK25
seven-case test task6e341999/run20261108-204335-d7899f97 passed99.47s, and separate
5→7→abort→8 taskb4024e54/run20261108-205007-af80144d passed27.58s. Each verified
three files twice, source/parent immutable; actual COMMIT loss vs rollback and
duplicate were distinguished, reissue refused. No native peer/closing claim.

Full Windows task8040a52f-c470-4a35-95d6-e4e47c7b93d4/run20261108-205135-a91569ee
is accepted and authoritatively observed RUNNING on SAME clean123d archive;
observe existing accepted-run-info, never resubmit. Exact command/auditor/context
in the linked guide. Source48/gen47d2d8e3 unchanged; no GUI/network, leave worker/
controller running. Future=None/query2=null/install off. After full gate/health,
implement actual bounded V2 no-admission report/worker cleanup/direct keeper ACK/
exclusive writer+pin+lease retirement and normal child exit, covering first V1
child too; then V2 entry/all providers/mixed native U2–U4. No external blocker.
[Exact evidence, live run and continuation](../../plans/worker-self-update/bridge-opening-history-2026-11-08.md).

**2026-11-08/.204: complete original opening history retained on success/failure; no native retirement yet.**
Successful claim now keeps original receipts in SAME journal with a weak actual
lease identity (no extra strong owner). Locked pre-effect rows/DDL/sequence hashes
exclude only separately checked own owner/epoch; schema25→26 additions derive
from real DDL in memory. Foreign coherent content/DDL/sequence or cold/equal-data
owner reconstruction refuses. V2 actor retains pre-SQL spec, observes original
admission before no-row history/parent/own-session checks. Unchanged duplicate
historical root key remains data only; no fresh admission/Handoff permission.
Selected7 SQL tests passed, including real SQLITE_BUSY writer retention. Full
local1306/18 ignored/138 groups/contracts/UI and workspace Linux+MSVC all-target
Clippy passed. Extended genuine SDK25 Windows proof is prepared/pending.
No wire/schema/installed runtime/budget changes, Future=None/query2=null/install
off. Next remains actual V2 worker cleanup/direct original-keeper ACK and exclusive
writer/pin/lease/child retirement, covering first V1-created schema26 child too;
then V2 CLI/all provider phases/mixed native U2–U4. No external blocker known.
[Exact implementation, test scope and continuation](../../plans/worker-self-update/bridge-opening-history-2026-11-08.md).

**2026-11-08/.204: a745 native618 + genuine no-admission observation PASSED; V2 owner/Ready source implemented.**
Task9429a9d5/run20261108-172041-437222f8: full Windows618,21 files twice/16
negative selections, all four opening regressions required. Separate genuine
SDK25 task4abe3477/run20261108-171634-b39f30ca: own6/7/7 observations1 passed,
44.50s, immutable parent5/source, no admission/writes/unlock/native retirement.
Installed source48/generation47d2d8e3 unchanged, connected idle0/errors null;
no test GUI/network, leave ordinary worker/controller running.

New OriginalReentryAdmission transfers SAME actual V2 creator/nonce/early abort
receiver, prepares endpoints before SQL, retains opening/owner/attempt/new COMMIT,
refuses reissue and produces strict V2 Ready only from SAME live journal/authority.
Late read-only observation retains original resources without renewing startup.
Private V2 phase slot is only reserved, no Handoff/control/effect permission yet.
Two new data projection tests cover exact full admission and both owner formulas;
full local1303/18 ignored/138 groups/contracts/UI and workspace Linux/MSVC
all-target Clippy passed. No actual V2 CLI/actor execution
or completed no-row closing/retirement/mixed native U2–U4 is claimed. Future=None/
query2=null/install off. Next: versioned actual no-admission closing/current-owner
proof and exclusive retirement, V2 entry/Handoff/control/all provider phases.
[Native evidence/recovery requirements](../../plans/worker-self-update/bridge-migration-without-admission-2026-11-08.md),
[V2 owner implementation/continuation](../../plans/worker-self-update/bridge-reentry-owner-2026-11-08.md).

**2026-11-08/.204: original opening writer/receipts retained; no-row native closing still open.**
Writer now enters failure container BEFORE backup/DDL/COMMIT; actual generated
migration/claim receipts are captured before writes and survive late errors.
Readonly SAME-connection observation resolves exact before/expected state without
reissue/unlock; foreign/changed/open-transaction cases refuse. Diagnostics are
DATA ONLY, not native/retirement permission. Four new SQL tests; selected16/1
ignored, full local1301/18 ignored/138 groups/contracts/UI and workspace Linux/
MSVC Clippy passed. New genuine SDK25 prefix three-case Windows test prepared,
native execution pending. Future=None/query2=null/install off. Next: real
versioned no-admission closing/retirement, V2 owner/Ready/all provider phases.
[Implementation, evidence scope and continuation](../../plans/worker-self-update/bridge-migration-without-admission-2026-11-08.md).

**2026-11-08/.204: pinned-input aeea7ba actual CLI regression PASSED; next no-admission recovery.**
Task8755bbcc/run20261108-162454-a7a86746: actual CLI/direct original-child report/
lost ACK/normal exit/input pin release,5 files twice/28 negatives. No native SQL
or actual original-worker authorization is claimed by that fixture. Prior genuine
SQL5→7→abort→8 and Ready613 gates remain separately scoped. Source48/gen47d2d8e3
unchanged/healthy/idle0, no windows, no active native run; leave worker/controller.
Next fix: original attempt can migrate to6/claim7 and fail BEFORE admission; it
currently retains barriers but cannot finish closing/reentry. Persist expected
own receipts before COMMIT/checkpoints and add versioned actual no-row retirement,
never invent a late root or adopt foreign6. Then retained V2 actor/all providers.
Future=None/query2=null/install off; no external blocker known, full goal active.
[Exact next requirement](../../plans/worker-self-update/bridge-migration-without-admission-2026-11-08.md).

**2026-11-08/.204: Ready fa33333 PASSED full Windows613; same-handle config fix prepared.**
Taskdbc44125/run20261108-160522-1213551c;21 files twice/16 negative selectors,
all5 new Ready tests independently required. No actual V2 server/mixed claim.
Entry and shared V1/V2 creator pins now parse config from SAME bounded held file,
with one validator and shared full-hash JSON reader; path freshness/guards remain.
Artifact2/entry3 tests and Linux/MSVC Clippy passed. Native actual CLI/pin-release
regression pending on the new source, separate from fa33333. Future=None/query2=null/
install off; worker48/gen47d2d8e3 unchanged, no windows, leave it running.
[Input scope and next check](../../plans/worker-self-update/bridge-pinned-input-2026-11-08.md),
[Ready results and retained-owner continuation](../../plans/worker-self-update/bridge-reentry-ready-2026-11-08.md).

**2026-11-08/.204: V2 Ready data/client prepared; full local1295 passed.**
Separate strict V2 frames bind full creator/current7→new8 and preserve historical5;
no-SQL5→7 uses actual migration. SAME held child/closing/files/startup window,
first valid Ready receipt kept before late physical checks; changed/old-root
aliases refused. Five selected tests; TypeScript contracts regenerated.
No V2 Ready producer, actual V2 CLI/Handoff/control/closing or mixed proof yet;
query2=null/future=None/install off. Unix CLI fixtures serialize copy/fork/exec
boundary after observed ETXTBSY;5 default CLI tests/full local passed without
changing budgets. Final selected5 tests/Linux+MSVC Clippy passed; Windows component gate pending.
[Exact scope and next retained-owner integration](../../plans/worker-self-update/bridge-reentry-ready-2026-11-08.md).

**2026-11-08/.204: genuine25 prefix and composed SQL5→7→abort→8 PASSED.**
SDK25 producer72d78c5 full Main33 task998f9717 passed/148 files twice/106 report
negatives; original Jobs retired, queue/history preserved, production refused.
Modern26 e515757 taska890773a passed actual full-prefix SQL migration/admission/
cleanup/retirement/reentry;3 files twice. First admission10.994s, second5.976s,
test23.73s. Peer/closing metadata remains synthetic; no live V2 authority or
mixed-SDK workflow is claimed. Installed worker48/gen47d2d8e3 unchanged/healthy/
idle0; no windows, leave ordinary worker/controller running. V2 Ready data/client
is being developed in main; future=None/query2=null/install off.
[Exact hashes, scope and next native integration](../../plans/worker-self-update/bridge-reentry-sql-2026-11-08.md).

**2026-11-08/.204: genuine SDK25 capture running; composed SQL regression prepared.**
SDK25 producer72d78c5 is isolated on feat/sdk25-parent-prefix-204; actual25/19
constants unchanged. Full Main33 task998f9717/run20261108-113653-9c69116d is
running; observe SAME saved context in the SDK25 worktree. Main26 adds explicit
Windows-only ignored full-prefix SQL5→7→abort→8 check. Native execution still
pending; the new test's peer/closing metadata is synthetic and grants no live
custody. Selected15 cleanup/reentry tests and Windows compilation passed.
[Exact scope, source pins and continuation](../../plans/worker-self-update/bridge-reentry-sql-2026-11-08.md).

**2026-11-08/.204: claim transaction fenced; V2 SQL entry implemented, composed positive gate pending.**
Exact captured owner and no-active-root/supervisor checks now run IN the claim
transaction; V1/V2 history is rechecked there. Unknown results retain the same
writer/lease. V2 entry requires actual opaque native scope and fixed runtime.
On-demand per-phase SQL timing added. Selected5 snapshot/12 migration/3 parent
tests and full local1290/18 ignored/138 groups/schema26/contracts/TypeScript/UI
plus Linux/MSVC Clippy passed. The partial old fixture
is correctly refused, not used as a positive full-history proof. Next: capture
genuine SDK25 parent5 history BEFORE Main33 cleanup's owner6, prove composed
SQL5→7→8, then connect typed execution/phase operations. Future=None/query2=null/
install off. Previous e6ce82e full Windows PASSED599/21 files twice/16 negatives,
954.471s; installed worker48/gen47d2d8e3 unchanged/connected/idle0/errors=null.
Code f934182 full Windows PASSED608 tests (557 updater,34 control,8 abort,
4 startup,5 CLI),21 files verified twice/16 negative selector audits;
task7b0a9658/run20261108-110401-daed0697. Initial build45.486s, updater488.869s,
control216.878s. Report SHA c6cd65643a0c3ae83a0ebf6ff710fc6beadd1159a6ebcbbb308fd76ea696e067.
Installed source48/gen47d2d8e3 still connected/idle0/errors=null. No windows;
leave the installed worker/controller running. Composed/native V2 is still pending.
[Exact scope, fixture hook and continuation](../../plans/worker-self-update/bridge-reentry-sql-2026-11-08.md).

**2026-11-08/.204: V2 native client/worker authorization/startup abort passed local checks.**
Actual original closing custody gates Start/Observe and held-child authorization;
first Created PID survives pin errors, lost ACK keeps the same nonce/attempt.
Fresh V2 scope binds abort before authorization, retains partial binding, and
uses the original startup deadline. Pending abort grants no SQL/cleanup.
Five new pure tests/all21 selected reentry tests and full local1281/18 ignored/
138 groups/schema26/contracts/TypeScript/UI plus Linux/MSVC Clippy passed. No actual V2 CLI/SQL/mixed proof; query2=null,
future=None/install off. Previous a8abbe6 full Windows PASSED594 tests/21 files
verified twice/16 negatives,706.408s; worker48/gen47d2d8e3 unchanged/connected/idle0.
Code e6ce82e pushed. Full SAME archive running as6884721e-2407-49cd-b1ec-515135b15cfa,
run20261108-101425-8855b518; observe SAME accepted context, no replay.
[Exact scope and next SQL integration](../../plans/worker-self-update/bridge-reentry-authorization-2026-11-08.md).

**2026-11-08/.204: same-registration transfer and V2 file preparation passed local checks.**
Transfer retains original Active/config/registration and closed child, rechecks
own-worker receipt/guard without writing, and never releases/reacquires the slot.
V2 wrapper is written once through a shared private encoder. Full local1276/18
ignored/138 groups/schema26/contracts/TypeScript/UI and Linux/MSVC Clippy passed. Actual V2 Start/worker authorization/SQL
remain open; query2=null/future=None/install off.
Code a8abbe6 is pushed. Actual V1 CLI regression9b1ea178 PASSED/5 files twice/
28 negative mutations,179.672s. Full SAME archive accepted as55414f42-6477-4503-b999-4b1358babb96,
run20261108-050908-b0f715ab; observe SAME accepted context, no replay.
Previous source dbb6f85 full Windows PASSED590 tests/21 files twice/16 negatives,
744.928s; installed worker48/gen47d2d8e3 unchanged/connected/idle0/errors=null.
[Exact scope and continuation](../../plans/worker-self-update/bridge-reentry-session-2026-11-08.md).

**2026-11-07/.204: V2 actual-creator binding implemented; native execution pending.**
Separate strict wrapper/attestation binds actual retained V2 child and keeps
historical parent distinct from current-owner receipts. Shared physical pin code
reads bounded bootstrap bytes from SAME pinned handle; no V1 authority reuse.
Seven new pure tests (14 reentry total), full local1272/schema26/contracts/UI and
Linux+MSVC Clippy passed. Actual V2 CLI/worker authorization/SQL are not connected.
Previous source5833ad8 full Windows PASSED583 tests/21 files twice/16 negatives;
worker48/gen47d2d8e3 unchanged/connected/idle0/errors=null, no windows.
New source needs actual V1 pin-regression and full Windows. Query2 reentry=null;
future=None/install off; no external blocker known.
[Scope and exact continuation](../../plans/worker-self-update/bridge-reentry-creator-2026-11-07.md).

**2026-11-07/.204: keeper V2 source5833ad8 native V1 regression PASSED.**
Local1265/schema26/contracts/UI/Linux+MSVC Clippy passed; actual-CLI V1 regression
f34bec44 PASSED/5 files twice/28 negatives. Actual V2 creation/SQL remains open.
Full SAME archive accepted as `38085a95-3383-4aca-8feb-8518065ce5a4`, run20261108-033646-352062fe;
observe SAME accepted context, no replay. SDK25 closing63d927e compatibility521
already closed; its history merged without changing main schema26/V2 code.
No windows; ordinary worker/controller remain. Next: V2 creator/worker binding,
same registration transfer, fresh SQL fence and versioned phase operations.
Query2 reentry=null; future=None/install off; no external blocker known.
[Exact source/task/evidence and continuation](../../plans/worker-self-update/bridge-reentry-2026-11-07.md).

**2026-11-07/.204: keeper reentry V2 model/dispatch verified locally.**
Separate Start/Observe binds exact closed attempt; retired correlations/child
handles retained, stale Ready reset before create, no-SQL preserves last SQL owner.
Seven new pure tests;5 actual CLI tests; local1265/18 ignored/138 groups/schema26/
contracts/UI and Linux+MSVC Clippy passed. No actual new V2 coordinator/SQL claim.
New marker-bound query2 returns reentry=null; V1 unchanged, future=None/install off.
SDK25 source63d927e Windows521/21 files twice/16 negatives closed. Worker48 remains.
Next: original creator/worker V2 authorization, same-slot transfer, fresh SQL fence
then versioned Ready/Handoff/abort/closing and genuine mixed gate.
[Implementation and remaining work](../../plans/worker-self-update/bridge-reentry-2026-11-07.md).

**2026-11-07/.204: SDK25 closing gate closed; V2 keeper transition in progress.**
SDK25 source63d927e: Windows521 tests/21 files twice/16 selection negatives;
local1202/schema25/contracts/UI/Linux+MSVC Clippy passed. Worker48/gen47d2d8e3
freshly unchanged/connected/idle0/errors=null; no windows.
Main now develops separate reentry V2 Start/Observe and retained closing lineage;
7 synthetic keeper/discovery tests passed, new CLI/MSVC checks running.
Actual fresh V2 entry/SQL/Ready/Handoff/abort/closing and mixed proof remain open.
Query2 advertises reentry=null; future=None/install off.
[Closed SDK25 gate](../../plans/worker-self-update/bridge-closing-2026-11-07.md) and
[next binding/SQL fence](../../plans/worker-self-update/bridge-reentry-2026-11-07.md).

**2026-11-07/.204: closing прошёл полный Windows gate; SDK25 gate running.**
Code8d566c2: full Windows574 tests (527 updater/34 control/6 own-abort/4 startup/
3 CLI),21 files twice/16 selector refusals;709.681s. Все10 SQL cleanup/retirement
и9 closing unit tests проверены. Отдельный actual-CLI no-SQL gate:5 files/28
negatives,normal exit0/lost ACK/foreign peers/pins. Full Main33/mixed не заявлены.
SDK25 port63d927e: local1202/schema25/contracts/UI/Linux+MSVC Clippy passed;
full Windows task `6a79f0f3-00a9-41ea-ade3-9c1e46274634` accepted, observe SAME
context under `.winbridge/sdk25-closing-204/.winbridge/updater-dev/20261108-030317-b6522e12/`.
Установленный source48/gen47d2d8e3 unchanged/connected/idle0/errors=null после main;
окон нет. Next: versioned reentry/live current-owner fence; future=None/install off.
[Evidence, timings and continuation](../../plans/worker-self-update/bridge-closing-2026-11-07.md).

**2026-11-07/.204: direct keeper closing native gate PASSED; full running.**
Code8d566c2: actual updater CLI, lost closing ACK/Observe, worker+sibling relay
refusal, normal exit0 and released input pins; V1 relaunch refused. Task2ddfe6bf/
run20261108-024551-bbc40935; independent5 files twice/28 negatives,207.885s.
Synthetic role/Start/worker confirmation, no SQL owner or mixed-workflow claim.
Linux1256/contracts/UI/Linux+MSVC Clippy passed. Full SAME archive accepted as
`e9e8171f-f81e-4dcf-adb1-adf14d4f90f5`; observe original accepted context.
SDK25 closing client backport in progress; next-owner/V2 remains next.
Installed runtime unchanged, no windows, future=None/install off.
[Scope, evidence, timings and remaining work](../../plans/worker-self-update/bridge-closing-2026-11-07.md).

**2026-11-07/.204: direct keeper closing реализован; Windows pending.**
Отдельный frozen namespace хранит отчёт actual child до ACK; lost return допускает
только Observe. После ACK закрывается SAME SQLite и все исходные authority refs;
SQLITE_BUSY сохраняет writer/lease. Keeper проверяет normal exit своим Child handle.
Linux1256/18 ignored/138 groups/contracts/UI и Linux+MSVC Clippy passed.
Подготовлен native gate с actual updater CLI/lost ACK/foreign peers/normal exit.
V1 остаётся single-shot; next-owner/V2 launch и SDK25 backport ещё не подключены.
Future=None/install off, установленный worker не менялся.
[Точный scope и продолжение](../../plans/worker-self-update/bridge-closing-2026-11-07.md).

**2026-11-07/.204: три ветки .205 в main; SQL abort finalization проверен.**
Code27b5495: точное сравнение root перед terminal COMMIT,7 новых SQL/OS-lock
регрессий; reader анализирует проверенные bytes без повторного открытия отчёта.
Linux1244/18 ignored/138 groups, compiled schema26/contracts/UI/Linux+MSVC Clippy
passed. Windows d4a94604 terminal PASSED515 updater/34 control/6 worker-abort/
4 startup/3 CLI; все7 новых SQL-тестов,21 files twice/16 selector refusals.
13m1.3s; основные затраты updater/control test bodies. Source48/gen47d2d8e3
установленного worker не менялся, .204 connected/idle0/errors=null; окон нет,
обычный worker/controller оставлены работать. Next: direct original keeper
closing report, normal exit и live closing-owner fence; future=None/install off.
[Ревью, точный native контекст, timings и продолжение](../../plans/worker-self-update/bridge-abort-sql-finalization-2026-11-07.md).


**2026-11-07/.204: Windows full27b5495 запущен.**
Linux1244/18 ignored/138 groups/contracts/UI/Linux+MSVC Clippy passed;10 profile/
report-reader tests passed. Task `d4a94604-4210-4eac-8933-2bc05833c2e9`, run
`20261107-220520-2c11d7ea`, original context
`.winbridge/updater-dev/20261107-220520-2c11d7ea/accepted-run-info.json`.
Наблюдать SAME task, без повторной выдачи. Рабочий worker48/gen47d2d8e3 не менялся;
новых окон нет. SQL Completed не даёт normal-exit/closing-owner разрешения.
[Scope и точная команда наблюдения](../../plans/worker-self-update/bridge-abort-sql-finalization-2026-11-07.md).

**2026-11-07/.204: merge/review .205, SQL abort finalization.**
Все три ветки объединены; main остаётся schema26, SDK25 source/history сохранены.
Исправлено принятие изменённой root перед terminal abort COMMIT; добавлены7
реальных SQLite/OS-lock тестов (включая lost COMMIT returns и pre-Handoff absence).
Linux1244/18 ignored/138 groups, compiled schema26/contracts/UI и Linux/MSVC
Clippy passed; целевые SQL7 passed. Windows нового снимка ещё не запускался.
Main33 readonly audit повторён:fullMain33=true/102 negatives. SDK25 Windows
28adffa0 terminal PASSED466/34/6/4/2,21 files verified twice; без нового запуска.
Контроллер .204 восстановлен прежним binary48, установленный worker48/gen47d2d8e3
подключён/idle0/errors=null. SQL finalization не даёт closing-owner/exit разрешения.
[Изменения, проверки и продолжение](../../plans/worker-self-update/bridge-abort-sql-finalization-2026-11-07.md).


**2026-11-07/.204: интеграция трёх веток .205 в main.**
Main33 audit, SDK26 retained bridge и SDK25 client объединены. Main сохраняет
schema26/server/SQL и более полные общие client-тесты; отдельная ветка
`feat/bridge-client-sdk25-205` остаётся воспроизводимым настоящим SDK25, а не
заменой schema26. Её история и source-bound результаты сохранены.
[SDK25 abort intent](../../plans/worker-self-update/bridge-abort-client-2026-11-07.md)
и [SDK25 worker confirmation](../../plans/worker-self-update/bridge-abort-worker-client-2026-11-07.md).
Незавершённый SQL-finalization из5141622 перенесён для ревью и продолжения;
новые проверки объединённого состояния ещё не завершены.


**2026-11-07/.205: original abort own-worker confirmation799b877 Windows closed.**
Full local1237/schema26/contracts/UI/Linux+MSVC Clippy and full Windows508 updater/
34 control/6 own-worker/4 startup/3 CLI passed. Independent21 files twice/16
selection refusals. SDK25 client83c4a92 local1193/compiled schema25/Clippy passed;
its full Windows task28adffa0/run20261107-155255-69595b48 is running.
Observe SAME accepted context in SDK25 worktree, no replay. Installed source48/
gen47d2d8e3 freshly unchanged/connected/idle0/errors=null after main closure;
no windows, ordinary worker/controller remain. WorkerConfirmed is NOT fresh SQL
final abort/normal exit/closing-owner or original Active/mixed proof. Next: fresh
separate finalization authority, including pre-Handoff absent supervisor; never
elevate old intent capabilities or weaken legacy checks. Future=None/install off.
[Evidence and remaining work](../../plans/worker-self-update/bridge-abort-worker-confirmation-2026-11-07.md).


**2026-11-07/.205: original abort own-worker confirmation verified locally.**
Opt-in original-peer challenge plus opaque original session/view can inspect only
the worker's OWN journal, CAS-release its matching SourcePending lease once and
atomically restore the sealed original Active startup guard. Unknown outcomes
retain the same snapshot/receipt/publication; no future updater SQLite in SDK25.
Full local1237/18 ignored/138 groups/schema26/contracts/UI and Linux/MSVC
Clippy passed, including all3 client and6 worker tests. Clean native/full Windows
pending. WorkerConfirmed is NOT fresh
SQL cleanup/final abort/normal exit/closing-owner permission. cfe8f59 full Windows
closed505/34/4/3,19 files twice/12 selector refusals. Fresh installed-worker check:
source48/gen47d2d8e3 connected to.205/idle0/errors=null. Future=None/install off.
Code799b877 native guard PASSED43/3 files twice; synthetic role/Start/server,
no app cleanup/Active/mixed proof. Full Windows task41d773d1/
run20261107-153917-ed7d7317 now running; observe SAME context, no replay.
SDK25 code83c4a92 full local1193/schema25/contracts/UI/Linux+MSVC Clippy passed;
clean archive ready, Windows not submitted until main full terminates.
[Scope, checks and remaining work](../../plans/worker-self-update/bridge-abort-worker-confirmation-2026-11-07.md).


**2026-11-07/.205: SQL intentcfe8f59 native no-SQL guard PASSED.**
43 negatives/3 files twice, same original peer/ACK/pins with synthetic role/Start/
server and forced fixture termination; NOT SQL/cleanup/original Active/mixed proof.
Full local1228/schema26/contracts/UI/Linux+MSVC Clippy passed, all6 intent units.
Full Windows44eb03b5/run20261107-113503-481ad01a now running on SAME archive;
observe that accepted context, no resubmit. SDK25 client427f9b8 full Windows463/
34/4/2 passed,19 files twice/8 selector negatives; no SQL26/coordinator port.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors=null after guard;
no windows. Complete abort cleanup/own-worker confirmation/keeper closing fence/
provider/mixed/families/phase custody/U2–U4 remain. Future=None/install off.
[Source-bound evidence and original full context](../../plans/worker-self-update/bridge-abort-sql-intent-2026-11-07.md).


**2026-11-07/.205: SQL intentcfe8f59 frozen, native guard running.**
Full local1228/schema26/contracts/UI/Linux+MSVC Clippy passed, all6 intent tests.
Exact same-owner BeginAbort callback only; no cleanup/release/finish grant.
Guard976d3948/run20261107-113208-52cafe96 is running on SAME archive; observe that
same task. New full Windows not yet submitted. SDK25 client427f9b8 Windowsaae87880
PASSED463/34/4/2,19 files twice/8 selector negatives; client remains genuine25,
no SQL26/server/entry/intent port. Installed source48/gen47d2d8e3 unchanged/
connected/idle0/errors=null before guard; no windows. Future=None/install off.
Actual cleanup/own-worker confirmation without future SQL, keeper closing fence,
provider/mixed/families/phase custody/U2–U4 remain. Preserve cold owner6/parent5.
[Evidence and original live context](../../plans/worker-self-update/bridge-abort-sql-intent-2026-11-07.md).


**2026-11-07/.205: SQL abort-intent callback verified locally.**
Exact original admission/peer approval/process/owner/physical File reserves only
BeginAbort; shared gate blocks ordinary/derived baseline effects. Same issued
intent/root remembered before COMMIT and observed after unknown return, never
cold attachment/retry. Full local1228/18 ignored/138 groups/contracts/UI/schema26
and Linux/MSVC Clippy passed, including all6 SQLite/OS-lock tests. New source-bound
native/full Windows pending. No cleanup/release/finish/next-owner permission.
SDK25 client427f9b8 full Windowsaae87880 remains running; its local1184/schema25/
Clippy passed. Main5e23f55 full Windows499/34/4/3 passed. Future=None/install off;
actual cleanup/own-worker confirmation/keeper closing fence/provider/mixed/
families/phase custody/U2–U4 remain. No SDK25 SQL/coordinator port.
[Source, checks and next](../../plans/worker-self-update/bridge-abort-sql-intent-2026-11-07.md).


**2026-11-07/.205: original SQL abort-intent scope in progress.**
One native original-peer proof + known admission reserves a BeginAbort-only
callback over the SAME physical lease. Shared abort gate fences ordinary and
derived baseline callbacks; no cleanup/release/finish permission. Exact intent/
root pair captured before COMMIT; lost return observes the SAME issue, no cold
attach or retry. Five SQLite/OS-lock tests passed; constructor negative test and
full local/Linux+MSVC Clippy running, new clean native/full Windows pending.
No SDK25 SQL/coordinator port. SDK25 client427f9b8 local1184/schema25/Clippy passed;
its full Windowsaae87880/run20261107-112002-91adeb92 is running. Frozen main5e23f55
full Windowsa7b1313c PASSED499/34/4/3,19 files twice/12 selector negatives.
Physical cleanup/worker confirmation without future SQL/keeper closing witness/
provider/mixed/families/phase custody/U2–U4 remain. Future=None/install off;
preserve cold owner6/parent5. Normal worker/controller remain; no windows to close.
[Implementation, evidence and live contexts](../../plans/worker-self-update/bridge-abort-sql-intent-2026-11-07.md).


**2026-11-07/.205: original-peer abort intent5e23f55 native PASSED.**
Actual peer/entry pins and pending authorization: invalid sibling/token/input/
premature Observe refused; one Request/lost ACK/same binding observation, no SQL
or authorization replay.43 negatives/3 files twice. Synthetic role/Start/server
and forced fixture termination remain explicit; no app cleanup/release/closing
owner/OriginalUpdaterSession/CLI/mixed claim. Full local1222/schema26/contracts/
UI/Linux+MSVC Clippy passed. Full Windowsa7b1313c/run20261107-110612-acf7508f is
running; keep the same accepted context. SDK25 selective client port is dirty,
its sequential full/schema25/Clippy checks running; no parallel Debian Cargo.
Installed source48/gen47d2d8e3 unchanged/connected/idle0/errors=null after native
intent guard; no windows. Real cleanup/closing fence/provider/families/phase
custody/mixed/U2–U4 remain; future=None/install off. Cold owner6/parent5 stays.
[Evidence, live contexts and next](../../plans/worker-self-update/bridge-abort-intent-2026-11-07.md).


**2026-11-07/.205: authenticated abort intent source in progress.**
Separate pre-SQL endpoint verifies original peer/pins/input/token and latches
before ACK. Valid Request interrupts the SAME pending authorization RPC; invalid
frames/Observe keep it pending without reissue. Latched intent fences new work,
retains resources and reports pending, never cleanup/release. Two synthetic-data
latch tests/latest all-target MSVC check/new reader regressions passed. Full local/
Linux+MSVC Clippy running; new original-peer native fixture/full Windows pending.
No SDK25 abort-client port yet; future=None/install off. Genuine abort cleanup/
closing-owner fence/provider/mixed/families/phase custody/U2–U4 remain open.
Frozen admission observerfe07754 full Windows4f2f4ae3 PASSED497/34/4/3,
19 files twice/12 coverage refusals/all5 new admission tests. Installed source48/
gen47d2d8e3 unchanged/connected/idle0/errors=null; no windows to close.
[Current implementation and next](../../plans/worker-self-update/bridge-abort-intent-2026-11-07.md).


**2026-11-07/.205: admission observation fe07754 native retention PASSED.**
Full local1220/schema26/contracts/UI/Linux+MSVC Clippy passed. Frozen retention
9bfd3873 passed50 negatives/3 files twice; synthetic server/role/Start and forced
fixture termination remain explicit, no positive SQL/original Active/mixed/abort
claim. Full Windows4f2f4ae3/run20261107-104148-843e3b92 is running; observe the SAME
accepted task, no resubmit. Independent full reader requires all5 new attempt
tests plus prior guards and3 CLI cases. Installed source48/gen47d2d8e3 unchanged,
connected/idle0/errors=null after retention; normal worker/controller remain,
no windows to close. Original abort/closing-owner fence has a concrete plan but
is unimplemented; future=None/install off. Cold owner6/parent5 refusal stays.
[Evidence and task context](../../plans/worker-self-update/bridge-admission-observation-2026-11-07.md),
[abort implementation order](../../plans/worker-self-update/bridge-abort-closure-2026-11-07.md).


**2026-11-07/.205: original admission COMMIT observation verified locally.**
An opaque live attempt retains the SAME process/Arc<File>/owner and exact receipt
before COMMIT. Lost return can only observe its own issue; cold/external rows,
open transactions and reissue are refused. Five new SQLite/OS-lock tests passed;
full local1220/18 ignored/138 groups/contracts/UI/schema26 and Linux/MSVC Clippy
PASSED. New source-bound native/full Windows checks pending. This is not abort,
cleanup permission or a next-owner fence; future=None/install off.
Frozen entry2eacf6e full Windows8b1d2877 PASSED492/34/4/3,19 files twice/
12 selector refusals. Installed source48/gen47d2d8e3 unchanged/idle0, no windows.
Original Active/production Start/mixed workflow, authenticated abort, other
families/phase custody and U2–U4 remain. Preserve cold owner6/parent5 refusal.
[Evidence and next](../../plans/worker-self-update/bridge-admission-observation-2026-11-07.md).


**2026-11-07/.205: owner entry2eacf6e native retention PASSED.**
Actual owner function/thread/pins survives unknown authorization ACK without
SQL or retry;50 evidence negatives/3 files twice. Synthetic server/role/Start,
forced owned fixture termination: no actual CLI binary, OriginalWorkerSession,
production Start, mixed workflow or application abort proof. Full local1215/
schema26/contracts/UI/Linux+MSVC Clippy passed. Full Windows task8b1d2877-017a-4cfe-8740-0f71ce7497c9
is running; new actual CLI negative case/remaining component gate pending.
Installed source48/gen47d2d8e3 unchanged/idle0/errors=null after retention guard;
no windows to close. Abort/provider/other families/phase custody/mixed/U2–U4
remain; future=None/install off. Preserve cold owner6/parent5 refusal.
[Source-bound evidence and next](../../plans/worker-self-update/bridge-entry-2026-11-07.md).

**2026-11-07/.205: fresh bridge owner entry source verified locally.**
Fixed CLI/input/config loader precedes actual creator/worker authorization. A
separate8MiB owner thread retains the same pins/journal/lease on unknown admission
and marks baseline dispatch before effects. No replay/implicit barrier release.
Full local1215/schema26/contracts/UI and Linux/MSVC Clippy PASSED; new native
retention/CLI/full Windows pending. Reader50 mutations/4 tests and profile/legacy
reader regressions passed, synthetic data only. Entry-native fixture scopes out
actual CLI binary/OriginalWorkerSession/production Start/app abort/mixed workflow.
Frozen dispatcher00ddaeb full Windows5f1c8a00 PASSED489/34/4/2,19 files twice/
8 coverage refusals/all3 named-pipe tests. Installed worker unchanged/idle0 and
controller.205 connected on recheck. Future=None/install off; abort/provider,
other families/phase custody/mixed/U2–U4 remain.
[Implementation and next](../../plans/worker-self-update/bridge-entry-2026-11-07.md).

**2026-11-06/.205: dispatcher00ddaeb native refusal guard PASSED.**
66 negatives/3 files twice; actual original opaque object refuses dispatch before
its own admission COMMIT. Synthetic authorization server/role/Start scope retained,
no original Active/peer positive or mixed claim. Full local1211/schema26/contracts/
UI/Linux+MSVC Clippy passed. Full Windows task5f1c8a00-b65e-4e5b-8c00-2e29017647fa is
running; its3 actual named-pipe routing/cancellation tests are still pending.
SDK25 source8edf0a1 full6d44652e PASSED461/34/4/2,19 files twice/8 coverage
refusals/all4 client tests. Installed source48/gen47d2d8e3 unchanged/idle0 after
terminal guard; normal worker/controller remain, no windows to close. Entry/
provider/Start/abort/phase custody/mixed/U2–U4 remain; future=None/install off.
[Source-bound evidence and next](../../plans/worker-self-update/bridge-dispatcher-2026-11-06.md).

**2026-11-06/.205: retained bridge request dispatcher verified locally.**
One actor accepts Ready/Handoff/control from its same listeners and invokes the
original typed peer/owner/phase handlers. Cancelled accepts retain listeners;
disabled control cannot fall back to another channel. Dispatch refuses before
this process's own admission COMMIT. Three real local IPC tests, full local1211/
18 ignored/138 groups/contracts/UI and Linux/MSVC Clippy PASSED; schema26 verified.
Reader66 mutations/4 synthetic tests passed; new native guard/full pending.
Fresh owner entry/provider/Start/abort and mixed-SDK remain open; future=None/
install off. Frozenb7e52ef full Windows92239cd3 PASSED486/34/4/2,19 files twice/
8 coverage refusals; SDK25 uncertainty client8edf0a1 full Windows6d44652e is
running. Installed source48/gen47d2d8e3 unchanged after b7e52ef/idle0; no windows.
[Scope, checks and next](../../plans/worker-self-update/bridge-dispatcher-2026-11-06.md).
Older checkpoint statuses below are historical.

**2026-11-06/.205: baseline capture uncertainty source in progress.**
Original execution retains its first bounded physical-read/COMMIT-return error.
`baseline_unconfirmed` is bound to the same approval/action; success of a later
control RPC cannot erase it. No repeat capture or generic callback is permitted.
Late same-attempt receipt can confirm completion while diagnostics retain history.
Nine targeted tests and full local1208/18 ignored/138 groups/contracts/UI PASSED;
compiled schema26 verified; Linux/MSVC all-target Clippy PASSED. New frozen
native task92239cd3/run20261107-023310-55c24b6d on frozenb7e52ef is running.
SDK25 selective response/client8edf0a1 passed full local1182/schema25 and
Linux/MSVC Clippy; exported clean, its new full Windows has not started. Frozen SDK25 client467b464
Windows46a98f22 PASSED460/34/4/2,19 files twice/8 coverage refusals; installed
unchanged/idle0. Fresh entry/provider/Start/abort, other families/phase pin retirement
and actual mixed25→26 remain open; future=None/install off.
[Behavior, source-bound evidence and next](../../plans/worker-self-update/bridge-live-control-2026-11-06.md).

**2026-11-06/.205: baseline live control source9e712d2 component gates PASSED.**
Full Windows bc375329/run20261107-020543-d732497d passed485 updater/34 control/
4 startup/2 CLI, desktop and artifact identities;19 files verified twice/8 coverage
mutation refusals, all8 new control tests ran. Native authorization6952edbb passed
65 negatives/3 files twice, synthetic server/role/Start scope retained. Full local
1207/18 ignored/138 groups/contracts/UI and Linux/MSVC Clippy passed. Installed
source48/gen47d2d8e3 unchanged, .205 connected/idle0 after main terminal; no windows.
SDK25 selective client467b464 passed full local1181/schema25/Clippy and its own
full Windows task46a98f22-621c-4072-be91-91915874dfeb is running. Actual original Active/
peer positive bridge, fresh CLI/provider/Start/abort, other families/phase pin
retirement and mixed25→26 remain open; future=None/install off.
[Source-bound evidence and next](../../plans/worker-self-update/bridge-live-control-2026-11-06.md).

**2026-11-06/.205: original control + scoped baseline callbacks in progress.**
Frozen proposal/approval/observation use known Handoff, original held process and
actual Active/runtime identity without future SQL. Native proof alone can mint
a baseline-only callback sharing the same File/owner/epoch; all generic callbacks
remain fenced. Exact read receipt precedes COMMIT; lost return only observes the
original capture.8 data/SQLite/file/lease tests and full local1207/18 ignored/
138 groups/contracts/UI/Linux+MSVC Clippy PASSED with synthetic causal/process
metadata; new native pending. SDK25 selective client full local running. Reader65
negative mutations/4 tests passed; new native guard pending. Future=None/install off.
SDK25 previous cache sourceb47b8dc Windows bf153ffa PASSED457/34/4/2,
19 files twice/8 coverage refusals, installed unchanged/idle0.
[Implementation, scope and next](../../plans/worker-self-update/bridge-live-control-2026-11-06.md).

**2026-11-06/.205: first action reservation source in progress.**
Original known Handoff reserves one baseline action/root0/input hash. Ordinary
same-owner authority callbacks are fenced while unknown outcomes retain original
binding and SAME OS File via Arc; caller loss never unlocks or reissues. No worker
decision/callback/effect permission yet.8 targeted tests passed (real SQLite/lease,
synthetic causal/process prefix). Corrected full local1199/18 ignored/138 groups/
contracts/UI and Linux/MSVC all-target Clippy passed. Frozen6f8354c Windows
fullf2f95ae6 PASSED477/34/4/2,19 files twice/8 coverage refusals; all3 new
Windows lease tests ran (synthetic causal/process prefix, no actual mixed claim).
Shared-target wrong-runtime
reuse was reproduced and fixed separately; actual binary schema26 verified.
Frozen Handoff e4e713d Windows full366dd1fe PASSED474/34/4/2,19 files twice/8
coverage refusals; authorization7c032a63 passed63 negatives/3 files twice with
synthetic authorization server/role/Start. SDK25 a27e031 local1178/Clippy passed,
full Windows b24a2046 PASSED457/34/4/2,19 files twice/8 coverage refusals.
Future=None/install off; installed unchanged.
[Reservation scope/next](../../plans/worker-self-update/bridge-action-reservation-2026-11-06.md),
[Handoff source-bound evidence](../../plans/worker-self-update/bridge-handoff-2026-11-06.md).

**2026-11-06/.205: original Handoff source and retained COMMIT observation in progress.**
Known Ready/keeper confirmation precedes one Handoff nonce; old client observes
same actual child after lost ACK without future SQLite. Fresh actor retains
control listener/journal/owner and original core attempt; late Observe can confirm
its own timely COMMIT, never attach from cold rows. Active0 receipt preserves
real old parent and actual migration owner; legacy parent+1 unchanged. Effects
still blocked pending live control interlock.5 portable tests, SDK26 full local
1196/18 ignored/138 groups/contracts/UI and Linux/MSVC Clippy passed. SDK25 checks
running separately; new native/full Windows pending. Future=None/install off.
[Behavior, proof scope and remaining](../../plans/worker-self-update/bridge-handoff-2026-11-06.md).

**2026-11-06/.205: original Ready observation/keeper confirmation source in progress.**
SDK26 producer binds Ready pipe before SQL and requires same known new COMMIT/
owner/Requested root; SDK25/26 clients use original held process/actual peer and
sealed worker scope without updater SQL. Unknown confirm ACK only observes the
same slot; keeper rejects expired original20s before changing custody.4 initial
portable tests passed; SDK26 full local1191/18 ignored/138 groups/contracts/UI
and Linux/MSVC Clippy passed. SDK25 backporte96700f full local1176/17 ignored/
138 groups/contracts/UI and Linux/MSVC Clippy passed, schema25 retained.
SDK26 native273e7b16 passed61 negatives/3 files twice, synthetic authorization
server/role/Start and no positive Ready/mixed claim. Full Windows4c1fac1/614fe0a3
PASSED469/34/4/2; SDK25e96700f/272081b6 PASSED455/34/4/2. Each19 files twice/8
coverage refusals, normal source48/gen47d2d8e3 unchanged/idle0. Handoff/control/effect
permissions remain unimplemented; capability=None/install off.
[Current source, tests and live fixture constraint](../../plans/worker-self-update/bridge-ready-2026-11-06.md).

**2026-11-06/.205: bridge parent preflight + retained fresh SQL coordinator in progress.**
Exact old owner/epoch and selected Confirmed Active/worker config are checked
before backup/migration. New opaque fresh coordinator retains original pins/nonce,
SQL failure/lease and only a positively acknowledged new COMMIT.3 portable tests
passed; full local1186/18 ignored/138 groups/contracts/UI and Linux/MSVC Clippy
passed. Native clientac07875f passed58 negatives/3 files twice with synthetic
authorization server; genuine SDK25 graph/refusal9aab7d64 passed on Windows.
Full Windows ffdf9391/run20261106-201651-a975defb PASSED464/34/4/2 on frozen2a08d73,
19 files twice/8 coverage mutation refusals; normal source48/gen47d2d8e3 idle0 unchanged.
Real Main33 SDK25 cold export has owner6
versus retained parent5: required refusal, never rewritten as a positive fixture.
Full historical validation passed on Windows: both old parents refused before
backup/migration/epoch change, same lease retained. Positive live admission pending. No provider/
Ready/Handoff/control/mixed-SDK completion; capability=None/install off.
[Implementation, evidence and next](../../plans/worker-self-update/bridge-parent-preflight-2026-11-06.md).

**2026-11-06/.205: authorization + WAL foundation verified in SDK25 and SDK26.**
Corrected SDK25 full67a6c22f (clean17c51e8) passed451/34/4/2; SDK26 fulle4896ab0
(clean2a134c7) passed461/34/4/2, desktop/clean artifacts,19 files twice/8 selector
mutation refusals. Actual opaque SDK26 client79a6dca9 passed48 negatives/3 files
twice; original authorization server/role/Start in that fixture remain synthetic.
Both full local checks/contracts/UI and Linux/MSVC Clippy passed. Failed05cf407e
is retained as failed, never replayed. Normal worker source48/gen47d2d8e3 unchanged,
controller.205 connected/idle0; no windows to close. Future capability=None/install off.
New parent preflight/opaque SQL coordinator is separate work in progress; these
completed checks do not cover it. [Evidence/scope](../../plans/worker-self-update/original-worker-authorization-2026-11-06.md).

**2026-11-06/.205: SDK25 forward client/creation integrated into SDK26; component/native checks PASSED.**
Current main source remains genuine worker19/updater26. SDK25 branch/source60ddea5
is retained in `/home/user1/winbridge-sdk25-205` for old-generation compatibility.
KeeperCreation1 observes the original retained Actor child/actual IPC peer before
updater SQL; opaque fresh-side object keeps process/file/input pins and original20s.
Same-parent unrecorded child is refused. No admission/Handoff grant from DTOs.
SDK25 full local1168/17 ignored/138 groups/contracts/UI/Clippy passed. Native origin
7f711a69/run20261106-153158-16377084 succeeded0:30 negative audits/3 files twice,
all owned exits/Jobs confirmed; installed source48/gen47d2d8e3 unchanged. SDK25
full Windows9dfa39ef PASSED448/33/4/2 (28 ignored),19 files twice/4 selector
negatives, report7966c1aa…; normal source48/gen47d2d8e3 idle0 unchanged. Source26
full local1178/18 ignored/138 groups/contracts/UI and Linux/MSVC Clippy
passed. Source26 native origin9a8b6247 PASSED30 negative audits/3 files twice
on clean799c95a; full Windowsbb11c98a PASSED458/33/4/2 (29 ignored),
19 files twice/4 selector negatives, desktop/4 query identities, reportebe9cf47… .
Normal worker/controller.205 connected/idle0/errors=null unchanged; no windows.
Terminal source-bound context
`.winbridge/updater-dev/20261106-155003-522b6285/accepted-run-info.json`; SQL migration/admission profile and
actual retained SDK25 refusal guard are preserved alongside new creation profile.
[Origin scope/evidence](../../plans/worker-self-update/keeper-creation-2026-11-06.md).
Next: current original-worker authorization and exact old parent/owner preflight
before any migration, then fresh SDK26 CLI/Ready/Handoff/control/abort/mixed SDK.
Future bridge capability=None/public install off. Older statuses below are history.

2026-11-06/.205: SDK25 forward preparation/consuming client69b51fa (separate branch,
not merged) full local1164/17 ignored/138 groups/contracts/UI passed. Eight real
file/model tests; original session/capture retained, no updater SQL in new client.
Windows full1513b8cd/run20261106-115225-829b1208 PASSED444/33/4/2,24 ignored,
8 new units/19 files twice/4 selector negatives; four clean artifacts/desktop,
0-rebuilt warm builds, installed runtime unchanged.
Fresh origin attestation/current worker authorization before SQL, SDK26 CLI,
Ready/Handoff/live control and actual mixed-SDK workflow remain open; future
capabilityNone/public install off. [Current handoff](../../handoff.md).

2026-11-06/.205: [original session Main33 PASSED](../../analysis/updater-main33-original-session-205-2026-11-06.md):
both actual SDK25 workflows, excluded SQLite reader/session capture,102+10 negatives,
15 session mutations/143 files twice, original cleanup/archive10. Installed unchanged.
[Fresh admission source19/26](../../plans/worker-self-update/fresh-admission-2026-11-06.md)
adds genuine25→26 backup/migration/owner acquisition under one OS-lock and atomic
Requested root/session. Full local1160/18 ignored/138 groups/contracts/UI and
Linux/MSVC Clippy passed; actual dev SDK25 readonly refusal passed separately.
Native Windows SQL gatea5f1dc69 PASSED:7 migration/DB-pin+3 atomic+1 actual clean
SDK25 refusal,26 negative audits/4 files twice; installed unchanged.
SDK25 side branch32340b2 adds keeper bridge1 and shared legacy1/2 slot (not merged):
launch12/updater-dev430+32+4+2 and Linux/MSVC Clippy/strict TS passed. Trusted worker
preparation/consuming client and actual new keeper execution remain next.
Fresh CLI/keeper Start/Ready/Handoff/
control interlock, genuine mixed-SDK workflow, U2–U4 and public install remain open.

2026-11-05/.205: [bootstrap support query](../../plans/worker-self-update/bootstrap-support-2026-11-05.md)
consumed before FreshUpdater admission, marker-negative no execution and exact
same-schema guard. Full1146/17 ignored/138 groups/contracts/UI/Linux+MSVC Clippy
passed. Actual Windows query03d6bd54:4+2 tests/23 negative audits/4 files twice;
BootstrapFiles fedc2096:1 native file-sharing test/24 negatives/4 files twice.
Daily checks include CLI2; exact-selector reader6 tests and150 tests/31 reader
suites passed. Same-schema workflow with query and future migration/Ready/control
bridge remain open; future contract=null/public install off.

2026-11-05/.205: [live keeper discovery](../../plans/worker-self-update/keeper-discovery-2026-11-05.md)
removes one Active-worker SQLite dependency. Native discovery28 negatives/3 files
twice, then new-path full Main33 a5561570 PASSED:102+10 negatives/143 files twice,
both A→B→C cycles/keepers/history/queue/sentinel/original cleanup/archive10.
[Proof/limits](../../analysis/updater-main33-discovery-205-2026-11-05.md). Mixed-version
bridge and remaining U2/U3/U4 still required; installed runtime unchanged.

2026-11-05/.205: **Main33 closed**. Saved native task59cc0fca succeeded0;
both update generations/Active/keepers/queue/history/sentinel passed. Corrected
three independent-reader assumptions without changing native evidence or replaying
Windows work. Audit102 negatives+10 marker negatives,143 files twice;47 Python
reader tests passed. Production admission/management, remaining U2 faults/rollback,
U3/U4 and public install remain open. [Evidence and next scope](../../analysis/updater-main33-completed-205-2026-11-05.md).

2026-11-04/.204: Main33 crossed C bootstrap and second shutdown. Fixed cache
lease metadata checks, legacy helper cache lookup and bounded-output/reader-error
confusion; native regressions passed. Second final-backup helper hit its1MiB
Windows main stack. Export now has its own8MiB owner thread; local updater-dev
and native retained-journal/negative-entry checks passed. Full two-generation
completion remains open. [Current evidence and next step](../../analysis/updater-main33-export-stack-2026-11-04.md).

2026-11-03/.204: updater-dev daily default completed and validated. Native
418 updater/33 control/4 startup passed without desktop/frontend/controller;
local413/32/4 and Linux/MSVC Clippy passed. Full requires explicit selection;
full Main33/deployment readiness is still separate. Runtime unchanged.
[Usage and escalation rules](../../guides/updater-development.md).

2026-11-03/.204: user selected updater-dev as daily default. Targeted component
build/test runner and explicit full admission implemented; current validation
pending. Full Main33/installation remains separate and unproved.
[Mode policy](../../guides/updater-development.md).

2026-11-03/.204: requested build/cache optimization implemented and measured.
Docs-only edits/commits cause0 compiles; identity is outside protocol/reusable
runtimes. Explicit compiler cache, leases, source mirrors and timestamp repair
validated on Windows; steady workspace1.225s/desktop2.143s, no rebuilt targets.
Real-cache inventory4.8941GiB, no deletion. Full updater/Main33 still pending and
runtime unchanged. [Results](../../plans/run-speed/build-identity-and-cache-layout.md).

2026-11-03/.204: user prioritizes build/cache optimization before another full
updater run. Documentation separated from executable inputs; metadata moved out
of protocol; reusable runtime packages and versioned compiler caches prepared.
Native filesystem guards passed; final build/performance validation pending.
[Plan](../../plans/run-speed/build-identity-and-cache-layout.md).

2026-11-03/.204:6s actual local peer/Job/capture probe passed;20s bootstrap still
needs full Main33. NEW332.31MiB10-entry conservation for retained70dcd425 prepared
and VerifyOnly passed; Apply requires a separate explicit user decision, no moves.
[Scope/guards](../../analysis/updater-main33-conservation-70dcd425-2026-11-03.md).

2026-11-03 user steering: prioritize successful complete fresh run with larger
capture/bootstrap budget (6s/20s); old frozen deadlines never renewed. Diagnostic
whole task39min1s, failure was local10s, not overall task timeout. Budget change
implemented with explicit immutable deadline/V2, legacy absent-field10s unchanged.
408 updater/5 retirement/observer tests/Linux+MSVC Clippy/TS checks passed; native
probe and full Main33 pending retained-slot decision.240s activation unchanged.
[Evidence](../../analysis/updater-run-timeout-diagnostic-2026-11-03.md).

2026-11-03/.204:4 joined full metadata inspections after guarded directory
discovery, then4 complete hash readers; no cache/skipped checks. Type changes refuse
unwalked subtrees.412 Linux tests/Linux+MSVC Clippy passed. Native3 guards and same
tree A/B passed:3295→1996ms (-39.42%), metadata1181ms/full hashes697ms. Full Main33
pending retained-slot decision; no clock renewal or runtime installation.
[Details](../../analysis/updater-source-breakdown-2026-11-03.md#parallel-metadata-подготовлено).

2026-11-03/.204: prepared5-stage full source verification diagnostic and readonly
verify-source-timing CLI; default result/guards unchanged.406 updater/4 source/5
reader tests passed; native3 guards/A-B/breakdown passed. Inventory/path/type takes
2507ms/76.1% of3292ms verifier; next bounded parallel metadata experiment, with all
checks and type-change rejection. [Details](../../analysis/updater-source-breakdown-2026-11-03.md).

2026-11-03/.204: current-schema bootstrap open+owner transaction with
one full history validation instead of two;8 SQL guards/405 updater tests and
Linux/MSVC Clippy passed. Windows8 SQL guards+paired disposable SQLite experiment
passed: median1284→754ms (-41.28%), full checks2→1. Live Ready remains unproved;
remaining startup work/margin and current blocked reservation need resolution.
Original deadlines/runtime unchanged. [Details](../../analysis/updater-journal-owner-startup-2026-11-03.md).

2026-11-03/.204: real Main33 crossed the fresh-C helper boundary, then the created
coordinator exited at the original10s budget before Ready. First Active/keeper
passed; two complete workflows remain unproved. Added narrow known-exit cleanup
scope for future runs and late-stage/nested timing diagnostics. Current70dcd425
slot remains blocked; no replay/TTL extension. Next: independent startup work
profiling/guard-preserving optimization, then separately reviewed preservation
and a NEW native run. [Evidence and continuation](../../analysis/updater-main33-startup-2026-11-03.md).

2026-11-02/.204: Main33 first cycle reached Active/keeper but requested-C bootstrap
correctly rejected the cached B helper. Fixed source preparation: build/query a
fresh C helper before bounded bootstrap admission, retaining compiler Job/cache
custody until known exit/empty/readers. Reader binds helper build to requested C
and native coordinator barriers to C, while loaded W1/baseline remain B.
Fixed failed-before-Start retirement and PS partial diagnostics; unknown Start/
cleanup still blocks reuse. Source-only validation passes; corrected full Main33
not yet run. Old activated test slot missed native retirement and remains blocked.
[Review, evidence and continuation](../../analysis/updater-main-review-204-2026-11-02.md).

**Current2026-11-01: Main32 closed.**
Actual run20261101-212201-5d14c644/task52dc70f8, sourceb0256c3→5c2d618,19/25:
294 preliminary/58groups +first real workflow/independent Active/keeper/next B
Created/Ready/Handoff/explicit Stop passed.83files twice/independent audit/
identical reread/actual owned cleanup confirmed. Original3s/10s/240s unchanged;
B Ready margin253ms, source hashing gain36.88% и coherent journal reads сохранены.
[Evidence](../../plans/worker-self-update/source-verification-startup-2026-11-01.md#explicit-stop-corrected-main32-passed).
Следующий [Main33: второй полный workflow](../../plans/worker-self-update/two-generations-native-plan-2026-11-01.md):
A→B→C, W1 exit/K0 Job+readers drain/retirement/W2 Active/K1 и at most2 custodians.
Main33 core source assembled: explicit generation context/third source/B pipeline/
K0 exit+Job query;7 portable tests и MSVC Clippy passed. Native admission CLOSED
до queue/sentinel/4-Job retirement/profile/independent reader. Actual execution
новых helpers и полный Main33 ещё не выполнены. Queue case подключён source-only:
WaitingAccepted→explicit user resume/pause→done до cutover→same-request dedup W2;
portable real-process/reopen regression passed, adapter8 views/71 negatives.
Sentinel source-only интегрирован с own Job/pin/confirmed cleanup; native producer
готовит4-Job retirement. Archive policy подтверждён на Windows:4 positive/
38 negative vectors и13 checks с actual4 Jobs; installed worker unchanged.
Explicit-generation reader prefixes и B-vs-C creation checker подготовлены;
14 Python methods/MSVC passed, saved Main32 reread83 files/32+10 audits passed.
Queue reader component: causal decisions/telemetry/whole-record dedup и actual
counter bytes,4 synthetic methods/51 negatives passed; actual shutdown DTO fixed. Sentinel/retirement reader:5 synthetic methods/67 negatives, matching original
K0 stderr/PID/birth/10 actual traces; all related Python suites23 methods passed.
Cross-generation/pipeline full reader и exact selector/PS/runner/exports pending,
admission CLOSED.
2026-11-02 пользователь выбрал isolated native-v13 Main33 с отдельным production
v19 refusal proof. Positive source переведён на13; сохранение blockers и запрет
v19→v13 fallback обязательны. Negative case переиспользует существующий actual
support actor на отдельном journal/runtime без сети. Pipeline/history readers и
общая композиция подготовлены source-only; coherent positive без mocks +95 graph
audits/38 separate-refusal audits passed.55 Python methods passed. Queue output
читается до cutover и после W2; original retirement checkpoint
снимается до W2 через retained pins. Saved actual Main32 reread83/32+10 unchanged.
Explicit selector/PS/three-archive runner/readonly wrapper соединены source-only;
82 Python methods/8 portable Rust/MSVC passed. Windows metadata-only gate19 checks
и47 export mappings passed. First actual attempt20261102-165521-ac997d2c
failed before the two-cycle body:300 preliminary tests passed and the separate
production-v19 refusal passed38 audits; a synthetic FK-parent omission failed
service-history-epoch-check. Fixed with FK enforcement retained; test moved before
slot reservation. Two unused generated slot files were conserved separately with
identity/SHA/report checks, no actor adoption or native retirement claim. New
A/B/C archives and a fresh full run required; actual two-cycle Main33 pending. Review corrected
candidate ValidationBuild from Cargo feature unification и actual source B native
markers во втором цикле. Production contracts/public install по-прежнему off.
Installed source48/genfa49 прежний; public install/U2 faults/U3/U4 остаются off.


**Main32 .203,2026-11-01:** run20261101-010233-d4f1fa54 terminal failed before Start;
known reservation/admission прошли, original3s capture истёк.286 preliminary native
test executions passed,75 files twice; cleanup/archive и здоровый installed worker
подтверждены отдельно. [Evidence и следующий performance experiment](../../plans/worker-self-update/main32-bounded-runtime-203-2026-10-31.md).
Далее retained completed diagnostics/readonly profile measurement, затем новый
Main32 только по новым данным. Next bootstrap/два workflow/U2–U4 не завершены.

**Runtime full-hash performance merged,2026-10-31 session:** bounded joined
verification preserves SHA/file IDs/paths and rechecks enclosing manifest after
all four readers finish; no cached hashes or longer budgets. [Native evidence](../../plans/worker-self-update/runtime-revalidation-performance-2026-10-31.md):
run20261101-004345-a76f9ff5/task66997fd9-3c1b-42a0-b5b6-97fbbfc72634 passed,
producer7ecdc86,6 files twice/11 audits, identical reread. Serial median504ms →
parallel262ms on one retained archive,6 hashes/69,338,962bytes per sample.
393 updater-library tests/4 ignored and Linux/MSVC updater all-target Clippy passed;
main workspace after merge1088 passed/17 ignored/130 groups. Installed source48/genfa49 unchanged,
worker оставить, desktop можно закрыть, окон/сети не было. Source19/25, original
budgets3s/10s unchanged. Live bootstrap expiry/следующий workflow ещё не доказаны:
далее один Main32 after fresh source/target/preflight, public install/U2–U4 off.

**.203/main review, 2026-10-31:** получен `ddb83ef→5f6fec4`, controller восстановлен
из прежнего retained0.2.0/f069 на192.168.44.203:1143/PID4326; actual Windows Info
connected/source48/genfa49/active0/errors=null. [Ревью и продолжение](../../analysis/updater-main-review-203-2026-10-31.md).
Исправлено удержание original known reservation COMMIT при последующей ошибке
fencing/directory/readback; failure сохраняет факт и ресурсы, не разрешая Start/replay.
1084 workspace tests/17 ignored/130 groups и23 bootstrap tests passed;14 Python
reader/profile tests/typecheck/scaffold passed. Linux/MSVC workspace all-target
Clippy с обоими validation features/-D warnings, fmt/diff passed. Source19/25; install off.
Короткий Windows SQL profile source5f6fec4 завершён: run20261031-235244-bd2d8947,
task808777c9-a912-414d-b80e-14018fd80b22 succeeded0, times28/22/33ms,2 files twice,
7 negative audits; повторный readonly audit идентичен. Это synthetic role history,
не live admission/два workflows. Installed unchanged; окон/сети тестового EXE нет.
Рабочий worker оставить, desktop можно закрыть. Следом bounded parallel FULL runtime
revalidation с теми же guards и измерением; budgets3s/10s не менять. Main32 пока
не повторять без новых данных. Ниже старые checkpoint; «SQL ещё не отправлялся»
в следующем историческом абзаце superseded этим результатом.

2026-10-31/.204: corrected Main32 прошёл source guard/first Active/keeper, но отказал
после известного reservation COMMIT из-за expiry original3s keeper capture. Start
не отправлен, новый actor не создан; runtime cleanup/archive подтверждены, installed
unchanged. Добавлены сохраняемые bounded admission timing/hash checkpoints и SQL/
pin measurements; actual latency cause и успешный next bootstrap ещё не доказаны.
Далее короткие измерения files/SQL и исправление причины до нового полного Main32.

2026-10-31/.204: первый Main32 завершился до Start следующего координатора:
source guard сохранил два unmanaged marker-файла от собственных fixture tasks.
Marker tasks Main32 перенесены в отдельный registered project; source guard прежний.
MSVC Clippy passed, исправленный native scenario ещё не запускался.75 report files
проверены дважды, owned Job cleanup/runtime archive подтверждены, installed unchanged.
Далее новый clean Main32; next bootstrap/два workflow ещё не доказаны.

2026-10-31/.204: feature-only validation trigger соединён с original Active service
owner; Main32 actual first workflow/keeper→W1 next bootstrap→Ready/Handoff/owned
cleanup подготовлен. Явный19/25 profile,23 new negative audits,42 Python tests,
550 Linux lib tests/7 ignored и Linux/MSVC Clippy passed. Native run ещё не был.
Это не два полных updater workflow; installed unchanged/public install off.

2026-10-30/.204: trusted Worker bootstrap driver соединяет intrinsic Active,
current Registration/config/policy, files, one probe/admission и original client
Start/Observe/Spawned/owner release/Ready/Handoff. Writer положительно закрывается
до owner-lock release; post-close expiry удерживает original owner/Closed attempt.
550 Linux lib tests/7 ignored и Linux/MSVC all-target Clippy passed. Native client
ещё не запускался; managed build/Active coordinator trigger и два workflow впереди.
Public install off, source19/25/installed worker unchanged.

2026-10-30/.204: intrinsic Active bootstrap scope добавлен. Он удерживает original
Active/Worker/runtime/process/domain, использует nonblocking Store→mode checkpoints
и связывает readonly keeper selection с actual authenticated probe. Это preparation,
не полный launch driver; managed fresh build/current registration/config checks и
original client attempt/failure ownership ещё нужно подключить. Windows compile
не является runtime gate; installed worker не менялся, public install off.

2026-10-30/.204: controlled keeper exit native gate passed (sourceb62e8a9,
run20261030-232522-2409a4e0): actual loop/Job/readers/OS exit,2 cases, successor
survived,3 idle samples0 ticks.8 files twice/40 negatives, installed unchanged.
Synthetic role/Ready history; bootstrap/client/full workflow не proved. Далее
intrinsic Active-worker factory/managed fresh helper и actual client handshake.

2026-10-30/.204: controlled old keeper exit реализован: known successor + same
root kernel exit + same Job.empty + joined readers, kernel wait без idle polling.
Root PID не reopening для exit verdict, wait/query errors retain custody.
475 updater/platform tests/8 ignored и Linux/MSVC Clippy passed; native exit-loop
gate ещё не запускался. Intrinsic worker factory/managed fresh helper/client
handshake/два workflows/future SDK/U2–U4 всё ещё впереди; installed unchanged.

2026-10-30/.204: native readonly original-handle continuation после3s expiry
прошла (source0794187,run20261030-224456-f079f929,3 files twice/25 negatives).
Это peer/Job unit, НЕ client Start/SQL/Ready/full workflow. Далее old keeper
exit без idle polling + intrinsic Active-worker factory; installed прежний.

2026-10-30/.204: consuming bootstrap client/one Start/readonly Observe и opaque
original Spawned COMMIT добавлены; owner release/Ready/ConfirmReady/Handoff сохраняют
original pins и query-only handle.460 updater tests/7 ignored, Linux/MSVC Clippy
passed. Runtime Start→SQL→Ready ещё не proved; own-worker integration/managed fresh
helper build/old keeper exit/два workflow/future SDK остаются открытыми.

2026-10-30/.204: native keeper launch primitives passed (sourceff3307e,
run20261030-221011-8c68630d): exact dual-Job spawn/cleanup и retained predecessor
exit.3 files twice/12 negative audits, installed unchanged. Это OS units;
full bootstrap/admission/Ready handoff ещё не proved. Далее consuming client.

2026-10-30/.204: keeper-launch1 server/one-attempt state подключён к closed
keeper; cold coordinator/retiring отказ, duplicate Start observe-only, unknown
create без replay. Exact predecessor handle переносится в keeper; positive exit
не заменяется saved PID. Delegated startup не продлевает original10s.
452 updater tests/7 ignored, Linux/MSVC Clippy и contracts/TypeScript/scaffold passed;
actual Windows launch и client/Spawned/Ready handoff ещё впереди. Installed прежний.

2026-10-30/.204: platform dual-existing-Job launch primitive added, exact parent/
child checks before/after CreateProcess, no breakaway. Linux3 tests/1 ignored и
Linux/MSVC Clippy passed; новый Windows unit только compiled. Wire one-attempt
creator/ancestry/ready/handoff ещё не подключены.

2026-10-30/.204: fresh updater helper/config/output pins и consuming bootstrap
admission добавлены (source19/25,446 updater tests/15 focused, Linux/MSVC Clippy).
Actual journal directory проверяется независимо от copied headers. Native
file-sharing unit passed (run20261030-213510-ab939497,4 files twice/24 negatives); wire creation/own-worker mode integration/max2
ещё не готовы. Следующий основной шаг — one-attempt keeper launch и handoff.

2026-10-30/.204: readonly keeper probe1/current-child IPC binding добавлен
в source19/25.3 portable/23 supervisor tests passed; live capture удерживает exact
handles/исходный3s deadline, не permission. Native peer/Job unit passed
(run20261030-175345-e76446dd,3 ready files twice/25 negatives); synthetic role history,
не полный updater workflow. Далее consuming factory/one create/ready handoff/max2.

2026-10-30/.204: source worker19/updater25 добавляет immutable bootstrap reservation
и supervisor Intent одной транзакцией; rollback/readback/idempotency проверены.
Это данные, не разрешение повторного запуска. Actual24→25 retained-copy gate
passed (run20261030-170706-bae5c263,4 files twice/24 negatives), installed unchanged. Known-COMMIT fact отделён от Existing data; требует original owner/root0/Intent.
Далее consuming live factory и keeper delegation; max2/fresh bridge/mixed schema/два workflow/U2–U4 остаются открытыми.

2026-10-30/.204: Main31/19/24 passed (run20261030-103611-811af539),73 files twice/19 keeper negatives; не replay.
Начат [next keeper bootstrap](../../plans/worker-self-update/next-keeper-bootstrap-2026-10-30.md):
exact query-only outside-Job primitive/portable tests/MSVC Clippy готовы;
native exclusion gate passed (run20261030-112100-b8658b84,3 tests/74 files twice/36 negatives).
Durable delegation/max2/fresh
schema negotiation не реализованы, install off; installed worker прежний.

2026-10-30/.204: source19/24 реализует original coordinator→keeper retirement,
writer close до release authority, минимальный keeper-control1/без idle polling.
1043 tests/17 ignored и Linux/MSVC Clippy passed. [Контракт/ревью](../../plans/worker-self-update/keeper-runtime-2026-10-30.md).
Native actual23→24 migration passed (run20261030-102602-ed780e0f,4 files twice/22 negatives).
Main31 пока не выполнялся. Strict duplicate-key rejection обоих IPC сохранён. Далее Main31,
затем bootstrap next generation/max2 keeper/U2–U4; public install off.

2026-10-30/.204: **Main30 Windows passed** (run20261030-093727-eb1f2df9,
source15d0b98→targeta2cfa21,19/23).71 files twice;22 finalization/10 marker
negative audits. Actual V8/lost ACK → independent Active → config write/atomic
replace → одна fenced task/duplicate подтверждены. Cold view не создаёт custody.
Permanent keeper/next generation/U2–U4 остаются открытыми; installed runtime прежний.

2026-10-30/.204/main: [V8 reply budget](../../plans/worker-self-update/finalization-reply-budget-2026-10-30.md)
отделён от framing/остальных IPC:30s после V8 frame, прежний original10s для других
requests.1037 workspace tests и Linux/MSVC Clippy passed, real IPC framing/reply
regression passed. Второй Main30 logged Confirmed Active, но failed на отсутствии
partial header после timeout; config/task proof ещё нет. Далее новый native run.

2026-10-30/.204/main: [original factory/actor29](../../plans/worker-self-update/finalization-factory-2026-10-30.md)
подключены к confirmation writer: consuming retirement всех parent pins, одно V8,
отдельное Active observation, сохранение actual child/Job/readers. Bounded known-seal
continuation не зависит от duplicate JSON/повторного SQL. Native Main30 запущен
для source19/23: первый task7cb7211b failed до V8 на capture expiry; исправление
сохраняет10s/full transaction checkpoints, далее новый отдельный run.
[Keeper preparation](../../plans/worker-self-update/keeper-runtime-2026-10-30.md): consuming
journal close c сохранением connection на ошибке реализован/3 tests passed,
сам переход роли ещё не подключён. Далее native audit → permanent keeper без updater
references → max2/two generations и U2–U4. Public install off.

2026-10-29/.204/main: [Active fact writer](../../plans/worker-self-update/finalization-completion-2026-10-29.md)
transactionally подтверждает independently observed Active, не меняя root/lease
и не создавая keeper/release grant. Source19/23; update426 tests/12 focused,
Linux/MSVC Clippy passed. Далее consuming physical factory/sender и native proof,
после него permanent keeper/two generations; install off.

2026-10-29/.204/main: [V8 owner mailbox](../../plans/worker-self-update/finalization-mailbox-2026-10-29.md)
соединяет normal-IPC decoder с original Pending/readiness/SQL/Active coordinator.
Bounded delivery, caller-loss semantics, retained uncertain/known commit и phase
timings реализованы. Далее native26 unit audit, physical factory/одно delivery/
independent Active observation/confirmation ledger/permanent keeper/two generations.

2026-10-29/.204/main: [readonly Active observation](../../plans/worker-self-update/finalization-observation-2026-10-29.md)
добавлена как отдельный authenticated normal-IPC read, без release/SQL writes/
mode adoption/startup renewal. Положительный native proof — часть будущего V8 gate;
далее bounded mutable mailbox и consuming physical factory, затем permanent keeper.

2026-10-29/.204/main: [source Active core](../../plans/worker-self-update/finalization-active-2026-10-29.md)
после same-Store release. Dynamic dispatch/Info/queue/scheduler, worker config-pin
retirement и staged listener readiness реализованы;1017 tests/17 ignored passed.
Native20 unit gate passed,6 файлов twice; physicalV8Proved=false. Далее
bounded V8 mailbox/physical factory/normal Active
observation, keeper conversion/next-update/two generations/U2–U4. Public install off.

**Same-Store release/ReleasePending source,2026-10-29:** internal worker transaction
сохраняет schema19 shutdown history и освобождает exact lease только после readback/
COMMIT; Existing — данные, не новый permit. Новый pending watchdog допускает exact
SQL/mode gap, mutations закрыты. Исправлен Store/mode race; native checkpoints
проверяют registries/Empty domain без инверсии lock order.144 worker tests/3 ignored,
9 новых; Linux/MSVC all-target Clippy/fmt passed. [Контракт и продолжение](../../plans/worker-self-update/finalization-worker-release-2026-10-29.md).
Source19/23; mutable V8 decoder/marker/factory/Active/keeper ещё нет. Windows этого
кода пока не запускали; installed source48/gen946 connected/error=null прежний.
Рабочий worker оставить запущенным, desktop не нужен, public install off.

**Pending finalization receiver data source,2026-10-29:** отдельный readonly
scope после root Committed сверяет same resident command/entry/child/keeper,
current updater owner/coordinator/schema и exact unconfirmed decision. Старые
V5/V6 admission не меняются; query не создаёт mode/OS custody/send permit.
15 targeted tests/2 новых, Linux/MSVC updater all-target Clippy passed.
[Контракт и продолжение](../../plans/worker-self-update/finalization-ledger-2026-10-29.md).
Source19/23, V8 handler/physical factory/Active/keeper ещё не включены; working
worker прежний, desktop не нужен, public install off.

**Receiver config pin handoff source,2026-10-29:** лишний File из outer native
receive больше не держится весь срок service: передан V4 receiver и закрыт после
File-ID check уже удерживаемого LocalService pin. Verification/quarantine по-прежнему
readonly.7 lifetime tests/2 новых, Linux/MSVC worker all-target Clippy passed;
Windows FileShare assertions ещё не исполнялись — включить в следующий V8 gate.
[Ревью и следующие границы](../../plans/worker-self-update/keeper-finalization-review-2026-10-29.md). Native22→23 ниже остаётся
frozenfcc49dd; этот runtime refactor в нём не проверялся. Source19/23, V8/Active/
physical factory/keeper conversion не включены; installed worker прежний,
worker оставить, desktop не нужен, public install off.

**Native retained22→23 passed,2026-10-29:** run20261029-202033-a2132bf8,
task18e1625b-d2bc-44d8-9b0b-949446ab685c succeeded0, producerfcc49dd.
Actual Windows copy/backup/old22 init+status refusal/cold20 passed;4 result files
verified twice,34 negative audits +142 reference audits; повторное чтение
идентично, reader7b6230c/SHA pinned в verified-after-reader-review.json.
Native task выполнен один раз. Первоначальный reader перепутал view.build (historical compiler record)
с producer BuildIdentity; исправлен со сверкой всей projection с pinned Main29,
7/24 portable tests passed. Перезапуск Windows не нужен. Исходный Python runner
завершён1 на ошибке reader; standalone fixed audit passed, это не worker failure.
[Результат и продолжение](../../plans/worker-self-update/finalization-migration-2026-10-29.md).Source19/23, root остаётся
AwaitingController/local7/lifetime Confirmed; новых finalization rows0, live grants0.
Installed0.2.0/source48/gen946 прежний/active0/errors=null; worker оставить,
desktop можно закрыть, окон не было. Далее physical factory/V8/worker Active/
keeper/two generations/U2–U4; public install off.

**Retained22→23 gate подготовлен,2026-10-29:** actual Main29 reference7ca206f→944a39c,
fixed Finalization22To23, consistent copy/old22 init+status refusal/cold20/no-grants.
[Сценарий и команда](../../plans/worker-self-update/finalization-migration-2026-10-29.md).23 portable reader tests/MSVC Clippy passed;
Windows parser/storage preflightdce79220 passed, old22 image прежний,17.8GB free.
Native migration пока не запускали; далее clean source export/один fenced task/
independent reread, затем physical factory/V8/Active/keeper/U2–U4. Installed worker
прежний, desktop не нужен, public install off.

**Finalization foundation source,2026-10-29:** updater23/worker19. Root Committed
и ReleasePending intent связаны одной SQLite transaction; pending блокирует
следующий admission, Known-runtime serve отказывает до worker Store. Proposed V8
не advertised; physical factory/receiver/delivery/Active/keeper conversion ещё нет.
[Контракт, review, проверки и продолжение](../../plans/worker-self-update/finalization-ledger-2026-10-29.md).
Full workspace999/17 ignored +после review13 targeted/4 CLI startup =1000 distinct;
Linux/MSVC all-target Clippy/fmt/scaffold passed. Actual Linux CLI22→23/backup/
old22 refusal passed; Windows23 gate ещё не выполнялся. Main29 ниже — frozen19/22.
Далее actual retained Main29 copy22→23, затем original factory/V8/release/Active/
keeper/two generations/U2–U4. Installed0.2.0/source48/gen946 прежний/active0/errors=null;
worker оставить, desktop не нужен, public install off.

**Main29 Windows passed,2026-10-29:** run20261029-155738-d847446d,
task2cd973db-9769-4695-b601-9d75344ab0ad, producer7ca206f→target944a39c.
235 native test executions/54 commands/67 files twice; independent audit и
readonly reread совпали. [Результат и pins](../../plans/worker-self-update/main29-native-2026-10-29.md).
Два authenticated V7 чтения после original expiry подтвердили current session
того же child/Job/Store; foreign peer/spoof/version отказали, bytes/history прежние.
Первая попытка772361c4 остаётся failed: test adapter28→20 исправлен и проверен.
Runtime204 archived; runner/test controller завершены0. Installed0.2.0/source48
прежний/active0/errors=null; рабочий worker оставить, desktop можно закрыть.
Далее durable finalization/root/release/Active/permanent keeper/two generations/U2–U4.
Public install off. Ниже — исторические checkpoint, их running статусы superseded.

**Main29 retry running,2026-10-29:** run20261029-155738-d847446d,
task2cd973db-9769-4695-b601-9d75344ab0ad, producer7ca206f→target944a39c.
Run-info `.winbridge/update-preparation/main29-204-20261029-155738-d847446d/run-info.json`,
log `.winbridge/review-2026-10-29/resident-main29-retry-run.log`, runner304946/tool2998,
test controller304947/.203:1144/state `/tmp/wb29-506_1vey`. Production131887 прежний.
Предыдущая попытка772361c4 terminal failed из-за test adapter28→20; cleanup доказан.
Новый run **не pass**, не повторять submit: читать тот же task до terminal/reread.
Working0.2.0/source48 прежний, desktop не нужен, worker оставить; public install off.

**Main29 завершился failed, не pass,2026-10-29:** run20261029-151031-f024760d/
task772361c4.231 предварительная native проверка прошла. Same child11644 вошёл
в lifetime, позднее reconciliation завершилось; первый Internal28 response
отвергнут **native test helper**, в его schema switch отсутствовал28→20.
V7 outcome не сохранён/не объявлять доказанным. Helper вынесен в общий portable/
native adapter,3 регрессии/58 Python/Linux+MSVC Clippy passed; retry parser46ab6ada passed.
Далее clean producer/автоповтор, нового native pass пока нет.
Cleanup taskc8326230 passed: slot204 processes0/worker EXE absent,18.8GB free;
failed runtime archived10 entries, installed0.2.0/source48/gen946 прежний/active0/
errors=null. Test controller302634 и runner302633 отсутствуют, повтор старого
submit запрещён. [Подробности](../../plans/worker-self-update/resident-native-gate-2026-10-29.md).
Рабочий worker оставить, desktop не нужен; public install off.

**Main29 запущен, пока не завершён:** run20261029-151031-f024760d,
task772361c4-ae8d-4ebe-8a6b-28fbce1df0fb, producerfcee32a→target944a39c.
Run-info `.winbridge/update-preparation/main29-204-20261029-151031-f024760d/run-info.json`,
log `.winbridge/review-2026-10-29/resident-main29-run.log`, runner302633/tool session6497.
Test controller302634/.203:1144/state `/tmp/wb29-3rsanhqa`, production131887 прежний.
Native supervisor/worker build passed, resident model checks начались. Не повторять
submit: читать тот же task/context/key до terminal + independent reread.
Installed0.2.0/source48 прежний; desktop не нужен, working worker оставить.

**Main29 source подготовлен,2026-10-29:** actual original keeper/current V7
connection после lost Ready/expiry, foreign OS peer/JSON spoof/version refusal,
unchanged snapshots и cold20 включены в отдельный native gate. Пока **не запускали**.
[Сценарий, target944a39c, команда и проверки](../../plans/worker-self-update/resident-native-gate-2026-10-29.md).
983 workspace/17 ignored/126 groups, Linux/MSVC Clippy/fmt,58 Python checks passed;
Main27/Main28 reread identical. Windows parser/slot/storage preflight9a18f07c passed,
slot204 свободен,20.3GB free, installed0.2.0/source48 прежний. Дальше clean producer
export/один Main29/independent reread, затем finalization/root/release/Active/
permanent keeper/U2–U4. Public install off, working worker оставить, desktop не нужен.

**Resident actor28/view20 source,2026-10-29:** отдельный readonly query/client/
mailbox подключён поверх V7, original guard/query/correlation сохранены. Ошибка
чтения не переписывает V6 history; observed — датированный факт, не commit/release.
[Контракт, проверки и Main29](../../plans/worker-self-update/resident-actor-2026-10-29.md).
Workspace982/17 ignored +1 новый bound-mailbox test =983 distinct passed;
Linux/MSVC all-target Clippy/contracts/typecheck/fmt прошли. Native V7 пока нет.
Исправлен service_started для pending lifetime; views1–19 не получают новых полей.
Следом Main29 на distinct target944a39c/stable runtime-test-204, затем durable
finalization/root/release/Active/permanent keeper/U2–U4. Source19/22 прежние,
public install off; installed worker0.2.0 не меняется, desktop не нужен.

**Readonly resident V7 source,2026-10-29:** actual OS peer связан с original live
keeper; current accepted frame/link проверяется после expiry/reconnect, отдельно
от historical V5/V6. Compact header+SHA полного projection и local readonly Info
predicate сохраняют bounded wire; strict query не меняет mode/journal/permissions.
[Контракт, source checks, disk cleanup и продолжение](../../plans/worker-self-update/resident-observation-2026-10-29.md).
978 distinct Linux tests/17 ignored (workspace969 +9 дополнительных worker validation).
Linux/MSVC all-target Clippy/fmt/scaffold прошли; нового native V7 gate пока нет. Worker19/
updater22/actor27/view19 прежние, public install off. Следом actor/current-view и
actual native V7 target, потом durable finalization/keeper/Active/U2–U4.
Working0.2.0/source48c834c/active0/errors=null прежний; desktop не нужен.

**Physical custody source отделена,2026-10-29:** private `ProcessCustody` владеет
original child/Job/channel/captures/readers, verification pins остаются в guard.
Drop запрашивает original tree cleanup до отпускания pins, без detach/unsafe/
новых grants. [Структура, проверки, ограничения](../../plans/worker-self-update/process-custody-owner-2026-10-29.md).
972 workspace tests/17 ignored/126 groups, Linux/MSVC all-target Clippy/fmt/diff
passed.3 новых IO tests проверяют concurrent1MiB drain/64KiB cap, move, error,
Unicode EOF. Нового native gate на refactor нет: Main28 относится к0426a13.
Source19/22/private6/actor27/view19 прежние; permanent conversion/root commit/
release пока отсутствуют. Следом typed OS-authenticated resident control/current
connection/finalization intent, затем consuming keeper/Active/new full native/
two generations/U2–U4. Working worker прежний, desktop не нужен, public install off.

## История предыдущих checkpoint

**Main28 Windows passed,2026-10-29:** run20261029-091025-be7fc543/task393a8003,
producer0426a13 → target90fc5b4.213 native tests/50 commands/63 files twice,
24+27+37+15+10 negative audits/4 markers; independent readonly reread identical.
[Результат и pins](../../plans/worker-self-update/main28-native-2026-10-29.md).
Actual header4/body0, Issued→Indeterminate→Confirmed после original expiry,
same child22096/Job/Store/authority, no private resend/cold adoption, closed roots
подтверждены. Runtime204 archived, test controller247140 exited0, installed0.2.0/
gen946f1128 прежний/active0/errors=null. Desktop можно закрыть, worker оставить.
Следом [physical custody/keeper finalization](../../plans/worker-self-update/keeper-finalization-review-2026-10-29.md):
выделить owned handles из verification pins; old stream после partial Ready
retire, не переиспользовать; отдельный authenticated control и root/release/Active
FSM, затем two generations/U2–U4. Public install off. Main28 terminal, не replay.

**Main28 запущен, ещё не завершён:** run20261029-091025-be7fc543,
task393a8003-e229-4b41-93c7-b65eea2fa992; clean producer0426a13 → target90fc5b4.
[Команды, source pins и границы](../../plans/worker-self-update/lifetime-ready-loss-2026-10-29.md).
Наблюдать ту же задачу/процесс, не resubmit. Run-info:
`.winbridge/update-preparation/main28-204-20261029-091025-be7fc543/run-info.json`,
log `.winbridge/review-2026-10-29/ready-loss-main28-run.log`.
Runner PID247139, test controller247140 на.203:1144, state `/tmp/wb28-x7geapm4`.
Production controller131887 и installed worker прежние. Пока нет terminal +
independent reread, native partial-Ready не объявлять подтверждённым. Worker
оставить, desktop/окон нет; public install off. В следующем goal turn проверить
живой runner/task, при terminal проверять сохранённый результат readonly.

**Main28 source подготовлен,2026-10-29:** exact-scope `update-validation` hook
оставляет private Ready body непрочитанным; original guard/Job/channel/window
сохраняются. Native fixture ждёт durable Indeterminate и original expiry, затем
один normal IPC подтверждает тот же command с revision2. [Реализация, проверки, gate](../../plans/worker-self-update/lifetime-ready-loss-2026-10-29.md).
969 workspace tests/17 ignored,52 Python tests, Linux/MSVC Clippy/fmt/diff passed.
Main27 readonly reread unchanged; его normal proof не переименовывается в fault.
Final PS/storage/slot preflight passed: task52def8ef, slot0/K:22.9GB; installed
worker прежний/idle. Source19/22/private6/actor27/view19, public install off.
**Actual Main28 пока не выполнен:** clean export → one native run → independent
reread, затем permanent keeper/commit/scoped release/two generations/U2–U4.
Рабочий worker оставить, desktop и окна не нужны. Старые gates terminal, не replay.

**Main27 Windows passed,2026-10-29:** merge5cbc7b0, run20261029-000947-c9ad6d6f/
taskdf6803ac.208 native tests/49 commands/60 files twice/24+27+37+10 negatives;
terminal succeeded0 и independent reread identical. [Pins, доказательства, далее](../../plans/worker-self-update/main27-native-2026-10-29.md).
WIP observation fix подтверждён: same child13156/Store/authority/Job и original
custody сохраняются после original240s, duplicate/no replay/cold NotResident
проверены; root AwaitingController/local7, commit/release закрыты. Reader review
добавил6 coherent key-alias refusals;5 focused Python tests passed. Source
worker19/updater22/private6/supervisor27/view19. Следом **private Ready loss fault**
(в Main27 false), затем permanent keeper role/commit/scoped release/two generations/
U2–U4. Main27 terminal, не replay ради продолжения. Installed0.2.0/gen946f1128
прежний/active0/errors=null; test controller231033 exited0, runtime204 archived.
Desktop можно закрыть, рабочий worker оставить; public install off.

**Ревью .203 ветки lifetime-runtime-204,2026-10-28:** commits90fc5b4/2a0bee6/49b6d7b
проверены вместе с пользовательским WIP. [Разбор и продолжение](../../analysis/updater-lifetime-runtime-204-review-2026-10-28.md).
964 workspace tests/17 ignored и45 Python regressions passed; TS/UI/fmt/scaffold,
Linux/MSVC all-target Clippy и generated contracts прошли. Исходный Main27 run20261028-224638-3e951af3 failed: entry confirmed, но
позднее наблюдение вызывало V5 Issued-only reader. Fix использует original owned
lifetime snapshot до/после normal IPC; регрессионный тест passed. Для Windows
подтверждения нужен один новый Main27 с fixed supervisor, distinct V6 target90fc5b4,
stable runtime-test-204 и test controller.203:1144. До terminal passed + independent
reread native V6 не объявлять завершённым. Installed worker прежний; preflight
PID2532/slot processes0/24GB свободно. Worker оставить, desktop/окон нет.

2026-10-28, .204: [supervisor27/view19](../../plans/worker-self-update/lifetime-actor-2026-10-28.md)
подключает original lifetime entry и readonly reconciliation. Source готов к
новому Main27/19+22; native gate ещё не выполнен. Затем private Ready fault,
keeper role/final commit/scoped release/U2–U4. Старые checkpoints ниже исторические.

2026-10-28, .204: [lifetime V6 source runtime](../../plans/worker-self-update/lifetime-runtime-2026-10-28.md)
продолжает original admission: same-child receiver, typed quarantine, single-send
и normal IPC observation; roots/dispatch закрыты. Остаток original deadline теперь
соблюдается и в раннем verification IO. Source19/22/private6/actor26/view18;
actor27/view19 + fresh native gate, keeper role/commit/scoped release и U2–U4 впереди.
Windows runtime в этом source шаге не заменяется, native proof не объявлен.

**Lifetime original admission/preparation — source checkpoint:** consuming
original guard → durable Issued → повторный current custody/readback; readonly
receiver data и strict proposed private6 packets добавлены. [Границы, ревью, далее](../../plans/worker-self-update/lifetime-admission-2026-10-28.md).
950 workspace tests/17 ignored, Linux/MSVC Clippy и contracts/fmt/scaffold passed.
Implemented private5/actor26/view18 прежние; receiver6, sender, typed quarantine,
normal IPC, actor27/view19 и native positive gate — следующий незавершённый шаг.
Далее keeper role/commit/scoped release/U2–U4; public install off. Installed
worker неизменён, новый Windows run не выполнялся.

**Actual21→22 copy gate passed:**1 native/4 files twice/26+61 negatives,
readonly reread identical. [Результат и границы](../../plans/worker-self-update/retained21-to22-2026-10-28.md).
Original controller/local7/root/rows сохранены; epoch2→3→4/backup/old21 refusal
подтверждены. Reader sessionId type fix проверил тот же native result,46 Python
regressions passed. Installed worker прежний. Следом fresh consuming original
lifetime admission/receiver → keeper/commit/scoped release/U2–U4. Public install off.

**Retained21→22 harness готов к native run:** fixed profile, archived Main26
controller/local7/root, consistent copy, backup/epoch/old21 refusal и24 observer
mutations. [План](../../plans/worker-self-update/retained21-to22-2026-10-28.md).
MSVC/16 Python и Windows syntax/image/storage preflight прошли; actual migration
ещё не проверена. Public install off. Следом clean export/run/reread, затем fresh
lifetime admission/receiver, keeper/commit/release и U2–U4.

**Lifetime ledger22:** immutable intent/current/history, CAS/causal readback
и readonly full-graph queries реализованы.11 SQL tests/946 workspace passed,
17 ignored. [Границы и продолжение](../../plans/worker-self-update/lifetime-ledger-2026-10-28.md).
Writers только cfg(test), private5/actor26/view18 прежние, public install off.
Следом actual21→22 consistent-copy/refusal → fresh original admission/receiver →
supervised keeper/commit/scoped release/U2–U4. Native22 runtime пока не проверен.

**Lifetime DTO/FSM:** compact contract и чистые causal transitions реализованы;
6 focused/935 workspace tests passed,17 ignored. [Контракт и продолжение](../../plans/worker-self-update/lifetime-contract-2026-10-28.md).
Никаких новых advertised support/private/schema версий или runtime permissions.
Следом updater22 ledger/readback → fresh original admission → actual retained21
copy/refusal gate → same-child supervised runtime/normal IPC → commit/release/U2–U4.

**Main26 passed:**175 tests/46 commands,57 files twice/24+27+10 negatives,
3 actual markers; independent readonly reread совпал. [Pins/результат](../../plans/worker-self-update/main26-native-2026-10-28.md).
Same child/authority/new session, lost ACK и cold no replay подтверждены; original
240s не продлены. Installed0.2.0 здоров/прежний, desktop не нужен. Root
AwaitingController/local7; lifetime/commit/release/public install ещё закрыты.

**Lifetime OS spike passed:**2 cases/73 files twice/36 negative audits,
readonly reread identical. [Evidence и scope](../../plans/worker-self-update/windows-lifetime-spike-2026-10-28.md).
Installed worker прежний. Следом compact DTO/FSM → ledger/admission → same-child
receiver/quarantine → final commit/scoped release/U2–U4. OS helper proof не даёт
production keeper/capabilities, original startup window и Job limits прежние.

2026-10-28/latest: supervisor26/view18 реализованы в source;927 workspace/17 ignored,
Linux/MSVC Clippy/TS/UI passed. Old views frozen, Observed отделён от current
connection и cold history. Следом full native Main26/stable204/SDK21; distinct
target b149eed сохранён. Runtime пока не проверен, whole updater не завершён.

2026-10-28/latest: same-child network/private5 + independent readonly normal IPC
реализованы в source, workspace921/17 ignored +26 focused controller tests,
Linux/MSVC Clippy passed. Новый runtime на Windows пока не исполнен. Следом
supervisor26/view18 и отдельный Main26 в stable204, затем Job lifetime/commit/
release и U2–U4. Installed worker не меняется; public whole update закрыт.

2026-10-28: source updater schema21 содержит controller ledger/read-only graph,
10 SQL tests/workspace914/17 ignored/MSVC Clippy passed. Production fresh admission
и same-child network пока отсутствуют. [Actual20→21 copy gate](../../plans/worker-self-update/retained20-to21-2026-10-28.md)
пройден:taskd5a75306/4 files twice/21+34 negatives, installed0.2.0 неизменён.
Следом original owner/receiver/actor и native full run; public install закрыт.

Original controller preparation реализована в source: consuming native factory,
current local7/root/owner/nonce/window guards, pinned configured topology и
data-only receiver snapshot.269 updater tests/4 ignored и MSVC Clippy passed;
network send/private5 receiver/actor26/view18 и native runtime proof ещё впереди.

2026-10-28: [controller-session DTO/FSM foundation](../../plans/worker-self-update/controller-session-activation-2026-10-28.md)
реализована и reviewed:10 focused tests,255 updater/75 protocol, Linux/MSVC
Clippy/TS/generated contracts passed. Выбранные endpoint/normal link/projection
связаны с тем же LocalVerified7/service/authority. На этом checkpoint network send
и ledger ещё не были подключены; далее ledger21 выше. Actor25 прежний.

2026-10-28,.203: [controller0.2.0 установлен](../../releases/controller-0.2.0-debian203-2026-10-28.md)
после review remote f069697 и18 actual controller tests. Worker0.2.0/две real VM
связи/прежняя история подтверждены; config неизменён. Следом updater подтверждение
новой controller session, затем Job lifetime/commit/release и U2–U4.

2026-10-27, .204: [post-install review](../../analysis/multi-controller-post-install-review-2026-10-27.md)
устраняет привязку native migration tests к installed0.1.1, удаляет superseded model
integration target и объединяет controller diagnostics metadata lookup. Реальные
multi-controller/old-schema guards сохранены; runtime deployment не меняется.
Новые PS reference параметры пока требуют будущей native проверки, не считать
этот review новым Windows gate. Updater продолжать по основному плану ниже.

2026-10-27, .204: **worker0.2.0 установлен пользователем; controller.204 обновлён
до0.2.0**. [Actual deployment двух Debian подтверждён](../../releases/controller-0.2.0-debian204-2026-10-27.md):
обе связи.203/.204 connected, один прежний worker generation/incarnation,10 tasks
сохранены, recovery errors=null. Runtime config.204 и controller.203 не менялись.
Общая readonly диагностика теперь доступна на.204; updater остаётся отдельной работой.

2026-10-27, .204: **[пакет worker0.2.0 для ручной установки](../../releases/worker-0.2.0.md)
готов**. Повторно проверены сохранённые native gate/evidence и ZIP; Windows runtime
не менялся. Далее пользователь устанавливает normal worker по постоянному пути
и topology.203+.204; на момент упаковки подключение двух разных Debian ещё не проверялось.
Завершение updater/controller session/Job lifetime/commit/release — отдельный этап.

2026-10-27: [Main25 после merge](../../plans/worker-self-update/main25-after-multi-controller-2026-10-27.md)
**полностью подтверждён**:140 native tests/41 commands/52 files twice,24 core+10
marker negative audits,3 original barriers и отдельный cold worker17→19.
Архив1000 files/152 directories проверен readonly; installed runtime не менялся.
[Actual retained19→20 copy gate](../../plans/worker-self-update/retained19-to20-2026-10-27.md)
также пройден:4 files twice/21 negatives/old reference60 negatives, original
history/backup/old19 refusal проверены. Следом controller session того же resident
child, Job lifetime/commit/release; U2–U4 остаются впереди.

2026-10-27: **multi-controller слит в main** после [ревью](../../analysis/multi-controller-merge-review-2026-10-27.md).
895 workspace/17 ignored, Linux/MSVC Clippy,3 browser scenarios, повторный readonly
audit Windows4 peers/5 tasks/16 negatives/15 files twice прошли. Runtime остаётся
одним; source journal19/updater20, установленный worker0.1.1 не меняется.
Следом actual Main25 profile19/20 в отдельном постоянном runtime-test-204 через.203.
Ниже сохранены прежние feature/checkpoint статусы.

2026-10-27: выполняются [Main25 profiles и изолированная worker17→19 migration](../../plans/main25-schema-profiles-2026-10-27.md).
Main ba9557b переносится в feature; profiles сохраняют17 и добавляют19 без ослабления
schema/authority checks. Windows slot204 отдельный, installed worker не обновляется.
После Windows работы пользователь переключит worker обратно на.203.

## Multi-controller: текущая ветка .204

2026-10-27: [main обновлён доba9557b, новое сравнение](../../plans/multi-controller-review-ba9557b.md).
Main25/archive/cache fix совместимы по архитектуре; новый preflight требует Links
adapter, а native audit требует явного переноса worker17→19 schema expectation.
Подготовлен полный новый integration patch;894 workspace/update-validation tests,
17 ignored, Clippy/MSVC/contracts/TS/UI passed. Ветки не слиты, Windows не запускался.

2026-10-27: подтверждён source/runtime сценарий3/4 controller, общий limit constant
и универсальный test harness. [Проверки и границы](../../plans/multi-controller-runtime.md#три-и-четыре-controller--2026-10-27).
Native Windows gate19 и интеграция с main остаются отдельными шагами.

2026-10-27: [review и сравнение с main c4b7aea](../../plans/multi-controller-review-2026-10-27.md).
Подготовлен source patch для общего startup и readonly service с topology.
Проверочное объединение879/0/17ignored, Clippy/MSVC/contracts/TS/UI passed;
ветки не слиты, Windows gate19/updater migration остаются впереди.

В `feat/multi-controller` (.204): [прямые сессии двух controller](../../plans/multi-controller-runtime.md).
Git coordination отменена. Pure sessions/origin, WorkerSettings topology и actual
transport подключены; Linux model и два реальных loopback WebSocket соединения
проверены с одним Worker/Store (187 passed /5 штатно ignored, Clippy/MSVC check).
Readonly список связей и RPC counters подключён отдельным контрактом/панелью;
scope/old-worker/offline проверены на Chromium + Linux worker. Durable creator
attribution (schema18, workflow inheritance, readonly API/task UI) добавлена:
819 workspace +3 protocol tests и actual Linux17→18 proof прошли. Затем добавлены
cancellation actor/propagation/readonly UI в schema19:829 workspace +3 protocol,
actual Linux17/18→19 proof и Chromium прошли. 2026-10-27 добавлены три readonly
CLI/MCP query wrappers с pinned context и отдельным IPC envelope: два Linux
controller, реальные CLI/MCP subprocesses, running-query/no-cancel, stale scope и
old-component refusal проверены (37 controller/72 protocol tests). Native Windows
gate19 ещё впереди. Windows переключает пользователь вручную;
установленный0.1.1 и его config здесь не меняются.

2026-10-26: по новой задаче пользователя выполняются
[review/merge performance-ветки и выпуск worker0.1.1](../../plans/run-speed/review-merge-2026-10-26.md).
Ветка слита в main: CPU fix и build profiles проверены, release harness исправлен. Worker0.1.1
выпущен: run20261026-182213-6cd81f3e succeeded,140 Rust +6 native policy,
actual old-controller RPC и source final readback passed. Постоянный runtime-test
path/port1144/900s approval budget проверены; ZIP готов к ручному применению.
Installed d052 ещё не заменён; дальше actual installed verification после ответа
пользователя, затем normal-service updater plan. Public updater/multi-controller
не включаются.

## Updater: checkpoint main ba9557b

2026-10-27: [Main25 native scenario](../../plans/worker-self-update/main25-2026-10-27.md)
подключён в source: pre-admission firewall wait, same-child service, IPC/history/pause,
cold exit и archive под original lease. Первый actual run:136 prerequisites passed,
setup отказал на Cargo hard link до Main; fix cross-checked и native regression1/0
прошёл с2 files twice, test slot сохранён.
Разовая консервация закрытого slot ожидает отдельного одобрения; positive Main25 впереди.

2026-10-27: [runtime archive](../../plans/worker-self-update/runtime-archive-2026-10-27.md)
имеет29 native policy checks; retirement hook cross-checked. Full Main25/wiring ещё впереди.

2026-10-27: [FixtureLayout/private input2](../../plans/worker-self-update/fixture-layout-2026-10-27.md)
подключён в source; workspace843/0, Linux/MSVC Clippy. Native layout5+2/3 files twice/12 negative audits подтверждён; archive/full Main25 впереди.

2026-10-26: [activation runtime reservation](../../plans/worker-self-update/activation-runtime-reservation-2026-10-26.md)
прошёл6+11 native checks. Full Main25/archive/layout ещё впереди; production не менялся.

2026-10-26: performance-ветка слита в main, worker0.1.1 выпущен и **установлен
пользователем, actual build/hash/history проверены**. [Проверка и продолжение](../../plans/worker-self-update/service-ledger-2026-10-26.md).
Source updater20 содержит intent/history, original-guard admission, shared Worker/
readonly IPC и trusted V4 sender/receiver с независимым parent normal-IPC probe.
Actor25/view17, resident service states и атомарные activation7/LocalVerified +
root AwaitingController реализованы. Source workspace833/0. Следом stable
activation runtime/network fixture → actual Main25/retained19→20.
[Checkpoint](../../plans/worker-self-update/local-service-actor-2026-10-26.md).
Native component gate15429a4:16+14 tests/3 files twice, independent verification
и readonly recheck; это не actual same-child V4/Job/Main25. Старый1f653b2/13+13
сохраняет лишь свой historical library scope.
Public updater/multi-controller не включаются.
Установленная0.1.1 не заменяется.

## Завершено: ускорение прогонов и выпуск 0.1.1

2026-10-26: [локальный worker0.1.1](../../releases/worker-0.1.1.md) с idle CPU fix и
startup/version diagnostics: Windows release/compatibility gate пройден, ZIP опубликован.
[Несколько Debian controller](../../plans/multiple-debian-controllers.md) — отдельная
будущая фича; конфигурацией0.1.1 один worker к двум controller не подключается.

2026-10-26 [маркировка validation storage](../../validation/validation-storage.md):
37.66GiB измерены readonly; tmp- для новых временных work dirs, storage guide,
inventory CLI и legacy-path compatibility. Очистка и перенос caches/references
в новую раскладку не выполнялись.

2026-10-26 дополнительный bugfix: [worker idle CPU](../../plans/run-speed/idle-worker-2026-10-26.md).
Полная история читалась каждые25ms. Pending-index queries/diagnostics и isolated
Windows CPU experiment завершены:99.19→1.51% одного ядра на synthetic history,
52 native tests passed/5 ready files twice. Затем worker0.1.1 выпущен и установлен;
проверка build/hash/history завершена в checkpoint выше.

2026-10-26 новая цель: [следующий раунд](../../plans/run-speed/round2-2026-10-26.md).
Раунд завершён: desktop rebuild ordinary release118.5625→private local opt0
41.7945s(64.75%),25 ready files twice, role/source/cleanup passed. Production argv
unchanged. Full gate с новым builder:201 tests/56 files twice/78 negative audits
passed. Command sum21.409→20.266min observational. Warm feature matrix не требует
перекомпиляции; дальнейшие варианты — dev/test codegen/symbols и точный SDK target set.

Исторический контекст отдельной perf-ветки до слияния: пользователь 2026-10-25
поручил продолжать эксперименты до существенных
результатов в отдельной ветке; другой агент продолжает updater в `main`.
[План оптимизации и E1 A/B эксперимент](../../plans/run-speed/README.md): сначала
opt-level1 при сохранённых safety checks; затем полный native gate и build
batching по результатам. E1: median65 tests36.165→20.6745s,42.83% быстрее,
но первая сборка дороже; [измерения и v2](../../plans/run-speed/results-2026-10-26.md).
Updater эта ветка не развивает.

2026-10-26 итог: v2(core/protocol/serde_json opt1, updater0) ускоряет paired65-test
suite45.65%; full E2 **201 Windows tests/56 files twice/78 negative audits passed**.
Ветка содержала профили и инструменты эксперимента; теперь они слиты в `main`. Полные команды
заняли21.41min против прежних24.10min, это observational сравнение. Следующий
кандидат E3 — стоимость feature variants/rebuild по Cargo fingerprint/timings.

## Текущий checkpoint — writer24 подтверждён 2026-10-25

[Актуальное продолжение](../../plans/worker-self-update/resume-2026-10-25-writer-verified.md)
и [review/диагностика](../../plans/worker-self-update/review-2026-10-25-latency.md).
Run20261025-232746-26bad6d7/taska49ade1f-4e35-4eff-84ac-3b8d21c0a9ea
**succeeded/0:193 tests,56 ready files twice,44+16+18 negative audits**.
Same-child journal writer19/17/actor24/view16/private3 проверен, обе actual migrations
прошли. Verifier исправлен и тот же report проверен readonly; replay не было.
Новые admissions240s разрешены пользователем; старые120s intent не меняются.

Первый незавершённый сценарий — [normal local service/reconciliation](../../plans/worker-self-update/local-service-activation.md)
в том же child/Store/lock без повторного owner epoch. Затем новая controller session
→ durable Job lifetime transfer → commit/scoped maintenance release → remaining
U2 faults/CLI/MCP/opt-in → U3 desktop → U4 actual installed update → возврат к A4.3.
Schema20 format/readback добавлены; private4/actor25/view17 ещё не реализованы.
Source data foundation для service включает strict DTO/binding, pure FSM и
журнал и consuming admission/connection transfer preparation. Service4 driver/
receiver/normal Worker/actual IPC впереди.
Public install выключен; worker0.1.1 применён вручную, новый updater20 не установлен.
Старые NEXT/ACTIVE ниже исторические. Точные source/task/proof pins и окружение
192.168.44.204 — историческое окружение writer gate; текущее .203 в новом checkpoint.
Terminal gate не повторять без новой причины.

## История предыдущих checkpoints: не текущие задания

2026-10-24: [combined native95 actor21/read binding запущен](../../plans/worker-self-update/windows-activation-files-gate-2026-10-24.md),
task01d7bf76-6c53-427c-8cd9-81d8f8798962/run20261024-153856-fe2e4f76,
producer74e8839. Наблюдать тот же task; proof ещё нет. Public install off,
installed runtime unchanged. После audit/review продолжать launcher/receiver/state.

2026-10-24: whole-set read binding library и **actor21/view13 добавлены**, пока
без native proof. Worker/updater schemas16/18 прежние, activation/public install off.
Workspace716/0 (16 ignored), legacy87/0 readonly recheck passed. Final checks,
clean producer export и combined native95 (`--activation-files`) впереди, затем
launcher/private receiver/state handoff и remaining U2/U3/U4. [Activation plan](../../plans/worker-self-update/runtime-activation.md).


2026-10-24: consuming one-file **read handoff прошёл native4/0**,
taskade260bf-de0a-436b-9920-589eb26ee86c/run20261024-143036-03cf8cbb,
producerd4c27a3,5 ready files twice. [Pins и свойства](../../plans/worker-self-update/runtime-activation.md).
Следом whole-set original-guard/journal binding, затем actor/launcher/state handoff.
Schemas18/16/20/view12 прежние; public install off, installed d052 unchanged.

2026-10-24: physical bridge начат с consuming one-file read handoff; Windows
all-target Clippy passed. Готовы4 native sharing/rebind/failure tests и короткий
`--runtime-read-handoff-only` gate, ещё не выполненный. Whole-set original-custody
binding и launcher/state handoff впереди; schema/capability/public install не менялись.

2026-10-24: **[native18 preparation/migration87/0 gate пройден](../../plans/worker-self-update/windows-activation-preparation-gate-2026-10-24.md)**,
26 ready files twice/72 Main +12 migration mutations и readonly recheck. Actor20
metadata preparation проверен в original supervisor; actual17→18/refusal passed.
Observer исправлен под tagged FilesVerified. Следом physical file-handle bridge,
launcher/private receiver/state handoff, local/controller/lifetime, remaining
U2/U3/U4. Public install off, installed d052 unchanged; старые pending ниже — история.

2026-10-24: [native18 preparation/migration task запущен](../../plans/worker-self-update/windows-activation-preparation-gate-2026-10-24.md),
`c1675a54-b250-4fa9-b2d3-66c653033180` / run20261024-111115-9272d0e2,
producerb12ecc6. Наблюдать ту же task; результата пока нет. Expected87 tests/16
групп, installed runtime unchanged, public install off. После terminal audit/review
продолжать physical activation/state handoff; старые NEXT ниже — история.

2026-10-24, продолжение после daa88da: combined **native18 preparation/migration
harness добавлен**, actual run ещё впереди. Actor20/ledger18 review без важных
ошибок, Linux/MSVC Clippy/Python4+9 passed. [Activation plan](../../plans/worker-self-update/runtime-activation.md)
содержит режимы и следующий порядок. Public install/activation capability off;
installed runtime не менялся. Проверки harness не являются native success proof.

2026-10-24, checkpoint: **supervisor20/view12 activation preparation** подключён
к ledger18; worker schema16 прежняя. Это metadata, не launch capability.
[Подробное продолжение](../../plans/worker-self-update/resume-2026-10-24-activation-preparation.md)
содержит итоговые проверки и карту следующей работы. Native17 readonly recheck
пройден; workspace713/0 (16 ignored), focused28/0, protocol-jsonschema53/0,
Linux/MSVC Clippy/contracts/TypeScript/UI/fmt/scaffold262 также прошли.
Combined actual18 preparation/migration harness/gate ещё впереди.
Execution/state handoff/local/controller/lifetime, remaining U2/U3/U4 не готовы;
public install off, installed d052 unchanged. Старые статусы ниже — история.

2026-10-24: [activation ledger18](../../plans/worker-self-update/runtime-activation.md)
добавлен: graph-bound reader, immutable history/CAS/readback и guarded metadata
preparation с transient nonce (не create permit). SQL6/model22, workspace709/0
(16 ignored), обе final Clippy passed. Actor20/view12, actual17→18/refusal,
actual owned preparation и execution driver ещё впереди; activation support=None.

2026-10-24: [activation intent/startup FSM](../../plans/worker-self-update/runtime-activation.md)
реализованы как data model:10 новых regressions, workspace703/0 (16 ignored),
обе Clippy passed. No-process отделён от unknown, late observations сохраняются
без новых grants. Fresh permission/ledger/OS driver ещё отсутствуют; activation
support=None. Следом schema18/graph-bound admission и physical handoff.

2026-10-24: [production drain17 actual Main/migration gate](../../plans/worker-self-update/windows-compatible-drain-gate-2026-10-24.md)
**пройден33/0**,27 ready files twice/38+19 mutations и readonly recheck.
Taska4f17a0d terminal succeeded/0, не resubmit. Root/SourceHeld сохранены при
Blocked, BeginDrain0, duplicate/legacy rejection и actual16→17/refusal прошли.
Следом activation intent/FSM/ledger и original-custody execution по плану ниже,
затем U2 faults/U3/U4. Public install off; whole updater не готов.

2026-10-24: [activation source model](../../plans/worker-self-update/runtime-activation.md)
добавлена отдельно: exact completed replacement digest/owner/generation и
installed worker/manifest,5 новых model tests +1 projection/обе Clippy passed.
Это metadata, не launch permit. Schema17/native gate остаются отдельной задачей;
следом activation intent/FSM/ledger/fresh original-custody admission и driver.

2026-10-24: второй native17 run тоже failed после успешного health10: main
stack overflow сохраняется при heap boxing. Package244/0 и обе Clippy отдельного
owner thread8MiB прошли; далее fresh namespace. Migration/refusal в обоих
прогонах подтверждены, полный Main gate ещё открыт.

2026-10-24: [первый native17 run](../../plans/worker-self-update/windows-compatible-drain-first-attempt-2026-10-24.md)
прошёл32 preliminary tests и actual16→17/refusal (23 ready files twice,
19 negative mutations), но Main завершился stack overflow до health/support.
Heap allocation mailbox future добавлен, supervisor tests8/0 и обе all-target
Clippy прошли; затем fresh native
namespace с новым producer. Production Main gate не закрыт, installed d052 unchanged.

2026-10-23 checkpoint по просьбе пользователя: [required production drain17/19](../../plans/worker-self-update/compatible-drain.md)
реализован, workspace688/0 (16 ignored), model/SQL7/IPC1/jsonschema51,
обе all-target Clippy/contracts/TS/UI/Python/docs passed. Immutable decision
и atomic outbox link блокируют legacy fallback после production decision.
Combined actual33 Main17 + migration16→17/refusal **не запускался**.
[Подробный порядок продолжения](../../plans/worker-self-update/resume-2026-10-23-compatible-drain.md):
два clean distinct exports17 → native gate/proof audit → activation/U2 faults/U3/U4.
Public install off, установленный worker не менялся. Нижние checkpoints — история.

Продолжение review17: независимый observer усилен (exact decision/view scope,
UUID/time/reason и fabricated-authority mutations), Main audit теперь38 +migration19.
Old16 readonly recheck28/Python3+7 passed; combined33 native gate ещё не запускался.

2026-10-23: [support actor18 Main gate23/0](../../plans/worker-self-update/windows-candidate-support-actor-gate-2026-10-23.md)
пройден,21 ready files twice/28 mutations. Lost ACK/duplicate/normal IPC/abort
подтверждены. Следом production support→drain/schema17/actor19 и migration/Main
blocked-request gates, затем activation/U2/U3/U4. Public install off.

2026-10-23: [support actor18/view10](../../plans/worker-self-update/candidate-support-actor.md)
добавлен, workspace679/0 и обе Clippy/TS/UI passed. Actual Main support gate
подготовлен; production drain binding ещё не подключён. После native проверки
продолжить новым production entry с atomic evidence link, затем activation/U2/U3/U4.
Ниже сохранены предыдущие checkpoints; public install off.

2026-10-23: [candidate support schema16](../../plans/worker-self-update/candidate-support.md)
и [Windows25/0 metadata/query/migration gate](../../plans/worker-self-update/windows-candidate-support-gate-2026-10-23.md)
завершены:13 ready files twice,36+22 mutations, actual15→16/refusal.
Local workspace674/0, обе Clippy/TS/UI passed. [Новая инструкция продолжения](../../plans/worker-self-update/resume-2026-10-23-candidate-support.md):
versioned actor/pre-drain binding → native Main → activation → remaining U2/U3/U4.
Actor/Main нового support driver ещё не проверены; public install off.
По просьбе пользователя текущие проверки закрыты и сохранена передача контекста.

2026-10-23: [updater support native8/0 gate](../../plans/worker-self-update/windows-updater-support-gate-2026-10-23.md)
пройден,9 ready files twice/36 mutations. [Pure typed compatibility policy](../../plans/worker-self-update/updater-compatibility.md)
добавлена: default107/schema108 core/protocol tests, обе Clippy/TS passed.
Это foundation, не durable gate. Следом versioned intent/journal-bound probe/
pre-drain admission (schema16 при необходимости, actual15→16/refusal), затем
activation и U3/U4. Installed d052 unchanged, public install off, цель active.
Исторические checkpoints и terminal задачи ниже не повторять.

2026-10-23: проверки завершены по просьбе пользователя. [Четыре replacement faults](../../plans/worker-self-update/windows-runtime-replacement-faults-gate-2026-10-23.md)
прошли60 native tests/12 groups,32 ready files twice/68 negative mutations.
Positive gate тоже повторно сверён; оба task terminal succeeded/0, активных
native/Cargo runs нет. [Актуальный handoff](../../plans/worker-self-update/resume-2026-10-23-replacement.md)
задаёт порядок продолжения: native updater support query и durable compatibility
до drain → activation/local health/controller confirmation → оставшиеся U2 faults
и U3/U4. Query пока local/cross only, public install off; whole updater не готов.
Исторические NEXT/ACTIVE ниже не являются заданиями к повтору.

2026-10-23: [actual Main15 replacement gate](../../plans/worker-self-update/windows-runtime-replacement-main-gate-2026-10-23.md)
**пройден60/0**: original custody, manifest-last/FilesMoved22, trusted FilesVerified,
post-crash history и maintenance startup refusal.20 ready files twice/44 negative
proof mutations. Следом fault matrix и activation, U3/U4. Public install off;
полный updater ещё не готов. Старые WIP/ACTIVE ниже — исторические точки.

2026-10-23: отдельный actual Main15 replacement gate подготовлен в native test /
PS/Python runner и independent verifier. Cross-check и9 Python tests passed;
Windows исполнение ещё впереди. Public install выключен.

2026-10-23 WIP: [replacement driver/actor v17/view9](../../plans/worker-self-update/runtime-replacement-actor.md)
добавлен: admission-before-ACK, original custody, manifest-last IO и trusted
FilesVerified → VerifyingLocal. Updater15/worker16 без новой миграции.
Actual Main positive/fault replacement gates и activation ещё впереди;
локальные/cross проверки не означают готовый updater. Public install off.
Ниже — исторические точки; текущий порядок продолжения в указанной инструкции.

2026-10-23 WIP: [consuming custody/rename library](../../plans/worker-self-update/runtime-replacement-custody.md)
добавлена, local workspace648/0 и обе Clippy passed. Библиотека удерживает original
process/state/instance lock и выполняет только сохранённые one-attempt moves с
physical receipt checks. Actor/driver/trusted root transition и positive native
replacement ещё впереди; public install остаётся off.

2026-10-23 WIP: [replacement ledger schema15](../../plans/worker-self-update/runtime-replacement-ledger.md)
добавляет immutable current/history и fresh original-guard admission, без rename
callback/actor. Package216/0, workspace647/0 и обе Clippy passed.
[Native15 metadata11/0](../../plans/worker-self-update/windows-runtime-replacement-ledger-gate-2026-10-23.md)
пройден,6 ready files twice; [actual retained14→15/refusal](../../plans/worker-self-update/windows-replacement-migration-gate-2026-10-23.md)
тоже пройден1/0,6 ready files/27 negative mutations. Positive original-custody
admission/consuming guard и rename/activation ещё впереди. Старые14 gates ниже
не переносить на новую schema.

2026-10-23: [три actual preparation faults](../../plans/worker-self-update/windows-runtime-preparation-faults-gate-2026-10-23.md)
пройдены40 tests/10 groups,24 ready files twice,48 negative mutations. Review
исправил недостающую сверку preimages в Python verifier,7 tests passed. Lightweight
replacement [model gate12/0](../../plans/worker-self-update/windows-runtime-replacement-model-gate-2026-10-23.md)
producer7f3a952 также пройден,6 ready files twice; ledger/custody/rename/
activation и U3/U4 ещё впереди. Установленный worker не менялся, public install off.

2026-10-23: цель возобновлена; [actual preparation faults](../../plans/worker-self-update/runtime-preparation-faults.md)
реализуются отдельным gate (occupied destination, changed candidate, owned crash
до receipt). Cross-check/all-target Windows Clippy прошли; native execution впереди.
Public install отключён, installed d052 worker не менялся.
Следующий data-only replacement record добавлен отдельно:6 local tests/обе Clippy
passed; native production rename/ledger/custody ещё впереди. Модель не входит в
выполняющийся immutable preparation fault producer.

2026-10-23: проверки завершены по просьбе пользователя; следующий агент начинает
с [подробной точки продолжения](../../plans/worker-self-update/resume-2026-10-23.md).
Оба последних Windows tasks terminal succeeded/0; повторно сверены22 ready files
и полные proofs, новых runs нет. Первый незавершённый блок — actual preparation
fault matrix, затем consuming custody/rename/activation, U3/U4. Public install отключён.

2026-10-23: [actual13→14 migration/refusal gate](../../plans/worker-self-update/windows-preparation-migration-gate-2026-10-23.md)
пройден1 integration test/6 ready files/19 negative mutations на реальном Verified-backup13
graph. Следом actual preparation fault matrix; installed worker unchanged.

2026-10-22 WIP: [preparation driver/actor v16/view8](../../plans/worker-self-update/runtime-preparation-actor.md)
добавлены; local workspace636/0, Clippy/TS/UI и
[actual Main40/0 gate](../../plans/worker-self-update/windows-runtime-preparation-main-gate-2026-10-22.md)
пройдены. Actual13→14/refusal закрыт2026-10-23; fault matrix впереди.
Это создание независимых files, не rename/activation/public install.

2026-10-22, продолжение: [U2.2 preparation library](../../plans/worker-self-update/runtime-preparation.md)
добавляет data FSM/ledger schema14. Targeted local10/0, package199/0 и обе Clippy passed;
[native model/ledger10/0](../../plans/worker-self-update/windows-runtime-preparation-gate-2026-10-22.md).
Затем разработаны copy driver/actor и пройден actual gate выше; consuming
custody/rename/activation впереди. Public install остаётся отключённым.

## Историческая точка перед началом U2.2 — 2026-10-22

[Подробный handoff](../../plans/worker-self-update/resume-2026-10-22.md) сохраняет эту
контрольную точку; текущий прогресс U2.2 указан выше. Тогда U0/internal U1 и U2.1
были закрыты; U2.2 имел file/FSM
primitives и manifest planner. **Первый незавершённый блок:** immutable proof
binding и durable preparation/replacement ledger, затем consuming custody и file
driver, activation, U3 и U4. Public update отключён. Windows-прогоны завершены;
старые записи «gate выполняется» ниже — исторические. Повторно отправлять их не надо.

## История контрольных точек

2026-10-22: [U2.1 final backup](../../plans/worker-self-update/windows-state-backup-faults-gate-2026-10-22.md)
завершён: happy/migration/refusal +23-test four-case fault gate,31 ready files,
18 negative proof mutations. [SDK/model gate9/0](../../plans/worker-self-update/windows-runtime-file-moves-gate-2026-10-22.md)
и manifest plan подготовили основу U2.2. Следом durable preparation/replacement
ledger и consuming custody/file driver, затем activation. Public update/U3/U4 не готовы.

2026-10-22: [runtime moves/FSM gate](../../plans/worker-self-update/windows-runtime-file-moves-gate-2026-10-22.md)
пройден9 native tests. Immutable full backup fault run203814-bc4258b9 выполняется;
U2.1 ещё открыт. Manifest plan — data-only; ledger/custody/driver/activation впереди.

2026-10-22: цель возобновлена. [U2.2 data FSM и review-план](../../plans/worker-self-update/runtime-replacement.md)
начаты без IO/installation authority (6 pure tests и обе Clippy passed).
Первый U2.1 fault gate выявил race fixture до admission; readonly ожидание
retirement исправлено, новый native repeat впереди. Отдельный four-case final backup fault runner/verifier
реализован; native execution ещё впереди. U2.1 остаётся открытым; затем U2.2
replacement/activation. Installed worker обновлять сейчас не требуется.

2026-10-21: internal U1 завершён, U2.1 final backup реализован до supervisor
v15/view7 (updater13/worker16). [Native success22 tests и migration12→13](../../plans/worker-self-update/windows-state-backup-gate-2026-10-21.md)
пройдены. Fault scaffold прошёл обе Clippy; отдельные runner/verifier и native
fault gate ещё впереди, U2.1 остаётся открытым. Replacement/activation/U3/U4 и
public update не готовы. Пользователь поставил цель на паузу и попросил handoff:
[точная инструкция следующей сессии](../../plans/worker-self-update/resume-2026-10-21.md).
Установленный worker не менялся, ручное обновление сейчас не требуется.

2026-10-20: сквозной [candidate health gate](../../plans/worker-self-update/candidate-health.md)
пройден —13 native tests /4 actor cases /9 groups, actual candidate build и
atomic acceptance. [Durable drain/quiesce](../../plans/worker-self-update/drain-quiesce.md) прошёл26 native tests,
12 groups и четыре full actor cases. Следующий U1 блок —
[exact shutdown](../../plans/worker-self-update/exact-shutdown.md). Самообновление U1–U4 ещё не завершено; installed runtime не менялся.

В следующем блоке реализованы data FSM и updater schema11: immutable intents,
Issued-before-delivery, append-only receipts/history и atomic root quiescence.
Добавлены consuming driver/supervisor v13 и view5: ожидание принятой очереди,
readonly reconciliation потерянного ACK и coordinated abort. 563 workspace tests,
15 завершающих worker tests, обе Clippy проверки, TS и UI build проходят;
объединённый native gate пройден (A28/C3b, отдельно от более позднего readonly
исправления статуса отмены). Shutdown/install этим не разрешаются.

Для exact shutdown добавлены [контракты и два журнала](../../plans/worker-self-update/exact-shutdown.md):
updater schema12 и worker schema16, immutable receipt/history, однократная выдача
разрешения после commit. Trusted exit adapter требует held OS handles и instance lock;
raw ShutdownVerified запрещён, runtime replacement пока отсутствует.
[19 native primitive tests](../../plans/worker-self-update/windows-shutdown-primitives-gate-2026-10-20.md)
пройдены; их область — отдельные process/state/ledger примитивы.
Результаты полного actual Main сценария приведены ниже.
Worker control v6 реализован: receipt-before-ACK и stop через existing loop;
584 workspace tests прошли для control v6. Cold readonly receipt verifier добавлен
и прошёл 11 проверок точек входа и [4 native reader tests](../../plans/worker-self-update/windows-shutdown-reader-gate-2026-10-21.md);
consuming supervisor v14/view6 реализован: 588 workspace tests и обе all-target
Clippy проверки прошли. Он сохраняет OS guard после driver retirement; combined
[actual Main stop/ACK/exit gate](../../plans/worker-self-update/windows-shutdown-main-gate-2026-10-21.md)
пройден: один integration test /4 полных случая /17 checksum artifacts.
[Supplemental delayed-lock/pre-exit-crash cases](../../plans/worker-self-update/windows-shutdown-supplemental-gate-2026-10-21.md)
также пройдены: два случая /13 checksum artifacts. Внутренний U1 цикл завершён.
Следующий блок — [U2.1 final consistent backup](../../plans/worker-self-update/final-state-backup.md)
после exact exit перед replacement. Public installation/activation и U2–U4 ещё
открыты. Raw FilesVerified/local health/controller confirmation закрыты до
появления соответствующих trusted drivers; 166 updater tests и обе Clippy проходят.

Правило каждого этапа: маленький рабочий сценарий → реальные события → понятный UI → проверка сбоев → обновление handoff. Подготовка архитектуры не считается выполнением runtime функции. Сетевую или файловую часть можно развивать независимо от UI, но этап закрывается только с видимым результатом для пользователя.

## Самообновление U0–U4 — 2026-10-17

В U1 добавлен [durable runtime baseline](../../plans/worker-self-update/runtime-baseline.md):
updater schema 8, atomic intent/receipt с parent transitions и запретом source effects
пока baseline pending. Baseline library / supervisor v7 прошли [175 native tests / full build / actual
Main и pins](../../plans/worker-self-update/windows-runtime-baseline-gate-2026-10-19.md).
[Preimages library](../../plans/worker-self-update/runtime-preimages.md), schema 9,
добавляет immutable intent/receipt и create-only пять copies до source effects;
[Library native gate](../../plans/worker-self-update/windows-runtime-preimages-gate-2026-10-19.md)
прошёл 189 tests/full build/Main/pins. [Actor v8](../../plans/worker-self-update/runtime-preimages-actor.md)
прошёл [193 native tests / full build](../../plans/worker-self-update/windows-runtime-preimages-actor-gate-2026-10-19.md); health/shutdown/install остаются впереди. Добавлен [fresh-state rehearsal](../../plans/worker-self-update/worker-rehearsal.md): четыре local tests passed, native gate pending; durable health approval ещё не готов. [Первый rehearsal native run](../../plans/worker-self-update/windows-worker-rehearsal-gate-2026-10-19.md) остановился на WAL Access denied в старом cancel fixture, добавлена bounded revalidation. [Compatibility v3/v9](../../plans/worker-self-update/worker-compatibility.md) реализован, native pending. Installed runtime не обновлялся.
[Schema-7 live control gate](../../plans/worker-self-update/windows-runtime-control-gate-2026-10-18.md)
прошёл: 165 native tests / 19 groups, full build и actual Main/pin lifetime.


По просьбе пользователя продолжение A0–A9 временно отложено.
[Анализ auto-update](../../analysis/worker-self-update/README.md) одобрен; уточнён
[план U0–U4](../../plans/worker-self-update/README.md). U0 завершён:
readonly source preflight, Update FSM и build-only staging прошли
[19 native tests и полную Windows сборку четырёх exe](../../plans/worker-self-update/windows-preparation-gate-2026-10-17.md).
Следующий U1 — durable source apply, updater supervisor и maintenance; полное
самообновление ещё не реализовано, bootstrap впереди после isolated gates.
[U1 journal/CAS/owner lock и bounded ZIP staging](../../plans/worker-self-update/durable-preparation.md)
реализованы и прошли [42 native tests/actual ZIP/candidate build](../../plans/worker-self-update/windows-durable-preparation-gate-2026-10-17.md).
[Worker source lease/drain/quiesce/startup guard](../../plans/worker-self-update/worker-coordination.md)
реализованы в trusted adapter с readonly UI; 393 local tests и
[52 native Windows tests / полный candidate build](../../plans/worker-self-update/windows-worker-coordination-gate-2026-10-17.md)
passed. [Source transaction](../../plans/worker-self-update/source-transaction.md) реализована
в trusted library: source lease, preimages, durable intents/receipts, no-clobber moves,
manifest-last и readonly crash inspection. 405 local tests и
[65 native Windows tests / полный candidate build](../../plans/worker-self-update/windows-source-transaction-gate-2026-10-17.md)
passed; source block завершён.
[Supervisor handoff](../../plans/worker-self-update/supervisor.md) реализован как trusted
library с отдельным authenticated IPC и updater schema 3; 413 local tests и
[76 native tests / полный candidate build](../../plans/worker-self-update/windows-supervisor-gate-2026-10-17.md)
прошли. [Worker launcher/control](../../plans/worker-self-update/worker-control.md)
добавлен как trusted API: exact binding, duplicate-first и supervisor-only IPC;
SourceHeld атомарно резервирует work slot, named resources пока откладывают grant.
417 local tests и [80 native tests / полный candidate build](../../plans/worker-self-update/windows-worker-control-gate-2026-10-17.md) passed.
[Fresh SourceControl](../../plans/worker-self-update/fresh-source-control.md) добавлен:
process-authenticated Info и source scan без общего mutex; 26 targeted regressions
passed; [82 native tests / candidate build](../../plans/worker-self-update/windows-fresh-source-gate-2026-10-17.md) прошли. Следом compiler ownership и exact shutdown.
[Managed compiler](../../plans/worker-self-update/compiler-driver.md) реализован как trusted
library: intent/PID/Job/resume, output и cleanup, updater schema 4. 429 workspace tests
и 10 итоговых compiler tests passed;
[95 native tests / candidate build](../../plans/worker-self-update/windows-compiler-gate-2026-10-18.md) прошли.
[Atomic compiler launch](../../plans/worker-self-update/atomic-executable.md) закрывает
CreateProcess/Job gap; [102 native tests / candidate build](../../plans/worker-self-update/windows-atomic-launch-gate-2026-10-18.md)
прошли. Source/build/install orchestration и
публичное включение не готовы; U1 целиком открыт.
[Source admission](../../plans/worker-self-update/source-admission.md) разделяет durable
Applying и одноразовый file driver permit; 26 integration tests и Windows cross-check
passed; [109 native tests / candidate build](../../plans/worker-self-update/windows-source-actor-gate-2026-10-18.md) прошли.
[Source preparation actor](../../plans/worker-self-update/source-actor.md) связывает ZIP,
source grant и source driver через internal v2; 438 workspace tests и Linux/Windows
Clippy passed; [109 native tests / candidate build](../../plans/worker-self-update/windows-source-actor-gate-2026-10-18.md) прошли. Build/install и public capability ещё отключены.
[Compiler admission](../../plans/worker-self-update/compiler-admission.md) добавляет fresh
Intent/one-use permit до dispatch; 31 integration tests и Linux/Windows Clippy passed,
native rollup пройден.
[Compiler actor/abort/output/artifact identity](../../plans/worker-self-update/windows-artifact-identity-gate-2026-10-18.md)
прошли 133 native tests / 15 groups, полный Rust/desktop build и четыре exe role
queries. Далее durable compiler-report/artifact-set binding и exact shutdown;
U1 целиком и public install ещё открыты.
[Compiler report binding](../../plans/worker-self-update/compiler-report-binding.md)
добавляет updater schema 6 и atomic completion/report receipt, не меняя legacy
wire shapes. 467 workspace tests и Linux/Windows Clippy passed;
[139 native tests / полный build](../../plans/worker-self-update/windows-report-binding-gate-2026-10-18.md)
прошли. Следующий блок — durable artifact-set/old runtime guards.
[Exact artifact set](../../plans/worker-self-update/candidate-artifacts.md) реализован
как trusted readonly verifier и atomic receipt/FSM driver, updater schema 7.
477 workspace tests и Linux/Windows Clippy passed; native gate ещё впереди.
Artifact receipt не разрешает health/install; mailbox и old runtime guards остаются.
[Artifact actor v5](../../plans/worker-self-update/artifact-actor.md) подключён; два
explicit fixture tests и 477 workspace tests passed. Native 149 tests/build/query
passed, overall gate failed из-за final PowerShell variable; readonly actual-file
диагностика passed, variable исправлена с portable regression. Combined native
rollup впереди; old runtime guards, health/shutdown и U2–U3 ещё не готовы.
[Known installed set](../../plans/worker-self-update/installed-set.md) reader/pins добавлен;
startup/control/publication ещё не подключены. [Abort read snapshot](../../plans/worker-self-update/abort-read-snapshot.md)
исправляет false Corrupt при concurrent commit. 482 local tests passed; Windows
artifact fixture staging исправлен после отказа extra-file guard, repeat впереди.
[Combined native gate](../../plans/worker-self-update/windows-artifact-actor-gate-2026-10-18.md)
clean 48b8d21 пройден: 156 tests / 16 groups, full build/four actual queries,
exact-file inspection, artifact actor и old-reader refusal. 36 ready files
проверены. Native blocks выше завершены; весь U1 остаётся открытым. Следом
normal worker startup/live identity и baseline до SourceApply, затем health/shutdown.
[Early startup guard](../../plans/worker-self-update/runtime-startup.md) подключён
в normal Main до journal; readonly verify-runtime и actual-main negative tests
добавлены. Positive actual Windows startup gate впереди. Publication/live identity/
baseline acceptance и весь U1 остаются открытыми.
[Actual startup/pin lifetime gate](../../plans/worker-self-update/windows-runtime-startup-gate-2026-10-18.md)
пройден: 159 tests / 17 groups, full candidate build, readonly Main и отдельный
actual serve/пять pins/owned idle stop. Bootstrap/install не включены. Далее
live identity/control и durable baseline до SourceApply; U1 остаётся открытым.
[Shared runtime identity DTO](../../plans/worker-self-update/runtime-identity-contract.md)
перенесены в protocol с exact-byte tests и generated TS, без wire/schema changes.
Control v2/live identity и durable baseline до source effects остаются следующими.
[Live runtime control v2 / supervisor v6](../../plans/worker-self-update/runtime-live-control.md)
реализованы как trusted readonly API, без public installation. 490 local tests и
Linux/Windows Clippy passed; positive native fixture/combined gate впереди.
Далее durable old-runtime baseline до SourceApply. U1 не завершён.
[Использование и ограничения](../../guides/worker-update-preparation.md).
A4.3 installed gate остаётся открытым. После самообновления вернуться к прежнему
архитектурному плану.

## Архитектурный переход A0–A9 — новая задача 2026-10-13

Этапы 0–7 ниже завершены и сохраняются как история. Пользователь поручил
объединить Actor Model + FSM, consistency/extensibility и consistency techniques,
повторно проверить план, зафиксировать его и начать выполнение.
[План и зависимости](../../plans/architecture-transition/README.md),
[повторное ревью](../../plans/architecture-transition/review.md).

- [x] A0: [frozen legacy contracts/journal tests и ADR инвариантов](../../plans/architecture-transition/baseline.md); 14 новых/171 workspace tests passed, Windows cross-check tests passed. Runtime не меняется.
- [x] A1: [Task FSM через прежний wire API](../../plans/architecture-transition/task-fsm.md); 182 workspace tests и [66 native Windows tests](../../plans/architecture-transition/windows-task-fsm-gate-2026-10-13.md) passed, runtime/wire/schema совместимы.
- [x] A2: [durable transitions](../../plans/architecture-transition/durable-transitions.md); task revisions/CAS A2.1 завершён (197 workspace/[107 native tests](../../plans/architecture-transition/windows-task-cas-gate-2026-10-13.md)); [A2.2 domain CAS/atomic links](../../plans/architecture-transition/domain-transitions.md) завершён (213 workspace/[125 native tests](../../plans/architecture-transition/windows-domain-cas-gate-2026-10-13.md)); [A2.3.1 authority/attempt tokens](../../plans/architecture-transition/ownership-context.md) завершены (229 workspace/[141 native tests](../../plans/architecture-transition/windows-ownership-gate-2026-10-13.md)); [A2.3.2 durable leases](../../plans/architecture-transition/project-resource-leases.md) завершены (245 workspace/[157 native tests](../../plans/architecture-transition/windows-resource-leases-gate-2026-10-13.md)); [A2.4.1 physical process reconciliation](../../plans/architecture-transition/physical-reconciliation.md) завершён ([164 native tests](../../plans/architecture-transition/windows-reconciliation-gate-2026-10-13.md)); [A2.4.2a journal inspection](../../plans/architecture-transition/journal-inspection.md) завершён ([176 native tests](../../plans/architecture-transition/windows-inspection-diagnostic-2026-10-13.md)); controlled archive/new-pair admission завершён ([197 native tests](../../plans/architecture-transition/windows-recovery-pair-gate-2026-10-14.md)).
- [x] A3: [discovery/read model](../../plans/architecture-transition/discovery.md); A3.1 завершён (286 workspace, 24 Rust/TS cases, [203 native tests](../../plans/architecture-transition/windows-discovery-gate-2026-10-14.md)); [A3.2a foundation](../../plans/architecture-transition/readiness-foundation.md) завершён ([39 native tests/desktop check](../../plans/architecture-transition/windows-readiness-gate-2026-10-14.md)); [A3.2b runtime producer](../../plans/architecture-transition/paired-runtime.md) actual paired/restart gate passed; [A3.2c UI projection](../../plans/architecture-transition/readiness-projection.md) [actual installed pair/projection gate](../../plans/architecture-transition/windows-projection-pair-2026-10-15.md) завершён; A3.3 read model — [48 native tests/desktop gate](../../plans/architecture-transition/windows-operation-pages-gate-2026-10-15.md) пройден; [actual installed read-model gate](../../plans/architecture-transition/windows-operation-pages-installed-2026-10-15.md) завершён.
- [x] A3.3: [согласованные страницы операций](../../plans/architecture-transition/operation-pages.md), A3.2 [actual pair/projection gate](../../plans/architecture-transition/windows-projection-pair-2026-10-15.md) завершён; A3.3 native candidate прошёл 48 tests/desktop compile, actual installed новый контракт проверен; A3 завершён.
- [ ] A4: global resources, очередь и fairness для нескольких проектов; первый пакет [A4.1 work slots](../../plans/architecture-transition/work-scheduling.md) прошёл [57 native tests/desktop check](../../plans/architecture-transition/windows-work-scheduling-gate-2026-10-15.md); [actual installed pool/MCP/UI gate](../../plans/architecture-transition/windows-work-scheduling-installed-2026-10-15.md) завершён, A4.1 закрыт. [A4.2 backlog/pause](../../plans/architecture-transition/queue-control.md) завершён: 337 workspace tests, [69 native tests/desktop compile](../../plans/architecture-transition/windows-queue-control-gate-2026-10-16.md) и [actual installed queue/MCP/UI gate](../../plans/architecture-transition/windows-queue-control-installed-2026-10-17.md) прошли. [A4.3 resource sets](../../plans/architecture-transition/resource-sets.md): 347 workspace tests и [80 native tests/desktop compile](../../plans/architecture-transition/windows-resource-scheduling-gate-2026-10-17.md) прошли, новый installed контракт ожидает update.
- [ ] A5: local actor pilot и постепенная миграция owners.
- [ ] A6: Run/Step и contract-tested one-shot executor/report.
- [ ] A7: outbox + inbox для нужного durable receiver (условный этап).
- [ ] A8: два независимых потребителя и automatic paired native gates.
- [ ] A9: расширение FSM/контрактов; дальнейшие изменения по доказанной потребности.

A0, A1, A2.1, A2.2, A2.3.1, A2.3.2 и A2.4.1 завершены;
A2.4.2a завершён: local/browser и
[176 native Windows tests](../../plans/architecture-transition/windows-inspection-diagnostic-2026-10-13.md) passed;
следующий пакет A2.4.2b — controlled restore/new incarnation/admission. До native gates process/runtime
изменения не считаются готовыми. Пользователь выбрал
[новую пару/журнал с архивом](../../plans/architecture-transition/restore-admission-options.md).
[A2.4.2b.1 request fence](../../plans/architecture-transition/fenced-requests.md) завершён:
271 local tests, browser gate и [186 native tests/desktop compile](../../plans/architecture-transition/windows-fenced-request-gate-2026-10-13.md) прошли.
Archive preparation и physical cutover [b.2/b.3](../../plans/architecture-transition/recovery-pair.md)
завершены: 280 local tests, cross-checks/browser и
[197 native tests/desktop compile](../../plans/architecture-transition/windows-recovery-pair-gate-2026-10-14.md) passed.
Полный A2 закрыт после финального ревью; далее A3 discovery/read model.

## Этап 0 — подготовка репозитория

- [x] Отдельный Git repository, Rust workspace и границы будущих модулей.
- [x] DTO для recipe/direct task и события, CLI help/describe.
- [x] UI prototype с fixtures: timeline, параметры, output, успех/ошибка/потеря свежести.
- [x] Принятые локальные решения, HGFS схема, UX, ADR и handoff.
- [x] Lockfiles и воспроизводимые проверки.

Результат этапа 0: сборка Rust/UI и contract tests проходят; на момент его завершения runtime отсутствовал. Текущее состояние следующего этапа описано ниже.

## Этап 1 — одна команда и реальный журнал на Windows

Статус 2026-10-05: этап завершён по [Windows отчёту и пяти подтверждённым native UI шагам](../../done/stage0-7/stage1/windows-gate-2026-10-05.md). Worker объявляет implementedCapabilities `task_submit`, `task_cancel`; на момент коммита этапа 1 controller оставался scaffold. Настройки validation и desktop находятся рядом с exe, отчёты — в shared. Дополнительно исправлено сохранение формы команды при повторном открытии окна; этот UI fix проверен Rust storage tests, browser integration и дополнительно подтверждён пользователем на Windows вместе с dev:ui.

- [x] Runtime config loader: один project, разрешённые recipes/direct, относительный cwd, timeout. Версионирование и actionable validation errors.
- [x] Windows worker выполняет команду в локальном fixture project. Direct executable одновременно читает stdout/stderr; recipe использует тот же service.
- [x] Durable task ID, accepted до ACK, idempotency key/payload check, локальное task/output хранилище. State transitions и recovery записываются явно.
- [x] User-scoped named pipe и Tauri shell; desktop только вызывает worker и читает read model. SID + WinBridge instance ID.
- [x] UI показывает источник, executable, массив аргументов, cwd, timestamps, output и exit code; реальные данные через adapter.
- [x] Управляемое дерево процессов, timeout и cancel. Закрытие UI не останавливает worker.

Критерий: пользователь выполняет fixture команду, видит успех и ошибку, отменяет длительный process tree; дубликат запроса не создаёт второй процесс. Сбой после запуска виден как interrupted/indeterminate без молчаливого повторения. Windows проверка обязательна; Linux cross-compile её не заменяет.

## Этап 2 — Debian управляет Windows по локальной сессии

Статус 2026-10-05: [настоящий Windows runtime gate](../../done/stage0-7/stage2/windows-session-gate-2026-10-05.md) пройден: шесть групп, включая Debian→Windows execution, cancel, dedup и reconnect с тем же PID. Подключение и три новых native UI наблюдения подтверждены пользователем; этап 2 завершён. Адреса VMnet8: VM 192.168.44.203, host 192.168.44.1. [Windows инструкция](../../validation/windows-session-validation.md).

- [x] Plain `ws://` listener на выбранном локальном IP Debian, Windows outbound connection; никаких TLS/certificates/relay.
- [x] Входящие IP не блокируются; источники активности записываются в JSONL с ротацией и видимыми ошибками записи (решение 2026-10-05).
- [x] Handshake, wire version, реализованные capabilities, instance/generation IDs, request/response correlation, bounded message sizes.
- [x] CLI для submit/get/cancel и подписки на события через controller. Controller не выдаёт собственный статус за подтверждение исполнения worker.
- [x] Worker сохраняет задачу перед подтверждением; reconnect восстанавливает её по прежнему ID и события по sequence.
- [x] UI отдельными состояниями показывает controller online/offline, последнее подтверждение задачи, очередь и возможные действия.
- [x] Постоянный Windows runtime из локального settings JSON; повторная подготовка сохраняет configs/форму/state, диагностика различает TCP/WebSocket/Hello.

Критерий: агент Debian запускает задачу в Windows fixture project, получает output; разрыв соединения не останавливает процесс, reconnect возвращает результат, повтор key не дублирует исполнение. Неверная версия и timeout имеют понятную причину в UI.

## Этап 3 — готовый snapshot через VMware Shared Folders

Статус 2026-10-06: [Windows runtime gate пройден](../../done/stage0-7/stage3/windows-snapshot-gate-2026-10-06.md), 19 actual import/build/run/cancel/junction checks. Пользователь подтвердил imports/preview/build/failure/history в native UI. По его замечаниям добавлены shared package select, сохранение delivery form и понятный отказ сборки непроверенного snapshot; 48 Rust tests и реальная UI integration проходят. Этап 3 завершён по решению пользователя: UI исправления приняты, подробная ручная проверка отложена. Это принятие не обозначается как дополнительный выполненный Windows UI test.

- [x] Общие Rust/TypeScript DTO manifest/ready и bounded metadata preflight: Windows пути, case collisions, file/directory conflicts, hashes/size syntax и byte counts.
- [x] Выбор mapping `/mnt/hgfs/shared` ↔ `K:\VMs\shared` и отдельного Windows workspace root.
- [x] Capture точного commit SHA из Git objects; dirty working tree исключён.
- [ ] Immutable dirty snapshot с явной маркировкой — отдельное последующее расширение.
- [x] Namespace, `.part`, manifest, ready marker, RPC import и локальный verified staging.
- [x] Policy/actual-byte/link guards и Windows compile для path/size/hash/traversal/collision/reserved names/incomplete transfers.
- [x] Настоящий Windows runtime gate: import/build/run/cancel/NTFS junction, 19 checks.
- [x] Пользователь принял новые UI исправления; подробные ручные наблюдения отложены по его решению.
- [x] Workspace lease: импорт и сборка одного поколения не пересекаются. Runtime configs и пользовательские данные сохраняются отдельно.
- [x] UI preview состава snapshot, bytes/files, progress и причины отказа, адреса обоих представлений shared folder.

Критерий: build запускается из verified Windows snapshot; потеря mount или обрыв записи не ведёт к сборке неполных исходников. Повтор import не создаёт другую задачу. Не изменяются файлы вне namespace/зарегистрированного workspace.

## Этап 4 — первый полный цикл разработки

Статус 2026-10-06: этап завершён. Автоматический Windows прогон `20261006-163840-a97da6e3` подтвердил 41 native test, native desktop check и полный import/build/artifact/start/IPC/log/dedup/stop на отдельном Netwatch clone. [Доказательства](../../done/stage0-7/stage4/windows-workflow-gate-2026-10-06.md), [изоляция](../../validation/netwatch-validation.md). Editable profiles/drafts, output filters и artifact UI проверены browser integration; подробные ручные Windows UI наблюдения отложены пользователем. Пользователь обновил runtime до 523fc5b; source commit и features подтверждены read-only запросом 2026-10-07.

- [x] Workflow fixture: выбрать SHA → publish/import → build → start → stdout readiness → log tail.
- [x] Принятый профиль и step IDs в journal; ошибка сборки блокирует запуск следующего шага, dedup не создаёт повторный процесс.
- [x] Process registry для приложений, отдельно от одноразовых build tasks; явный stop и indeterminate recovery.
- [x] Log read/tail: byte offset, UTF-8, truncation/rotation/prefix rewrite, page/UI квота. Task output сохраняется в journal; файл лога читается у приложения.
- [x] UI workflow steps/timeline, ссылки на build/start tasks, app status и связанный лог; принятие request не считается завершением.
- [x] Автоматические Windows regression через старый fixed worker, isolated source/build/state и checksum-verified shared report.
- [x] Netwatch profile с отдельными config/logs/IPC и фактическим health/PID probe; production экземпляр не использовался.
- [x] Отдельные editable именованные profiles/drafts, фильтрация output и artifact catalog; Rust storage и browser integration прошли.

Критерий: на примере Netwatch агент получает стабильный snapshot, собирает на Windows, запускает его, читает лог и видит все шаги в UI. Падение приложения и провал readiness показываются отдельно от успешной сборки.

## Этап 5 — внимание пользователя и нормальная ежедневная работа

Дополнение 2026-10-10: исправлены ложная dirty configuration после undo проекта,
неограниченное ожидание закрытия и no-op popup hide. [Диагностический desktop log](../../guides/desktop-diagnostics.md)
и [42 Windows tests + два native UI запуска](../../done/stage0-7/stage5/windows-desktop-diagnostics-gate-2026-10-10.md)
проверены автоматически; это исправления завершённого этапа, отдельный manual gate не требуется.

План и порядок реализации согласованы 2026-10-07: [объяснение этапа 5](../../done/stage0-7/stage5/stage5-plan.md).
Первый сценарий — читаемый PowerShell и долговечный список внимания с acknowledgement.

Первый сценарий реализован: [журнал внимания и границы](../../guides/attention.md). Task outcomes,
dedup и acknowledgements сохраняются у worker; UI раскрывает EncodedCommand и
предлагает task links/explicit acknowledgement. [Tray/popup/sound/preferences](../../guides/companion.md)
реализованы и [прошли автоматический Windows gate](../../done/stage0-7/stage5/windows-companion-gate-2026-10-07.md):
21 core + 9 attention tests, два native UI запуска, 16 verified artifacts.
[Первый прерванный прогон](../../done/stage0-7/stage5/windows-companion-attempt-2026-10-07.md) остаётся историей;
исправлены обозначение тестового окна, защита close и публикация отчёта.
Workflow/app attention реализованы по [плану](../../done/stage0-7/stage5/workflow-attention-plan.md) и
[прошли автоматический Windows gate](../../done/stage0-7/stage5/windows-workflow-attention-gate-2026-10-08.md):
19 backend tests, actual popup → точный workflow → явный UI ACK, 12 verified artifacts. История/диагностика реализованы, [автоматический Windows gate](../../done/stage0-7/stage5/windows-history-gate-2026-10-08.md) пройден. [MCP adapter](../../guides/mcp.md) также прошёл actual Windows gate; projects/connection settings и согласованная output retention также прошли [native gate](../../done/stage0-7/stage5/windows-settings-retention-gate-2026-10-09.md).
[Автоматические Windows проверки](../../done/stage0-7/stage5/windows-attention-gate-2026-10-07.md): 7 native tests
прошли через установленный worker без повторения завершённого workflow gate.

[Ревью](../../done/stage0-7/stage5/review-attention-2026-10-07.md) исправило fresh running после failed result commit.
Сценарий [tray/popup/sound/preferences](../../done/stage0-7/stage5/tray-plan.md) завершён; план был зафиксирован
коммитом `bbba964` до реализации. План workflow/app attention зафиксирован `aeae684`
до реализации; сценарий завершён. [История/диагностика](../../guides/history-diagnostics.md) добавляет keyset pages, старые IDs, keyboard actions, redacted editable task report и storage usage; [Windows gate](../../done/stage0-7/stage5/windows-history-gate-2026-10-08.md) пройден: 13 tests, actual UI и 17 artifacts. [MCP](../../done/stage0-7/stage5/mcp-plan.md) и settings/output retention также завершены.

- [x] Attention event → Tauri popup/tray badge/встроенный звук. Dedup, rate limit, quiet hours, severity.
- [x] Открытие нужной task page из уведомления, acknowledged state; pending attention при закрытом companion.
- [x] Workflow/application attention: typed targets, единый сигнал родительского workflow, атомарная запись и native target navigation gate.
- [x] История task/import/workflow/application, поиск/фильтры/keyset pages, точные старые IDs, быстрые действия и keyboard shortcuts.
- [x] Projects/connection settings, навигация разделов/controls с клавиатуры и защита незаписанных правок.
- [x] Editable task diagnostic с redaction, default omission, create-only save и проверкой readback/SHA-256.
- [x] Output paging/quota, recovery без UI и read-only размеры журнала.
- [x] Согласованная output retention policy и настройки: preview/atomic cleanup, protected targets, durable results и opt-in automatic cleanup. Metadata/history/dedup не удаляются.
- [x] [MCP stdio adapter](../../guides/mcp.md): 30 typed tools над теми же RPC/handler; contract, actual Unix lost ACK и [Windows gate](../../done/stage0-7/stage5/windows-mcp-gate-2026-10-08.md) прошли.

Критерий: пользователь понимает, что сделал агент, получает уместный сигнал, открывает причину и может продолжить работу. Рутинные разрешённые действия не требуют повторяющихся confirmations.

## Этап 6 — скорость и объёмы после измерений

Статус 2026-10-10: этап 6 завершён [automatic chunk/resume gate](../../done/stage0-7/stage6/windows-resume-gate-2026-10-10.md). Первый сценарий: [воспроизводимый baseline](../../done/stage0-7/stage6/stage6-plan.md) существующей доставки,
Windows import/build, HGFS tree/archive и объёмов output/journal. План зафиксирован
после ревью этапа 5; выбранные расширения теперь измерены и проверены.

- [x] [Baseline HGFS tree/archive и time-to-build](../../done/stage0-7/stage6/performance-baseline-2026-10-09.md) с fixture параметрами: 3 повтора, 59 actual Windows операций, output/control/cancel/storage evidence.
- [x] [Первая измеренная оптимизация capture](../../done/stage0-7/stage6/performance-capture-gate-2026-10-09.md): bounded Git batch, 13.58× в 9 matched pairs, identical hashes и 21 Windows operation без изменения wire/ready.
- [x] [Incremental full/delta](../../done/stage0-7/stage6/windows-delta-gate-2026-10-09.md): три fresh Debian → Windows one-file commit; ZIP 2 367 994→193 bytes, publication/import timings и actual build/output/control/cancel/attention.
- [x] [Delta от verified snapshot](../../guides/snapshot-delta.md): schema 2/pinned base/local source cache, full target verification, CLI/MCP/UI; 40 native tests и cross-host gate прошли. Старые поколения сохраняются; удаление отражается новым составом.
- [x] [Пакетное чтение output и виртуализация строк](../../done/stage0-7/stage6/windows-output-gate-2026-10-10.md): bounded pages/cursors/tails, не более 28 DOM rows; 11 Windows tests, три native IPC пары, hashes/dedup/restart/control и browser integration.
- [x] [Chunk/resume больших объектов](../../done/stage0-7/stage6/windows-resume-gate-2026-10-10.md): manifest-pinned 1 MiB blocks, explicit import после cancel/crash, exact Debian pins и offline build; 39 native tests, shared ZIP bytes на 75% меньше.
- [x] Оценена необходимость SocketDelivery/дальнейшей list virtualization: текущие gates не выявили необходимости. Shared resume и bounded output/history достаточно для измеренных сценариев; другой adapter и дополнительная виртуализация выбираются при новых данных.

Критерий: измеряемое улучшение выбранного сценария, отсутствие регрессии cancel/attention latency, корректное восстановление после прерывания. Не менять транспорт ради обещания абстрактной скорости.

## Этап 7 — каркас для следующих проектов

Первый вертикальный сценарий реализован: [общие recipe profiles](../../guides/project-profiles.md),
статический CommandHandler/runner, metadata и общий JournalTimeline. Task origin и
workflow recipe definitions сохраняются до ACK; queued workflow с изменённым
рецептом не начинает новые import/build/start. [Automatic Windows gate](../../done/stage0-7/stage7/windows-profiles-gate-2026-10-10.md)
passed: 68 native tests, five verified artifacts; 152 workspace tests и full
browser integration проходят. [Второй прикладной сценарий](../../done/stage0-7/stage7/windows-projects-gate-2026-10-10.md)
прошёл: isolated Netwatch и WinBridge используют общий профиль, 59 native Rust
tests и оба application cycles, 15 verified artifacts. 153 workspace tests;
**этап 7 завершён 2026-10-10**.

- [x] Статические handler interfaces runner/workspace-sync закреплены [контрактами](../../guides/project-integration.md) и проверены на двух реальных проектах; ACK/journal/processes остаются у worker.
- [x] Project profiles и reusable recipes; общий UI renderer событий и capability metadata.
- [x] Второе приложение: WinBridge worker рядом с isolated Netwatch, без изменений transport/RPC и копирования task service; actual IPC/log/artifacts/managed stop/restart подтверждены.
- [x] Необходимость SDK/package versioning оценена: оба consumer используют статический workspace contract, отдельный SDK не нужен. Динамические plugins и другие ОС — отдельные запросы.

Критерий: следующий проект подключается конфигурацией/модулем, сохраняет journal/cancel/recovery и получает понятный UI.

Этап 5 завершён 2026-10-09: [Windows settings/retention gate](../../done/stage0-7/stage5/windows-settings-retention-gate-2026-10-09.md)
подтвердил 36 backend tests, два native UI запуска и 19 artifacts.
Пользователь выбрал manual restart для config и включаемую automatic output cleanup;
история/ключи/attention/snapshots/reports остаются. Все сценарии этапа 5 прошли
автоматические Windows gates; новый ручной gate не назначается.

## После основного roadmap

Этапы 0–7 завершены. Новый цикл A0–A9 описан в начале этого документа.
Следующий проект подключается по [готовой инструкции](../../guides/project-integration.md)
через registry/recipe profile и прежний workflow/journal/cancel/recovery. Native
evidence и актуальный source archive находятся в handoff. Новые возможности
выбираются по следующей пользовательской задаче: dirty snapshots, source-cache
cleanup или другой delivery adapter остаются отдельными расширениями с собственными
критериями. SDK/plugins без потребителя не вводить. Старые snapshots/reports/history
не очищать; после reboot заново проверять связь и build identity.

### U1: compiler mailbox и coordinated abort — 2026-10-18

[Реализация и границы](../../plans/worker-self-update/compiler-actor-abort.md): внутренние
v3 build / v4 abort, config 3, updater journal 5. Compiler Intent до ACK, один
execution permit; source/Job/output proof до worker Release. Runtime apply,
public update и bootstrap не включены. Native gate этого блока ещё не выполнен.


## U1: compiler output и исправление PowerShell paths — 2026-10-18

[Bounded output](../../plans/worker-self-update/compiler-output.md): typed readonly byte
pages, File ID cursor, live/terminal distinction и retained SHA proof. 18 compiler
regressions, explicit PowerShell actor и 8 worker-control tests passed locally.
Linux/Windows Clippy и contracts/typecheck passed для output; финальная проверка
path fix и native повтор ещё впереди.

Первый native run clean d2c7fdd `20261018-093814-ca0a18e6` прошёл 124 tests,
но compiler actor завершился exit 1; gate НЕ пройден, candidate build не выполнен.
Отдельная Windows диагностика `f5420c13-3c16-4836-bd70-7a5f662d3dda` подтвердила:
PowerShell принимает K:\… и отклоняет эквивалентный \\?\K:\… с
AuthorizationManager check failed. Fixed resolver теперь передаёт tool paths без
verbatim prefix, сохраняя canonical cwd/source identity и запрет UNC/devices.
Failure fixture сохраняет bounded stdout/stderr и делает coordinated abort.
Незавершённый validation Task `37321e75-f4fa-49bf-ad2b-ed4265dbc2f9` отменён явно;
worker подтвердил cancelled, idle 0, complete coverage и прежний generation.
Installed source 1f3aa9f / runtime/config/journal не менялись; bootstrap не нужен.
Автоматический повтор разрешён пользователем. A4 остаётся на паузе.

## U1: artifact identity/probe и абсолютные tool paths — 2026-10-18

[Контракт](../../plans/worker-self-update/artifact-identity.md). Четыре exe получают
--artifact-info; static marker проверяется до запуска legacy desktop. Bounded
Job/stdout/stderr query не читает config, не пишет state, не разрешает installation.
Build-only script проверяет четыре role/source identities внутри compiler tree
и сверяет SHA с payload. Durable artifact-set receipt/health/shutdown ещё впереди.
11 preflight tests и worker/fixture metadata checks passed; Linux/Windows Clippy
all-targets passed. Native проверка desktop/query и полный повтор ещё впереди.

Второй native run 6ae7382 `20261018-095232-7c0952a3` завершился failed/1
штатно с report.ready.json: 20 passed tests, один новый unit test выявил допустимый
для общего prefix helper drive-relative `K:relative`. Tool resolver теперь
отдельно требует is_absolute; schema-3 PowerShell executable тоже.
Windows free before/after 25,076,011,008 / 25,038,508,032 bytes; installed worker
idle 0, прежний generation, recovery/maintenance errors нет. Первый run и
PowerShell AuthorizationManager diagnosis сохранены ниже. Gate ещё НЕ пройден.

U1 native 06211fe: 133 tests / 15 groups и полный Rust/desktop compile passed;
финальная identity-проверка отказалась от Cargo hard link. Create-only payload
copy перенесён перед probes; hard-link isolation portable test passed. File ID
review и UTF-8 wrappers также добавлены. Полный gate и U1 ещё открыты.

## U1: health journal и supervisor v10 — 2026-10-20

[Health-driver](../../plans/worker-self-update/candidate-health.md): schema 10, fresh
one-use intent, managed config/rehearsal helpers, immutable PID/cleanup, atomic
CandidateAccepted и abort после quiescence. Внутренняя реализация проверяется;
сквозной native health gate и public update/exact shutdown/install ещё впереди.
U1 не помечается завершённым.

Сквозной actor run20261020-103249-4030e35e выявил несовместимость rehearsal
с собственным строгим health-контрактом: обычный readiness banner попадал в
stderr. Обе проверки завершались exit0, но approval был правильно отклонён.
Исправляется вывод пробного worker, добавлена проверка actual exe; повтор gate
впереди. [Drain/quiesce](../../plans/worker-self-update/drain-quiesce.md) — следующий
запланированный блок после health gate, ещё не реализация.

Подготовительный контракт следующего блока: supervisor v11 / worker control v4
читает immutable command receipt без повторной мутации. Local547 tests/doctests,
Linux/Windows Clippy и UI checks passed; native v11/v4 ещё требуется. Это не
durable drain driver и не разрешение остановить установленный worker.

Run20261020-161358-d2e84c59 прошёл три отмены, но выявил неверный pre-transition
guard внутри уже post-transition atomic acceptance hook. Исправлен точный новый
parent proof; SQLite regression проверяет rollback чужих bindings. Ревью также
исправило compiler-slot deadlock при Draining/capacity1. Local549 tests/doctests
и Linux/Windows Clippy passed; объединённый native повтор всех новых проверок
и четырёх health actor cases ещё требуется. U1 остаётся открытым.

Supervisor v12 / worker control v5 подготавливает logical drain observation с
queue pause/revision и coherent DB snapshot. Local551 tests/doctests, Clippy и UI
checks passed; native v12/v5 ещё требуется. Нулевые счётчики не подтверждают
physical quiescence. Durable drain driver и exact shutdown остаются впереди.


2026-10-27: в feature готовится worker0.2.0 с topology1–4 и schema19.
[Native multi-controller gate](../../plans/multi-controller-native-2026-10-27.md) подготовлен;
Windows proof/release пока не объявлять. Main25 profiles используют отдельные pins,
installed0.1.1 остаётся прежним. Новая версия не включает public updater install.


2026-10-27: [Windows multi-controller gate](../../plans/multi-controller-native-2026-10-27.md)
пройден на0.2.0/source48c834c:4 independent controllers,5 tasks, native cold17→19,
independent16 negative audits/15 files twice. User разрешил новые TCP ports;
installed0.1.1 не заменялся. Source19 Main25 и выпуск ZIP ещё впереди.
