# Build identity и отдельные compiler caches

2026-11-03/.204. Пользователь разрешил существенный рефакторинг ради ускорения
прогонов и отдельно подтвердил исключение документации из сборочных исходников.
Три старых target дерева удалены пользователем. Runtime updater functional work
не расширять; сохранять current guards/source verification и installed worker.

1. Исключить docs/Markdown из build snapshots и source dirty/revision computation.
   Документы остаются в Git. Docs-only edit/commit не меняют code identity.
2. Вынести compiled identity из protocol; DTO и executable artifact-query contract
   сохранить. Проверять identity конкретного EXE и изменённые входы, без fake clean.
3. Создавать cache/validation-v1 с независимыми tests/runtime/desktop targets и
   отдельными locks/ownership marker. Новый cache может быть пустым. Воспроизводимые
   build данные не смешиваются с runtime/state/reports. Legacy saved paths не менять.
4. Измерить unchanged/docs-only/Rust-edit cases: wall clock, Cargo fresh/rebuilt
   packages и raw logs. Cold setup учитывать отдельно от warm измерений.
5. Linux/Windows checks, actual Windows build/test и UI/contract compatibility;
   обновить handoff/roadmap фактическими результатами. Не заявлять full updater success.

Архитектурный критерий: изменения только документации не запускают компиляцию.
Изменение Rust DTO пересобирает необходимых consumers; подмена build input не
остаётся clean. Перемещение cache само по себе не доказывает ускорения компиляции.

## Linux A/B: фактический результат

2026-11-03, baseline `0b8b140`, отдельная Git fixture, одинаковый Cargo target,
`CARGO_INCREMENTAL=0`, actual `cargo build -p winbridge-controller --locked --offline`.
Cold/setup учитывается отдельно:35.627s baseline и32.894s candidate; третьесторонние
зависимости уже были в target. Это не сравнение полностью пустых caches.

| Случай | До, s | После, s | Пересобрано целей до → после |
| --- | ---: | ---: | ---: |
| Без изменений |35.653|0.205|7 →0|
| Правка README |33.292|0.204|7 →0|
| Docs-only commit |32.920|0.199|7 →0|
| Rust-изменение другого модуля |34.586|2.341|7 →3|

Последние3 цели: metadata library, controller facade и executable. Protocol,
core, platform, transport и большой controller runtime не пересобирались.
Исходные JSON Cargo fresh flags, stderr и source digest сохранены в
`.winbridge/build-optimization-2026-11-03/identity-ab/`; воспроизведение:
`python3 scripts/benchmark-build-identity.py --baseline 0b8b140 --output-directory NEW_DIR --target-directory target`.
Это измерение Linux controller build, не ускорение полного Windows Main33.

Windows filesystem probe: два task `05bc5d3f`/`3e39165b` succeeded0. Проверены
инициализация пустого cache, отдельный занятый lease, сохранение timestamps,
обновление изменённых байтов, write-deny pins, generated Tauri schemas,
сохранение неизвестных файлов, чужой lease, junction и unsupported marker.
Новые fixture directories очищены самим тестом; исторические данные не удалялись.
Последующий cold Windows build/test, desktop identity и warm timings pending.
Cleanup tool подготовлен, `-Apply` на пользовательских caches не выполнялся.


## Native findings and timestamp repair

Second native `ccb32bc2`, source6fa28d8: workspace rebuild28.522s, warm1.340s
(0 rebuilt), new3 cache tests84.216s including82s compilation/0.63s execution;
406 updater tests+15 ignored234.273s (Cargo0.91s, tests230.73s); worker harness
link67.198s. Final EXE provenance guard FAILED, so this is not a successful full
measurement. Actual EXEs still claimed9a75b39/manifest117d… while verified inputs
were6fa28d8/manifestc4fe… . Raw report SHAda14b9906236769b6190f9e142e3a752a15e198c817e09f01f7f90a4b4524efe,
all report files re-read and verified twice. Installed runtime unchanged.

Cause: .NET File.Copy preserves source mtime; an updated snapshot file may retain
an mtime older than Cargo's preceding build. Content verification alone cannot
make Cargo invalidate its fingerprint. Changed buffers now get current host UTC
mtime before atomic replacement. Unchanged buffers retain their identity/mtime.
Workspace ownership receipt v2 records this policy. Original v1 receipts trigger
one complete owned-buffer refresh; an interrupted refresh retains v1 until full
verification/pinning succeeds. Rust and PowerShell share both versions. No target,
report, source snapshot or installed runtime is deleted by this repair.

Native filesystem probe4bb76182 passed deliberately old input timestamps, changed
bytes, v1→v2 repair and subsequent no-op reuse in addition to existing safety
cases. Linux4 cache guards passed; corrected final build/EXE identity and desktop
measurement pending. Native full updater suite does not need to repeat merely to
measure desktop: explicit `test-compiler-cache-native.ps1 -Phase build-cache-desktop`
selects build/warm/identity/cache-regressions/desktop only and records its phase.
`full` remains default and includes updater suite plus worker harness link.


## Как читать затраты времени

Windows updater unit stage source6fa:234.273s wall clock = Cargo0.91s,
Rust harness230.73s, остальное запуск/сбор output.406 тестов passed,15 отдельных
native cases ignored. Для этого последовательного прогона узкое место уже внутри
тестов. Это наблюдение не доказывает, какой отдельный тест самый медленный;
Поштучной профилировки здесь нет. Новый cache ускоряет подготовку
бинарников; SQL/filesystem/process assertions не пропускаются ради времени.
Первый запуск3 новых cache guards:84.216s, из них Cargo82s и tests0.63s.
Поэтому смешивать "cargo test занял84s" с временем выполнения тестов нельзя.

У `build-windows-update.ps1` каждая compiler/frontend команда теперь записывает
`startedAt` и `elapsedMs`; health/Main runner сохраняет существующее разделение
Cargo build/test execution. Source mirror сообщает sourceVerifyMs,
workspaceSyncMs, finalVerificationAndPinsMs и copied/reused file counts.
Direct .NET ancestor checks заменили тысячи PowerShell cmdlet pipelines,
сохранив проверку reparse ancestors. Во втором native зеркалирование заняло7.213s:
2.218s verification,3.008s workspace scan/sync,1.987s final hashes/pins (11 changed,
919 reused). Это не чистое A/B сравнение с первым207s preparation: первая попытка
включала распаковку/полное заполнение и прогрев файловой системы.

Ограничения результата: полноценный Main33 после refactor не запускался;
самообновление/установка runtime остаются отдельной задачей. Исторические
Windows каталоги не очищались. Старые diagnostic runners с явным --cache-run
сохраняют legacy contract; новый default подключён к updater Main/lifetime runners.


## Финальный результат Windows

Native resume `e6fd2809`/run`compiler-resume-ff3153b8` succeeded0. Компилируемые
источники — frozen clean `b852cb421ce686731f9497d1fbee042666d7fe1a`; исправленный
измерительный PS harness доставлен отдельно с SHA pins каждого файла. Повторно
скопировано0/переиспользовано930 файлов. Worker/updater/desktop EXE source hash
совпали с manifest; штатный `artifact-query` подтвердил cleanupVerified/readOnly
для всех трёх ролей, включая GUI desktop. Raw ready files проверены полностью
дважды, report SHA8bbec7fc595070a283aed3d564fa7d281bd1369fc254ac00a065e163c2e6abd9.

| Этап | Wall, s | Cargo, s | Выполнение tests, s | Rebuilt |
| --- | ---: | ---: | ---: | ---: |
| Workspace, первый повтор |1.402|0.86|—|0|
| Workspace, следующий повтор |1.225|0.71|—|0|
| Cache regressions,4 tests |2.155|0.88|0.96|0|
| Desktop, первый повтор |2.240|1.97|—|0|
| Desktop, следующий повтор |2.143|1.89|—|0|

Mirror verification/sync/pins:6.921s (2.215/2.508/2.198). Это дополнительная
полная проверка исходников до Cargo; она не включена в строки compiler table.
Initial actual desktop cold build в предыдущей попытке:130.856s,411 targets;
первый warm21.628s/1 target, последующие два warm2.240/2.143s/0 targets.
Постоянная повторная пересборка desktop не воспроизвелась. Cargo fingerprint
info logs сохранены; cold и steady-state результаты не смешаны.

Дефект последней diagnostic harness исправлен: прямой PowerShell запуск GUI
EXE возвращался до завершения и закрывал stdout. Измерения теперь используют
штатный bounded artifact-query, create-only независимую копию Cargo output,
marker/source checks и подтверждение завершения Job/readers. Предыдущая задача
fb51be49 закончилась failed именно на диагностике после успешной сборки и4 тестов;
это не успешный full run и не установка desktop.

Maintenance task579fe2f8 succeeded0. На НОВОЙ owned fixture busy lease отказал в
очистке; inventory сохранил outputs; Apply очистил только3 target и сохранил
locks/source buffers. Настоящий cache только инвентаризирован, applied=false:
tests3632414487 bytes, desktop1622625603 bytes, runtime0 — суммарно4.8941GiB.
Исторические validation directories/runtime/state/reports не удалялись.

Итог проверок: Linux workspace1111 passed/17 ignored до последнего узкого
cache repair; актуальные4 cache guards отдельно прошли Linux и Windows.
Windows updater406 passed/15 ignored на предыдущем frozen source6fa; после repair
повторены4 затронутых cache tests наb852. Clippy Linux/Windows all-targets,
Windows update-validation feature, fmt, Rust/UI contracts, TypeScript, UI build,
Python export/proof/cache regression suites и scaffold passed. Полный Main33
после optimization не запускался; источник48 установленного worker не менялся.
