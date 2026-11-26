# Launcher service packages, .204, 26 ноября2026

Code81b13e38 в `feat/launcher-reviewed-operations-204`. Не слито в main до actual
приёмки запуска пакета вне Job. Рабочий runtime не заменялся.

## Что проверено

Linux10 launcher tests passed. Windows taskd8f2c3d9-6ef2-4a64-a85d-b4b5deca3f5a:
15 tests passed/0 ignored, сборка тестов59,91s, сами tests0,04s, EXE build8,43s.
MSVC Clippy с tests/-D warnings, fmt/diff checks passed.

Новые проверки: unlisted entry script/чужой slot/case collisions/traversal/Windows
aliases; digest mismatch; actual запрет write/delete при удержании reviewed file;
restart с Running→Indeterminate, повтор исходного UUID без нового запуска,
другой payload и новая операция при indeterminate отвергаются.
Старый launcher2948 проверен новым CLI: capability refusal до service request.
Это unit/native-file proof, не proof actual outside-Job child.

Windows free18,55→18,30GB; Debian16GB. Network tests/новые порты не использовались.
Report: shared `launcher-service-packages-204-20261126/launcher-native-report.json`.

## Ревью и решения

- При запуске отдельная durable квитанция до spawn; Child удерживается до wait,
  даже если последующее получение stamp/запись receipt не удалось.
- Прямые stdout/stderr file handles, без pipe, зависимости от TEST worker или
  его Job. Launcher проверяет себя и созданный child вне Job, без breakaway.
- SHA256 манифеста и файлов, read pins, local staging, fixed portable PowerShell;
  нет execution-policy bypass. Это trusted same-user operation, не sandbox.
- После неизвестного ACK только package-status с тем же UUID. После рестарта
  без исходного Child handle — indeterminate. Автоматический replay запрещён.
- `exited` не подменяет итог recovery: проверять его штатный completion report,
  оба журнала, actual connection и сохранение истории.
- UI/tray launcher, автозапуск и универсальное восстановление потерянного handle
  отложены. Сейчас важны независимый запуск, отсутствие дублей и диагностика.

## Поставка

Task9b80ffed-b5f5-4370-be84-cee9aeb9e5f4:
`K:\_proj-26\winbridge\.winbridge\updater\test-launcher-204-service-v1\winbridge-test-launcher.exe`,
SHA256 `6c46ea12469e10fa41bfef4a467bc673b19f46fdeb06af32affac1fda0c2b165`.
Старый image/shortcut не изменён. Новый CMD:
`K:\VMs\shared\WinBridge\launcher-service-packages-204-20261126\Start-launcher-204.cmd`.

Task8104bfde-7f74-4098-b14f-f7b903179d45 штатно остановил исходный run14 через
его launcher2948: stopped, tracked=[], процессы test runtime отсутствуют,
worker.lock/owner.lock свободны. Старое окно можно закрыть. Temporary generated
fixture direct policy сохранена для следующего observer15, exact original backup
c00c690e... проверен; вернуть после окончательного owned stop.

## Продолжение после manual ready

Новый процесс объявляет service packages v1. Через production task вызвать новый
CLI `--slot 204 run-package PID UUID MANIFEST SHA`, затем package-status.
Сначала probe manifest:
`.winbridge/updater/staging/launcher-service-probe-204-20261126/probe-package.json`,
SHA256 `bdce8e403eaaaeea0078347e7b43e3fa0963005d985d97b42c7867d0c1b711e0`.
Проверить once-proof.json/outsideJob/точные аргументы, оба logs, duplicate UUID
возвращает тот же PID и после exit не создаёт новый effect.

Потом новый launcher start15 (тот же TEST config/context), фактическое1144
подключение, independent observer. Frozen recovery directory:
`.winbridge/updater/staging/recover-bootstrap-9038-204-20261126`.
Inspect manifest `recovery-inspect-package.json`, SHA
`4ac975262d45a5997f35888dee204b00410b335832d655356f765b57fd312bc6`;
Apply manifest `recovery-apply-package.json`, SHA
`43c0e8fcffd284a50deb3df0c1b4c91198aa43667b8ee4926514889d7dab8972`.
Файлы прежнего reviewed пакета не менялись; добавлены только manifests.
Проверить Desktop normal Exit до Apply (скрипт умеет ждать15min, не kill).
Не выполнять старый recovery CMD вручную параллельно и не повторять старый
Standard key. После recovery — полный main57b пакет, закреплённый в
[плане recovery](../plans/worker-self-update/abandoned-bootstrap-recovery-204.md).
