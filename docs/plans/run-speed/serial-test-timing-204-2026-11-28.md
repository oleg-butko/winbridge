# Измерение длительности отдельных тестов

Цель — выбрать следующий эксперимент по фактическим затратам времени. Рабочая
поставка апдейтера имеет приоритет; Windows-измерение запускается после неё.

Последний подтверждённый Windows updater-dev (source b524, task312fca06) занял
983.121s по сумме команд: updater-unit-tests490.705s, worker-update-control226.708s,
component build65.754s. Это сумма последовательных этапов, не время одного теста.
Полный отчёт: shared WinBridge/updater-dev/20261128-095243-f3a7d11d/result.

Первый шаг — `scripts/measure-test-binary.py`: запустить уже собранный libtest
последовательно, сохранить SHA executable, список выбранных имён, raw stdout,
полный набор completion statuses и интервалы между ними. Сборка и Cargo не входят
в этот замер. Никаких retry, сокращения набора или изменения deadline тестов.
Ignored helpers остаются ignored; их количество не выдаётся за passed.

Интервал — наблюдение stdout, включает задержки планировщика/доставки/вывода и
не является точным CPU time. Имена из `--list` должны полностью совпасть с
результатами; пропуск/дубликат/failed/nonzero/изменившийся EXE запрещают passed.
Незавершённый процесс нельзя автоматически перезапускать по отсутствию отчёта.

Linux pilot: группа supervisor на существующем test binary, без компиляции.
Windows: повторить полную updater-unit группу и worker-update-control в том же
source/cache с проверенным SHA prebuilt binaries из frozen Cargo JSON. Сетевые
тесты из случайного EXE path не добавлять; предыдущие native selections/ignored
не менять. Installed worker нужен как runner; Desktop не нужен, окон не ожидается.
Обычный runner должен сохранить accepted task/Job и дождаться terminal до reuse.

После измерения выбрать один эксперимент: разделение наиболее дорогой независимой
группы в отдельный процесс параллельно остальным. Сначала проверить общие fixed
paths, env, ports, Jobs и lock files. До такого аудита не включать test-threads>1.
Принять только после совпадения полного множества names/statuses и повторяемого
снижения общего wall time; не заменять этим ordinary update или Main33.

Ветка `perf/updater-test-timing-204`. Изменений default runner/main здесь нет.

## Linux pilot, фактический результат

13 passed, 2 ignored; 101.100s, binary SHA
f1969007d6ad27b15c666a4c778f13b204fe4db58c7d1f53bdb7ce5fe14a3fe8.
Local evidence: .winbridge/review-204-2026-11-23/serial-supervisor-timing-20261128T150720Z.
Наиболее длинные completion intervals:

| Проверка | Интервал |
| --- | ---: |
| crashes_before_receipt_or_handoff_never_start_effects_or_replay | 39.990s |
| ignored_launch_and_handoff_writes_never_ack_or_duplicate | 11.579s |
| changed_config_and_image_block_spawn_and_preserve_intent | 6.175s |
| coherent_startup_snapshot_keeps_current_file_checks_and_rejects_mixed_scope | 5.556s |

Crash test действительно ожидает завершения без receipt/handoff, включая cold
startup budget; его нельзя ускорять простым сокращением production deadline.
Fixture::new_source копирует и хеширует настоящий debug updater (127MiB в этом
Linux target). Это возможная часть общей стоимости остальных тестов, ещё не
измеренная отдельно. Параллелизм и fixture reuse пока не реализованы.

Review измерителя: добавлена поддержка CRLF в --list, missing/duplicate/failed
results запрещают passed, raw log сбрасывается после каждой строки для наблюдения
хода. Три focused regression tests прошли. Результат Linux не подменяет Windows.
