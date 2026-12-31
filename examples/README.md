# Образцы контрактов

`task.direct.json` и `task.recipe.json` соответствуют Rust TaskSubmission. Worker принимает их через `--config PATH submit REQUEST.json`, если зарегистрирован соответствующий проект и запущен `serve`. Controller передаёт тот же submit через локальную WebSocket сессию к выбранному worker. Это образцы для Netwatch, а не команда проверки fixture.

`worker.config.json` поддерживается loader schemaVersion 1. Зарегистрированные workspaceRoot и recipe cwd должны существовать; stateDirectory должен указывать на отдельную локальную папку вне shared. `controller.config.json` поддерживается controller loader schemaVersion 1. Все IP и Windows workspace paths — примеры, их нужно выбирать в setup. Выбранная пара VMnet8 `192.168.44.203`/`192.168.44.1` подтверждена пользователем; смена адреса Debian требует обновить listenAddress/controllerUrl. IP источника не фильтруется и записывается в activity.jsonl с ротацией; старое allowedWorkerAddresses игнорируется. Примерный port WinBridge — 1143, не Netwatch 1113. controllerUrl задаёт legacy одиночную сессию; controllerTopology поддерживает до четырёх controller с явным primary. Режимы взаимоисключающие. Snapshot publication/import, delta и resume реализованы; [путь доставки](../docs/reference/shared-folders.md).

Mapping shared folder задан пользователем. Пути в JSON не используют подстановку переменных окружения. `netwatch` — пример первого реального проекта; sourceRoot относится к соседнему самостоятельному repository. Не создавать runtime dependency на его Rust crate.

Настройка project даёт обычные recipes/direct в выбранном workspace. Она не обещает OS sandbox. Snapshot/generation binding реализован; приём команды проверяет конкретную поставку и project scope.

Project `maxConcurrentMutations` поддерживает значение1, recipe arguments фиксированы (request.arguments для recipe должен быть пустым), effective timeout ограничен request и recipe. `maxOutputBytesPerTask` по умолчанию 16 MiB; превышение помечает gap и продолжает drain. Task history/output читаются страницами; полный record берётся по Task ID, output — с cursor afterSequence. Размер страницы не является обещанием полного вывода.

`desktop.config.json` — образец файла `winbridge-desktop.local.json` рядом с desktop exe. `workerConfigPath` задаётся явно; относительный путь отсчитывается от папки desktop config.

`windows-validation.config.json` задаёт defaults для `target/debug/winbridge-validation.local.json` рядом с worker exe. Отчёты по умолчанию находятся в `K:\VMs\shared\WinBridge\validation`, fixture/state — в локальной `.winbridge/windows-validation` папке исходников. Сценарий сохраняет существующие настройки и desktop configs, для каждого прогона создаёт собственный каталог. См. [инструкцию](../docs/validation/windows-validation.md).

`windows-session.config.json` задаёт seed настроек Windows session подготовки. Скрипт создаёт `target/debug/winbridge-session.local.json`, существующий файл сохраняет. Новые worker/desktop configs и exe размещаются в отдельном локальном runtime; setup report публикуется в shared. [Инструкция](../docs/validation/windows-session-validation.md).

windows-update.config.json — readonly/source-preparation config schema3, без
installation policy. Он не является шаблоном разрешения Standard install.
Installed initializer создаёт schema4 с конкретными installation/source/config
pins. Не заменять им существующие runtime settings.
[Подготовка](../docs/guides/worker-update-preparation.md),
[установленный updater](../docs/guides/installed-updates.md).

[polling.config.json](polling.config.json) содержит штатные интервалы для
[ручного измерения фонового I/O](../docs/guides/idle-polling.md).
Локальное имя рядом с EXE — `winbridge-polling.local.json`.
