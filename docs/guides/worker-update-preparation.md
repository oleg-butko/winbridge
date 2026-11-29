# Подготовка и readonly проверки updater

Сверено29 ноября2026. Standard updater, source/build orchestration, activation и
agent/MCP entry реализованы. Текущая native приёмка ограничена конкретными builds;
новый Save/Exit ещё проверяется. [Checkpoint](../handoff.md).

Основной путь обновления — [оператор из Debian](installed-update-operator.md) или
типизированный [installed management](installed-updates.md#агентский-mcp-вход).
Внешний launcher используется для подготовленных операций при недоступном worker.
[Прежнее руководство U0](../history/updater/readonly-preparation-through-2026-11-29.md)
содержит историю реализации, а не текущий список неподключённых возможностей.

## Проверка поставки

Проверенный winbridge-update из установленного runtime или подготовленного
cohort поддерживает readonly команды:

```powershell
.\winbridge-update.exe verify-archive K:\path\to\source.zip <ZIP_SHA256> <MANIFEST_SHA256>
.\winbridge-update.exe verify-source K:\path\to\incoming <MANIFEST_SHA256>
.\winbridge-update.exe --config K:\path\to\winbridge-update.local.json plan K:\path\to\incoming <MANIFEST_SHA256>
.\winbridge-update.exe --config K:\path\to\winbridge-update.local.json journal status
```

verify-archive проверяет ZIP/manifest/actual bytes; verify-source — локальное
поколение. plan сравнивает source и показывает blockers/Add/Replace/Remove/Keep.
`canApply` относится к source plan, а `runtimeUpdateReady:false` в этом ответе
означает scope readonly planner, не отсутствие реализованного Standard updater.
Эти команды не выдают установочное разрешение и не подтверждают запуск/успех.

Installation config, clean full source ZIP с built UI, exact hashes и текущая
installation/context/generation проверяются отдельно. Не заменять existing
configs примерами и не собирать из меняющегося shared дерева.
[Readonly образец config schema3](../../examples/windows-update.config.json) не
включает installation policy; для установленного режима initializer создаёт
schema4. Не копировать readonly пример поверх рабочего config.

Полный [состав и команды](installed-updates.md).

## Разработка и полный candidate

По умолчанию python3 scripts/check-updater.py использует updater-dev и проверяет
часто меняемые worker/updater без frontend/Desktop/Windows controller. Это не
полная установка или migration/compatibility proof. Full candidate, Main33 и
GUI gates требуют предусмотренного полного режима и original ownership guards.
[Подробности и Windows параметры](updater-development.md).

Диагностика конкретного update и retire-unstarted описаны в
[установленных командах](installed-updates.md). Init/retire/установка являются
отдельными effectful операциями; не включать их в readonly проверку пакета.
