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
