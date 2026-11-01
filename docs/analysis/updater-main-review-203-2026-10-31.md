# Ревью main после продолжения на .204

Сессия2026-10-31, Debian.203. Получен fast-forward `ddb83ef→5f6fec4`:
180 файлов, около19 тысяч добавленных строк. Область ревью — переходы original
owner: V8/mailbox → SQL release → Active → independent confirmation → keeper
retirement → next bootstrap reservation/creation; отдельно native profiles и
последний SQL timing reader. Изучен переданный пользователем console-log в shared.

Controller восстановлен из прежнего сохранённого executable0.2.0/sourcef069,
`.203:1143`, PID4326. Конфиг и firewall не менялись. Actual Info подтвердил
соединение, installed source48/build1793126009319459400, generationfa49e884,
active0, maintenance/recovery errors=null. Native private contracts нового source
не выдаются за поддержку установленного worker: он служит для запуска изолированных
проверок в зарегистрированном snapshot-fixture.

## Что подтвердилось при чтении

- Active выдаётся после same-Store release и typed seal; readonly queries и
  saved receipts не создают владельца или разрешение нового запуска.
- Mailbox удерживает принятый запрос после потери caller; повтор Pending не
  исполняет SQL заново. Продолжение known seal ограничено тремя попытками,
  использует прежние resources/peer и не повторяет release.
- Retirement разделяет закрытие SQLite writer, освобождение всех authority Arc
  и сохранение physical Job. Ошибка закрытия возвращает исходный owner.
- Bootstrap сохраняет original keeper/worker kernel handles, single-attempt
  semantics и отдельные Requested/Intent/Spawned/Ready факты. Unknown Start
  разрешает Observe той же попытки; historical rows не создают процесс.
- TCP library lifecycle test уже ограничен Unix; Cargo binaries из hash paths
  в выбранном native lifecycle profile не выполняют его. Нативная сеть должна
  по-прежнему идти через стабильный runtime-test-204 и actual port1144 checks.

## Исправление: известный COMMIT терялся при последующей ошибке

`UpdateJournal::commit_bootstrap_reservation` подтверждал SQLite COMMIT, затем
проверял directory/authority и перечитывал reservation, и только после этого
возвращал opaque known fact. Ошибка этих проверок уничтожала различие между
неизвестным исходом COMMIT и уже известной успешной записью. Stage оставался
закрытым, поэтому автоматического повторного CreateProcess не происходило;
однако диагностика `knownOriginalCommit=false` и исходные данные восстановления
могли быть неверными.

Теперь known fact создаётся сразу после успешного COMMIT. При последующей ошибке
новый internal failure возвращает его исходному PreparedBootstrapFiles owner
вместе с ошибкой. Existing остаётся данными; фактическая COMMIT error не создаёт
fact. Current directory/epoch/root/readback проверки по-прежнему обязательны;
удержание факта в failure не разрешает Start, повтор SQL или adoption.

Новый regression использует настоящую SQLite transaction и замену owner.lock
pathname в Unix fixture: COMMIT сохраняется, post-check отказывает, known fact
удерживается, current fencing продолжает отказывать. После восстановления только
тестового pathname duplicate возвращает Existing. Deferred-FK regression
дополнен проверкой отсутствия fact при реальной ошибке COMMIT. Bootstrap tests:
23 passed. Полный workspace с обоими update-validation features после исправления:
1084 passed/17 ignored/130 groups, ошибок0.14 Python tests в пяти выбранных
reader/profile наборах, UI typecheck и scaffold344 прошли. Linux и Windows MSVC
workspace/all-target Clippy с обоими validation features/`-D warnings`, fmt и
diff checks прошли. Это ещё не native proof данного исправления. Логи находятся
в `.winbridge/review-2026-10-31`.

## Windows SQL experiment агента .204 завершён на .203

Run`20261031-235244-bd2d8947`, task`808777c9-a912-414d-b80e-14018fd80b22`,
terminal succeeded0. Producer`5f6fec46a71b64a79ed19c14141c68a1ff5689b8`,
archive`winbridge-20261031T235123Z-5f6fec4-d2a1fd33.zip`,
SHA`72b6547c6c0dcd661785f3af6dc361e45163d2f56b4e622d1d92758a107e20b7`,
manifest`6b51f83be20fc1bc1d89b60224ec535724daca8cdcb93ee43755f304404aec6a`.
Exact test с тремя reservations прошёл;2 result files сверены дважды,
7 negative reader audits. Report SHA
`4c3cd246926ffb427769becf6860d4968440b143c3583fdfcf6c69300b22ef2e`.
Times28/22/33ms, включая readback8/9/16ms. Это реальная Windows SQLite работа
с synthetic role history, без live admission/нового coordinator/двух workflows.
Полную стоимость чтения retained actual Main32 journal этот experiment не измеряет.

Локальный run-info:
`.winbridge/update-preparation/bootstrap-sql-20261031-235244-bd2d8947/run-info.json`.
Shared result: `WinBridge/workflow-validation/20261031-235244-bd2d8947/result`.
Log `.winbridge/review-2026-10-31/bootstrap-sql-native-ui.log`.
Installed worker unchanged/idle; окон и сети тестового EXE не было, закрывать
ничего не требуется. Рабочий worker оставить, desktop можно закрыть.
Windows free54,384,631,808→54,382,903,296bytes. Перед следующей локальной сборкой
сохранён `storage-before-build.json`, Debian/shared выше6GiB; очистки не было.
Первый preflight архива без built UI отказал до отправки Windows task. Повторный
экспорт с built UI использовал те же clean sources; guards не ослаблялись.

## Продолжение и независимые ветки

### Дополнительное ревью: known Spawned COMMIT

Во время нового Main32 найден аналогичный случай в
`commit_bootstrap_spawned`: original COMMIT подтверждался, opaque fact создавался,
но ошибка subsequent directory/owner/readback уничтожала его до возврата
`publish_spawned`. Publish-attempt flag уже запрещал replay, поэтому дублирующего
процесса не возникало; исходный caller терял подтверждённый факт записи.

Reservation и Spawned теперь используют общий internal non-Clone/non-Serde
`BootstrapWriteFailure<T>`. Он возвращает acknowledged fact вместе с ошибкой,
а `BootstrapLaunchAttempt` сохраняет его до возврата failure. SQL/current
directory/epoch/receipt/actual child/file checks и single-attempt flags прежние.
Ни historical row, ни COMMIT failure не создают такой fact, owner release всё
ещё требует повторной проверки original known Spawned/current physical state.

Регрессия использует реальный SQLite COMMIT и замену только generated owner.lock
pathname в Unix fixture: после успешной записи fencing отказывает, fact остаётся,
пока underlying original OS lock удерживается. После восстановления fixture
pathname тот же original fact проверяется, новый write/fact по duplicate запрещён.
Deferred-FK actual COMMIT failure отдельно подтверждает отсутствие fact/rollback.
Четыре Spawned tests и полный updater-library394 passed/4 ignored; Linux и MSVC
updater+worker all-target Clippy с обоими validation features/-D warnings passed.
Логи `spawned-review-*` в review directory. Schema19/25 и public install off прежние.

Этот последующий source fix **не входит** в frozen Main32 archives32981f6→df11c57,
task4a8fc185-3027-4b15-9d84-b6e709aa060d. Текущий actual run доказывает только
свой frozen source. [Наблюдение и порядок продолжения](../plans/worker-self-update/main32-bounded-runtime-203-2026-10-31.md).

### Исходная последовательность после первого ревью

Полный Main32 не повторять до новых данных. Actual первый workflow/Active/keeper
у .204 прошёл, следующий bootstrap остановился после reservation COMMIT на expiry
original3s capture, без Start. Новые diagnostics ещё не измеряли actual admission.
`ActiveWorkerBootstrap::require_current` повторно хеширует весь installed set,
включая проверки после keeper query и внутри SQL callbacks. Это вероятный вклад
в expiry сверх измеренных helper pins180ms и synthetic SQL33ms.

Следующий эксперимент — ограниченное параллельное полное хеширование четырёх
runtime images с сохранением прежних path/file identity/content checks, join
всех threads и последовательным fallback при отказе spawn. Измерить serial/parallel
на одинаковом retained native runtime; не менять budgets3s/10s и не заменять hash
на metadata. Затем один новый Main32 с diagnostics и тем же стабильным EXE slot,
после подтверждения cleanup/lease/ownership прежнего прогона. При Unknown outcome
продолжать прежний task/attempt, не создавать ещё один.

Подходящие отдельные ветки: performance/runtime revalidation; объединение build
features/cache reuse в native runner; UI статусов обновления по замороженным DTO.
У этих работ должны быть свои тесты и явные границы файлов. Root/keeper/bootstrap
FSM и изменения journal schema лучше вести последовательно до Main32, затем
разделять по согласованным контрактам. Самостоятельные агенты не запускались.
Public install/future SDK/U2–U4 остаются открытыми.

Для performance создана отдельная ветка `perf/runtime-revalidation-203` и worktree
`/home/user1/winbridge-runtime-perf`. Там подготовлен первый вариант полного
параллельного hash четырёх images с joined scoped threads/serial fallback и
повторной проверкой enclosing directory/manifest. Это пока непроверенный prototype,
в main его нет. После фиксации этого review сначала перенести актуальный main
в ветку, использовать общий `/home/user1/winbridge/target` и выполнять Cargo
последовательно. Дальше проверить failures/panics/fallback/реальное изменение
байтов, измерить serial/parallel на том же retained native runtime, затем решать
о merge. Main32 до новых данных не повторять.
