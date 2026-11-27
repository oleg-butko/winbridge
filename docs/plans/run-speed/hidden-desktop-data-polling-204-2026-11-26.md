# Эксперимент: опрос данных скрытым Desktop

Ветка `perf/hidden-data-polling-204`, база main05c42217. В main не сливать до
Windows-замера и проверки Save/Exit/восстановления. Рабочий runtime не изменять
ради подготовки эксперимента.

## Исходное наблюдение

После двух успешных GUI-обновлений и остановки всех TEST процессов штатная
диагностика дала worker94,31%/90,08% одного ядра, renderer37,29%/37,96%, keeper0%.
Компилятора и активных задач на границах не было. Видимость основного окна
в том census неизвестна. Это подтверждает проблему, но не доказывает её причину.
Report: `.winbridge/idle-diagnostics/20261126-234800-beeda2d1/report.json` основного checkout.

UI продолжает опрашивать задачи, workflows, imports, attention, историю и логи
с интервалами750–3000ms, независимо от видимости. Список задач уже ограничен
recent summaries: не считать его загрузкой всей истории и не повторять старую
оптимизацию scheduler/all(). Гипотеза — лишние запросы и перерисовки скрытого
интерфейса создают существенную часть CPU, особенно у Active worker с state pins.

## Изменение

Общий `startVisibleDataPolling` обслуживает только чтения для отображения.
Он разрешает начальное чтение для инициализации форм, при скрытии прекращает
периодические чтения, а при возврате сразу запрашивает свежие данные. Текущий
read завершается, следующий не накладывается в том же poller. Компоненты,
формы, output buffer и log cursor сохраняются. History debounce200ms и быстрый
output drain10ms сохранены. После возврата подключение помечается устаревшим,
пока не завершится свежий info/tasks read.

Сохранения форм, unknown mutation reconciliation, backend companion и
frontend Save/Exit/tray control не используют этот планировщик. Worker,
протокол, SQL, Job/ownership и исходные дедлайны не меняются.

## Уже проверено

- TypeScript strict и сборка UI.
- Новый scheduler test: начальное скрытое чтение, hide/show, возврат во время
  pending read, отсутствие перекрытия, cleanup, debounce/output delay и error recovery.
- Существующие desktop-save-queue и desktop-preparation tests прошли.
- Браузер с настоящим Unix worker:17 display RPC за2.2s при видимости и0 за2.2s
  после скрытия; Save/Exit status и tray control продолжили опрос. Задержанный
  первый info после возврата оставляет UI без свежего подтверждения соединения.
- Полный UI integration script прошёл на окончательном коде: команды/output,
  reconnect/recovery, черновики, workflows, attention, history и settings/retention.

Браузерная проверка управляет DOM visibility явно. Она не доказывает, что
реальные Windows hide/minimize дают такой же visibility event, и не измеряет
Windows CPU.

## Windows gate и принятие решения

1. Две clean full-сборки с `--keep-query-copies`: baseline main05c42217 и эта ветка.
   Full нужен из-за изменения Desktop. Сохранить accepted metadata, оригинальные
   task IDs, hashes и source manifests; неизвестный исход не повторять.
2. Штатный `validate-desktop-idle-native.py`: один и тот же изолированный worker,
   обе точные Desktop-сборки, собственные Jobs, hidden/visible samples, CPU дерева
   WebView2 и worker, проверка фактического состояния окон и owned cleanup.
   Это отдельный runtime без сети, его окна будут объявлены заранее.
3. Проверить настоящий Save/Exit и весь state непустых форм с новым Desktop,
   включая скрытый/свёрнутый старт. Не подменять этот gate браузерной имитацией.
4. После ревью выбирать слияние по измеренному эффекту. Не объявлять ускорение
   production на основании пустой тестовой БД; после поставки измерить её отдельно.

## Результат Windows

Full baseline05c/taskf4edecb1 и candidate5f/task7350207c прошли.
Native CPU taska8f42573 также passed с исправленным измерителемbb116727:
Desktop Job baseline hidden29.17%/visible18.88%, candidate hidden33.98%/visible19.79%
одного ядра. Все owned Jobs empty,17 файлов/ready сверены.

**Польза не подтверждена; эту ветку не сливать и не устанавливать.** Короткая
последовательная пара также не доказывает регрессию. Состояние document.hidden
на настоящем WebView не измерено: нельзя утверждать отсутствие visibilitychange.
Изолированный worker1–2% не воспроизводит production Active worker90–94%.
GUI Save/Exit gate для этого кандидата не запускался, поскольку пока нет причины
его поставлять. Следующее — отдельное сопоставление native visibility/minimization
с renderer visibility. Для нового кандидата full/GUI gates сохраняются.

Ошибочное требование ровно1 worker PID исправлено отдельно в main: системный
conhost входит в Job; учитывается всё дерево при живом root и стабильных
active/total. Ownership, window checks и подтверждение Job empty сохранены.
Полный отчёт в main: docs/validation/hidden-desktop-polling-204-2026-11-26.md.
