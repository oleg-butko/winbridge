# Скорость двух тестовых групп, первая Windows пара, 2026-11-28

Эксперимент на готовых EXE без Cargo дал185.844s экономии (**30.38%**) для двух
изолированных групп. Рабочий runtime не менялся. Default runner не переключён.

| Режим | Updater | Worker | Вместе |
| --- | ---: | ---: | ---: |
| Последовательно | 422.922s | 188.672s | 611.657s |
| Одновременно | 425.781s | 184.422s | 425.813s |

Внутри каждого EXE test-threads=1. Updater642 passed/37 ignored и worker37 passed/
7 ignored совпали в обоих режимах. Проверены все names/statuses против прежнего
native отчёта, а не только counts. Ошибок нет; ignored helpers не включались.

Worker task **9deba0f4-bed1-4c8a-ac33-a0548ce11095** succeeded0. Frozen Shared:
`WinBridge/prebuilt-test-pair-204-20261128T204635Z/result`,22 файла прочитаны
дважды с проверкой SHA/bytes. Report SHA
`268770c05f682e6dbaaf73f17274e8ef1a6ee4b250d4c560ab4f17b28d29892a`.
Local verified summary:
`.winbridge/review-204-2026-11-23/prebuilt-pair-verified.json`.
EXE SHA updater e564c3f8dd0b3591275295fe22977cdcc471b150f89624447e50a087501b4904,
worker a39b2a3289046c9167e6eae2e54f67e47cb308aca74c5c3c0cb9ad58c1fe7a6b.

Readonly cleanup taskdccca33b-cb07-464c-824d-5a2b988c1139 succeeded0:
no test processes, both standard cache locks released,18.174GB free.
Production22004/gen66d36f2d остался подключённым; accepted task закончилась.
Старое PID17356 не использовать как live ownership после terminal.
Окон не появлялось; рабочий worker/native launcher/client оставлены запущенными.

Послеэтапное ревью проверило: выполнение обеих paired задач ожидается даже при
ошибке одного child, saved receipt не разрешает replay, полные результаты
сравниваются до passed. Local5 tests passed, включая настоящие subprocess smoke,
парную ошибку и обратный порядок. Код и идеи только в экспериментальной ветке
`perf/updater-test-timing-204`, checkpoint **811076c8**.

Это одна пара serial→paired на существующих compiler-cache binaries. Выигрыш
не переносится автоматически на весь updater-dev, компиляцию, Main33 или обычное
обновление установки. Следующее — новая immutable попытка paired→serial на тех
же EXE/SHA с plan.order. Не переиспользовать старый stage/accepted task.
При подтверждении подготовить opt-in штатного runner с последовательным
Cargo --no-run, затем параллельным выполнением выбранных prebuilt tests;
сохранить честные argv/artifact links и существующую arrival telemetry.


## Подтверждение обратным порядком

Новая taskc26517ac-a1b9-4f9b-8e39-c67bce7de188 succeeded0, все EXE SHA из
первой пары совпали. Сначала paired426.421s (updater426.390/worker188.156), затем
serial622.234s (updater429.453/worker192.719):195.813s экономии/**31.47%**.
Весь набор names/statuses неизменен; снова679 passed/44 ignored.22 файлов
проверены дважды, report SHA
519ef293cf68e548c846792dca6c5032d3ea0e59d4e0d040f6aa39e7fbed5e89.
Shared `WinBridge/prebuilt-test-pair-reverse-204-20261128T210626Z/result`.
Это две пары в обычной рабочей среде; одновременно выполнялись два коротких
offline mock smoke PowerShell, без compiler cache. Не считать стерильным CPU
benchmark или полной matrix-проверкой. Первый результат30.38%, второй31.47%.
Cleanup task1fa042e5 succeeded0: процессы завершены, locks released,17.990GB free.

Опциональная интеграция подготовлена в perf ветке/source10990e72; Linux40+3+5
checks и native parser/helper/parent success/failure smoke прошли. Штатный
updater-dev task7fdd4f71-33b4-458e-ba1c-a9e95f069a00 уже принят с parallelTests=true,
run20261128-212429-158c4f6e. Пока он выполняется, main/default runner не менять.
Проверка actual Cargo→EXE→полный профиль ещё не завершена; прежний Standard
production root53 остаётся подтверждённым, новая поставка runtime не выполняется.


## Штатный opt-in runner: PASSED

Task **7fdd4f71-33b4-458e-ba1c-a9e95f069a00** succeeded0; source
**10990e72a03dcc0f9fc550122e7cbdd5708c996c** (archive07f11096…, manifest388ab4b2…).
Все18 групп профиля сохранены: **792 passed,44 ignored**,21 команд с двумя
отдельными компиляциями.55 файлов report прочитаны дважды с SHA/bytes;
report SHA **4711260d38cb63d095b71b7942f97b148c04eb84bdd429804f78eaef7c7b1f58**.
Shared `WinBridge/updater-dev/20261128-212429-158c4f6e/result`.
Verifier принял exact profile argv, Cargo metadata/libtest target, реальные EXE,
полный список/results/arrival, role build identities и cleanup query copies.

| Неперекрывающиеся этапы | Время |
| --- | ---: |
| Worker/updater/fixture binaries | 59.595s |
| Два Cargo --no-run для libtest | 101.563s |
| Обе тестовые группы вместе, включая helpers | 434.382s |
| Остальные проверки профиля | 199.601s |
| Подготовка/проверки/публикация вне этих интервалов | 37.020s |
| Вся Windows task | **832.161s (13:52.161)** |

CommandWindow808.036s исключает подготовку до первой команды и завершение после
последней; recordedCommandElapsed979.043s включает параллельные интервалы и не
является длительностью всей задачи. Cargo reported270.380s также пересекается
с wall intervals. Не складывать эти разные представления времени.
Последовательного полного профиля той же source109 не было: прежний983.121s был
суммой команд другого source. Поэтому20% ускорения всей matrix здесь не заявлено.
Точные A/B30–31% относятся к двум группам на одних EXE в двух порядках.

Короткая actual Cargo telemetry taska79226b9 succeeded0,1 protocol test/702ms:
выделенный общий helper корректно обрабатывает и Cargo stdout с JSON/summary,
и prebuilt EXE. Frozen smoke result verified; native parent success/failure
проверен ранее. Дополнительная readonly task **4e8f2a35** succeeded0:
owned test processes empty, cache locks released,17.647GB free.

Послеэтапное ревью проверило ожидание обоих children при ошибке, сохранение всех
остальных profile tests и отсутствие fake Cargo argv в report. Новых важных
ошибок не найдено. В main перенесены **только8 рабочих script files**, byte-equal
с tested archive109; отдельный serial/paired meter и его5 tests остаются в perf
ветке.40 runner/CLI и3 report tests прошли и на main. Полный Main33 не повторялся;
runtime/source62/worker22004/keeper9384 не обновлялись этим этапом.
