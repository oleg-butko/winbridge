# Самообновление: план U0–U4

Актуализировано 5 декабря 2026. На .203 пройдены нативные TEST Save/Exit
и восстановление потерянного Reserve ACK. Рабочий headless Standard
`62c27d27 → 26db774d` сохранил историю, новый Debian controller прошёл проверку
MCP. Пройден полный Main33 `worker19-updater27-headless` с двумя сетевыми
циклами и независимой проверкой отчёта.
[Точный checkpoint](../../handoff.md), [остальные этапы](../../roadmap.md).

Прежний план и хронология Main25–Main33 сохранены в
[историческом снимке](../../history/updater/implementation-plan-through-2026-11-29.md).
Успех старого Main33 не закрывает приёмку последующих изменений.

## Пакеты и критерии готовности

| Пакет | Реализация и доказательства | Что ещё требуется |
| --- | --- | --- |
| U0: preflight/build staging | Verify source/archive, exact manifest, source plan, сборка и candidate checks реализованы. | Закреплять новый source/пакет и scope полного candidate gate при изменениях. |
| U1: source transaction/supervisor/maintenance | Journal, ownership, source leases, supervised build и pre-cutover abort реализованы и применялись. | Проверять текущий failure mode и окончательное освобождение original custody, не только terminal root. |
| U2: same-schema apply/agent tracking | Standard replacement, activation, worker confirmation и MCP Inspect/Start/Observe реализованы. Рабочий headless переход на26 и MCP Inspect/Observe подтверждены. | Проверить оставшиеся fault/release gates актуального source. |
| U3: Desktop/миграции | Сетевой TEST Save/Exit из26 и новый нативный Reserve ACK-loss пройдены, подтверждены сохранение форм и завершение GUI Job. | Проверять миграцию для точных схем, указанных в каждом профиле. |
| U4: следующий bootstrap/installed update | Full Main33 подтвердил два нативных обновления, переход оригинального владельца и историю задач. В рабочей установке26 подтверждены keeper, актуальные данные и комплект восстановления. | Сверить оставшиеся release/fault gates перед следующей поставкой. |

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

1. Подготовленный возврат целого комплекта и отказы при изменении журнала/владельца
   подтверждены на .203 и приняты в main. Последний component full проверен.
   Standard TEST .204 затем подготовлен через initializer/launcher, connected
   и fixture подтверждены. Далее — подготовка рабочего перехода source26
   с recovery и независимым observation; ограничения исходной версии в handoff.
2. После каждого этапа исправлять выявленные важные ошибки и проверять исходные квитанции.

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
