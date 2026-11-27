# Проверка фонового опроса Desktop, .204, 26 ноября 2026

## Решение

Эксперимент `perf/hidden-data-polling-204`/5f53a74d **не переносить в main**:
снижение Windows CPU не подтверждено. Рабочая установка de57 не менялась.
Нулевое число display RPC в браузерной имитации document.hidden не заменяет
проверку поведения WebView2 при настоящем скрытии окна.

## Проверки

Обе clean full-сборки прошли; exact retained EXE и manifests сверены.
Baseline05c42217: taskf4edecb1-e30f-4914-b74d-498fb12f7774.
Candidate5f53a74d: task7350207c-4a9b-4368-89a3-9a71e43a1506.
В обоих updater640 passed/36 ignored (676 найдено), worker-control37 passed/7 ignored
(44 найдено). Игнорируемые сценарии требуют отдельного явного native запуска;
не считать их выполненными этим full component gate. Candidate initial12.595s,
warm workspace1.681s/0 artifacts; Desktop warm20.745s/rebuilt1 — отдельная
неисследованная пересборка, не объявлять весь warm gate нулевым.

Native CPU taska8f42573-f066-4065-b0d5-b7086de4151d succeeded/exit0.
Harness sourcebb116727; product EXE остаются точными full05c/5f.
Shared `WinBridge/desktop-idle/20261127-042708-57af50c0/result`,17 файлов,
дважды сверены SHA/ready и отдельный verifier. В каждой выборке12 секунд.
CPU ниже — проценты одного ядра, Desktop включает все7 процессов своего Job.

| Сборка | Окно | Desktop Job | Worker Job |
|---|---|---:|---:|
| baseline05c | hidden | 29,17% | 1,56% |
| baseline05c | visible | 18,88% | 2,08% |
| candidate5f | hidden | 33,98% | 1,43% |
| candidate5f | visible | 19,79% | 1,04% |

Это короткий последовательный эксперимент; он не доказывает регрессию5f.
Он также не воспроизводит90–94% production worker с Active lifetime и накопленными
данными: изолированный обычный worker имеет пустую тестовую БД, без сети/обновления.
Native hidden/visible подтверждены одним и тем же HWND/PID до/после каждого
интервала. Состояние document.hidden этим **не подтверждено**. Причина сохранения
нагрузки renderer пока неизвестна; не утверждать, что WebView не присылает событие.

## Ревью измерителя

Предыдущие cc16dce4 и278fac0a failed из-за ошибочного требования ровно1 процесса
worker Job. Partial sample показал stable active2→2/total2→2 и живой worker;
последующий census установил worker+системный conhost.exe. Измеритель теперь
считает CPU всего исходного Job, требует живой исходный root и стабильные
active/total, сохраняет counts/exit/census до возможного отказа. Смена состава,
подмена окна, чужой Job и неподтверждённое завершение по-прежнему отвергаются.
Read-only census выполняется вне timed interval. Пять Python verifier checks
прошли, включая отрицательные случаи dead worker/invalid counts и чужой cleanup.
Windows native exact test прошёл на исправленном измерителе; все3 owned Jobs
подтверждённо пусты. Рабочий worker/launcher оставлены работать.

## Следующий этап

Отдельный эксперимент: подтверждать видимость и minimization через native window
API и сопоставлять с renderer visibility, а не предполагать их эквивалентность.
Сначала получить наблюдение; затем решать, нужен ли явный native сигнал для
паузы display polling. Control Save/Exit/tray и сохранение данных не приостанавливать.
Нативный GUI Save/Exit gate для5f не запускался: без измеренного эффекта поставки
этого варианта не будет. Для следующего кандидата full и реальный GUI gate нужны
перед merge/deploy. Исследование лишней Desktop warm пересборки отложено.
