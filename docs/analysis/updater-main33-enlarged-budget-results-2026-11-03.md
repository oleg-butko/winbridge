# Main33 с6s/20s: время и следующий найденный отказ

2026-11-03/.204. Пользователь разрешил перенос10 entries, затем полный прогон.
Перенос [выполнен и проверен](updater-main33-conservation-70dcd425-2026-11-03.md).
Новый Main33 task `1a66bebe-539e-4518-ba9f-ae36dd38905a`,
run `20261103-122619-c91db5eb`, A420a0ad/B31cefb7/Ccc4163e,
worker19/updater25. Итог **failed1**, полный успех двух workflow не заявляется.
69 commands;68 completed commands passed, last main test failed101.
111 report files проверены twice; report SHA
`ba434b9c2a81c845dc87533424c5cdc33f28113c4fde6ccb41300752344c7e94`.

## Неперекрывающиеся времена

Worker journal started1793708780787→finished1793711001486ms:
**2220699ms =37min0.699s**. Внутренние интервалы из command startedAt/elapsedMs:

| Часть | Время |
| --- | ---: |
| Предварительные проверки, включая3 service checks |13min10.219s|
| Сборка исходного Windows комплекта |2min41.519s|
| Отдельный production-v19 refusal |4min31.651s|
| Основной Main33 |15min28.979s|
| Подготовка, промежутки и завершение/архивирование |1min8.331s|

Command window35min58.065s; сумма command elapsed35min52.368s, gaps5.697s.
Логи Cargo сообщают662.280s до начала test bodies и63.000s внутри них.
Это неполные/пересекающиеся наблюдения, не отдельные части, которые можно
прибавить к таблице. Test body Main33 уже включает сборки B и helper C.
В частности helper C собран63s, а outer Cargo до старта основного test body0.91s.

Неперекрывающиеся `main_fixture` marks:

| Этап | Seconds |
| --- | ---: |
| Setup |11.114|
| Baseline/preimages/source/candidate build/health/drain до old exit |253.611|
| Backup |7.917|
| Runtime preparation |26.962|
| Shutdown audit |2.054|
| Replacement пяти файлов |125.948|
| Activation entry |144.272|
| Controller confirmation |31.846|
| Lifetime, включая ожидание исходного deadline |109.202|
| Resident connection |27.880|
| Finalization |27.413|
| Keeper |11.280|
| Helper C, новый bootstrap, baseline/preimages второго workflow до ошибки |134.866|

В activation Ready68939ms/StateOwned85490ms.240s не исчерпаны.
Lifetime намеренно проверяет работу после исходного срока; этот интервал не
означает, что процесс109s только запускался. Остальные интервалы включают
проверки/IPC/SQL; их внутренняя детализация ограничена имеющимися marks.
Сумма main_fixture914.375s меньше927.760s test body: вне этого scope остаются
подготовка/завершение оболочки теста. Не подменять одно время другим.

## Старый отказ устранён, обнаружен следующий

`None-bootstrap-observed.json`: passed=true, восемь фаз до ready_confirmed/handoff.
Original prepared1793710921350, immutable expiry1793710941350 (**20s**),
Ready1793710929497 (**8.147s**), Active1793710931980 (**10.630s**).
Actual coordinator PID19076, sourceC; это подтверждение нового V2 bootstrap,
а не только synthetic probe. Ready и Active — разные этапы. Нельзя утверждать,
что именно Ready в этом новом запуске потребовал10.63s: в старом запуске до
Ready не хватило10s, а здесь также действуют source/SQL ускорения.

Новый отказ: второй workflow прошёл baseline/preimages и упёрся в03-source:
`Another update startup guard exists; preserve it and reconcile`.
Первый WorkerUpdateLease уже Released, но `worker-update-guard.json` всё ещё
содержит его spec. Обычный write_guard справедливо отказывает другому update.
Guard вручную не удаляли и первый SQL release не повторяли.

Исправление: только original in-process Active seal с exact Released lease,
текущими generation/context/authority и живым original keeper разрешает
атомарно заменить **свой** старый guard новым. Файл staging сначала CreateNew+
sync_all, затем recheck old guard и atomic rename; барьер не исчезает между
операциями. Следующая SQL acceptance выполняется после записи барьера; если
SQL отказан, новый guard остаётся и блокирует cold startup, exact retry допустим.
Pending/сохранённый SQL receipt/foreign guard не дают такого права.
Проверки:166 worker lib tests passed/3 ignored (включая4 новые регрессии),
5 coordination tests passed/2 native-reference-only ignored. Linux all-target
Clippy (bundled-sqlite,update-validation) и Windows MSVC all-target Clippy
(update-validation) passed. Actual Windows bundled guard regression PASSED (см. ниже).
Полный Main33 после исправления ещё не запускался.

## Завершение текущего native run

В отличие от предыдущей попытки, original native cleanup подтверждён:
`main33-runtime-retirement.json` nativeExitConfirmed=true, executionBodyCompleted=false,
archivalOnly=true; исходные activation/guardian/sentinel Jobs и readers завершены.
Runtime автоматически сохранён штатным archive API,10 entries, plan SHA
`460a9a63cf6234283afc67d74ed70b12812dd7d7bdb9ce6a8f4c81ecea949701`.
Reservation22ffb533-50f6-456f-a1d1-57138c392eed.
Missing later second-workflow exports честно отмечены в error; они не созданы
задним числом.111 доступных files остаются checksum-bound partial failed evidence.
Рабочий installed source48/genfa49 unchanged/connected/idle0/errors=null.
Test windows не было; оставить только обычный worker запущенным.
Windows available33084747776→30604169216bytes; Debian перед запуском8.07GiB.
Старый Start не повторять; следующая проверка — новая attempt после fix review.


## Native проверка исправления guard

Clean source09f355d3726d8cb70393d55a08670bfd3aae2564,
archive SHA60c219fd73666e8ea98ff3282a77dfb0a8a8134f62ce4a601a21e0f008ccdfde.
Task19ef2919-c5ae-428c-9bd4-e60f4bbcb096 succeeded0,
run guard-rotation-20261103-132349-038ef4cf.4 tests passed7.01s,
Cargo86s/whole command94.764s. Реальные Windows rename/файлы/SQLite/local IPC,
synthetic runtime/keeper metadata; это не новый full Main33 или actual V8 proof.
2 ready files verified twice; report SHA
96d8aac2bfd410e9ca10ab2e8743cac7a42337c4d3117f0c5148df023931dbdd.
Два предыдущих wrapper tasks отказались до staging/build при обходе FileInfo/
DirectoryInfo; исправлен только preflight script. Никакого Start повторно не было.
Normal installed build/gen/context unchanged/connected/idle0; port1144 listener
fixture закрыт, observer/controller завершились. Окон/network test не было.
Слот source48 не обновлялся. Full Main33 после guard fix **ещё не повторён**.
Следующий шаг — новый clean A/B/C Main33 из кода09f355d или новее; предыдущий
архив сохранять. Разрешение на обычный повтор тестирования уже есть; новая
ручная консервация не нужна: в этой попытке native retirement+archive прошли.
