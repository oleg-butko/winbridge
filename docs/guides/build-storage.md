# Место для сборок и проверок

[Временные каталоги агентов на Debian](agent-tmp.md) · [Замер .203](../analysis/agent-storage-203-2026-12-31.md).

Перед тяжёлым прогоном проверить `df -h /home/user1/winbridge` и свободное место
на Windows по `report.json → storage`. При запасе менее 6 GiB не начинать новые
сборки. Отчёты, journals, configs и пользовательские файлы сохраняются.

Локальные последовательные проверки запускаются с `CARGO_INCREMENTAL=0`.
Используйте основной `target`, чтобы повторно использовать зависимости.
Не создавайте новый полный cache для каждой небольшой проверки.
Для освобождения места достаточно удалить неиспользуемые `target/**/incremental`
только при отсутствии активного cargo/rustc. Эти файлы восстанавливаются сборкой.
Работающий controller и его exe сохраняются. При нехватке места можно удалять
устаревшие файлы в `K:\_proj-26\winbridge` и `K:\VMs\shared\WinBridge`
по правилам [AGENTS.md](../../AGENTS.md#работа-с-файлами-и-безопасностью).

Очистка Debian 2026-10-14: удалены только четыре incremental-каталога основного
Rust workspace и native desktop. Освобождено 20,810,207,232 bytes (~19.4 GiB),
доступно 28,755,800,064 bytes (~26.8 GiB) вместо 7,945,592,832 bytes.
Исходники, настройки, БД, логи, reports и работающий controller не изменялись.

Историческое измерение Windows gate b.1,13 октября: после сборки оставалось 32,443,744,256 bytes
(~30.2 GiB); [native report](../plans/architecture-transition/windows-fenced-request-gate-2026-10-13.md).
Это измерение конкретного прогона, а не обещание текущего свободного места.

Для full CAS повтора после исправления используйте
`--task-cas-reuse-build-cache <run-id>`: [проверка receipt и lease](../validation/windows-workflow-validation.md).
Новые исходники, test-temp/state и report отдельные; Cargo target один.
Результат предыдущей попытки сохраняется в её отчёте.

Текущие validation targets и compiler-owned source mirrors размещаются в
cache/validation-v1 с role leases, source/work и одноразовыми tmp namespaces.
Для инвентаризации использовать scripts/clear-validation-compiler-cache.ps1;
Apply требует отсутствия активных владельцев и сохраняет configs/journals/reports.
[Контракт кэша](updater-development.md),
[отдельная ротация updater archives](updater-archive-retention.md).
Разрешённые TEST runtime можно очищать после подтверждения завершения их процессов.
