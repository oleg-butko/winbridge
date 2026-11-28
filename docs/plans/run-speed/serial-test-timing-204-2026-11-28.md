# Измерение длительности отдельных тестов

Цель — выбрать следующий эксперимент по фактическим затратам времени. Рабочая
поставка апдейтера имеет приоритет; Windows-измерение запускается после неё.

Последний подтверждённый Windows updater-dev (source b524, task312fca06) занял
983.121s по сумме команд: updater-unit-tests490.705s, worker-update-control226.708s,
component build65.754s. Это сумма последовательных этапов, не время одного теста.
Полный отчёт: shared WinBridge/updater-dev/20261128-095243-f3a7d11d/result.

Для Linux pilot использован временный standalone измеритель: запустить уже собранный libtest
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

При review обнаружено, что основной native runner УЖЕ сохраняет testArrival.
Повторный Windows прогон ради этих же данных не нужен. Standalone измеритель и
его три tests удалены из итогового состояния ветки, чтобы не дублировать штатный
инструмент. Его исходный эксперимент и Linux результат остаются в Git/history и
ignored evidence. Результат Linux не подменяет Windows.

## Windows: использована существующая телеметрия

`python3 scripts/summarize-update-timings.py` на том же frozen native report
проверил 39 файлов дважды; report SHA
71a7ad6351d848f0b9c94c2efbe8e1444b397b92e60fdd9fd2a2a94fe39fc58e.
Последовательные arrivals полные:679 updater results и44 worker results.

| Группа | Полное время | Cargo build | Test body |
| --- | ---: | ---: | ---: |
| updater-unit-tests | 490.705s | 63.000s | 425.940s |
| worker-update-control | 226.708s | 34.240s | 191.300s |

Длиннейший updater interval42.036s — тот же crash/timeout test; следующий
12.530s — ignored_launch_and_handoff_writes_never_ack_or_duplicate. В worker
максимум9.048s у changed_source_blocks_abort_and_retains_worker_barrier;
ещё много интервалов5–7s. Это не один зависший тест.

Следующий кандидат эксперимента: два РАЗНЫХ заранее собранных binary одновременно,
updater-unit и worker-update-control, внутри каждого test-threads=1. Тот же полный
набор/ignored/statuses, сборку вынести из measured body. Теоретический потолок
выигрыша около191s из617s этих двух bodies, но CPU/IO contention ещё не измерен.
До запуска нужен аудит общих файлов/ports/Job cleanup. Production updater не менять.
