# Ревью U3 и продолжение .205

2026-11-12. Main получен через fast-forward до a304b7b; текущий handoff
обновлён в main0f39fdd. Экспериментальные U3 commits72ad147…ccf1141 рассматриваются
в review/updater-desktop-205-20261112, `/home/user1/winbridge-u3-review-205`.
Ветка включает текущий main, в том числе исправление SQLite FK fixtures и
проверки retained worker в явном full mode. Код U3 пока не слит в main.

## Результат ревью

1. **P2: сохранённый успех переживает пустой восстановленный журнал.**
   `publish_desktop_status` возвращал None, оставляя старый desktop-status.json.
   Desktop продолжал читать и показывать прежний WorkerConfirmed. Регрессия
   воспроизведена тестом: до исправления ожидаемый None оставался Some старого
   результата. Теперь отсутствие записей очищает только generated проекцию под
   publisher lock. Удерживаются directory pins; отказ при hardlink/директории
   сохраняет посторонний объект, busy lock не допускает очистку. Ошибка удаления
   возвращается вызывающему коду. Счётчики, journal и update authority неизменны.
2. **P2: подтверждённая отмена показывалась как ошибка.**
   FailedBeforeCutover включает нормальный Completed abort. Панель и tray больше
   не называют каждую такую запись ошибкой: «остановлено до переключения runtime»/
   «не выполнено». ManualIntervention отдельно требует восстановления.
   Формат данных и значения enum не меняются; native DOM validation обновлена.
3. Проверка future/foreign schema выполняется внутри installation_info.
   Исходная гипотеза о её отсутствии не подтвердилась; новый regression test
   проверяет отказ без создания publication lock/file. Код guard не ослаблен.
4. Full Windows profile раньше не исполнял integration journal tests. Добавлен
   явный updater-publication-journal (`--test journal`) только в full. Проверка
   профиля запрещает подмену на ignored/no-run; updater-dev остаётся прежним.
5. All-target Clippy выявил err().expect() в тесте исходного retirement. Он
   заменён эквивалентным expect_err без изменения поведения/ownership checks.

Проверены порядок original connection snapshot → publication → SQLite close →
release authority, сохранение того же retirement при file/lock error, отсутствие
дополнительного owner claim/worker command и статeless file-only чтение desktop.
Проекция остаётся историческим представлением, не доказательством текущего
соединения worker или новым execution permit. Public install выключен.

## Проверки

Full local: **1332 passed / 18 ignored / 140 groups**, actual compiled schema26,
Rust/TypeScript contracts, typecheck и UI build. Все три новых journal regressions
исполнены. Отчёт `.winbridge/updater-dev/local-20261112-052109-d21e162c/report.json`.
Debian available bytes11,893,026,816→10,663,645,184; after Clippy10,669,645,824.
Workspace/all-target Linux bundled/validation и MSVC external-SQLite/validation
Clippy-D warnings, fmt прошли. 50 Python reader/profile/cache checks прошли;
scaffold пройден. Node dependencies использовались из идентичного package-lock
основного worktree; временная ссылка удалена после UI build.

Эти проверки не заменяют native Windows выполнение, actual publication/closing,
UI lifecycle или полный U2–U4. Чистый candidate ещё должен пройти полный Windows
профиль с новыми journal regressions и отдельный Main33 worker19/updater26.

## Восстановленное внешнее состояние

Controller.205 PID3896 слушает192.168.44.205:1143 из сохранённого immutable image,
SHA2562e45d77175b12d04ed192bb6ba73cd876a476aa0c5903094fa62a5c1325543b4.
Config не изменялась. Worker PID3600/source48c834c/generation24c3972c-a544-488d-
96a0-f5c52e94f1d0 connected/idle0/errors=null.

Прежний Main33 task96b97604/run20261111-055951-6705aab3 **interrupted** при
остановке worker. Last output: второе replacement MovingFiles4/5; полноценного
final proof/report.ready нет. Нельзя считать automatic publication проверенной,
повторять тот же Start или восстанавливать live custody по оставшейся SQLite.
Readonly inspection29436c80 succeeded0: только обычный worker,46GB свободно,
старый slot lease доступен, но runtime-test-204 содержит partial runtime,
update/update-state/config/activation marker. Он не очищен/не перемещён и не
переиспользуется. Полная verified retirement/archive прежнего run не подтверждена.

Следующий Main33 — отдельный сценарий с новым source/state/instance/report и
отдельным постоянным network EXE slot. Перед ним проверить отсутствие нового
владельца и фактическую связь; разрешение EXE/порта не предполагается по старому
пути. Не менять firewall автоматически. Рабочий worker остаётся прежним.

Далее: actual original-owner publication, запуск нового desktop в фоне,
уведомление открытого desktop и подтверждённое сохранение/выход до замены EXE.
Genuine SDK25/pre-SQL experiments остаются отдельными; их foundation не переносится
в main26. Общая цель updater/U2–U4 не завершена.


## Зафиксированный кандидат и Windows context

Code7ffa1bfbdeaf8198ed981ad613ae62798f8cc9cd, clean archive с built UI:
`WinBridge/sources/updater-u3-review-205-2026-11-12/winbridge-20261112T103621Z-7ffa1bf-a0f06d34.zip`,
SHA256f33d3c59d5921e98f781effbe6e8850ca83f74ecfade2b1d7541fccdd19b2da9.
Full Windows task9e48b15c-88e3-4e9b-bc8d-bb25a93a84c8,
run20261112-103653-0b382405; original context
`.winbridge/updater-dev/20261112-103653-0b382405/accepted-run-info.json`.
Observer24246. Наблюдать SAME task; не пересоздавать после timeout observer.
Этот прогон не открывает UI/network listeners и не использует runtime-test-204.
Новый updater-publication-journal должен исполнить все20 integration cases,
включая stale projection, foreign/future schema и unsafe destination guards.
Полный успех проверяется по pinned bytes отчёта и точным selectors, не по build.

Frozen A11fb2cd/Bd01b6d6 и retained worker17 reference доступны в shared;
SHA worker17 подтверждён536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.
C для следующего независимого Main33 — этот кандидат7ffa1bf. Новый сетевой слот
нужно отдельно проверить перед запуском; старый204 partial state сохраняется.
Native UI/cache reuse и Main33 не запускать параллельно с активным Windows Cargo.


## 7ffa1bf: полный Windows gate закрыт

Task9e48b15c-88e3-4e9b-bc8d-bb25a93a84c8/run20261112-103653-0b382405
terminal succeeded0:586 updater/35 ignored,20 journal/CLI,34 control/7 ignored,
8 own-worker abort,3 opening cleanup,4 startup,6 bootstrap CLI,3 fixture CLI.
Desktop/four executable identities проверены.27 report files сверены дважды,
точные selectors из pinned archive подтверждены; все три новых regressions ok.
Report SHA256e16c314ae22f823d25a4911225aae7324bbd8e028fb4c93d1c83c08f35987134;
Windows available45,717,528,576→42,668,920,832 bytes. Observer24246 closed0;
не повторять. Это component gate, не полный Main33/automatic-publication proof.

Path probea007cc1d подтвердил одинаковые current_exe parents для normal/verbatim
Windows paths. Desktop уже canonicalize-ит directory, исправление не нужно.
Пробаbd5bec47 не дала валидных observations из-за stdout/GUI ожидания; её пустой
ответ не используется как доказательство. В новом runtime-test-205 файлов нет;
старые runtime-test/runtime-test-204 не изменялись.

Native UI source7ffa1bf теперь taskf4bc4874-3614-44f1-9979-77ab42f9c13b,
run20261112-060016-fad41693; observer56431, log
`.winbridge/review-205-20261112/native-ui-fixed.log`. Наблюдать SAME task.
Первый host invocation отказал до Windows submit: .205 не имела локальной metadata
старого cache run. Она восстановлена только для cache provenance по immutable
submission успешного taskb0c8915b из readonly worker history; source archive SHA
сверен с командой и checksummed report. Не восстанавливается runtime custody,
исходное исполнение не повторено. Cache chain верифицирован до исходногоd01b6d6;
новые source/state/tests/report независимы. Пользователю объявлены test windows,
не трогать их до terminal cleanup. Обычный worker/controller оставить работать.

Для следующего независимого Main33 подготовлен (НЕ отправлен) точный argv:
`.winbridge/review-205-20261112/main33-next-command.json`. A11fb2cd/Bd01b6d6/
C7ffa1bf, explicit full worker19/updater26, immutable controller, cache-v1 и
отдельный fixed network slot runtime-test-205. Worker17 referenceSHA536d8637…
проверен. Не запускать до terminal UI/cleanup и fresh preflight. Actual connection
нового EXE/порта обязателен; firewall не менять автоматически. Old204 сохраняется.

## Native UI закрыт; новый fixed-slot contract для .205

UI taskf4bc4874/run20261112-060016-fad41693 terminal succeeded0. Initial/restart,
background/duplicate, offline DOM, invalid-file clearing/recovery и cleanup прошли.
24 файла сверены дважды. Report SHA256afaa6a5fb1e03a9ddf8fd828b2fd0fe8ca035bc1c5666c02ba505b83123b8519.
Reader дополнительно отвергает False/0.0 вместо integer Cargo exit0 (a434c41,
6 synthetic reader tests; два mutations отклонены на настоящем saved report).
Это усиление reader, Windows side effects не повторялись. Observer56431 closed0.
Тестовые окна/процессы завершены; обычный worker и controller остаются.

Первая Main33 invocation не отправила Windows задачу: host guard разрешал только
старый runtime-test-204. Он не обойдён. Добавлен отдельный **явный**
`--network-slot debian-205` только для Main33 worker19-updater26, literal host
192.168.44.205 и nodeId debian-205. Путь фиксирован заранее:
`K:\_proj-26\winbridge\runtime-test-205\winbridge-worker.exe`.
Legacy default/путь204 и старые metadata не изменяются. Ни arbitrary path,
ни другой host/node/profile/Main32 не могут воспользоваться новым slot.
Declaration записывается ДО submit; verifier сверяет её с исходным Info,
фактической runtime reservation и exact saved command. Проверяется integer
schema1 и отсутствие утверждения о firewall access; новый reader hash сохраняется.
3 slot contract tests,14 runner/profile tests,4 pipeline и12 Main33 reader tests
прошли. Firewall/системные настройки не меняются, actual connection обязательна.

Новый argv хранится отдельно, без изменения прежнего rejected intent:
`.winbridge/review-205-20261112/main33-slot205-command.json`. Старый204 сохраняется;
новый205 был inspected absent. Это отдельный fixture contract/новый runtime,
а не подмена пути старого activation run или восстановление его live authority.

## Main33 .205: принят новый независимый full run

Task `0f63baba-6260-4977-b910-59eb3c40b641`, run `20261112-111915-a970e29c`,
observer session99493, auxiliary controller PID24596/.205:1144. Original run-info:
`.winbridge/update-preparation/main33-204-20261112-111915-a970e29c/run-info.json`.
В имени namespace сохранён legacy suffix204; actual explicit networkSlot=debian-205,
runtime `K:\_proj-26\winbridge\runtime-test-205`, paths/command/profile сверяются.
Это НОВЫЙ accepted run, не повторять argv. При timeout наблюдать этот же task;
не завершать auxiliary controller до terminal outcome. A11fb2cd/Bd01b6d6/C7ffa1bf
и worker17 SHA536d8637… зафиксированы до submit. Local free10,654,363,648 bytes;
Windows preflight перед сборкой требует6GiB, итоговое измерение ещё ожидается.
Завершение/publication/actual connection пока не подтверждены. Старый204 сохранён.
Обычный worker3600 и controller3896 остаются; public install не выполняется.

## Readonly observation без повторной отправки

Добавлен `scripts/observe-updater-run-native.py` для original accepted Main25–33.
Проверяет request SHA/context и exact task ID/submission; numeric types различаются.
Only info/get_task/read_output; новые отчёты, исходные run файлы не меняются.
Follow ограничен observation budget даже при непрерывном output. Прерывание,
terminal history или смена generation не дают custody и не вызывают cancel,
перезапуск controller, новое исполнение, slot reuse либо success общего сценария.
5 targeted tests прошли. Реально проверены текущий task0f63baba (running,
original generation/context совпали) и старый taske229141c/run20261104-130643-579caad1
(failed1, original generation f0a8d843…, current24c3972c…, mismatch явно отражён).
Это только чтение сохранённой истории. Отсутствующий local run-info чужой .203
не реконструируется и не выдаётся за полученный original context.
Отчёты `.winbridge/review-205-20261112/readonly-observe-main33-{current,historical}`.
Windows side effects не повторялись. Текущий Main33 продолжает исходный observer99493.

Next desktop launch/save/exit plan перемещён из текущего review tree в отдельную
`feat/updater-desktop-gate-205` (файл там сохраняется с prototype progress).
Ни идеи этого этапа, ни platform prototype не входят в reviewed U3 result.
Текущий prototype sourcece295a6:6 Linux tests, включая original process exit/Job,
Linux/MSVC Clippy и fmt passed. Retained probe context не удаляется; clean next
full Windows archive SHA5e7a67c0…/manifestdd63f297… (см. prototype plan) НЕ отправлен.
Main33 сначала должен закончить свою исходную попытку. First generation уже
прошла Active/retirement/keeper и начала second generation; это ещё не весь proof.

## Main33 закрыт: исходная Windows попытка + corrected readonly audit

Task0f63baba/run20261112-111915-a970e29c Windows succeeded0. Host observer99493
вышел1: нижний finalization reader ещё содержал literal .204. Не менялся runtime,
не повторялись Windows/команды/activation. Fixd07f661 передаёт исходную verified
network declaration из admission через оба keeper/finalization graph. Legacy
без declaration по-прежнему требует .204; explicit .205 только Main33/schema26/
node+host205/exact constant path.4 slot/4 finalization/2 keeper/12 Main33 tests
прошли; положительный full graph .205 и его wrong-image отказ проверены.

Readonly `independent-audit-slot205-v2.stdout` passed, observerCommitd07f661 clean:
144 files twice;102 Main33/15 original-session/10 marker/7 desktop negative audits.
C original update7cfd72e2-039d-438b-862d-d1479f1ed4fd, finalization revision2,
source7ffa1bf; copied status SHAaa5a87270a5bec460d031a5591a3b3402248a00a3b0a356b4896052b6813c835.
Сверены exact archived bytes/root/finalization. Four actual Jobs retired, 10-entry
runtime archive retained. Both generations actual connection/Active/retirement
проверены, ordinary workersource48/generation24c… unchanged/idle0/errors=null.
Auxiliary24596 stopped0. Original failed audit files сохраняются. Дополнительный
closure-slot205.json объясняет host exit1/Windows success без подмены старого run.

Report SHA f0738e88799044661337fc9921eaedd31a4f3ddda7999ac812713769f9cf7605,
proof SHA4be801d0003cda67b8fb443ac2bb27fdec1a2d7217bb022952982079384164e5.
Windows available39,808,675,840→31,880,974,336 bytes. Raw report/ready в исходном
shared run;144 files/3061 controller observations/14 activity records проверены.
Рабочий worker/controller3896 оставить работать. Test windows не остаются.
Публичная установка и оставшийся U3/U4 этим не завершены. Old204 не изменялся.

После fresh idle preflight отправлен separate full Windows component gate для
experimental lease sourcece295a6/archiveSHA5e7a67c0…, в его feature worktree.
Он не меняет runtime205 и не открывает UI/network. Его успех ещё ожидается.
