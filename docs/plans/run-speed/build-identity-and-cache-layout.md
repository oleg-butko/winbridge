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
