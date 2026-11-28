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

## Подготовленный serial/paired эксперимент

После успешного production root53 запущен opt-in эксперимент
`prebuilt-test-pair-204-20261128T204635Z`, worker task
`9deba0f4-bed1-4c8a-ac33-a0548ce11095`. Он ещё выполняется; выигрыш не заявлен.
Source scripts находятся только в этой экспериментальной ветке.

`scripts/experiment-test-pair.py` не собирает и не устанавливает компоненты.
Сначала выполняет две группы последовательно, затем обе одновременно, внутри
каждой `--test-threads=1`. Это сравнение wall time готовых бинарников; отдельный
измеритель arrival не добавляется. Предыдущая штатная telemetry определяет полный
набор679+44 names/statuses; несовпадение списка или результата останавливает опыт.
Оба режима используют одни pinned EXE/SHA и один cwd; сборка не входит в замер.

Аудит: supervisor Fixture::new_source создаёт source/runtime внутри tempfile,
ExecutionDomain получает новый UUID. Worker update_control::tests использует
собственный TempDir; включённые local IPC пути зависят от config/instance этих
fixtures. Native GUI/real-network opt-in helpers остаются ignored; процессные
WINBRIDGE_* opt-in/report variables не наследуются. Synthetic-runtime строки
в runtime_preparation/runtime_exchange — DTO fixtures, не реальные общие записи.
Раздельные процессы изолируют глобальные env changes. Test threads внутри каждого
EXE не увеличиваются. Тесты реально копируют большие debug images и проверяют
SQLite/Job/config, поэтому IO contention может полностью съесть выигрыш.

Windows wrapper удерживает штатные locks/tests.lock и locks/runtime.lock,
readonly file pins пяти test/helper EXE, проверяет свободные6GiB до старта.
Эксперимент выполняется как одна управляемая worker task/Job, bound40 минут;
потеря observer не разрешает повтор. После ошибки одного parallel результата
runner дожидается второго процесса до выхода. В report остаются hashes, PID,
полные stdout/stderr, selected names и все statuses; публикация ready содержит
SHA/bytes каждого файла. Установка/базы/config пользователя не меняются.

Предварительное ревью исправило ожидание child после ошибки записи process
receipt: child.wait теперь в finally. Linux tests4 passed: два реальных subprocess сценария (полная serial/paired
последовательность и ошибка одного paired процесса с ожиданием второго),
а также parser checks (шесть отказов:
nonzero, missing, duplicate, false summary, duplicate run, FAILED). До native
результата default runner/main не меняется; один успешный замер сам по себе
не доказывает повторяемое ускорение.

## Первая Windows пара: PASSED, 30.38% для этих двух групп

Task9deba0f4 succeeded0.22 ready files verified twice, report SHA
`268770c05f682e6dbaaf73f17274e8ef1a6ee4b250d4c560ab4f17b28d29892a`.
Shared `WinBridge/prebuilt-test-pair-204-20261128T204635Z/result`;
local `.winbridge/review-204-2026-11-23/prebuilt-pair-verified.json`.

| Режим | Updater | Worker | Общая стенка |
| --- | ---: | ---: | ---: |
| Последовательно | 422.922s | 188.672s | 611.657s |
| Одновременно | 425.781s | 184.422s | 425.813s |

Выигрыш185.844s =30.38%. Updater642 passed/37 ignored, worker37 passed/7 ignored
в ОБОИХ режимах; весь набор names/statuses совпал с verified прежним report,
а не только counts. EXE hashes:
- updater e564c3f8dd0b3591275295fe22977cdcc471b150f89624447e50a087501b4904;
- worker a39b2a3289046c9167e6eae2e54f67e47cb308aca74c5c3c0cb9ad58c1fe7a6b.

Storage18.670→18.141GB во время замера включает прочую активность диска;
это не количество накопившегося мусора. После automatic TempDir cleanup свободно
18.174GB. Дополнительная readonly taskdccca33b succeeded0: test processes empty,
tests/runtime locks released. Рабочий22004/gen66d36f2d не перезапускался.

Ревью после native этапа: число679 успешных проверок и44 ignored сохраняется;
сокращение никак не связано с отключением тестов. Но сравнение выполнено один раз,
serial перед paired, на существующих compiler-cache EXE. Оно не доказывает
новую скорость всей updater-dev matrix или обычного Standard update. Результат
показывает, что выбранный параллелизм перспективен и не дал заметной IO деградации.

Далее повторить в обратном порядке, чтобы проверить повторяемость и влияние
прогрева. Plan поддерживает `order:["paired","serial"]`; первоначальный pinned
Windows script не менялся. Local5 tests passed, включая настоящий subprocess
reversed-order smoke и ожидание второго child при ошибке первого.

Если обратная пара подтвердит выигрыш, интегрировать отдельным opt-in в штатный
runner: Cargo --no-run последовательно готовит оба libtest и возвращает их paths;
только затем два готовых EXE выполняются одновременно. Не запускать параллельный
Cargo в том же target и не представлять prebuilt invocation как старый Cargo argv.
Расширить verifier честной связью compile-command→artifact→selection, сохранив
per-test arrival telemetry. Full/Main33 режимы пока не менять.

## Reversed pair и интеграция (ещё не готово для main)

Новая task **c26517ac-a1b9-4f9b-8e39-c67bce7de188** выполняет paired→serial
в stage **prebuilt-test-pair-reverse-204-20261128T210626Z**. EXE SHA обязаны
совпасть с первой парой до любого test run. Paired updater426.390s/worker188.156s
завершились, serial ещё выполняется. Не replay/не запускать Cargo в занятых caches.

Подготовлен opt-in `check-updater.py --platform windows --parallel-tests` только
для нового updater-dev run, не full/Main33/local/observe. CLI flag сохраняется
в принятом run-info и сверяется с отчётом. Две Cargo --no-run команды идут
последовательно, их compiler-artifact JSON связывает paths с фактическими EXE.
Затем два pwsh helpers запускают libtest, по одному thread внутри каждого.
Существующая arrival telemetry вынесена в один общий helper, не продублирована.
Timestamp каждой команды позволит считать commandWindowMs без сложения overlap.

Verifier требует реальные compile argv, профиль/target/libtest artifact, actual
EXE argv и SHA, список --list, весь per-test stdout/statuses, clocks и все остальные
группы frozen профиля. Старый последовательный формат по-прежнему проверяется.
Full Main33 contracts не менялись. При отказе одного child родитель ждёт обоих
до release image pins/cache locks; общий worker Job остаётся границей процесса.

Локально40 прежних/CLI tests,3 prebuilt report tests с26 mutation cases и5 pilot
subprocess tests passed. Native parser/helper service7ef9213d exited0; native
parent success/failure smoke f93f8552 exited0, оба children собраны до возврата.
Это mock smoke без Cargo/runtime effects, **не** полноценный updater-dev gate.
Source scope/report examples frozen в Shared prebuilt-helper-smoke-204-20261128T211305Z
и prebuilt-pair-smoke-204-20261128T211423Z. До actual native gate не merge/default.

## Обратная Windows пара: PASSED, 31.47%

Taskc26517ac succeeded0, тот же frozen EXE SHA и весь набор679 passed/44 ignored.
22 files verified twice; report SHA
`519ef293cf68e548c846792dca6c5032d3ea0e59d4e0d040f6aa39e7fbed5e89`.
Shared `WinBridge/prebuilt-test-pair-reverse-204-20261128T210626Z/result`.

| Режим | Updater | Worker | Вместе |
| --- | ---: | ---: | ---: |
| Сначала одновременно | 426.390s | 188.156s | 426.421s |
| Затем последовательно | 429.453s | 192.719s | 622.234s |

Выигрыш195.813s =31.47%; первая пара30.38%. Это две наблюдаемые пары в рабочей
Windows среде с запущенными worker/tray; во время обратного опыта выполнялись
два коротких offline mock smoke новой PowerShell обвязки (без compiler cache).
Это не стерильный CPU benchmark, но эффект порядка3 минут устойчив к порядку.

Readonly cleanup task1fa042e5 succeeded0: test processes empty, cache locks released,
17.990GB free. Production22004/gen66d36f2d прежний. Послеэтапное ревью подтвердило
одинаковые sets/statuses и отсутствие работы с установленным runtime/DB.

**Штатный opt-in gate уже принят**, task7fdd4f71-33b4-458e-ba1c-a9e95f069a00,
run20261128-212429-158c4f6e, source **10990e72a03dcc0f9fc550122e7cbdd5708c996c**.
Archive SHA07f11096fe71a186f0ac187d0fbd494ad4bb7e965090756b6f51097fa25015a7,
manifest388ab4b28ef47f619b382d5912105499b84b59c50b0c9c6d715571b5c41a433f.
Run сохраняет parallelTests=true в accepted meta, проверяет весь updater-dev
профиль с настоящим Cargo. Результат ещё неизвестен; не merge/default.
Accepted meta находится в worktree:
`.winbridge/updater-dev/20261128-212429-158c4f6e/accepted-run-info.json`.
Наблюдать тем же branch/scripts/check-updater.py --observe ABS-META, без flag
--parallel-tests и без нового submit. Все cache build locks принадлежат этой task.
