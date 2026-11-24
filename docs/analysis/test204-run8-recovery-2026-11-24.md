# Восстановление test204 после run8 — 24 ноября 2026

Run8 заменил файлы и подключил worker3417cd88, но не завершил обычное обновление:
root `awaiting_controller`, coordinator `indeterminate`. Наблюдение lifetime
получило10s на два IPC и проверки владения; native trace показывает13.5s.
Вход в lifetime уже был подтверждён. Позднее readonly observation через исходного
supervisor подтвердило тот же worker; повторного V6/start не было.

Попытка первого внешнего FinalizeActivation отклонена до исполнения:
`Original automatic continuation owns this attempt; effects cannot be interleaved`.
Guard сохранён. Root/journals не переписаны; normal success не заявлен.

## Исправление и проверки

3de3dc5b задаёт30s для составного readonly наблюдения lifetime/finalization.
Отдельный IPC остаётся10s, исходные startup/admission/Save/Exit сроки не продлеваются.
Linux88 activation tests и cross Windows MSVC Clippy update/lib прошли.
Предыдущий3417 native full прошёл39 команд и8 origin boundary tests, но ещё
содержал короткое окно наблюдения. Новый ordinary GUI cycle пока не подтверждён.

На Windows построен Standard candidate всех четырёх ролей, production profile.
Exact payload files и readonly identities проверены. Отдельный preview успешно
выполнил fresh initialization и verify-runtime. Worker/Desktop preview не запускал;
он не подтверждает обычное обновление/миграцию.

- Source commit: `3de3dc5bad94802094a7077c46b325c872cdaf13`.
- Source manifest: `a4f499a3a5c203728cfdc260733a24a2aea9d095bb6a012d05f6a00d31381a1a`.
- Candidate report: `cdc71daef0e085a6231001683b6a5304f745805432ff20cf9048a2900a954dab`.
- Local stage: `K:\_proj-26\winbridge\.winbridge\updater\staging\observation-budget-3de3dc5b-204`.
- Shared reports: `WinBridge/updater-observation-budget-204-20261123/candidate`.

## Подготовленный операторский reset

**Ещё не выполнен. Требуется один запуск пользователем вне Windows Job.**
Разрешение пользователя на перенос/очистку runtime-test-204 уже действует.
Повторного согласования каталога не требуется. Это отдельный operator reset
тестового слота; он не обходит coordinator для продолжения/commit обновления.

Из Проводника открыть:

`K:\_proj-26\winbridge\.winbridge\updater\staging\reset-test204-run8-3de3dc5b-v3\Recover TEST .204 and start launcher.lnk`

Ярлык запускает conhost→pwsh→проверенный сценарий. Execute проверяет, что сам
находится вне Job; автоматического breakaway/COM escape нет. Скрипт завершит
только закреплённого владельца неудачного TEST update. Его KillOnClose завершает
owned Job; затем требуются подтверждённые exit worker/conhost и пустота Job.
После этого завершается старый TEST launcher, проверяются exclusive locks/обе
БД, и весь runtime переносится в архив. Новая установка создаётся из проверенного
candidate; затем в той же независимой консоли запускается slot204 launcher.
Рабочий runtime и worker на1143 не меняются. Desktop не запускается, звука нет.

Ожидаемые закреплённые процессы:

- supervisor22204, birth134399670390939633;
- worker4384, birth134399677785529429;
- его conhost5140, birth134399677805354057, parent4384;
- launcher18968, birth134399328636235330.

Проверяются paths/SHA-256, update/launch/installation/scope, настоящий состав Job
и instance/node/controller конфигурации. Неизвестный процесс запрещает reset.
Первый inspect остановился на дополнительном conhost; его принадлежность затем
подтверждена отдельно. V3 inspect прошёл без эффектов, actual Job members4384/5140.

- Recovery script SHA-256: `7c7f6e4eff08c0ff4ea414ac169cff1afb5bb78e4defc9bbb2394c2767a1d6b1`.
- Plan SHA-256: `86eae13e66c6bc333e532d5ca582f80f106dd41c57aa27b17888428f2147aebb`.
- Immutable delivery: `WinBridge/updater-observation-budget-204-20261123/recovery-v3`.
- Archive destination: `K:\_proj-26\winbridge\.winbridge\updater\archives\runtime-test-204-uncommitted-run8-3de3dc5b`.

Reset intent создаётся перед первым stop. При ошибке/неизвестном исходе повтор
того же ярлыка запрещён: сохранить окно/журналы и разбирать тот же plan. Архив
сохраняет незавершённые журналы как есть, без фиктивного committed/aborted.

## Дальше

После `WinBridge test launcher ready`, slot204 и .204:1144 — подтвердить новый PID,
outside-Job, свежие installation/incarnation и cold start. Затем обычный full GUI
Save/Exit→whole-state restore→tray/quit→keeper stop и settings rejection.
Старые run9/run10 wrappers с базой3417/8d2fae05 не использовать.

Локальные квитанции — `.winbridge/review-204-2026-11-23/`:
`prepare-test204-recovery-v3.log`, `preview-initialize-observation-baseline.log`,
`build-observation-baseline.log`, `run8-observe-original-lifetime.log`,
`read-run8-finalization-refusal.log`. Все содержат фактические исходы, не обещание
успеха следующего прогона.
