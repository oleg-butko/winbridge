# Однократный рабочий переход .204

Эксперимент оператора: проверенный app source ce59138b, без изменения target
пакета. Скрипт устанавливается с session-runtime.ps1 и
prepare-windows-installed-update.ps1 в новый Windows updater/staging каталог.
Прямой запуск из репозитория не предусмотрен. Значения baseline, target, runtime,
config и источников закреплены для установки .204 от24 ноября2026.

PlanOnly проверяет пакет/установку без старта и обновления. Обычный запуск
требует Explorer/outside Job и отсутствия уже работающего production worker;
старый процесс пользователь закрывает в его Terminal tab. Скрипт сам никого
не останавливает. Новый worker проверяется через сохранённый handle/PID/birth,
запрос Standard выдаётся один раз. Внешний наблюдатель переживает выход старого
worker; сохраняет локальный и shared report, сверяет committed/worker_confirmed,
историю и новую fenced fixture. Новый worker остаётся работать. Повторный запуск
после записи operation не разрешён; неизвестный исход не повторяется.

Core updater deadlines не меняются. Бюджет наблюдателя3600s относится только к
наблюдению. Никакого COM/Terminal breakaway, правки конфигов/SQL или test-slot
доступа к production. Подготовка пока не означает выполненный production update.

Подготовленный пакет на Windows:
`K:\_proj-26\winbridge\.winbridge\updater\staging\production-transition-ce59138-204`.
Task8e5b32fb подтвердила PlanOnly, syntax, отказ реального inherited Job,
отсутствие operation/start/update и неизменность production2460. Созданы основной
ярлык `Start WinBridge PRODUCTION update 204.lnk` и резервный запуск неизменённого
worker (только если update не выдавался). Пакет manifest SHA:
950d3d9452e09cfe2e20d842e53cc0c6adb6a30e2d360ccc5f547590fe526917.

Пользователю отправлено действие: закрыть старую рабочую Terminal tab и открыть
основной ярлык из Explorer. Пока действие ожидается, не выдавать Windows-задачи:
закрытие старого worker может прервать их. Наблюдать shared
`K:\VMs\shared\WinBridge\production-ce59138-204-20261124\report.json`;
локальный полный отчёт находится в `operation` внутри пакета. Отсутствие report
не доказывает, что пользователь ничего не запускал: preflight мог завершиться
раньше. Не повторять update/start после появления operation/intent.

Ревью после запуска: в будущей версии helper успешный connected сохраняется
и при первом успешном probe; ready дополнительно ждёт journal supervisor phase
keeper. Уже запущенный Windows-пакет950d/c58 не изменяется: для его приёмки
после завершения нужна отдельная readonly проверка keeper. Это изменение
наблюдателя, app sourcece и выполняемый update остаются прежними.

Фактический рабочий переход d6e48074-f995-422a-9ef0-b86e42d47de6 завершён:
worker9052/ce, keeper2624 вне Job, root committed, worker_confirmed, история
сохранена, fixturee89790e1 прошла. Старый report.json оставлен failed: оператор
c58 ошибочно остановил наблюдение на историческом committed/waiting сообщении.
Это не ошибка updater и не повод повторять upgrade. Независимые подтверждения
лежат рядом: verification-after-observer-stop.json, process-lifetime-proof.json,
history-byte-proof.json и observer-fix-validation.json.

Исправленный source84527e76cbe8092d7238d0e41b6b7df2701b3aad2913dd57be190371c7cc43b2
прошёл native regression task04ffda7c: воспроизведён настоящий waiting response,
проверены indeterminate/другая ошибка, keeper gate и отказ inherited Job.
Test-Observer-Regression.ps1 — воспроизведение этой отдельной .204 приёмки,
а не универсальный тест для других установок. Первые диагностические wrappers
были отвергнуты по лимиту аргументов и ошибке генератора; они не повторяли update.
Windows-пакет исходной операции не перезаписывался.
