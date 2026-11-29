# Launcher control: обнаружение PID и ожидание статуса, .204, 2026-11-28

Рабочий control-клиент больше не закрепляет PID11748. Он определяет текущего
Windows user SID через whoami, открывает slot204 named pipe, получает PID через
GetNamedPipeServerProcessId и проверяет QueryFullProcessImageNameW против известного
native EXE. SHA native файла4cd3bec5e77be0cfb27efd4772fd4485e7e7e32f5cf20f50fdffb31116541e12
по-прежнему проверяется перед вызовом; native CLI затем сам проверяет peer PID.
Путь/роль не выбираются из произвольного списка процессов. Handles закрываются,
busy/missing pipe имеет bounded wait со sleep, background subprocess без окон.

Default PID отсутствует; --launcher-pid остаётся явным diagnostic pin.
Каждый запрос обновляет PID, Ready публикуется после обнаружения и повторно при
смене сервера. Session fence, immutable intent до Run и запрет повторного запуска
сохранились. Старые session IDs кэшируются как ignored, чтобы не перечитывать их
каждую секунду. Startup CMD и Debian helper тоже освобождены от hardcoded11748.

## Проверки и поставка

13 Linux tests passed: actual request/intent flow, PID1234→5678 после unknown Run
с единственным Run, wrong image refusal, SID parsing, publication failures,
переход observation_pending→terminal только через package-status.
Native discovery3133dc10 exited0: kernel определил actual11748, readonly inspection
f93f8552 прошёл через автоматически выбранного peer. Result/SHA verified twice.
Это проверка настоящего Windows API; сам native server в этой итерации не
перезапускался. Изменение PID сервера проверено отдельным unit сценарием.

Два подготовленных service packages обновили только Python control-клиент:
8c3aa4d2 (13772→14840), затем34c0634c (14840→4396). Оба exited0, frozen result/SHA
проверены дважды; новая сессия подтвердила статус самого обновления без повторения
Run. Новых ручных Windows команд, портов, services или прав не потребовалось.
Current client4396/sessione137319c-20c1-4de9-bad9-1f5a9850892f,
SHA38954b50e5ce389a970b43ddd676349ff631c2090cef865b920a40a6543fd68d,
local script `.winbridge/updater/staging/launcher-control-observation-204-20261129T011050Z/launcher-control.py`.
Shared `WinBridge/launcher-control-204/launcher-control.py` byte-equal Git source.
`Start-launcher-control.cmd` запускает его без PID argument; оба файла validated.

## Выявленный при приёмке важный дефект

Через новый канал native operation041f58ea остановила TEST run22/root67e1cd07.
Первое чтение статуса получило Supervisor IPC connect timeout, но сама операция
успешно завершилась. Повторный Run НЕ отправлялся; readonly inspection подтвердил
exited0, run.phase=stopped, trackedUpdates=[], kernel processes/Job empty (проверка
в native stop_successor). TEST17592/keeper18240 закрыты штатным owned stop.

Причина ложного отказа: Python прекращал наблюдение после краткого connect timeout
во время длительного control action. Теперь timeout/temporary pipe errors после
saved intent либо в inspect дают observation_pending+observationError. Loop ждёт
1/2/4/8/10s и повторяет только inspection, потому что saved intent уже существует.
Изменённый пакет/auth/path/неподдержанный protocol остаются terminal errors.
Native CLI caller budget100s покрывает две control RPC по45s; внутренние connect,
updater startup/handoff/freshness deadlines не продлеваются.

Native b94dd2e9 exited0 проверил first simulated timeout + actual second readonly
call к041f58ea, calls=[package-status,package-status], без Run. Frozen result/SHA
прочитаны дважды. Настоящая остановка и её наблюдение — раздельные факты.

Production worker22004/gen66d36f2d-eed9-43ed-ba1a-1595d934dcce/keeper9384
не менялись, connected/idle/no maintenance error. Native launcher11748 оставить,
TEST остановлен, новый client4396 работает скрыто. Активных Windows проверок нет.
Произвольные старые native процессы не завершались по одному PID.

## Backup и восстановление вручную изменённых файлов

Перед первым изменением двух важных untracked файлов выполнен codex-backup,
результат проверен byte-for-byte. Git source/delivered generated Python отдельно
не копировались. Restore возвращает старый PID-bound startup/helper; это команды
на случай намеренного отката этих файлов, они не выполнялись.

Источник: `/mnt/hgfs/shared/WinBridge/launcher-control-204/Start-launcher-control.cmd`.
Backup: `/home/user1/backup/codex/snapshots/20261128T215120.932426075Z-40494/mnt/hgfs/shared/WinBridge/launcher-control-204/Start-launcher-control.cmd`.

```bash
cp -a -- /home/user1/backup/codex/snapshots/20261128T215120.932426075Z-40494/mnt/hgfs/shared/WinBridge/launcher-control-204/Start-launcher-control.cmd /mnt/hgfs/shared/WinBridge/launcher-control-204/Start-launcher-control.cmd
```

Источник: `/home/user1/winbridge/.winbridge/review-204-2026-11-23/launcher-control-request.py`.
Backup: `/home/user1/backup/codex/snapshots/20261128T215121.152127175Z-40509/home/user1/winbridge/.winbridge/review-204-2026-11-23/launcher-control-request.py`.

```bash
cp -a -- /home/user1/backup/codex/snapshots/20261128T215121.152127175Z-40509/home/user1/winbridge/.winbridge/review-204-2026-11-23/launcher-control-request.py /home/user1/winbridge/.winbridge/review-204-2026-11-23/launcher-control-request.py
```
