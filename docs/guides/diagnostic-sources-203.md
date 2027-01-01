# Где искать сведения для диагностики

Для текущей версии и открытых попыток сначала сверить [handoff](../handoff.md)
и [запись своего агента](../agents/README.md). Для чтения сохранённых данных
использовать [локальный CLI](agent-diagnostics.md). Для рабочего обновления
действует [руководство по установке](installed-updates.md). Датированные
материалы ниже описывают отдельные решения и проверки. Они не подтверждают
состояние запущенных процессов и не дают разрешения повторять команды.

## Карта компонентов

| Вопрос | С чего начать |
|---|---|
| Кто показывает статус и запускает графическую оболочку | [Desktop](../../apps/desktop/README.md), [уведомления](../../modules/attention/README.md) |
| Кто выполняет команды и следит за процессами | [Runner](../../modules/runner/README.md), [платформенные операции](../../crates/platform/README.md) |
| Откуда берутся файлы и вывод | [Синхронизация](../../modules/workspace-sync/README.md), [чтение логов](../../modules/log-reader/README.md) |
| Как устроены контракты | [Модули](../../modules/README.md), [диаграммы](../diagrams/README.md), [примеры](../../examples/README.md) |
| Как воспроизвести проверку на Debian | [Тестовые данные](../../tests/fixtures/README.md), [обслуживание кэшей сборки](../../scripts/build-cache-maintenance/README.md) |

## История решений и проверок

### Запуск, наблюдение и нагрузка

- [Вход агента в установленный updater](../plans/updater-agent-entry-204.md), [управление launcher](../plans/launcher-control-inbox-204.md).
- [Холодный старт supervisor](../validation/cold-supervisor-startup-204-2026-11-28.md), [бюджет чтения resident](../plans/resident-readonly-budget-204.md), [общий источник Info контроллера](../plans/controller-projection-snapshot-204-2026-11-27.md).
- [CPU активного и ожидающего worker](../plans/active-worker-idle-204-2026-11-27.md), [опрос экрана](../plans/native-display-polling-204-2026-11-27.md).
- [Данные скрытого Desktop](../plans/run-speed/hidden-desktop-data-polling-204-2026-11-26.md), [видимость окна и renderer](../plans/run-speed/native-visibility-probe-204-2026-11-26.md).

### Жизненный цикл Desktop

- [Фоновый запуск](../plans/worker-self-update/desktop-background-203-2026-11-10.md), [поведение tray после обновления](../analysis/updater-background-tray-203-2026-11-19.md).
- [Проверка скрытого окна](../plans/worker-self-update/desktop-native-window-review-203-2026-11-11.md), [повтор после исправления сборки](../plans/worker-self-update/desktop-cache-retry-203-2026-11-11.md).
- [Владелец публикации](../plans/worker-self-update/desktop-publication-owner-203-2026-11-11.md), [профиль schema26](../plans/worker-self-update/desktop-publication-native-profile-203-2026-11-11.md).
- [Проверка поддержки](../plans/worker-self-update/desktop-support-query-205-2026-11-12.md), [сохранение и завершение Desktop](../plans/worker-self-update/desktop-quiescence-plan-205-2026-11-12.md).
- [Владение GUI при остановке](../analysis/desktop-compatible-drain-204-2026-11-14.md), [восстановление ответа reservation](../validation/updater-desktop-reservation-recovery-204-2026-11-29.md).

### Обновление и восстановление

- [Ранние снимки этапа 1](../context/stage1-close-recovery-2026-10-05.md), [первый комплект обновления](../analysis/updater-first-release-203-2026-11-18.md).
- [План координации](../plans/worker-self-update/first-production-coordinator-204-2026-11-15.md), [продолжение в исходном supervisor](../analysis/updater-production-coordinator-204-2026-11-15.md).
- [Закрытие клиента keeper SDK25](../plans/worker-self-update/bridge-closing-sdk25-2026-11-07.md), [диспетчеризация управления](../validation/updater-management-dispatch-204-2026-11-28.md).
- [Доступ к каталогу архивов](../plans/worker-self-update/archive-pin-sharing-205-2026-11-13.md), [удержание каталога исходников](../plans/worker-self-update/compiler-directory-pins-205-2026-11-13.md).
- [Разбор восстановления TEST-204 после run8](../analysis/test204-run8-recovery-2026-11-24.md).
