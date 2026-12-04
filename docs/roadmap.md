# Roadmap WinBridge

Актуальное состояние на 4 декабря 2026. На .203 завершены тестовый GUI Standard
и рабочий headless Standard, новый Debian controller прошёл проверку MCP.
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

На .203 пройдены изолированный ACK-loss и сетевой Standard Save/Exit из
`26db774d`. В рабочей установке восстановлен согласованный `src` для
`62c27d27`, через launcher установлен `26db774d`. Подтверждены keeper,
подключение и сохранность всех прежних задач и вывода.

Порядок следующих этапов:

1. **Пройдено на .203.** Windows full и native GUI ACK-loss из
   `test/desktop-reservation-ack-203`. Подтверждены один Reserve, один Observe,
   Save/Exit, сохранность форм и освобождение GUI Job. [Квитанции](handoff.md).
2. **Пройдено на .203.** Run4 архивирован. Run6 подключён на 1144 с fixture.
3. **Пройдено на .203.** Обычный Standard save_and_exit из26 с тихим Desktop,
   восстановлением форм, подтверждением worker/keeper, побайтной сверкой двух
   прежних задач и новой fixture. Launcher удерживает подтверждённый successor.
4. **Пройдено.** После native результата и ревью принята логика recovery
   reservation. От admission до штатного выхода Desktop прошло 3725 мс.
5. **Пройдено на .203.** Рабочий headless Standard `62c27d27 → 26db774d`
   через launcher. Согласованные снимки обоих журналов сохранены, 1 142 записи
   задач и 20 723 123 байта прежнего вывода совпали.
6. **Пройдено на .203.** Debian controller обновлён на 1143. Рабочие MCP
   Inspect/Observe подтвердили installed baseline и исходный update ID.
   Новая контрольная задача завершилась с exit 0.
7. Первый full Main33 `worker19-updater27-headless` на .203 остановился в
   проверке стартового окна после первого сетевого перехода. Проверка
   исправлена, исходная попытка архивирована. Новый full прогон остановился
   до замены файлов из-за запаса места на K:. Место освобождено, новый full
   Main33 принят. После его завершения сверить оставшиеся release и fault gates.
   [Квитанции](handoff.md#main33-на-203).

Для каждого этапа: реальный результат, отдельное ревью, исправление важных ошибок,
честный checkpoint. Сценарий инъекции ACK-loss остаётся в тестовой ветке.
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
Тестовый run 7 .203 штатно остановлен через launcher. Новый Main33
использует 1144 и отдельный `runtime-test-204`. Прежние данные архивированы.

## Остальные направления

- Этапы 0–7 завершены. Проверки по каждому этапу доступны в
  [архиве этапов](done/stage0-7/README.md), а возможности повседневной работы
  описаны в [руководстве пользователя](user-friendly-guide-v1/README.md).
- Долгосрочный переход A0–A9 отложен до возврата к архитектурному плану.
  В нём сохранены последовательность внедрения и результаты этапов.
  [План Actor Model и FSM](plans/architecture-transition/README.md).
- Устройство системы, границы компонентов и контракты остаются в
  [архитектуре](architecture.md).
