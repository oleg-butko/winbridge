# Настоящий parent5 для original-session fixture, .203, 2026-11-10

Рабочая ветка: `feat/original-session-parent5-203`, от `130dd67` ветки
`feat/original-session-native-203`. Worktree `/home/user1/winbridge-sdk25-203`.
Это SDK25 fixture: **не сливать его SQL25 foundation в main26**.
Цель исходного плана сохраняется: настоящий keeper5/SDK25 → V1 без SQL →
SAME original session V2 → migration25→26/claim5→7/no-admission/direct closing.
Замена ожидания5 на2, ручная запись epoch и возврат закрытой SQLite-копии в live
runtime не являются решением. Public install и полный U2–U4 остаются выключены.

## Что доказал последний запуск

Task `72733347-86f3-4001-a397-bdd3095ba84e`, run `20261110-081501-5d3c995b`,
source A1e8d883 / B6e3228e, staged helper26 f81. Оригинальный Active/lifetime/
finalization/keeper prefix прошёл. Новая цепочка дошла до V1 Create/guardian pin,
удержания настоящего authorization frame без grant, abort до SQL и собственной
worker confirmation без записи. Helper вышел раньше post-reply live-peer check;
клиент сохранил `Pinned process has exited`. Fixture продолжал опрашивать умерший
child и закончился по300s. В `130dd67` ObserveCleanupV1 переведён на существующий
SAME keeper closing observer: без повторной confirmation/Start, с теми же
challenge/worker confirmation/creator/actual normal-exit требованиями.
Нормальный direct closing и V2 этим failed run **не доказаны**.

Оба actual Jobs завершены, архивирование прошло при исходной live lease.
94 файла failed report/retirement/archive проверены дважды, report SHA
`51382314427d20005e8b4cc2fd6a061e5f482c41c350009183a559df2208f028`.
`executionBodyCompleted=false`; архив не превращает запуск в success.
Readonly task `c8a532fc-aaf0-47f2-aef4-eb6c11f8957d` подтвердил: только base
markers в runtime-test-204, единственный worker15084/source48/gen47, idle0,
свободно35099316224bytes. Windows validation directories не удалялись.

## Ошибка подготовки родителя

Readonly task `89a9308c-21b2-42dc-8a9d-ea9976b5a30d` прочитал только публичные
owner/schema поля архивированного bootstrap, проверив envelope SHA до/после.
Фактический `keeperOwnerEpoch=2`, helper schema26. Raw private envelope и tokens
не экспортировались. SHA envelope:
`39a27a614ac7f38ab563dab717e8664a2d5997c5a9930e7553d09235ed6ac96c`.

Сохранённый настоящий Main33 `20261108-113653-9c69116d` подтверждает:

| Этап | Selected keeper | Диагностический acquire_owner после Retire |
|---|---:|---:|
| Первое поколение SDK25 | 2 | 3 |
| Второе поколение SDK25 | 5 | 6 |

Существующий keeper fixture намеренно делает новый owner claim, чтобы проверить
освобождение прежнего SQL lock. Он подходит обычным Main31/Main33 проверкам.
Для живого original parent5 нужно сначала получить настоящее второе поколение,
а на его финальном keeper проверить доступность OS-lock **без нового SQL claim6**.
Первое поколение/диагностический claim3 сохраняются: они часть прежнего пути.

## Подготовленный код и его границы

В `apps/worker/tests/update_shutdown/activation_keeper.rs` обычный `execute`
по-прежнему выбирает DiagnosticClaim. Новый `execute_preserving_original`
проверяет освобождение существующего owner.lock без UpdateJournal owner ctor;
прежний root/owner/info неизменны, ordinary IPC и idempotent task проверяются
тем же кодом. Probe держит реальный file lock до конца проверки и повторно
сверяет path/file identity. `newOwner=null`, `actualNewOwnerAcquired=false`,
`ownerProbe.mode=preserved_original`; metadata не выдаётся за authority.

`tests/support/retired_owner_probe.rs` не создаёт отсутствующий lock, не
перехватывает существующего владельца, отвергает symlink/replacement, не пишет
байты. Portable4 прошли; Windows-target Clippy для update_shutdown/retired_owner_probe
с `-D warnings` прошёл9s (два Unix-only cases там не исполнялись).
Новый keeper mode **ещё не подключён и не выполнен в native scenario**.
Временный allow(dead_code) у wrapper отражает эту границу; снять при подключении.
Ревью не меняло обычный диагностический claim/guards старых selector.

## Реализовать следующим

1. Отдельный exact parent5 selector/input contract, три clean SDK25 snapshots
   A/B/C с built UI, плюс отдельный helper26 D. Переиспользовать настоящий
   `second_workflow::execute`: A→B и B→C, а не snapshot/SQL reconstruction.
   Текущий A/B OriginalSession runner недостаточен для parent5; не запускать
   его снова в прежнем виде. Legacy Main32/33 contracts/defaults не ослаблять.
2. Только финальный C keeper вызвать через execute_preserving_original. Первый
   keeper остаётся DiagnosticClaim. Проверить selected epoch5 и неизменный actual
   SDK25 current owner5 перед новым original trigger. Сохранить/восстановить
   исходный C worker config вокруг finalization probes, как раньше для B.
3. Разделить private fixture trigger paths: legacy B→C и final C original session.
   Оба input содержат actual worker stamp/generation. Старый B trigger не должен
   запускаться на C; один worker не может одновременно исполнять оба driver.
   Текущий запрет merely-by-presence legacy ENV в original driver надо заменить
   явной target/generation dispatch policy и протестировать. Наличие metadata
   не заменяет OriginalUpdaterSession/registration/native handles.
4. После completed second workflow сохранить оба original activation Job identity
   ДО открытия SQL26, затем запустить original hook на SAME live C/keeper5.
   Expected baseline/source build — snapshot C, не B. Native parent должен
   проверять actual guardians для обоих bridge children как раньше.
5. Сохранить прежние Main33 production-refusal/isolated-v13/queue/dedup/output/
   old-authority/sentinel/previous-keeper-readers guards. Нельзя удалять или
   переименовывать durable v19 decision, чтобы пройти через v13. До запуска
   полного prefix требовать нужные отдельные production-refusal prerequisites.
6. После SQL26 SDK25 parent не открывает future journal даже для retirement.
   Сохранённые Job identities используются только для actual OS-empty queries,
   не для восстановления custody. Новая retirement/archive profile должна
   проверять четыре Jobs: guardian, два activation, sentinel — как Main33;
   дополнительно разрешать update-bridge только для этого exact profile.
   Старые двух-Job archive contracts не расширять молча.
7. Independent reader привязывает все A/B/C/D pins, worker C build/generation,
   полный двухпоколенный prefix, worker/closing/lineage/digests и actual before5→7.
   Существующий Main33 reader продолжает требовать его diagnostic new owner;
   preserved-current-parent разрешён только новому explicit namespace.
   Raw readonly after-exit SQL check сохраняет все старые root/task/output rows.
8. В каждом этапе: подходящие проверки, ревью, исправление важных ошибок,
   Conventional Commit с точной source readiness/native evidence/следующим шагом.
   Перед новым native run — disk≥6GiB, fresh lease/marker/no-process checks.
   После terminal — ready/files reread twice, actual Job exit/archive, installed
   health, review и commit. Не повторять unknown attempt.

## Практическое продолжение

На .203 primary controller PID13783:192.168.44.203:1143 оставлен работающим.
Installed worker source48c834c/gen47d2d8e3 прежний; desktop не нужен.
Сетевой тестовый slot только `K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe`,
aux controller1144. Не менять firewall/порты/системные настройки.
Сейчас никаких Windows validation tasks не оставлено running.

Кэши CARGO_TARGET_DIR=/home/user1/winbridge/target, CARGO_INCREMENTAL=0,
WINBRIDGE_BUILD_WORKSPACE=/home/user1/winbridge-sdk25-203. Не запускать второй
Cargo одновременно. Следить за свободным местом, Windows retained reports не
удалять. Local logs/requests/failed audits: main worktree
`.winbridge/review-2026-11-09/`; native run-info — SDK25 worktree
`.winbridge/update-preparation/original-session-203-20261110-081501-5d3c995b/`.

После обязательного первого parent5 сценария остаётся отдельный V1 с настоящим
admission/abort before Source owner7 close → SAME V2 claim7→8/no admission.
Затем NoOwnerWrite/initial cleanup, committed V2 abort/Handoff/current-owner
succession/providers и полный mixed U2–U4. Этот подготовительный этап их не закрывает.


## Реализация prefix (следующий source checkpoint, 2026-11-10/.203)

Подключён отдельный `native-original-session-parent5` сценарий с тремя чистыми
SDK25 архивами A/B/C и отдельным helper26 D. Он выполняет настоящий второй
workflow, оставляет выбранного C keeper5 текущим SQL owner, проверяя доступность
OS-lock без acquire_owner6. UUID/epoch/root state до и после probe сравниваются.
Legacy Main33 продолжает делать свой диагностический claim6 и его reader не
принимает новый prefix. Original trigger имеет отдельный путь; выбор driver
привязан к actual process stamp/generation, а не к наличию inherited ENV.

Перед SQL26 синхронно сохраняются оба activation Job identity с SHA ready marker.
После миграции SDK25 parent использует их только для фактического OS-empty query,
не открывает future SQL и не восстанавливает custody из metadata. Новый архивный
профиль требует четыре реальных Jobs; default legacy archive остаётся строгим.
Отдельный reader проверяет исходные A/B/C pins, оба workflow/queue/history/
sentinel/production-refusal и сохранённый owner5. Никакие cold custody/SQL claims
не синтезируются. Сохранены 13 negative audits original-session и добавлены 25
мутаций полного prefix; scoped readers не ослабляют прежние default contracts.

Проверки: Linux updater-dev555; portable dispatch2/lock-probe4; новые Python
prefix3 (+25 mutations), CLI3, original reader3 (+13 mutations); прежние readers
прошли. MSVC Clippy worker/lib/update_shutdown/dispatch/probe с -D warnings
прошёл. PowerShell parser5 и portable metadata policy14 прошли. Полный новый
Windows parent5 сценарий и 9-case actual Job archive policy ЕЩЁ НЕ ЗАПУЩЕНЫ.

Следующее: зафиксировать A, добавить осмысленные regression checkpoints B/C,
экспортировать три разных чистых source+UI archives; проверить idle/slot/disk,
запустить full original runner с --second-target-archive и неизменным helper26 D.
До результата не заявлять native success. На ошибке сохранить ту же попытку и
четыре actual Job retirement; неизвестный исход не повторять. Установленный
worker source48/gen47 и controller.203 остаются работающими; desktop не нужен.


Source A: 2472c51, archive winbridge-20261110T101749Z-2472c51-0f31aecb.zip.
Следующий B checkpoint добавляет regression для повторного PID с другим birth/
host/session и неоднозначного duplicate JSON selector. Portable dispatch3 passed;
это новый реальный source pin, без изменения SQL/epoch или legacy contracts.


Source B: 20d6561, archive winbridge-20261110T101837Z-20d6561-1fd04db3.zip.
C checkpoint добавляет regression для отсутствующих/не-bool attempt flags:
диагностический JSON не должен разрешать abort barrier через coercion. Три
portable signal tests прошли. Дальше запуск A/B/C, не новый SQL/state contract.


## Первый настоящий parent5 прогон: отказ fixture, 2026-11-10/.203

Taskb7a70c67/run20261110-101940-9faa57c2 terminal failed101.337 предварительных
native tests passed; archive policy7/9 и metadata14 прошли. Оба реальных SDK25
workflow дошли до final keeper5; исходные owner assertions прошли. Original hook
сделал Bind/Start/Observe и опубликовал original-trigger.phase-03.json с
wait_guardian_v1. Но parent всё ещё фильтровал hardcoded trigger.phase-* после
разделения trigger paths. Он не заметил фазу, не выдал guardian barrier, через300s
завершился. Helper остался без authorization и SQL не открывал. Это дефект теста,
не успешный original closing/V2 proof и не дефект установленного worker.

Четыре actual Jobs завершены, sentinel отдельно подтвердил exit/readers/empty;
archive под той же lease завершён.165 ready/report files проверены дважды,
report SHA64c580ee1eb98d0d9edf97124276d4490bf7788d528b8399831399720b4b38fc.
executionBodyCompleted=false. Readonly taskd8646698 подтвердил только base
markers в runtime-test-204/единственный worker15084/31633223680bytes свободно.
Installed source48/gen47 unchanged, primary controller оставлен; окон нет.

Исправление: phase filename выводится из actual trigger stem, общий data-only
helper тестирует новый/старый namespace и malformed/partial/foreign names.
Он не выдаёт native authority: parent по-прежнему открывает physical process pin
и проверяет guardian/outside-activation membership перед barrier. Portable2 и
MSVC Clippy update_shutdown/phase -D warnings прошли. Новый обязательный target
включён в preflight и independent verifier; legacy selectors не изменены.

Дальше fresh source A с исправленным parent; допустимо повторно использовать
immutable B20d6561/C46c88bc (их live hooks корректны и parent harness там не
исполняется). Все три code/source/manifest pins должны оставаться разными.
Не возвращать archived SQL в live runtime и не возобновлять failed attempt.
Новый full run начинается только после проверенного terminal/retirement/slot.


## Второй parent5 прогон: V1 closing доказан, V2 opening истёк

Taskf1311a7b/run20261110-130204-c7895594 terminal failed101.341 prerequisite
native tests прошли. A81db/B20d/C46c, прежний debug helper26 f81/56828782….
Оба настоящих workflow/keeper5 прошли. Parent теперь увидел original-trigger
фазы; V1 получил own-worker confirmation, прямой keeper ACK/normal exit и
передал ту же session в V2. Сохранённый phase12/details.closing содержит
originalOwnerEpoch5, schema25, subject=no_sql_attempt и report SHA
6fae021b162e803626d019a4284b872920bc9306820dc37fcf87b86f7925dac0.

V2 создан22680, birth134387919516353924; launch expires1794318365551ms:
после фактического Create осталось13.916s из неизменных20s envelope budget.
Original-worker authorization подтвердился. SQL input inspection1326ms,
locked inspection1288ms, before_migration182ms, backup_and_migration8347ms,
итого opener11173ms. Migration25→26 committed/acknowledged, owner5→6; затем
current() отверг expired startup до claim7. Это корректный безопасный отказ,
а НЕ planned5→7/no-admission proof. SAME failure сохранил writer/database/lease;
ownerRetained=false, opening.progress.migration acknowledged, claim=null.
NoOwnerWrite/partial opening не подменяет целевой сценарий.

Parent ожидал только конкретный issued-admission conflict и ждал300s. Исправлен
fail-fast для явно завершённого opening failure: отдельная pure policy распознаёт
только post-return admission_unconfirmed/sqlAttempted/opening, НЕ выдаёт abort
barrier и НЕ допускает успех. Original parent сохраняет обычный owned cleanup.
Четыре portable signal tests и MSVC Clippy update_shutdown/signal прошли.

Все четыре actual Jobs завершены, archive под исходной lease готов.181 ready
files сверены дважды; report SHA
f25235bb54477bdb9f7fadfe81dbbbcfadf1d25f5cf85a2f303ea26d2fb90775.
Readonly task6b5c8824 подтвердил only base markers/installed15084/29305507840bytes
свободно; installed source48/gen47 unchanged. Primary controller оставлен.

Следующая проверка: тот же неизменный f81 helper в release profile (обычный
updater/candidates также собираются release), без продления20s/240s и без удаления
проверок/истории. Сейчас taskcc8b87c3-7d20-4cd6-8507-da66a75ca0da строит только
winbridge-update/--bin winbridge-bridge-fixture, --release --features
bundled-sqlite,update-validation --locked --offline. Source manifestf81 проверен,
compiler tests lease/mirror pins held; fresh output original-session-candidate26-
release-203 рядом с прежним immutable helper. Ничего не заменяется в runtime.
Локальные script/log main: .winbridge/review-2026-11-09/build-candidate26-release-203.ps1
и parent5-release-candidate.log; fenced task metadata сохранена отдельно.
После результата проверить SHA/descriptor/schema/scope, создать новый candidate
input (старый не перезаписывать), freeze новый A с fail-fast и повторить full
с теми же immutable B/C. Если deadline снова истечёт — профилировать настоящий
path по существующим admission timings, не расширять budget/не подменять state.
