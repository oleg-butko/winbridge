# U3: сохранение desktop и запрет повторного запуска на время замены

2026-11-12, .205. Это план следующего вертикального сценария, не реализованная
функция и не основание разрешать установку. Текущий runtime-кандидат `7ffa1bf`
остаётся неизменным. Его component/full Windows и native UI gates пройдены;
новый Main33 `20261112-111915-a970e29c` ещё выполняется.

Эксперимент вынесен в `feat/updater-desktop-gate-205`, checkout
`/home/user1/winbridge-desktop-gate-205`. Новый platform primitive
`desktop_launch_gate` удерживает shared presence/exclusive gate на одном
пустом фиксированном lock-файле. Проверяет directory/file identities, single
link, regular/empty file; Windows handles запрещают rename/delete. Unix
development adapter обнаруживает rebinding при revalidate, не обещает
Windows deny-delete semantics. API не создаёт update authority и не подтверждает
save/exit/compatibility старого desktop. Пока НИ desktop, НИ updater его не вызывают.

5 Linux tests прошли; Linux и MSVC all-target Clippy-D warnings прошли, fmt
исправлен/проверен. Debian available10,650,267,648→10,577,690,624 bytes; основному
target уделяется один Cargo процесс. Это НЕ Windows execution. Full Windows
profile теперь явно запускает `desktop-launch-gate`; updater-dev не меняется.
Следующий native запуск ждать до terminal текущего Main33. Нужны ещё actual
process-exit/crash tests, control capability и интеграция с existing save/quit.

Добавлен отдельный process-exit component test. Оригинальный managed child
удерживает presence; parent подтверждает отсутствие exclusive gate, завершает
ТОТ ЖЕ owned Job, ждёт process exit/empty tree и проверяет, что gate доступен
без команды unlock. Input/image SHA/PID/native process identity/Job и stdout/
stderr остаются в отдельном retained temp directory даже при ошибке. Unknown
exit не разрешает повтор/очистку: исходный context сохраняется. Child helper
ignored отдельно и не входит в обычный filter `desktop_launch_gate::tests`.
Теперь6 Linux tests passed; Linux/MSVC all-target Clippy и fmt повторно прошли
для нового process test. Windows runtime ещё не исполнял этот код. Этот тест
проверяет ОС lease release, не desktop saved forms, не UI exit и не install.

## Существующий путь сохранения

`ui/src/features/tasks/NativeWorkbench.tsx::requestClose` уже проверяет незакрытые
settings операции, дожидается command/delivery/workflow/preferences saves и
вызывает `companion_close(quit=true)`. Ошибка или deadline удерживают окно.
Нельзя обходить этот путь через прямой `app.exit`, WM_CLOSE, TerminateProcess
или завершение всех процессов по имени. Titlebar close по текущему UX скрывает
desktop в tray, поэтому сам по себе не означает выход.

В `apps/desktop/src-tauri/src/companion.rs::companion_close` вызов `app.exit(0)`
только запрашивает выход. Даже успешный ответ этого handler не является фактом
завершения Windows процесса. Диагностический log также не заменяет process handle.

## Выбранный порядок

1. Проверить pinned установленный desktop и поддержку отдельного control
   контракта, прежде чем посылать ему новый запрос. ArtifactQuery1 сохраняется
   неизменным: его DTO запрещает неизвестные поля. Новый query требует своего
   marker/версии, проверенного до исполнения. Старый desktop с неизвестным
   аргументом нельзя пробовать запускать для обнаружения возможностей.
2. Привязать original coordinator, installation/scope/runtime directory,
   update ID, запрос завершения и actual desktop process (PID + birth + image
   identity/hash + build). Local IPC использует существующую user-only защиту;
   peer берётся из ОС. Caller-supplied PID или сохранённый JSON не дают разрешений.
3. Открытый desktop показывает причину остановки и запускает существующий
   save/quit путь. Пока идёт save, блокировать новые изменения форм, submit и
   competing quit. Settings blocker, failed save, lost ACK и expired request
   сохраняют исходную попытку; поздний ответ не разрешает новый выход.
4. Подтвердить именно этот процесс завершённым по удерживаемому handle и
   подтвердить успешное сохранение. Выход сам по себе не доказывает save; ACK
   save сам по себе не доказывает выход. Оба факта нужны вместе.
5. Удерживать физический запрет нового desktop запуска до завершения замены.
   Рекомендуется отдельный локальный файл lease в стабильном update-state:
   desktop держит shared lifetime lease, coordinator получает exclusive lease
   после выхода. Между выходом и получением exclusive lease процесс может
   открыться снова — тогда замена не допускается, нужно явно наблюдать/завершить
   новую регистрацию. Timeout не разрешает убить её или считать слот свободным.
6. Поддерживающий контракт desktop проверяет lease ДО чтения/записи desktop
   state, WebView и single-instance forwarding. Пока exclusive lease удержан,
   он завершает этот запуск с понятной диагностикой и не создаёт новый UI.
   Lease path защищён pin/reparse/hardlink checks и не пересоздаётся при каждой
   попытке. Порядок освобождения и восстановления после crash проверяется ОС.
7. Перед filesystem cutover повторно проверить directory identity, installed
   image/manifest и ту же held lease. Нужен opaque original guard, а не запись
   `desktopExited=true`. Новая фаза не восстанавливает этот guard из journal.
8. После замены и durable результата опубликовать desktop-status из исходного
   journal, освободить launch gate и запустить точный новый desktop с одиночным
   `--background`. Запуск GUI не включать в критическое окно Active/keeper
   retirement и не менять порядок SQL close → updater authority release.
   Конкретный post-retirement launcher и владение его процессом требуют отдельной
   реализации; desktop не должен случайно погибать с тестовым/worker Job.

Для старого desktop без control/lease contract нужна явная compatibility policy.
Пустой список процессов или прочитанный старый PID не заменяет запрет нового
запуска. До решения этой границы unattended cutover с таким desktop не разрешать.
Установленный рабочий runtime этой сессией не обновляется.

## Первый проверяемый вертикальный сценарий

Отдельный тестовый runtime с новым contract, отличимое окно desktop и настоящая
несохранённая Unicode command/delivery/workflow форма. Original coordinator
запрашивает завершение; JSON state после выхода содержит точные значения,
original handle подтверждает exit, exclusive launch lease удержан. Попытка
повторного foreground/background запуска до освобождения не создаёт WebView и
не меняет state. После освобождения foreground launch восстанавливает форму.
Ни worker shutdown, ни замена установленного EXE для этого первого сценария
не нужны. UI и leases исполняются на Windows; модель не закрывает этот gate.

Затем отдельно: failed save/dirty settings; timeout и late save; duplicate/lost
ACK того же request; чужие peer/update/scope/image; рестарт процесса с тем же
PID; crash desktop/coordinator; reparse/hardlink/подмена lease; повторный запуск
в гонке перед exclusive lock. Каждый unknown outcome сохраняет тот же context
и partial logs. Не подменять отсутствующий native exit фактом из истории.

## Непокрытые части

Оповещение уже открытого desktop о результате пока ограничено polling панели и
tooltip. Отдельное уведомление, его дедупликация/доставка, привязанный launcher,
save/exit/launch guards и их включение в updater pipeline ещё не реализованы.
Публичная установка U2–U4 остаётся закрытой. Ветки genuine SDK25/pre-SQL
экспериментов не смешиваются с этой desktop задачей и schema26 main.

Текущий runtime/test source `ce295a6d69aaa3c80dd4fe269cb41905ddb11a96`.
Retained Linux probe: `/tmp/winbridge-retained-desktop-lease-process-jbBahu`,
original process exit/empty tree подтверждены;6 tests passed в
`.winbridge/desktop-gate-205-20261112/tests-retained-context.log`.
Linux/MSVC Clippy повторно прошли для explicit retained namespace/README.

Clean archive с built UI (UI source совпадает с проверенным7ffa1bf):
`WinBridge/sources/desktop-gate-experiment-205-2026-11-12/winbridge-20261112T114903Z-ce295a6-1ad75ac0.zip`,
SHA256 `5e7a67c052f62de73c3747014c8bc075de7084a85b644582585ef2cd8ec7f51f`,
manifest `dd63f297ce596c9399479caf113992ef197da33f75a49874beb07a435386ef2f`.
Все1133 manifest rows проверены. Ещё НЕ отправленный full Windows argv:
`.winbridge/desktop-gate-205-20261112/native-full-retained-context-intent.json`.
Он заменяет прежний unsubmitted d047609 intent, не удаляя снимки/контексты.
Выполнять только после terminal Main33/проверки его процессов и fresh ordinary
healthy idle worker. Native group должен исполнить5 Windows tests этого module
filter; helper запускается самим тестом в original owned Job, сеть/UI не открывает.
Это отдельная component проверка; frozen C7ffa1bf текущего Main33 не меняется.

## Physical lease full Windows gate закрыт

Task6bbc51b9-f852-4107-b1c0-94a0544d6be8, run20261112-121902-b8dfb1ce,
sourcece295a6/archive5e7a67c0…, terminal succeeded0; observer58542 closed0.
Original context `.winbridge/updater-dev/20261112-121902-b8dfb1ce/accepted-run-info.json`.
Full586 updater/20 journal/5 physical desktop lease/34 worker-control/8 abort/
3 opening/4 startup/6 bootstrapCLI/3 fixtureCLI passed;35+7 deliberate ignored.
Все пять expected Windows lease test names и exact selected filter сверены.
Оригинальный child/Job завершён, shared lease освобождена без unlock command;
file identity/rebinding/hardlink/nonempty guards исполнены на Windows.
29 files twice, report SHA75ae5a8ff776aac5ee757559abb4b10aa43f90cfae1c9d01e8db552bac176d72.
Windows available31,790,272,512→31,580,045,312 bytes. No UI/network/install effects;
это component gate, не desktop save/exit integration. Reports/context retained;
подробный audit `.winbridge/desktop-gate-205-20261112/full-native-audit.json`.

Следующее действие — actual cooperating desktop IPC: scope/request + original
OS peer/process/image; UI save/quit; подтверждение exit и held launch gate.
Marker-gated readonly capability query не запускает UI/config/journals. Старый
desktop без контракта требует отдельную compatibility policy; не завершать его
по имени и не посылать неизвестные флаги. Включение в updater pipeline и rollback/
ошибки остаются открытыми. Обычный Windows worker/controller остаются работать.

## Следующий native риск: загрузчик EXE до регистрации lease

Presence/exclusive lease защищает cooperating registration и state access, но
сам `CreateProcess` происходит раньше входа в main. Поэтому его нельзя объявлять
доказательством отсутствия новых mappings desktop EXE в окне replacement.
Особенно нельзя удерживать новый отклонённый desktop живым в MessageBox, пока
updater считает launch gate свободным от процессов. Требуется отдельный native
image exclusion guard для старого/подготовленного нового desktop image, либо
другое решение с настоящим доказательством Windows loader exclusion.

Перед UI integration проверить на owned disposable PE: handle с проверкой exact
file identity/hash и Windows sharing, попытка загрузки до/после rename и release,
оригинальный process/Job и ошибки no-start/unknown. Возможность запретить READ/
execute при разрешённом rename через FILE_SHARE_DELETE — пока гипотеза, её надо
проверить на Windows и по API. В Linux не моделировать такой запрет как настоящий.
После этого исходный сценарий UI save/exit + gate + replacement остаётся целью;
не считать cooperative lease его более узкой заменой. Production support/launch
и legacy compatibility ещё не реализованы. Следующий шаг — этот физический probe,
затем тот же user-visible сценарий с настоящим frontend save/quit.

### Loader-sharing probe source

`scripts/test-desktop-image-sharing.ps1` + `lib/desktop-image-sharing-probe.cs`
используют только fresh disposable copy проверенного fixture PE. Четыре попытки:
baseline, held-before-rename, held-after-rename, released-after-rename. Process
создаётся CREATE_SUSPENDED|EXTENDED_STARTUPINFO_PRESENT с original Job list;
ResumeThread отсутствует. Подтверждается исходный process exit и empty Job до
следующей попытки. Unknown cleanup наблюдает тот же объект до outer deadline,
не освобождает handles и не переходит к следующей попытке. File identity/hash
сверяются у удерживаемого handle и по renamed path. Source/runtime не заменяются.

ProbeCompleted не равно loaderExclusionProved: отрицательный результат гипотезы
также сохраняется без выдачи install/launch authority. Требуются baseline/released
admission, denied CreateProcess под handle (5/32) и успешный rename того же file ID.
Источники API: [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew),
[File Security and Access Rights](https://learn.microsoft.com/en-us/windows/win32/fileio/file-security-and-access-rights).
Sharing и FILE_EXECUTE — разные понятия; вывод о loader делается по native API,
не по успешному Open/Read. Source native compilation/execution ещё впереди.

### Native loader hypothesis подтверждена, Rust adapter ещё проверяется

Task0108ec1e-efe9-44d6-afb6-792600576ef5/casee5005fd5-fc82-4c0d-941e-a0336ddaa789,
probe source451e490, succeeded0. CreateProcess pattern true/false/false/true,
errors0/32/32/0: до guard и после release процессы созданы suspended; под guard
до/после rename API отказал до создания. Оба original atomic Jobs/processes retired,
ни один thread не resumed. Held identity2765797879:1114112:769682 сохранилась.
Три report файла дважды проверены, SHAf8c7259617718f28667b2315d81631c2e7ab42286db667ac6986598c348c646b.
Audit `.winbridge/desktop-image-probe-205-20261112/native-audit.json`.
Source fixture из immutable query-copy sourcece295a6/SHAe6514401… . Прежние
bc7cdce8 и f42cb4a2 отказали до первого CreateProcess (source single-link/cache hash);
их reports/roots не удалены. Mutable Cargo bin не использовать как frozen reference.

Добавлен Windows-only `DesktopImageExclusion`: exact expected file ID/length/SHA,
read через original read-handle с FILE_SHARE_DELETE, single-link/reparse checks,
attributes-only require_at после rename. Не доказывает existing process exit,
save/authority или pathname после внешнего rebinding. Важно: существующие обычные
read-pins должны быть retired до acquire; future runtime validation должна читать
через удерживаемый guard, а не заново открывать desktop image. Иначе собственный
reader получит sharing violation. Не ослаблять ни original pin/owner fences,
ни pre/post-cutover validation ради обхода этого ограничения.

MSVC all-target Clippy и fmt прошли;16 runner/profile tests passed. Три новых
Windows tests проверяют loader/read exclusion/rename/release, failed acquisition
без утечки handles, hardlink и равнобайтовый rebinding. Rust guard пока не исполнялся
на Windows. Он и cooperative lease ещё не подключены к desktop/updater pipeline.
Следом native Rust gate, затем исходный user-visible save/quit + exact old exit +
old/prepared-new image exclusion + replacement + background launch. IPC authorization
должна исходить от текущего original updater/worker; same-user PID/JSON/receipt
не заменяют этого. Protocol и migration/rollback этой интеграции ещё впереди.


## In-process draft freeze перед выходом — отдельный prototype

После frozen source204c607 добавлен `DesktopDraftStore::freeze_for_exit`.
Original RAII object держит Arc того же store и validated snapshot. Все пять
путей записи (command/delivery/workflow/preferences/notification cursor)
проверяют одну блокировку. Freeze дожидается уже выполняющегося writer;
последующие writers получают ошибку. Drop после failed/expired exit возвращает
возможность сохранять. Повторный freeze не создаёт второй guard; read/load
разрешены. Ошибка чтения не оставляет store замороженным, invalid file сохраняется.

Это только in-process барьер: его нельзя восстановить из snapshot/JSON; другой
DesktopDraftStore или внешний процесс им не защищён. Он не удостоверяет file ID,
сохранение frontend queue, авторизацию updater, process exit или cutover. Отсутствие
файла даёт readonly default snapshot, а не доказательство сохранённых форм.
Интеграция в frontend save/quit ещё не выполнена. Guard нужно держать до exit,
а не освобождать после возврата Tauri handler; на deadline/отказе — освободить.

11 desktop_state tests passed на Debian, включая concurrent save vs freeze,
все пять writers, nested freeze rejection, failed read и cross-thread drop.
Первый узкий запуск использовал прежний worktree target; последующий запуск
явно переиспользует `/home/user1/winbridge/target`, CARGO_INCREMENTAL=0.
Этот core код НЕ входит в уже принятый Windows run20261112-164623-d3da334a.
Его source204c607/archive4b9ed020… остаются неизменными; taskf79a1b65-a9f7-4321-a46f-36bab1d4e181
наблюдается по original accepted-run-info. Не менять profile до окончания
original observer, который проверяет ожидаемый состав selected checks.


## Ранняя регистрация desktop и freeze обычного save/quit подключены в prototype

После core3ebcf5d `main` desktop получает presence до config/state/diagnostics,
WebView и single-instance forwarding, держит original lease до возврата Tauri
loop. Readonly `--artifact-info` по-прежнему выходит раньше регистрации и не
создаёт state. Занятый gate/небезопасный update-state даёт exit3 до UI/state;
никакого MessageBox под held gate нет. Новый desktop создаёт только свой
`update-state/desktop-launch.lock`; это не запись updater authority/journal.

Существующий frontend requestClose после всех scoped saves передаёт saveState
и короткий absolute deadline. Native normal quit валидирует/замораживает тот же
Arc<DesktopDraftStore> на blocking executor, проверяет deadline после freeze и
flush, затем сохраняет opaque freeze в Tauri managed state до actual exit.
Ошибка/expired request до app.exit освобождает local freeze и оставляет окно.
Explicit recovery «Закрыть без сохранения» не получает saved-state claim.
Titlebar hide не держит freeze. Deadline ограничен wall clock и original Instant;
Promise.race сам по себе не отменяет native handler. app.exit всё ещё request,
а не OS exit receipt: original coordinator должен отдельно подтвердить процесс.

На Debian4 desktop launch tests прошли (registration lifetime/busy gate, symlink
refusal, deadline, forwarded argument rules);11 core state tests passed. Desktop
all-target Linux Clippy-D warnings, TypeScript, built UI и scaffold431 passed.
MSVC core Clippy passed. Cross-check всего desktop дошёл до известного отсутствия
llvm-rc в Debian; SDK/global config не менялись, native проверка нужна отдельно.
Full profile дополнен explicit desktop-state-exit/desktop-startup-exit; daily
updater-dev не меняется,17 Python selection/reader tests passed. Live observer
первого gate читает profile из frozen accepted archive, поэтому этот новый
состав не выдаётся за coverage source204c607.

Найдено и исправлено следствие ранней регистрации в native UI harness:
`test-companion-native.ps1` раньше безусловно создавал update-state перед offline
fixture; теперь он принимает только уже созданную директорию с единственным
regular empty desktop-launch.lock, отвергает reparse/прочие файлы. Все captured
desktops к этому моменту должны завершиться по прежним проверкам. Runtime новый
на каждый run; existing partial runtime не переиспользуется.

Debian перед desktop test8,617,717,760 bytes, после6,351,556,608 (<6 GiB): новые
сборки остановлены. После завершения всех Rust процессов очищены33 устаревших
неиспользуемых ELF test executables в main target/debug/deps (2,278,439,376 bytes).
Сохранены свежий executable каждого target, сегодняшние outputs, hardlinks,
активные process inodes, runtime/controller, reports и Windows directories.
Свободно8,627,400,704 bytes; exact cleanup manifest/completion в
`.winbridge/desktop-image-gate-205-20261112/debian-stale-executables-cleanup*.json`.

Это ещё не внешний authenticated desktop control: updater request/update/scope,
original peer/process/image, saved receipt + actual old process exit и held
old/new image exclusions вокруг replacement остаются впереди. Новый source ещё
не исполнялся в native desktop Windows; не сливать prototype как готовый U3.


## Frozen204 image guard gate закрыт; frozen89 desktop gate выполняется

Official full taskf79a1b65-a9f7-4321-a46f-36bab1d4e181,
run20261112-164623-d3da334a, source204c607, terminal succeeded0.
31 files twice и exact frozen selectors проверены;3 expected image exclusion
и5 lease test names присутствуют.586 updater/20 journal/34 control/8 abort/
3 opening/4 startup/6 bootstrap/3 fixture passed,35+7 deliberate ignored.
Report SHA13b118ac90cdf8a98d51b73147a7b802e2ac335d5c08d08800dc3cbdbc0c86a0,
Windows available31,326,683,136→30,967,726,080 bytes. Observer44778 завершён0.
No UI/network/install effects. Detailed audit
`.winbridge/desktop-image-gate-205-20261112/full-native-audit.json`.
Main documentation commit2650157 содержит отдельную сводку proof; prototype code
в main не переносился. Main scaffold431 passed.

Новый source89e596584a4977ff70d45a0c3fa68e537f8dbe8b clean archive с rebuilt UI:
`WinBridge/sources/desktop-exit-freeze-205-2026-11-12/winbridge-20261112T165952Z-89e5965-9243adbd.zip`,
SHAefdd35c09cb26e09c003569cc021abfcf280343d98187bb79df799914ddc4cf8,
manifest8992ebc3f20c04ac306a7974e31986da9a16555569974dc9e26beaa6239ff45c.
Official full Windows task02889d73-967d-4d6d-bb60-7f2bfd105116,
run20261112-170211-74739bff, observer3817. Original accepted-run-info:
`.winbridge/updater-dev/20261112-170211-74739bff/accepted-run-info.json`.
Workspace build/warm passed, updater tests выполняются. Наблюдать SAME task;
нового Windows Cargo не запускать до terminal и проверки original contexts.
Debian available8,626,593,792 перед submit; Windows prebuild6GiB guard выполнен,
exact measurement будет в terminal report. Рабочий worker/source48/gen24c3972c…,
связь .205 connected, activeTaskCount1 — этот full; maintenance/recovery null.

После terminal проверить frozen profile,31+4 expected report files и новые
Windows desktop-state-exit11 / desktop-startup-exit3 tests (Unix-only link test
на Windows не ожидается), все image/lease names и executable provenance. Только
после этого запускать distinct native UI на ТОМ ЖЕ archive89. Подготовленный,
ещё НЕ отправленный argv:
`.winbridge/desktop-exit-freeze-205-20261112/native-ui-intent.json`.
Он использует host runner review checkout, где есть original verified metadata
terminal UI f4bc4874/run20261112-060016-fad41693 и cache chain. Переиспользовать
только Cargo cache, не runtime/state/instance/proofs. Fresh preflight и объявление
TEST окон обязательны; обычные worker/controller оставить, old204 не трогать.
Новый full/desktop source ещё не подтверждён native UI; public install off.


## Frozen89 full отказал; same-image observation исправляется отдельно

Task02889d73/run20261112-170211-74739bff terminal failed1, observer3817 closed1.
586 updater/20 journal/5 lease passed, image group2 passed/1 failed до получения
guard: baseline PID6132 original Job завершён, затем acquire дал Windows code32.
13 files twice/reportSHA63ac921b183a977361af0c21317e2a13f47769e18546fe9d98be129edd5cddfe.
Desktop state/startup группы и desktop build этого source НЕ выполнялись;
прежний pending UI intent не отправлять. Failure audit и отдельная отменяющая
intent запись в `.winbridge/desktop-exit-freeze-205-20261112/` сохранены.

Readonly inspection4b5df213-d2b6-4e67-9f08-0507a765a694 succeeded0:
retained `K:\Temp\SYS_TMP\winbridge-retained-image-exclusion-0CrKCJ` содержит
baseline-retired с original process exited/Job empty/never resumed, исходный PID/
birth/Job/hash и пустые stdout/stderr. Сейчас только обычный worker3600; на том
же probe.exe READ/ShareDELETE guard доступен, held SHA совпал с baseline
b6eec8ddd41afaf25ca0c571730e434ada480157a8463805c4fea7145311ff0c.
Это доказывает исчезновение sharing conflict, не устанавливает причину (например,
section teardown или сторонний reader). Windows available30,711,169,024 bytes.
Оригинальный baseline не перезапускался, runtime/файлы не удалялись.

Тестовый Fixture::gate теперь до10s наблюдает ТУ ЖЕ identity/size/SHA при code32,
записывает каждый исход в retained gate-acquisition.jsonl. Любая другая ошибка
или deadline — отказ; успешный acquire остаётся обязательным. Production API,
startup deadline, process retirement и held loader assertions не меняются.
Четвёртый image test намеренно держит read handle в своём thread, освобождает
его только после actual sharing failure и проверяет получение exact guard.
Ни новый процесс, ни новая authority из ожидания не возникают. MSVC all-target
platform Clippy-D warnings passed. Нужен новый clean full/native UI source.

Readonly support query WIP сохранён отдельно в feat/updater-desktop-support-205,
a59684a,3 Debian lib tests passed; actual Desktop CLI/Windows не проверены.
Он НЕ включён в следующий исправленный desktop gate. Это не control authority;
prepare_exit_contract=None. Вернуться после закрытия исходного physical/UI шага.


## c3b0336 full и actual native UI завершены

Full3a5e31b7-fa5d-4c0c-94b5-3d5f9676f063/run20261112-171816-3dbd7f14
succeeded0; observer55729 closed0.35 files twice, exact frozen selectors и4
image/5 lease/11 state/3 desktop startup names проверены;586 updater/20 journal/
34 control/8 abort/3 opening/4 startup/6 bootstrap/3 fixture passed,35+7 ignored.
ReportSHAf562ff1b0fe820e7094ce4e958636cdf722fe05a2f9ee08c380289953c5dd443.
Windows available30,617,653,248→27,334,123,520 bytes. Warm desktop повторно
собрал1 bin; source/image identities passed, warm workspace rebuilt0. Результат
фиксирует этот performance факт, не обещает zero-rebuild desktop.

Native UI2fab1a7b-751f-4384-a855-e44c6951bf2c,
run20261112-123756-e4c21968 (host run ID local time), SAME archivec3b/fb6b07c4…,
succeeded0. Observer67018 closed0.24 files twice, reader verify и source/archive
pins совпали; reportSHA352c6f9ddb79b541500ac1172024e64444cd97cc8159d793bf1a175d20782659.
Initial/restart, save timeout/late-save recovery, titlebar hide, normal UI save/quit,
duplicate/background/native hidden-window samples и offline status invalid-file
clearing/recovery прошли.3 нормальных test desktop завершились0; background и
isolated worker stopped по исходным captured Process handles, exit-1. Всего5
captures retired, cleanupErrors=[], workerSurvivesQuit=true. Ordinary worker48/
gen24c3972c… healthy connected idle0; controller3896 остаётся. Test windows закрыты.
Audit `.winbridge/desktop-exit-sharing-wait-205-20261112/native-ui-audit.json`.

Это подтверждает раннюю регистрацию + обычный frontend save/quit route с freeze.
Не подтверждает внешний updater request/авторизацию, receipt и process-exit guard
оригинального coordinator, replacement под old/new image exclusions и post-update
background launcher. Эти части — следующий реальный U3 сценарий, public install off.
Readonly query разработка остаётся отдельной feat/updater-desktop-support-205;
source551b648, full e04471ca/run20261112-175258-b5912126 выполняется из её checkout,
observer69408. Он не подменяет закрытые c3b Windows/UI proofs. Next native source
query должен доказать marker/descriptor/process binding и отсутствие state writes;
prepareExitContract пока null. Не сливать prototype в main как готовую установку.
