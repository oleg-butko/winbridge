# Launcher service packages, .204, 26 ноября2026

Launcher code81b13e38 перенесён в main как92431a09 после actual service-package
приёмки. Разовые recovery helpers/SQL и исправление их Json остаются в ветке
`feat/launcher-reviewed-operations-204`. Native рабочий runtime при приёмке
launcher не заменялся. Следующий ordinary update57b выполняется отдельно.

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


## Actual приёмка и восстановление после ready

Новый launcher27368, TEST run15/worker25236/generation46cfab10 подключён к1144.
Task5cbf6b3f принял package operationd21f2e88: actual outside Job, child12292,
оба UTF-8 logs, exact Unicode/space/literal args; duplicate во время работы и
после exit вернул тот же PID, другой SHA для того же UUID отвергнут. В первом
probe v1 не был явно выставлен Console.OutputEncoding: кириллица в logs была
заменена вопросительными знаками. Исправлен только fixture v2, не launcher EXE;
пакеты с UTF-8 logs обязаны выставлять кодировку сами. Raw bytes не преобразуются.

Readonly inspect through launcher operationa2517920 подтвердил DesktopAbsent,
executionDomainEmpty, requested0/intent/epoch10. Apply3139568c/PS11280
создала consistent archive, pause, retired/rootFailed1+supervisorStopped1/epoch11,
затем cold b48 PID21444/birth134401609594007201, connected1143.
Архив: `.winbridge/updater/archives/recover-bootstrap-9038-20261126T1001582790Z-e9f32abb`.

Original coordinator завис после выхода native helper на ReadToEndAsync: live
cold child удерживал writer handle; отсутствие EOF не означает живой helper.
Наблюдение подтвердило отсутствие native children у11280, существующий cold
receipt и actual подключённый21444. Завершён только закреплённый original PS11280,
не worker и не launcher. Original service operation честно exited125.
Taskaecb08c0 подтвердил тот же cold worker, оба journals, **611 TaskRecords и5680
output rows без изменений** и вернул очередь revision1→2/running. Completion в
архиве и shared/recovery-completed.json. Native retire/start не повторялись.

Исправление Json в экспериментальной ветке: успешный --start принимает durable create-only receipt
только после native exit0 и exact helper/archive command; physical cold PID/birth/
config/context/connection/history gates в caller сохранены. Для прочих exited
commands отсутствие EOF теперь диагностируется за2s. Это budget только чтения
после actual process exit, не ограничение исполнения и не новый startup deadline.
Windows task36a05887 прошёл4 gates: actual durable acceptance, wrong root refused,
обычный stdout/stderr JSON, настоящий inherited writer у живого finite child.
Диагностика2,30s; child завершён по gate release с ожиданием собственного handle.
Рабочий runtime при проверках не менялся. Старый frozen Apply не обновлялся.

При чтении живого stdout.log нужен FileShare.ReadWrite (обычный ReadAllText
отвергает открытый writer). Это также исправлено в readonly observer.
Универсальный restart/handle adoption, UI launcher и нормализация любых epochs
остаются отложены. Сейчас важны working service launch, preserved data/rollback,
и последующий штатный update fixed worker; full Main33 этой проверкой не заявлен.
