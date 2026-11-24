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
