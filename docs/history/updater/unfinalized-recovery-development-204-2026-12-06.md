# История подготовки восстановления .204 — 5–6 декабря 2026

Это последовательные записи разработки до запуска нативной приёмки. Пометки
«ещё не выполнялся» и «выполняется» ниже относятся к моменту этих записей.
Текущее состояние: [handoff](../../handoff.md).

## Уточнение native acceptance — 6 декабря 2026

После старта full изменён ТОЛЬКО ignored integration test
`apps/worker/tests/update_shutdown.rs`: новый rollback вызывается отдельным
Standard `oldImages/winbridge-worker.exe` через реальный CLI, с сохранением
stdout/stderr/exitcode в recovery-cli.json. Production/runtime код, frontend,
протокол и check profile относительно024ffbeb не менялись. MSVC check entry
passed. Full024 наблюдать до terminal; для native gate экспортировать новый
чистый ZIP с этой поправкой и built UI. Не повторять component full ради этой
замены test invocation; native full-candidate gate собирает и выполняет новый
Standard EXE. Обновить подготовленный local template по новым archive/source
pins и instance ID до отправки launcher package. Template пока не исполнялся.

## Продолжается full validation recovery — 6 декабря 2026

Ветка `feat/unfinalized-activation-rollback-204`, executable inputs024ffbeb.
Windows full run `20261206-090423-884d399e`, task
`68593f6d-ad68-4a54-a85a-e42f3181f98a`, выполняется через прежний TEST204.
Наблюдать ту же task через
`.winbridge/updater-dev/20261206-090423-884d399e/accepted-run-info.json`;
повторный submit не нужен. Это full component gate, не Main33 и не установка.
Frozen ZIP `WinBridge/unfinalized-recovery-204-20261206/full-sources/`
`winbridge-20261206T090354Z-024ffbe-ea3802d2.zip`, archiveSHA
`d15b8ecfdb2264d1b0db7bcd34ba3f2399c5271b583f0a036d0ded4521888cf7`,
manifestSHA `03860458c7034432872851ee1a827430f0d1c2e3febfe22005d90568c81c5efb`.

После full: освободить TEST204 только через launcher Stop исходного run1
и проверенный выход worker18224; сохранить свежий Standard TEST целиком в
updater archives, не очищая Windows validation directories. Заменить TEST
controller1144 на отдельный fixture controller с workerNodeIdshutdown-main-test.
Запустить новый explicit UnfinalizedRollbackGate через independent launcher
service package на stable EXE runtime-test-204. Подготовлен, но НЕ выполнялся
локальный `.winbridge/session-204-20261205/native-unfinalized-gate-template.ps1`.
Его mandatory FullReportPath/SHA надо закрепить по успешному full report и
убрать param из create-only run.ps1 service package. Перед Windows действием
перепроверить ownership/identities. Старый TEST controller5211/exec67242 ещё
запущен; service launcher13204 и client16836 прежние. Рабочие10788/20784 не
останавливались. Перед reuse/restoration TEST slot требуется native retirement
receipt с подтверждёнными выходами всех owned Jobs.

Recovery fixture читает startup budget из исходной сохранённой activation,
не задаёт его заново и наследует lifetime проверку после исходного deadline.
Ожидание до исходного deadline в этом явном native gate преднамеренное.
Он не продлевает сохранённый permit. Прежнее test-only число600s не задавало
actual admission budget; это несовпадение исправлено до native запуска.
После rollback сверяет все таблицы кроме двух изменённых lease/command tables,
проверяет неизменный current authority и успешный cold Worker::open_file.
Native execution/connection и новая fixture после recovery ещё не приняты.

## Native readonly inspect принят — 6 декабря 2026

Windows updater-dev `20261206-084849-34a19e29` на c3e3edeb прошёл24 команды.
Report SHA256 `e7bf51d698e357d55019a2f2ed25b14ed1fdbee60a63f2523154209263830966`.
Windows free before/after93146689536/92831203328 bytes; Debian перед full14948253696 bytes.
Отдельная task `d92ee1de-a481-4fd2-b58f-fc7a54327123` успешно выполнила
`inspect-unfinalized-recovery` на рабочем root85cfc886. Подтверждены
AwaitingController, отсутствие всех finalization decisions и совпадение user data
с final backup; current authority epoch36, incarnation48f843d5, fingerprint
be233cdda0f8cb5dea408be9a29ba25ae82b1ef9f473407667246e8cb815293a.
Supervisor10788/birth134409848324007311 и worker20784/birth134409858298643121
живы. Original worker завершён. Inspect ничего не записывал и не выдавал permit.
Inspector SHA2569ad5808b2209ec45a983560114f81290269389ae7e2413120d6221c6de8125f7.

## Экспериментальный native recovery route — 6 декабря 2026

В ветке добавлен отдельный worker CLI `rollback-unfinalized-standard`.
Обычный `rollback-interrupted-standard` сохраняет отказ после activation.
Новый путь несёт confirmed writer через оба заново проверяемых owner lock,
требует завершения original worker/supervisor/current receiver, exclusive
instance lock и пустых execution domains. Сверяет все данные с final backup,
сохраняет CURRENT DB/header/activation history, освобождает только исходный
worker update lease, сохраняет новый updater journal и возвращает подготовленный
idle checkpoint с текущим fencing/cursor. Автозапуска worker нет.

Добавлен отдельный ignored native test и явный PowerShell selector
`-UnfinalizedRollbackGate -StandardRollbackFixture -RollbackBaselineArchivePath`.
Это schema27 Standard/lifetime prefix, отказ прежнего rollback, новое
восстановление и проверка неизменного текущего authority. Исторические Main27
и Main33 selectors не расширены. MSVC check worker/updater и нового integration
entry passed; host rollback5passed. **Native recovery ещё не выполнялся**;
в main не слито, рабочие процессы не останавливались. Следующий этап — full
компоненты и отдельный native gate на освобождённом TEST204 stable slot через
launcher, затем ревью до рабочего восстановления.

## Readonly recovery inspect — 6 декабря 2026

В той же экспериментальной ветке добавлен Windows CLI
`--config PATH journal inspect-unfinalized-recovery UPDATE_ID`. Он читает
исходный typed lifetime/writer graph и требует AwaitingController, неизменного
owner/epoch и отсутствия всех finalization intents/records/history. Затем
сверяет CURRENT journal с final backup через metadata validator. Inspect
не берёт owner lock, не выдаёт permit, не останавливает процессы и не меняет
базы. Состояние процессов в JSON — наблюдение, не разрешение на восстановление.
Host rollback suite: 5 passed; MSVC cargo check passed. Native inspect ещё
не выполнялся; executable recovery route ещё не готов.

## Новый этап восстановления — 6 декабря 2026

Timeout fix принят в main (`7befb2d9`, executable inputs `070fa9b4`):
120s capture/60s test exit, Windows updater-dev24 commands и native652passed.
Текущий source26 supervisor в Windows не менялся; последняя readonly проверка
`cce49f7c-47cd-4bdb-b984-e02f48d9c570` снова подтвердила его failure и живые
PID10788/20784. Start/повтор финализации и остановка этих процессов не выдавались.

Разработка продолжена отдельно в `feat/unfinalized-activation-rollback-204`.
Первый компонент — readonly проверка worker journal после неподтверждённой
финализации: `runtime_replacement/rollback/unfinalized.rs`. Она сверяет header
по source/confirmed writer fingerprints, resource policy без изменений кроме
подтверждённого epoch и ровно одну новую запись writer activation. Схема,
остальная activation history, все прочие таблицы и output должны совпасть с
final backup. Старый require_same_journal продолжает полную сверку без исключений.
Новые проверки ничего не записывают, не возвращают authority назад и не создают
permit/OS ownership. Обычный pre-activation rollback не расширен.

Два targeted unit-теста прошли: допустимый переход и отсутствие записи в header;
отказы при изменении задач/output/policy/epoch/activation receipt или при
добавлении посторонней activation. Перед сборкой Debian14974918656 bytes,
Windows K:93247594496 bytes. Это только тестируемый компонент будущей recovery,
не готовая операция и не native приёмка. В main не переносить как готовое recovery.

Далее: связать проверки с typed исходным updater graph и отсутствием любого
finalization intent/decision, owner/worker identity и подтверждённым выходом
owned процессов/Jobs. Добавить отдельный native inspect/rollback route, сохранив
CURRENT journal authority и current DB, затем проверить Windows fixture этого
prefix перед рабочим восстановлением. Сначала подготовить reviewable inspect
для текущей живой попытки; никакой ручной правки guard/epoch или восстановления
старой task DB. После восстановления собрать/принять Standard с120s как исходный
updater и завершить реальный цикл обновления. Работа по активной цели продолжается.

## Продолжение после разрешения увеличивать таймауты — 5 декабря 2026

Пользователь разрешил самостоятельно увеличивать необходимые таймауты и отложить
оптимизацию до рабочего цикла. Эта инструкция записана в AGENTS.md и отменяет
прежнее требование сохранять10s. В ветке `fix/finalization-time-budget-204`:
`6781784c` увеличивает capture до120s с сохранением исходной точки отсчёта,
проверок процесса/Job, owner/epoch и журнала. Новый тест проверяет медленный
допуск и конечный срок. Debian updater-dev прошёл21 команду, unit suite633
passed/5ignored; отчёт `.winbridge/updater-dev/local-20261205-190436-7b946549`.

Первый Windows run `20261206-000748-e92d9795`, task
`2e4a28a1-11ce-490f-a337-b871e1f6cf6a`, завершёнfailed/exit1. Native unit suite:
651 passed/1 failed/37 ignored. Ошибка в тестовом helper `stopped`: после Stop
ACK с phaseStopped ожидание фактического выхода процесса ограничивалось5s.
`070fa9b4` увеличивает только это тестовое ожидание до60s, сохраняя проверку
actual exit. Оба child процесса prebuilt pair завершены по runner receipt;
повтор выполняется из нового чистого архива `070fa9b4`, а не replay старой task.
Повтор `20261206-002334-dc08f2c9`, task `89b93797-1166-49b2-bc8f-dc176e31a588`,
прошёл:24 команды, native updater652passed/0failed/37ignored. Проверены61 файла,
report SHA256 `7c08b89e6c7c76780090546578730679ac77e173a4396fb7225980e72c00467e`.
Свободно Windows до/после94096179200/93240205312 bytes. Отчёт в
`WinBridge/updater-dev/20261206-002334-dc08f2c9/result`.
Целевая Debian проверка изменённого stop helper также passed. Ревью: const
используется одновременно моделью admission и monotonic factory, исходный capture
не продлевается; actual process exit, owner/epoch и data gates сохранены.
Изменения принимаются в main. Это updater-dev, не Main33 и не runtime установка.

Текущая рабочая попытка по-прежнему indeterminate: старый живой supervisor26
содержит10s и уже перешёл FinalizationPrepareFailed. Новый EXE не меняет его
память и не возобновляет этот этап. Следующий этап после приёмки timeout fix —
узкое восстановление незафинализированной activation с сохранением CURRENT DB.
Readonly сравнение `716bedc1-52f8-461a-bf40-671a40ba2a8f` с исходным final
state-backup `state-backup-bf745432-9623-4d6c-ad43-1d1615eb1d65.sqlite`:
21 таблица совпала полностью; изменились journal_authority, resource_policy,
worker_journal_activations. Это служебный переход activation, но не основание
пропускать authority проверки: обычный pre-activation rollback неприменим.
Для recovery проверять новые metadata по их typed writer/lifetime receipts;
не возвращать старую task DB и не править epochs/guard вручную.


## Снимок handoff во время native gate (уже завершён)

Состояния процессов и будущие действия в следующем снимке исторические.
Итог — [native acceptance](../../validation/unfinalized-recovery-204-2026-12-06.md).

## Native recovery gate выполняется — 6 декабря 2026

Full component run `20261206-090423-884d399e` на024ffbeb PASSED42 команды.
Report SHA256 `f5a52b8b65a11decbc355eebf8294156eafe8e824190cc7df7fef4b4e92556b8`;
Windows free before/after92722642944/92181286912 bytes. Это component full,
не Main33. Последующие изменения runtime кода отсутствуют; изменён ignored
integration test (Standard CLI и чтение actual admitted budget).

Native source d190db41: ZIP `WinBridge/unfinalized-recovery-204-20261206/`
`native-final-sources/winbridge-20261206T091735Z-d190db4-49fe8d91.zip`,
archiveSHA `ab0fd07fc133e3e78234753f6acb2e8c61cac19236b23e3806466c1a3142ad5d`,
manifestSHA `b2892a49ee1e79f17523d393e4a8c7b05eb3de3bc9bb8ca2c6810d2d5bd1bb75`.
Native stage `K:\_proj-26\winbridge\.winbridge\updater\staging\unfinalized-gate-204-d190db4`.
Target — прежний Standard1cb source/archive pins ниже в handoff.

Launcher service operation `ff70db2e-b80f-418c-844b-6fdf564af523`, PID6124,
выполняется. ManifestSHA `e4f24b83a7b35072e3b8694a9efd0918bcead14aac44c93f110553da4a99c774`.
Наблюдать `.winbridge/session-204-20261205/native-unfinalized-gate.dispatch.json`
через observe-service.py; НЕ отправлять пакет/Start повторно. Он сохранил обе
TEST DB через consistent backup с explicit close/integrity check, подтвердил
Stop run1/PID18224 и архивировал TEST в
`K:\_proj-26\winbridge\.winbridge\updater\archives\test-204-before-unfinalized-d190db4`.
Пакет выполняет explicit UnfinalizedRollbackGate; исходный Standard set собран.
Текущая установка рабочего WinBridge и PID10788/20784 не менялись.
Старый independent monitor297f2628 подтверждён exited/exit1 по своему3600s budget.

TEST controller5211 штатно остановлен. Первый fixture controller21704
имел ошибочный instanceId и отвергал worker; он штатно остановлен. Новая
точная пара: config `.winbridge/uf204-d190/controller-native-pair.json`,
instanceunfinalized-recovery-204-d190db4, workerNodeIdshutdown-main-test,
exec40118, generationedfbf577-80dd-4a85-974e-4c8a41e048d0. State dir0700.
Actual connection подтверждена: session85e39c60-72be-4659-8fd0-4c34dc13167d,
worker generation9c86a9bf-1c86-40fa-8c4d-59b0f9c95f0a; тот же native Main
прошёл00-controller-preflight и01-baseline без перезапуска/продления окна.
Production controller4918/exec50259 остаётся1143. После native gate проверить
все retirement receipts/Jobs перед reuse слота; восстановить сохранённый TEST
и controller v2, запустить новый launcher run и сверить историю по snapshots
`test-worker-before.sqlite`/`test-updater-before.sqlite` в native stage, затем
новую fixture. Native reports публикуются create-only в
`WinBridge/unfinalized-recovery-204-20261206/native-result-d190db4`.
Рабочий rollback ещё НЕ запускался. Native Main PID12280 уже прошёл
replacement5/5 и StateOwned того же receiver; service operation6124 ещё running.
Наблюдение/ожидание не означает разрешение повторить Start или reuse слота.

Для следующего шага подготовлены, но НЕ отправлялись:
`.winbridge/session-204-20261205/restore-test-after-native-template.ps1`
(ReadySha256 закрепить только после успешного native report.ready;
требует complete archive и повторных OS Job-empty проверок; новый cold run2)
и `verify-test-history-after-native.py` (сравнивает прежние records/events/output
с consistent TEST snapshot, не подменяет DB). После terminal native сначала
проверить результат и все cleanup receipts, переключить только fixture
controller22112/exec40118 обратно на исходный config v2 и отправить create-only
restore package через launcher. Новый TEST run2 затем наблюдать до connection,
fixture и сверки истории. Native архивы остаются только историей, не custody.
Active goal продолжается.

