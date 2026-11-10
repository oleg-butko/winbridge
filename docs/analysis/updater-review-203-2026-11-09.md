# Ревью updater после передачи .204/.205, 2026-11-09

## Исходное состояние

На .203 fast-forward получен main `887f25fcec77a8cde5fb795f01fea254d78b982d`.
Предыдущий локальный main303cb8b отстал на478 изменённых файлов. Прочитан
`K:\VMs\shared\WinBridge\history\.204\console-log-2026-11-09(1)`.
Главный текущий документ — [original-session fixture](../plans/worker-self-update/original-session-fixture-2026-11-09.md).
Это ревью наиболее рискованных недавних путей, а не построчный аудит всех52 тысяч
добавленных строк: V1/V2 authorization, internal argv/strict input, original session,
opening confirmation, direct closing ACK и exclusive SQL retirement.

Controller запущен из сохранённого runtime0.2.0 на192.168.44.203:1143; существующий
config не менялся. Windows worker source48c834c/build1793126009319459400,
generation47d2d8e3-11f2-44f5-99e6-90a6b6e44123 подключён, idle0, maintenance/recovery
errors=null. Readonly Windows taskf09ca503-e96d-4c07-a093-a46c30a8523a подтвердил:
`runtime-test-204` содержит только mutex/base marker, тестовых worker/child/Cargo
нет, рабочий workerPID15084; свободно43172646912bytes. Новые network grants не
проверялись и не предполагаются. Установленный runtime не обновлялся.

Локальные скрипты очистки из предыдущей задачи сохранены отдельным коммитом
9f6d0a7. Кэши уже очищены пользователем разрешённой предыдущей операцией;
новая задача не удаляла Windows-каталоги или прежние отчёты.

## Исправленный дефект

`WorkerUpdateBridge::accept_original_worker_authorization` в V1 принимал socket,
затем ждал request через обычный IPC timeout и лишь после этого проверял actual
created-child peer. V2 уже проверял peer до чтения и использовал remaining_startup.
Чужой/молчащий локальный peer мог занять драйвер до полного IPC timeout сверх
оставшегося startup budget. Поздняя валидация не выдавала grant, но операция могла
задержать исходную попытку и её обработку abort.

V1 теперь проверяет исходный physical peer до ожидания frame и ограничивает чтение
оставшимся ORIGINAL startup deadline. Нового окна, повторного Start или ослабления
grant correlation нет. Это изменение стандартного V1 пути, а не fixture stub.

## Проверки

- Основной `python3 scripts/check-updater.py`: actual compiled schema26,636 passed /
  8 ignored в7 test groups; build и все8 command stages exit0.
- Worker Windows-target Clippy, `--lib --features update-validation -D warnings`:
  passed61s. Это компиляция нативного пути, не исполнение authorization на Windows.
- Existing CLI fixture discovery остаётся явным stub; обычный updater не объявляет
  future/V2 готовым. SQL retirement сохраняет SAME writer/lease при failure,
  direct ACK предшествует close, JSON/история не создают physical custody.
- Локальная metadata: `.winbridge/review-2026-11-09/main-dev-203/`,
  `main-msvc-clippy-203.log`, `installed-info-initial.json`. Не коммитить runtime data.

## Продолжение в отдельной SDK25 ветке

Создана `feat/original-session-native-203` от origin/feat/sdk25-parent-prefix-204
9925667; worktree `/home/user1/winbridge-sdk25-203`. Это продолжение .204, включая
работу .205. Не сливать SQL25 foundation этой ветки в main26.

Начат validation-only resident hook: typed states и сохранённые boxed V1/V2 owner,
ранний V1 frame parking, own-worker confirmation/closing, перенос SAME original
session в V2, отдельный parent barrier перед V2 abort, actual typed25→26/5→7 receipt
и normal child exit. Ошибки preparation/capture сохраняют исходный объект;
неизвестный Start/abort/confirmation не превращается в повторную команду.
Три portable input/policy regressions passed; первая MSVC-компиляция driver passed.
**Hook ещё не исполнен в настоящей session.** Native selector/parent harness/
archive policy/independent reader остаются следующей работой. Source readiness
не заменяет Windows proof; U2–U4/public installation по-прежнему не готовы.

## Frozen f81 проверен на Windows

Source f81b0453acff28246d0b83bacf59644fc73ddbdc, clean/no-built-UI archive
`winbridge-20261109T180732Z-f81b045-6342bb08.zip`, SHA
`7dec710299f70ec5cf9725036ec4dae76c13f1ad61a222e9bd34c6930f02966f`,
manifest `a70e98d7e801bc7fe07e2f0dd121fbae069909b3485960897abe347a3f57a1fd`.
Task be852709-757c-4968-8245-13e2ceeb93b1, run20261109-180735-74515757 terminal0.
Windows updater-dev:641 passed/42 ignored,7 test groups,8 command stages exit0.
Build32.711s, updater454.769s, worker-control218.915s; остальные stages1.9–24.2s.
Report/16 referenced files checked twice byte-for-byte. Report SHA
`275b852dcf85c1ed90c7d857790df4146bc0405c1201988b3741a74314a50491`.
Shared report `/mnt/hgfs/shared/WinBridge/updater-dev/20261109-180735-74515757/result`.
Windows free43233722368→42906017792bytes; ordinary worker/gen47 unchanged/idle0.
No desktop/network fixture or runtime replacement. This confirms the selected
regressions/build, not the new original-session native chain or public update.

## Новый original-session native сценарий (.203)

Полная связка подготовлена и опубликована отдельно в
`feat/original-session-native-203`, worktree `/home/user1/winbridge-sdk25-203`.
Exact selector: `actual_original_session_aborts_before_sql_then_closes_migrated_reentry`.
Новый runner `scripts/run-update-original-session-native.py --mode full` требует
SDK25 A/B с UI и отдельный pinned helper26. Архивирование нового профиля допускает
update-bridge только при исходной live slot lease и подтверждённом завершении
actual guardian/activation Jobs. Release query/install остаются выключены.

Дополнительно проверены4, затем5 portable input-policy tests,3 reader methods/
13 mutation audits,11 runner/3 legacy wiring, финальная Windows-target compilation
lib/update_shutdown; frontend и PowerShell parser. Windows candidate26 preflight
и7 archive-policy cases уже passed: это component evidence, ещё не native chain.

Первый run20261109-192104-5c612368/taskdd11c1e7-ab3e-46e8-8982-ef433be37bda
отказал до команд/reservation: PS profile всё ещё выбирал Keeper24 вместо25.
Исправлены source guard/profile9fe7767. Ошибочная попытка сохранена; live процессы
не запускались. Docs-only target не подходит: export-source исключает docs из
executable identity. В B добавлены реальные portable tests всех reentry bindings.

Текущие frozen A9fe7767/Ba7527a2, run20261109-192304-1f25f8f8,
taskbf639cba-7ebd-4231-bf1c-101f53450449. Observer
`.winbridge/review-2026-11-09/original-session-full-native-2.log`; run-info находится
в SDK25 worktree `.winbridge/update-preparation/original-session-203-20261109-192304-1f25f8f8/`.
На момент этой записи выполняются prerequisites. После terminal обязателен
independent reader/проверка архива и installed health. Не повторять при неизвестном
завершении owned processes; не сливать SQL25 ветку в main26.

## Продолжение 2026-11-10: failed prefix safely archived

Предыдущая попытка bf639cba terminal failed1;62 command stages,61 completed0.
Native prefix дошёл через actual connection/lifetime/finalization до keeper,
но optional parent-prefix env оказался empty вместо отсутствующего: assert1
остановил fixture до original-session hook. Весь owned process tree завершён,
retirement actual2Jobs подтверждён; исходная PS live lease архивировала slot.
ExecutionBodyCompleted=false: никакого original-session success здесь нет.
Readonly Windows taskf7b0b7d2-1305-4424-80c6-fe15446de29e подтвердил: только
base marker/lock, обычный PID15084/source48/gen47, idle0/errors=null,
free37340737536bytes. Установленный worker не менялся.

На SDK25 ветке cb4238a: absent/empty optional flag выключает export, exact1
включает, прочие nonempty отвергаются;2 portable regression и5 input cases passed.
Они включены Windows prerequisite до reservation. Ранний отказ не маскируется
отсутствием ещё не созданных bridge logs; частичные логи сохраняются. Independent
reader дополнительно связывает archive slot-control с plan/directory. MSVC check
lib/update_shutdown passed3.05s;3 reader methods/13 mutation vectors passed.
Следующее действие — новый clean SDK25 A/B с built UI, тот же staged helper26,
тот же exact full scenario на runtime-test-204/1144. Никакой old run adoption
или изменения startup deadlines. Main26 не получает старый SQL25 foundation.

## 2026-11-10: reviewed projection, SQL barrier and pending cleanup

Third run20261110-073010-595035a4/task00824127 failed after complete original
keeper prefix: new parent read spec.binding instead of actual first.binding.
Parent and verifier fixed2f12735; portable typed projection also read SHA-pinned
actual Main33 proof20261108-113653-9c69116d.80 failed-report/cleanup files checked
twice;62/63 command stages passed. Both Jobs drained/archive complete, body=false.
Inspection001583b1 confirmed empty test slot and installed worker unchanged.

Fourth run20261110-080149-be5053f4/task16046c0a was cancelled intentionally during
preliminary keeper tests BEFORE reservation. Review caught circular waiting:
noAdmissionObservation appears only during abort/cleanup, but parent required it
before sending abort.0914c61 instead recognizes completed SQL failure diagnostics
only for the parent barrier; typed receipt/claim5→7 remains mandatory afterward.
Cancellation terminal and inspectionac9a800e confirmed no test/Cargo processes,
base markers only/free36220166144bytes. No Windows validation data deleted.

1e8d883 adds explicit ObservePreparationV1/V2 before confirmation. Pending Prepare
reply or lost ACK keeps SAME client and only Observe; no early confirmation or
second Prepare. Reader requires all24 transitions and rejects omitted observes.
Windows-target checks passed;3 reader methods/13 audits, local contract suite13
plus explicit real-report projection passed. No joined chain success yet.

CURRENT run20261110-081501-5d3c995b/task72733347-86f3-4001-a397-bdd3095ba84e
is running through installed worker, clean SDK25 A1e8d883/B6e3228e with built UI;
staged helper26 f81/imageSHA56828782… remains unchanged. Observer
`.winbridge/review-2026-11-09/original-session-full-native-5.log`, worktree run-info
`.winbridge/update-preparation/original-session-203-20261110-081501-5d3c995b/`.
Observe SAME task/controller until terminal; do not restart or reuse slot on an
observation timeout. After success run independent verifier, recheck actual
cleanup/slot and installed health, review changes, commit outcome. If only reader
fails, audit saved artifacts before repeating Windows. Next real variant remains
admitted V1/before-Source owner7 close → SAME V2 claim7→8/no-admission. SQL25 branch
is fixture only, never a wholesale merge to main26.

## Latest handoff: actual V1 and the missing genuine parent5

Task72733347/run20261110-081501-5d3c995b is terminal failed, NOT running. Real V1
park/abort/no-write own-worker confirmation occurred; child exited before reply
validation. Driver erroneously polled the exited child, fixed130dd67 to use the
existing SAME keeper closing witness. No replay. Both Jobs drained/original lease
archive completed;94 files reread twice, reportSHA51382314427d20005e8b4cc2fd6a061e5f482c41c350009183a559df2208f028.
Normal direct closing and V2/full chain were not proved. Inspectionc8a532fc confirms
base markers only/no test processes, Windows free35099316224bytes.

Readonly archived owner projection89a9308c found actual bootstrap keeperEpoch2,
not planned5. Genuine Main33 has first selected2/probe3 and second selected5/probe6.
Do NOT lower5→7 requirement or copy a closed DB into live state. Need a real second
SDK25 generation, then preserve its actual retired owner5 instead of diagnostic6.
Current old A/B-only OriginalSession runner is insufficient and must not be rerun
unmodified. Source A/B snapshots/f81 helper stay retained as earlier evidence.

New branch feat/original-session-parent5-203, commit0bdb990, same SDK25 worktree.
Legacy keeper execute still does diagnostic claim; dormant new wrapper proves
OS-lock availability without a SQL claim and revalidates owner/root/path identity.
Portable4 passed (exclusive/no-create/no-adopt/symlink/replacement), MSVC selector/
probe Clippy -D warnings9s passed. New mode not yet wired/native-proved.
[Concrete full prefix/dispatch/four Jobs/reader implementation plan](../plans/worker-self-update/original-session-parent5-203-2026-11-10.md).

Installed-info-after-parent5-preparation.json confirms source48/gen47 unchanged,
idle0/errors=null. Primary controller13783 remains running. No active Windows
validation tasks or GUI; leave ordinary worker/controller, desktop unnecessary.
Review/commit every following stage; goal remains active through full updater work.
