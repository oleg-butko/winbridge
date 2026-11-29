# Управление существующим TEST launcher независимо от worker

Клиент `scripts/launcher-control.py` запускается на Windows пользователем один раз.
Пакеты исполняет native launcher слота204, а клиент передаёт ему запросы через
локальный IPC. Debian публикует запросы в доверенном WinBridge shared namespace.
Новых портов, firewall rules, services, конфигурации worker или прав ОС нет.

Причина: после resident timeout worker доступен только для чтения, поэтому не может
выполнить даже команду обращения к launcher. Ранее каждый такой вызов требовал
ручного запуска. Зависеть от worker для восстановления самого worker неправильно.

Папка обмена: `K:\VMs\shared\WinBridge\launcher-control-204`.
ready.json содержит sessionId; новый запрос должен явно закрепить эту сессию.
requests/<requestId-UUID>.json и responses/<requestId-UUID>.json.

Request schemaVersion1: sessionId, requestId, operationId(UUID), kind.
`inspect-package` читает native статус и последние64KiB stdout/stderr конкретной
операции. `run-package` дополнительно содержит sourceDirectory (относительно
WinBridge shared), stageName (один basename под updater/staging), manifestSha256.
Клиент копирует только объявленные проверенные файлы, а native launcher повторно
проверяет manifest/файлы и создаёт процесс вне TEST Job. Запрос не содержит shell
команд. Manifest — уже существующий servicePackageVersion1; новый execution API
не вводится. Namespace доверенный: writable туда агент может передать проверенный
service package с теми же правами пользователя, что прежний local launcher client.

До Run сохраняется локальный immutable intent. Неизвестный ответ не повторяет Run;
повтор того же запроса наблюдает тот же operationId. Изменённый intent отвергается.
После перезапуска клиента старая сессия не исполняется; новую inspect-заявку на
прежний operationId можно отправить отдельно. При ошибке не создавать новый Run
до разбора прежней попытки. Выход клиента не останавливает принятые launcher tasks.

Windows канал принят: inspect/readonly probe, подготовленный production rollback
и обновление control-клиента выполнены без новых ручных команд. Startup
`K:\VMs\shared\WinBridge\launcher-control-204\Start-launcher-control.cmd`
не содержит PID. Пользователь запускает native launcher и этот клиент после входа
в Windows; дальнейшие package requests приходят из Debian. Нативный launcher
нужен вне Windows Job, как в исходном сценарии запуска из Проводника.

Actual PID берётся из named pipe текущего user SID и сверяется с expected EXE;
client pin/hash и native peer checks сохранены. Ready содержит launcherPid как
последнее наблюдение, clientPath, clientSha256 и sessionId. Перед запросом PID
обновляется. Явный --launcher-pid нужен только для diagnostic pin.

Ответ phase=observation_pending с observationError означает временную недоступность
статуса, automaticReplay=false. Sender продолжает ждать тот же request/operation,
не отправляет новый Run. Client делает readonly retry с backoff до10s; неизвестный
Run не повторяется. Terminal error/auth/package mismatch отделены от pending.
[13 unit tests и реальные Windows операции](../validation/launcher-control-discovery-204-2026-11-28.md).
