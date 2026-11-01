# Два последовательных обновления: следующий вертикальный сценарий

План после Main32; полный сценарий и native proof пока не завершены. Актуальный
прогон находится в [handoff](../../handoff.md). Production worker обновлять для
подготовки этого изолированного теста не требуется.

## Что именно ещё не доказано

Main32 проходит W0 → coordinator A → W1 → keeper K0; W1 через K0 создаёт
coordinator B, затем fixture явно останавливает B до source effects. Root нового
update остаётся Requested до Stop и становится FailedBeforeCutover после Stop.
Это не второй workflow. В следующем сценарии B должен действительно обновить
W1 до W2, а K0 — завершиться после освобождения своего дерева и output readers.

Имена обозначают роли: coordinator A и K0 — один процесс до/после retirement;
coordinator B и K1 — следующий процесс. Новые процессы keeper при retirement
не создаются. Объекты Job/процесса/владения сохраняются в исходном владельце;
SQL rows и архивы не используются для восстановления физического разрешения.

## Последовательность реализации

1. Закрыть Main32 независимым reader, повторным чтением ready files и actual
   cleanup. Сохранять failed runs как failed. Original budgets3s/10s/240s не
   увеличивать; наблюдение того же RPC после потери ответа не повторяет эффект.
2. Добавить opt-in Main33, сохранив Main32 и его explicit Stop как отдельную
   регрессию. Ввести третий clean source pin C: A → B → C. Первый пилот может
   менять только документацию между snapshots, но каждый build/source/manifest
   связывается со своим pin. Не подменять C значением глобального target B.
3. Выделить reusable fixture context: exact SupervisorRecord/private client,
   root/runtime/state paths, current update/request, baseline history и effects
   project. Current modules читают первый supervisor-control.private и требуют
   глобальные counts0/1 в worker_journal_activations: это предположения первого
   поколения, их нельзя переносить на второй запуск. Сохранять immutable
   baseline всех прежних rows; требовать ровно один новый receipt текущего
   update и неизменность прежних, а не ослаблять assertions до count>=1.
4. Feature-gated BootstrapValidation должен передать исходный живой
   SupervisorHandle B в следующий driver, а не повторять launch из сохранённых
   spec/PID. Первый driver уже умеет source/build/artifacts/health/support/drain;
   переиспользовать его шаги через этот handle. До принятого shutdown W1 не
   должен удерживаться в Arc, который сохраняет instance lock. Никакой новый
   публичный mutation RPC для самого native fixture не нужен.
5. Выполнить second source/build/health/drain/shutdown W1 один раз. Observer
   сохраняет каждый accepted command, revision и PID/birth до ожидания ответа.
   После потери ACK — только наблюдение того же owned actor. Backup и runtime
   replacement остаются под теми же физическими/SQL/file guards.
6. До превращения B в K1 подтвердить, что исходный query-only predecessor
   handle наблюдает exit K0. K0 сам ждёт exact W1 exit, пустой original Job и
   завершение обоих readers. Coordinator B не должен находиться в K0 Job или
   task domain. Подтвердить W2 Ready/StateOwned/writer/service/controller/lifetime/
   independent Active, затем retirement B → K1 и normal task через W2.
7. Добавить independent Main33 reader с обязательными negative audits; затем
   один настоящий Windows run в том же stable runtime-test-204 на actual1144.
   На стороне пользователя рабочий worker запущен, desktop не нужен, окон нет.
   После terminal — actual owned cleanup/archive, рабочий worker оставить.

## Какие факты требовать в результате

- Два разных update ID, exact source pins A/B/C, monotonic installation owner
  epochs, immutable request/operation keys и initial journal incarnation.
- Физически наблюдаемые PID/birth A/K0, W1, B/K1, W2. Для каждого live role —
  реальный Job membership, а не сериализованное заявление о нём.
- K0 остаётся живым при B Ready. После W1 exit K0 не завершает B/W2; его Job
  пуст и readers finished до собственного exit. Проверка использует сохранённый
  original handle, без повторного открытия по одному PID.
- B не получает право создать следующий keeper, пока predecessor K0 жив или
  исход его завершения неизвестен. Нельзя считать исчезновение IPC exit proof.
  В каждый момент не больше двух процессов, удерживающих keeper/Job custody;
  coordinator, ещё не ставший keeper, показывается отдельной ролью.
- Две independent Active confirmations и два ровно один раз записанных
  receipt. Старые history/output/request dedup rows неизменны, кроме явно
  контрактных owner epochs и новых transitions. Один deduplicated task effect
  до/после обновления и queued task переживают принятый drain по текущей policy.
- Отдельный nonowned sentinel process переживает managed shutdown/cleanup.
  Fixture guardian управляет только зарегистрированными test descendants.
- Отчёт, ready marker, source archives, test selector и build identities
  связываются независимо; полнота pipeline не выводится из одного Passed=true.

## Что можно вести отдельно

`feat/native-run-report-reader-203`: read-only разбор verified ready reports,
сравнение этапов/build/test durations, связанный список task/PID/role и безопасные
указания после terminal. Не требует новых worker contracts или сетевого exe.
Reader должен отказывать при неполном/изменившемся manifest и не превращать
частичный результат в full pass. Такая ветка слабо пересекается с Main33.

`perf/updater-history-read-203`: только измеренные transaction-local чтения
historical graphs, одинаковые результаты и corruption regressions. Не вводить
cross-transaction grants/cache и не исключать orphan/history checks. Сначала
профиль реального журнала, затем изменение. Это может стать нужно при росте
числа поколений, поскольку B startup уже имеет небольшой запас original10s.

Публичное управление update через CLI/MCP, U2 fault matrix, U3 desktop/tray/
уведомления и U4 установленное самообновление остаются последующими задачами.
Пройденный Main33 сам по себе не включает их и не заменяет release gate.


## Подготовка истории поколений: source only

Подготовлена часть шага3 в native fixture activation_writer/activation_service.
Новая `snapshot_retaining_prior_activations` исключает только activation row
текущего update ID, а все прежние rows включает в тот же readonly SQLite
transaction/digest. Проверка остаётся 0 receipts до writer и ровно1 после него
для текущего update; typed receipt lookup, stale authority rejection и остальные
history/output/policy checks сохранены. Legacy snapshot API продолжает прежний
контракт для существующих отдельных readers.

Portable real-SQLite regression прошёл: synthetic prior/current receipts,
изменение каждого прежнего поля/ID, удаление старой строки, лишняя строка,
NULL update ID, смена schema shape/отсутствующая таблица и точная policy epoch
normalization. Synthetic receipt contents не являются activation proof или
разрешением. Windows target Clippy -D warnings для update_shutdown и
journal_history прошёл. Production code/contracts/schema не менялись.

Изменение НЕ входит в frozen Main32 sourceb0256c3→5c2d618 и не влияет на
running task52dc70f8. Его actual Windows execution ещё не проверено; оно войдёт
в следующий frozen Main33 source с тем же mandatory history test. Остальное
из шага3 (явный supervisor context), шаги4–7 и второй workflow остаются впереди.
