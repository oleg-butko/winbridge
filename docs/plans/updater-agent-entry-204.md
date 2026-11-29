# Агентский вход в установленный updater: следующий вертикальный сценарий

28 ноября 2026, .204. Рабочий анализ на отдельной ветке; не утверждение готовности.

## Что уже работает

Обычное обновление рабочего runtime подтверждено в
[отчёте](../validation/production-resident-update-204-2026-11-28.md).
`UpdateManagementCommand` и Windows local IPC уже предоставляют Inspect, Start,
Observe и AbortBeforeCutover. Менеджер сохраняет исходный запрос, удерживает
ресурсы попытки и возвращает историческое наблюдение после смены worker.
Независимый launcher control позволяет проводить восстановление при недоступном
worker; MCP через worker не заменяет этот канал.

В MCP сейчас нет admission/observe для updater. Readonly extension явно не
разрешает управляющие команды; frozen LocalRequest менять ради этого не нужно.

## Ближайший результат

Агент читает установку, один раз подаёт явный запрос и наблюдает тот же ключ после
разрыва связи. Используются существующий management manager и его policy,
Save/Exit, source verification, backup, release и подтверждение нового worker.
Не добавлять второй механизм обновления.

1. Исправить разбор MCP JSON: повторные поля должны отклоняться до dispatch,
   включая вложенный idempotencyKey и escaped имена. Value сейчас теряет их.
2. Выделить общий обработчик существующего management manager, сохраняя
   сериализацию admission и исходные ресурсы. IPC и будущий сетевой вход должны
   попадать в один обработчик. Не держать Store-lock при ожидании manager.
3. Добавить отдельный типизированный management session contract и объявление
   его поддержки. Старый worker возвращает отсутствие возможности, без fallback
   на произвольную shell-команду. Не использовать readonly extension для Start.
4. Привязать новый Start к наблюдавшимся worker generation и journal context.
   Уже принятый точный key/payload возвращает наблюдение исходной попытки;
   непринятый запрос нельзя молча перенаправить на новое поколение worker.
   Windows caller identity получает сам worker из текущей регистрации; Debian
   PID или переданные клиентом runtime/exe paths не дают authority.
5. Подключить controller/MCP inspect, start, observe. Unknown reply означает
   Observe того же key, без автоматического второго Start. Вернуть существующий
   management reply (phase/error/update/coordinator), не новый граф custody.
6. Проверить один настоящий цикл через stable runtime-test-204, затем ревью:
   duplicate Start, обрыв ACK, reconnect/смена поколения, неверный пакет/установка,
   отказ старого worker. Сначала updater-dev; full нужен для изменённой полной
   установки/GUI/миграции, а не для каждого изменения MCP parser.

## Что обязательно сейчас и что отложено

Обязательны сохранение текущей task DB/output и rollback-комплекта, явный допуск
установки, одна попытка по ключу, честный indeterminate, наблюдение после cutover.
Ограничения Main33 и ownership не ослабляются. Не вводить дополнительные барьеры,
если уже существующий менеджер проверяет тот же риск.

Полная матрица crash после каждого file intent, новый интерфейс всех внутренних
ресурсов и долгосрочные A0–A9 compatibility stages остаются отдельными задачами.
Проверки существующих реальных рисков не объявлять завершёнными по одному успеху.
Правило старого U2 об отсутствии rollback после journal effects нельзя смешивать
с разрешённым пользователем подготовленным восстановлением: оно сохраняет текущую
базу задач и архивирует новую историю, а не возвращает старую task DB.

## Промежуточная реализация общего входа

Ветка feat/updater-agent-management-204: IPC вызывает
`Worker::manage_installed_update`, который обращается к исходному State через
Weak registration, учитывает in-flight callback при shutdown и не создаёт новый
manager. `State::dispatch` сериализует полный admission/history lookup. Политика,
Start/Observe/Abort и удержание ресурсов прежние. Weak исключает цикл
Registration → State → Registration; после остановки serving новый dispatch
отклоняется, даже если фоновая попытка ещё удерживает State.

Ревью: два Windows unit cases проверяют отказ по binding/version до чтения
частичной истории и exact historical Start без relaunch после утраты worker.
Windows MSVC Clippy --lib --tests passed; это пока компиляция, не исполнение
Windows-тестов. MCP/session routing ещё не подключён.

## Состояние agent entry в feature

Код пунктов1–5 подключён: отдельная session family, общий State dispatcher,
context/generation pins и original-key observation, controller negotiation и MCP.
Linux protocol/transport/controller tests, MCP Unix IPC и unsupported-worker TCP
проверены. MSVC --all-targets Clippy passed; TypeScript generated/typecheck passed.
Пункт6 остаётся открытым: full/Windows и настоящая установка через этот вход.
Текущий рабочий runtime не обновлён. Успех старого native baf76874 подтверждает
только общий dispatch до последующих agent изменений.

## Результат 29 ноября

Пункты1–6 завершены для указанного вертикального сценария: Linux/full1467,
Windows/full884, late-close12 и настоящий MCP headless переход в TEST прошли.
Exact Start после смены поколения возвращает прежний root, changed payload
отклонён; текущие task records/events/output сохранены полностью.
ACK-loss проверен на настоящих memory WebSocket frames, не принудительным
обрывом реальной установки. Старые отметки «ещё не подключён/не выполнен» выше
описывают промежуточные checkpoints. Production rollout — отдельный следующий
этап; полная crash matrix/Main33 этим gate не объявляются завершёнными.
[Отчёт](../validation/updater-agent-entry-204-2026-11-28.md).
