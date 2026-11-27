# Active worker: повторные проверки состояния, 27 ноября 2026

Изолированный TEST `runtime-test-204`; production worker de57 не изменялся.
Цель — убрать лишние открытия путей, сохранив проверки владения и возможность
следующего обновления из уже работающего Active worker.

## Исходное измерение

Внешний launcher11748/run19 выполнил headless Standard→Active и сохранил
successor19476/birth134402512093717063, root
`a7c7ac10-11c3-4a9a-a29e-2429e24a532a`, committed17/worker_confirmed/keeper.
Cold CPU0.00/0.52% одного ядра, Active12.37/12.70%; повторное измерение того же
процесса11.65/10.51%. Горячий поток — `activation-receiver`.
Ready/length/SHA исходных CPU отчётов проверены повторным чтением.

## Проверка кандидата

Source90558319:64 readonly state revalidations607.1865ms, kernel562.5ms,
user46.875ms, initial capture32.8634ms.
Source0f879f80: те же64 проверки73.6959ms, kernel62.5ms, user15.625ms,
initial capture49.9432ms. Повторная проверка ускорилась в8.24 раза;
однократный захват стал дороже. Общий CPU измерен отдельно ниже.

Native task4905f4a9-3c4b-49cc-b5ee-bc7a0c45774b succeeded0:
benchmark1 + platform source_files6 + shutdown state/handoff9 =16 passed.
Shared `WinBridge/state-pin-candidate-20261127T150711Z`: report/benchmark/platform/
state logs проверены через ready, length/SHA и повторное чтение.
Windows free до36,037,087,232, после35,806,040,064 bytes.
Baseline task78124f44-5d68-4b87-88f8-237efa492ee6 также succeeded0.
Ни benchmark, ни эти тесты не открывают writer к рабочему журналу;
runtime/конфиги/пользовательские данные не менялись.

Linux platform2/state8 tests и Linux/MSVC all-target Clippy прошли.
Full Windows component gate taskae04f487-51a2-41d9-9d94-bce5fe973364 succeeded0:
874 passed results,45 ignored.81 files ready/length/SHA twice verified.
Это выбранный full component профиль, не полный Main33 и не GUI сценарий.
Command elapsed1288.119s; Cargo build587.61s, test body678.27s.
Updater unit641 passed/37 ignored:472.969s, из них Cargo64s/test body407.33s.
Worker update-control37 passed/7 ignored:188.855s, test body187.65s.
Самый длинный наблюдённый интервал одного updater test31.878s
(`crashes_before_receipt_or_handoff_never_start_effects_or_replay`);
line-arrival intervals включают buffering/scheduler, это не точный CPU timer.
Архив с built UI:
`winbridge-20261127T151050Z-0f879f8-239fcd98.zip`, manifest
`901832d7d6c12d72209a601ec90e8d07de2c93862d9cd2ad9f7b0a4a418f2785`.

## Ревью и оставшиеся проверки

Windows сохраняет handles всей цепочки каталогов с deny DELETE sharing;
initial capture остаётся полным. Повторная проверка читает metadata/identities
удержанных каталогов и файлов и заново проверяет имя drive root. Тесты проверяют
отказ при изменении root identity, запрет rename предка, разрешённую запись
SQLite-файла и освобождение handles после drop. Unix-путь не менялся.
Частота watchdog, deadlines, Store/authority/finalization checks не менялись.

Следующее настоящее обновление из retained Active завершено: package
81b0a926-3b9c-4cc8-b569-cb6492800e9d exited0, launcher11748/run19, stage
`fast-active-worker-update-20261127T153859Z`. Root
`81c9ce43-7554-4cb9-b079-a7dd8517d85f` committed17/worker_confirmed/keeper.
Новый worker12520/birth134402685116742713, gen c3c21d1b…,
build e417844a…/source0f879f80/manifest901832d7…; keeper7756.
Command line по-прежнему `--activate-update`, холодного перезапуска не было.
Тот же journal7d5b46d9, baseline fixture доступна; after fixture
023e4371-7f13-420a-a5df-7b890f5708f3 succeeded. Это проверка anchor task;
не заявляется независимое побайтовое сравнение всего журнала.

Shared `WinBridge/fast-active-worker-update-20261127T153859Z/result`:
report/active/active-process/cycle —4 files ready/length/SHA twice verified.
Actual CPU2.2873/2.1828% одного ядра вместо12.37/12.70%; повторный старый
profile был11.65/10.51%. Kernel1.46/1.04%, user0.83/1.14%.
Hot activation-receiver281.25/265.625ms за15s вместо1578.125/1437.5ms.
Процесс/birth/build/generation/incarnation стабильны, queue0, compilers0,
actual connected .204:1144, без maintenance/recovery ошибок. Rust diff a62→0f
для worker/update/platform содержит только state.rs и source_files.rs.

Cycle1194.187s, track-successor8.186s. Из coordinator timings: baseline7.227s,
preimages17.605s, source61.689s, candidate build193.852s, artifacts15.868s,
candidate health52.896s, support52.217s, drain102.642s, stop37.627s,
final backup18.987s, runtime preparation27.621s, local service53.987s,
controller40.467s, finalization20.903s. Это вложенные этапы; они не покрывают
весь wall time и не должны повторно суммироваться с общим временем цикла.

Повторное ревью важных ошибок не выявило. Fix готов к main: native/full,
реальный keeper→Active и CPU подтвердили цель без ослабления guards.
Остаточные~2% и дальнейшие micro-оптимизации отложены. Production не обновлялся;
Desktop CPU/GUI Save/Exit остаются отдельным следующим gate.
Не replay/Start заново: launcher11748/run19 удерживает roots[a7…,81c9…],
последний root81c9 обязателен для следующего managed cycle/stop.
