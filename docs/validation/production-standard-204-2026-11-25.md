# Ordinary production Standard: fixed2de → main226d

25 ноября2026, .204. **Первое обычное production обновление прошло** через
Debian operator, без разовой замены файлов. Проверенный main ZIP содержит
code226d943a: последующий коммит358028d6 менял только документацию и правильно
не меняет identity экспортируемого кода. Manifest6bda436e..., built UI присутствует.

Root0ddcbe42-885e-49f3-8463-953226b2d7b8, key standard-e51ef5c8-8c14-49c3-9e80-f4a6c8d83f1d,
state `.winbridge/installed-updates/1a460915-011a-40ad-9578-26b04cbe4878/state.json`.
Новый worker20320, generation5d7f6da3-1ad3-4c5e-b4b8-07ebd35af25e,
actual .204:1143 connected, root committed/worker_confirmed/keeper.
Original instance/journal incarnation48f843d5 и config df72ab30... сохранены.

Independent runner — test launcher2948/run14/worker2672, source2de/context7032e8c9,
port1144. Он остаётся доступен при замене target worker. Generated fixture policy
временно direct=true; перед завершением остановить owned run14 и вернуть исходный
config байт в байт из `production-standard-runner-204-20261125` (SHAc00c690e...).

## Сохранность данных

До Start readonly snapshot transaction закрепила hash **каждой** строки tasks
и output:588 задач,5532 output rows,4,894,598 bytes. После обновления все исходные
строки и bytes совпали; это не проверка только нескольких выбранных task IDs.
Метаданные/контрольные hashes сохранены локально на Windows, содержимое пользовательского
вывода не публиковалось в shared. Новая задача4ad95faf-2fa6-4d4b-b81e-1c494517fa08
прошла и сохранила126 bytes UTF-8, SHA256
a9a2e66a03b8d0382ebc83b543768667f8bcaf375ec7f8541b46ff8252868c96.
Её сохранность после возврата версии ещё требуется подтвердить.

## Время

Native stages суммарно841,848s (≈14min02s). Самые долгие:

| Этап | Секунды |
| --- | ---: |
| Сборка candidate | 182,756 |
| Замена runtime files | 136,723 |
| Drain | 73,019 |
| Вход в resident lifetime | 49,750 |
| Запуск local service | 43,418 |
| Подготовка source | 37,014 |
| Проверка candidate health | 37,315 |
| Проверка production support | 35,182 |

Полный список — shared `WinBridge/production-standard-204-20261125/forward-stage-times.json`.
Замеры показывают значительное время вне компилятора; причина каждой проверки
пока не профилирована. Нельзя приписывать всё замедление размеру истории без измерений.
GUI не открывался; Main33/full GUI здесь не повторялись.

## Ревью: self-hosted возврат выявил contention bug

Следующая попытка226d→2de через **тот же** production runner отказала до root/helper/
build и изменения source/runtime: `Bootstrap execution domain busy/poisoned`.
State `.winbridge/installed-updates/2c01fd34-fa5e-4322-982e-81a0040e8c6c/state.json`,
key standard-323e9a3f-b83a-4f58-9625-c16d40399c0a.
Independent runner проверил отсутствие root/helper-start и штатно отправил
native update-abort того же key. Native подтвердил aborted, root=null,
рабочий226d/root0ddcbe42 не менялся. Это **не** успешный возврат версии; Start не повторять.

Причина в коде: transient WouldBlock для execution-domain/runtime/mode/recovery
mutex превращался в Invalid; повторялась только конкуренция Store. Занятый
execution domain на admission уже разрешён, ожидать завершения всех задач здесь
не нужно. Подготовка теперь различает Busy и poisoned, повторяет только Busy с
прежним bounded2s staging wait и заново проверяет исходный Active owner. Остаточный
250ms staging wait заменён тем же общим budget. FS prepare checkpoints используют
staging-путь. SQL-bound callbacks сохраняют однократные try_lock, без ожидания.

Ветка `fix/active-bootstrap-contention-204`. Linux worker198 passed/3 ignored,
включая4 новых concurrency/poison/budget/authority regression tests.
MSVC Clippy проверяет Windows-код без bundled feature; для bundled cross в Debian
нет lib.exe. Actual bundled Windows12 tests прошли на sourceb48f16e1, task5f73f139,
80,931s whole command, tests1,56s; report `bootstrap-contention-native-report.json`.
Self-hosted приёмка исправления ещё нужна. Оно не меняет DTO/schema, не отключает owner/domain/Job checks и не
продлевает updater startup grants. Старый worker226d сам этого исправления не
содержит: первую доставку делать через независимый runner, затем повторить
self-hosted сценарий с новым key после подтверждённого abort прежнего.


## CPU после успешного обновления

Независимый runner измерил worker20320 и keeper19152 по закреплённым birth/handles
за10,045s до старта compiler и нового native update. Worker:
7515,625ms CPU,74,816% одного ядра; keeper0ms. Высокая загрузка worker воспроизведена.
Позднейший census обнаружил Desktop12700 (создан00:57:19UTC): native failure
presentation сам запустил tray по notifyDesktopInTray=true после первого отказа.
Пробник не снимал Desktop census на границах интервала, поэтому этот результат
не доказывает изолированный idle без Desktop. Очереди проверены отдельно: tasks
только terminal, imports/workflows/applications пусты, четыре update leases released.
Нужно повторить CPU с census на обеих границах после спокойного состояния.
Этот замер не разделяет scheduler/watchdog/Store pin проверки и не доказывает
их связь с domain mutex contention. Следующий точечный профиль — после рабочего
self-hosted install. Сырые counters — `production-idle-after-main.json` в shared.


## Доставка contention fix в production: подтверждена

Root2295a578-7f86-4ca5-9645-8d78bf23dcb0, statefeff859a... завершён succeeded.
Sourceb48f16e1, worker5068/generation71ef4aba..., keeper22452;
actual .204:1143 connected, committed/worker_confirmed, activeUpdateId=null.
Все588 исходных tasks/5532 rows/4,894,598 bytes совпали, current592 tasks.
Новая4ad95faf также совпала целиком по TaskRecord,126 bytes иSHAa9a2e66a....
Native Save/Exit закрыл Desktop перед cutover. Independent runner доставил fix
старому actor; bootstrap наблюдался journal-only без Worker Info contention.
Self-hosted приёмка нового actor ещё впереди, как и совместимый возврат/cold.

Shared `bootstrap-fix-stage-times.json`: building145,685s; replacement139,629s;
drain96,027s; local-service56,520s; resident58,552s. Это сумма native этапов,
не длительность всех операторских probes. Source/schema/ownership checks сохранены.


## Self-hosted b48 →226d: отказ, не успешный rollback

Root9038f0f0-4134-4e7d-8592-ae0c4e7dccbd Requested0, key8ff52d48,
operator state3c2da7e9... needs-inspection: `Bootstrap execution domain busy`.
Worker5068/b48 остаётся working. Native abort taskbd3f694d **отказал**:
`No acknowledged original supervisor; preserve bootstrap/helper custody`.
Это не aborted: сохранить исходные объекты/журнал, не запускать новый key.
Ревью нашло оставшиеся single try-lock checks до/после readonly keeper discovery.
Follow-up использует существующий bounded2s retry только там, сохраняет
SQL nonblocking callbacks и capture.require_current после ожидания.
Linux11 focused tests, Windows all-targets Clippy и fmt прошли; actual Windows
follow-up/восстановление текущей попытки ещё не подтверждены.

PID5068 — actual management worker, PID28212 принадлежал отдельному
verify-runtime inspector. Последний подтверждает файлы/identity и не является
PID обслуживающего controller процесса.

Readonly SQL уточнение (tasks4b877d60/ec84ba66): reservation=1,
supervisor phase=intent, receipt только intent. Поэтому Requested0 и отказ abort
не означают, что keeper не мог получить Start; нужен actual original attempt.
Дополнительный bounded keeper-checkpoint retry не объявляется исправлением
этого конкретного post-reservation отказа. Management follow-up также сохраняет
существующие bounded traces/phase/startAttempted в bootstrap-failure.json и
различает admission/publish-spawned/release-owner в ошибке. Новых grant/replay нет.

Follow-up full worker lib:198 passed/3 ignored (33,77s); MSVC all-targets
Clippy21,43s, fmt passed. Review: retry bounded и вне SQL; post-probe capture
проверяет исходный expiry; diagnostic write не подменяет исходную ошибку.
Readonly process census taskccb6ecbd: только production5068/keeper22452 и TEST2672;
нового supervisor на момент census нет. Это не историческое доказательство
отсутствия CreateProcess. Нативное восстановление исходного9038 пока не сделано.
