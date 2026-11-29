# Самообновление: план U0–U4

Актуализировано29 ноября2026. Последняя headless TEST установка завершена;
рабочий source62 остаётся прежним. На новой26 требуется отдельная native проверка
Save/Exit и восстановления ACK. [Точный checkpoint](../../handoff.md),
[результаты и следующий порядок](../../validation/updater-progress-204-2026-11-29.md).

Прежний план и хронология Main25–Main33 сохранены в
[историческом снимке](../../history/updater/implementation-plan-through-2026-11-29.md).
Успех старого Main33 не закрывает приёмку последующих изменений.

## Пакеты и критерии готовности

| Пакет | Реализация и доказательства | Что ещё требуется |
| --- | --- | --- |
| U0: preflight/build staging | Verify source/archive, exact manifest, source plan, сборка и candidate checks реализованы. | Закреплять новый source/пакет и scope полного candidate gate при изменениях. |
| U1: source transaction/supervisor/maintenance | Journal, ownership, source leases, supervised build и pre-cutover abort реализованы и применялись. | Проверять текущий failure mode и окончательное освобождение original custody, не только terminal root. |
| U2: same-schema apply/agent tracking | Standard replacement, activation, worker confirmation и MCP Inspect/Start/Observe реализованы; последние headless TEST переходы прошли. | Непройденные fault/release gates актуального source; поставка новой версии в production. |
| U3: Desktop/миграции | Save/Exit и сохранение форм реализованы; положительные GUI проверки есть на прежних builds. | Native ACK-loss и обычный TEST Save/Exit на26. Поддержку миграции доказывать для точных схем, не произвольного downgrade. |
| U4: следующий bootstrap/installed update | Реальные последовательные обновления, supervisor/keeper и original-session handoff проверялись. | Приёмка текущих изменений и итоговая рабочая поставка с данными и rollback. |

Эта таблица различает готовый код и границы его проверки; она не объявляет
U2–U4 закрытыми целиком. Текущий updater journal schema27 независим от worker
journal19, app version0.2.0 и frozen SDK конкретного исторического Main gate.

## Постоянные пути и границы

- Рабочие EXE находятся в runtime; updater заменяет четыре EXE и installed manifest.
  Config, актуальная task DB и output сохраняются.
- Подготовка — .winbridge/updater/staging/<run>, backup/recovery — archives/<operation>.
  Ротация хранит минимум проверенных комплектов; незавершённые операции закреплены.
- Shared содержит готовые delivery/packages/reports. Build caches и SQLite локальные.
- TEST network EXE сохраняет постоянный разрешённый путь runtime-test-204;
  slot reuse требует confirmed owned process/Job exit и согласованного tracking.
- Отдельный updater journal владеет update transaction; task execution authority
  остаётся у worker, physical custody — у исходного supervisor/keeper.

## FSM и разрешения

Принятие ключа не равно запуску процесса; SQL commit не равен подтверждению
нового рабочего режима. Unknown ACK наблюдается в той же попытке. Новый key,
перепривязка context и cold reconstruction из history не являются восстановлением.
Существующие process/file/config/Job pins и исходные deadlines сохраняются.
После завершения сверять runtime, оба journals, connected worker, maintenance,
сохранённые данные и новую task; после этапа выполнять ревью.

## Ближайший порядок

1. Согласовать launcher tracking с подтверждённым successor377 и выполнить fixture.
2. Получить full component/native GUI ACK-loss proof подготовленной тестовой ветки.
3. Выполнить normal TEST save_and_exit из26, сравнить формы и task/output history.
4. Исправить важные ошибки и принять проверенные изменения в main.
5. Проверить graceful путь первой production поставки: до cutover работает
   исходный driver62, который не меняется от одного выбора нового target.
6. Обновить рабочий runtime и Debian controller, проверить production MCP и
   оставшиеся обязательные full/Main33/release gates.

Необязательные scans/cache/CPU оптимизации, общий recovery framework и A0–A9
отложены до рабочего результата. Data preservation, ownership и возможность
подготовленного отката остаются обязательными.

## Запуск проверок и оператор

Для разработки по умолчанию updater-dev; full нужен для полного candidate и
интеграционных сценариев. [Ограничения режимов](../../guides/updater-development.md).
[Оператор из Debian](../../guides/installed-update-operator.md),
[CLI/MCP и восстановление](../../guides/installed-updates.md),
[внешний test launcher](test-launcher.md),
[архивы восстановления](../../guides/updater-archive-retention.md).

Исторические отдельные gate documents сохраняют свои exact pins и критерии.
При повторе такого gate использовать его исходный контракт, а актуальную
готовность брать из handoff и новых квитанций.
