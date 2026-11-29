# Roadmap WinBridge

Актуальное состояние:29 ноября 2026, .204.
[Рабочий checkpoint](handoff.md), [подробный итог и отложенное](validation/updater-progress-204-2026-11-29.md).
[Аудит инструкций и руководств](validation/documentation-audit-204-2026-11-29.md)
отделяет текущие контракты от прежних заявлений о готовности.
Промежуточная хронология, включая старые «pending/выполняется», перенесена в
[архив](history/updater/checkpoint-204-before-reconciliation-2026-11-29.md).

## Текущий приоритет — рабочий апдейтер без ручных команд

Подтверждены независимый launcher control, typed agent/MCP entry на TEST,
Store admission fix, узкое offline retirement незапущенного root и сохранение
актуальных задач/вывода при recovery. Последний normal/full **headless** TEST5a→26
завершён: worker подключён, пять прежних полных историй сохранены.

Production35 остановился до cutover на Desktop Reserve и штатно отменён.
Рабочий source62 отвечает; его файлы не заменялись. На новой26 ещё не выполнены
Save/Exit и ACK-loss. Ранее успешные GUI/Standard gates на других исходниках
сохраняют историческую ценность, но не закрывают эти текущие изменения.

Порядок следующих этапов:

1. Согласовать launcher tracking с successor377, выполнить новую fixture в TEST.
2. Получить full component gate и исполнить подготовленный native GUI ACK-loss
   сценарий из test/desktop-reservation-ack-204. Сверить квитанции и original custody.
3. Исполнить обычный TEST Standard save_and_exit из26: реальные формы, фоновый
   Desktop без звука, Save/Exit, замена, worker/keeper confirmation, сохранность
   истории и новая задача. Выполнить ревью и исправить важные ошибки.
4. После native результата принять reservation recovery в main. Если Reserve
   всё ещё медленный, установить причину, не маскировать её успешным headless gate.
5. Выпустить рабочую поставку с актуальной task DB/выводом и возможностью отката.
   Учесть, что Save до cutover выполняет исходный driver62: target с fix сам по
   себе его не меняет. Нужен подтверждённый graceful путь первой поставки через launcher.
6. Обновить Debian controller после подтверждения рабочей установки; проверить
   production MCP Inspect/Observe. Старые activation bindings failed operator35
   и target5a переподготовить; frozen совместимый controller не пересобирать без причины.
7. Закрыть обязательные release/Main33/fault gates в full режиме. updater-dev,
   компиляция, данные verifier и headless установка имеют разный scope доказательств.

Для каждого этапа: реальный результат, отдельное ревью, исправление важных ошибок,
честный checkpoint. Ветки26db774d и6f1d31aa пока отдельно от main.
Режим разработки по умолчанию — updater-dev; [когда обязателен full](guides/updater-development.md).
План U0–U4: [самообновление](plans/worker-self-update/README.md).
Оператор: [установленные обновления](guides/installed-updates.md).

## После рабочего Save/Exit и подтверждённой поставки

- Оптимизировать самые дорогие scans, source preparation и проверки по
  [фактическим временам](validation/updater-progress-204-2026-11-29.md#на-что-ушло-время-последнего-прогона).
  Новый runtime строился180s, replacement132s; прежний build48s не benchmark всех случаев.
- Продолжить CPU/cache измерения и получение Store timing из resident worker.
  Поддерживать минимальное хранение согласованных recovery kits и нескольких
  последних отчётов; [хранение](validation/validation-storage.md).
- Вернуться к необязательным рефакторингам и общему recovery/process observer
  только при реальной необходимости. Не заменять сохранение данных force kill GUI.

## Завершённая основа launcher

Первая версия проверена23 ноября: один первоначальный запуск Windows launcher,
затем cold cycles, Standard successor/keeper stop и recovery из Debian.
Восстановление TEST использует архив закрытого runtime и существующий initializer,
с положительным подтверждением owned process/Job exit перед повторным использованием.
[План и квитанции](plans/worker-self-update/test-launcher.md).
Независимый канал и исправления timeout/discovery добавлены позднее:
[приёмка28 ноября](validation/launcher-control-discovery-204-2026-11-28.md).
Текущий слот занят worker26; исторический cold cycle не означает, что слот сейчас свободен.

## Остальные направления

- Этапы 0–7 завершены. Проверки по каждому этапу доступны в
  [архиве этапов](done/stage0-7/README.md), а возможности повседневной работы
  описаны в [руководстве пользователя](user-friendly-guide-v1/README.md).
- Долгосрочный переход A0–A9 отложен до возврата к архитектурному плану.
  В нём сохранены последовательность внедрения и результаты этапов.
  [План Actor Model и FSM](plans/architecture-transition/README.md).
- Устройство системы, границы компонентов и контракты остаются в
  [архитектуре](architecture.md).
