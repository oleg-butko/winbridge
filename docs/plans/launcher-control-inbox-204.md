# Управление существующим TEST launcher независимо от worker

Клиент `scripts/launcher-control.py` запускается на Windows пользователем один раз.
Пакеты исполняет прежний native launcher11748, а клиент передаёт ему запросы через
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

Linux:5 tests passed (unknown acceptance/no replay, changed intent, path/hash
refusal, dangling links, bounded fixed-scope output). Windows запуск ещё ожидается.
Приёмка: inspect failed42 → новый read-only package/outside-Job probe с возвратом
stdout/stderr → фактическое восстановление. Готовность Windows пока не заявлена.
