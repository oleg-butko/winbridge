# Ревью updater после передачи .204/.205, 2026-11-09

## Исходное состояние

На .203 fast-forward получен main `887f25fcec77a8cde5fb795f01fea254d78b982d`.
Предыдущий локальный main303cb8b отстал на478 изменённых файлов. Прочитан
`K:\VMs\shared\WinBridge\history\.204\console-log-2026-11-09(1)`.
Главный текущий документ — [original-session fixture](../plans/worker-self-update/original-session-fixture-2026-11-09.md).
Это ревью наиболее рискованных недавних путей, а не построчный аудит всех52 тысяч
добавленных строк: V1/V2 authorization, internal argv/strict input, original session,
opening confirmation, direct closing ACK и exclusive SQL retirement.

Controller запущен из сохранённого runtime0.2.0 на192.168.44.203:1143; существующий
config не менялся. Windows worker source48c834c/build1793126009319459400,
generation47d2d8e3-11f2-44f5-99e6-90a6b6e44123 подключён, idle0, maintenance/recovery
errors=null. Readonly Windows taskf09ca503-e96d-4c07-a093-a46c30a8523a подтвердил:
`runtime-test-204` содержит только mutex/base marker, тестовых worker/child/Cargo
нет, рабочий workerPID15084; свободно43172646912bytes. Новые network grants не
проверялись и не предполагаются. Установленный runtime не обновлялся.

Локальные скрипты очистки из предыдущей задачи сохранены отдельным коммитом
9f6d0a7. Кэши уже очищены пользователем разрешённой предыдущей операцией;
новая задача не удаляла Windows-каталоги или прежние отчёты.

## Исправленный дефект

`WorkerUpdateBridge::accept_original_worker_authorization` в V1 принимал socket,
затем ждал request через обычный IPC timeout и лишь после этого проверял actual
created-child peer. V2 уже проверял peer до чтения и использовал remaining_startup.
Чужой/молчащий локальный peer мог занять драйвер до полного IPC timeout сверх
оставшегося startup budget. Поздняя валидация не выдавала grant, но операция могла
задержать исходную попытку и её обработку abort.

V1 теперь проверяет исходный physical peer до ожидания frame и ограничивает чтение
оставшимся ORIGINAL startup deadline. Нового окна, повторного Start или ослабления
grant correlation нет. Это изменение стандартного V1 пути, а не fixture stub.

## Проверки

- Основной `python3 scripts/check-updater.py`: actual compiled schema26,636 passed /
  8 ignored в7 test groups; build и все8 command stages exit0.
- Worker Windows-target Clippy, `--lib --features update-validation -D warnings`:
  passed61s. Это компиляция нативного пути, не исполнение authorization на Windows.
- Existing CLI fixture discovery остаётся явным stub; обычный updater не объявляет
  future/V2 готовым. SQL retirement сохраняет SAME writer/lease при failure,
  direct ACK предшествует close, JSON/история не создают physical custody.
- Локальная metadata: `.winbridge/review-2026-11-09/main-dev-203/`,
  `main-msvc-clippy-203.log`, `installed-info-initial.json`. Не коммитить runtime data.

## Продолжение в отдельной SDK25 ветке

Создана `feat/original-session-native-203` от origin/feat/sdk25-parent-prefix-204
9925667; worktree `/home/user1/winbridge-sdk25-203`. Это продолжение .204, включая
работу .205. Не сливать SQL25 foundation этой ветки в main26.

Начат validation-only resident hook: typed states и сохранённые boxed V1/V2 owner,
ранний V1 frame parking, own-worker confirmation/closing, перенос SAME original
session в V2, отдельный parent barrier перед V2 abort, actual typed25→26/5→7 receipt
и normal child exit. Ошибки preparation/capture сохраняют исходный объект;
неизвестный Start/abort/confirmation не превращается в повторную команду.
Три portable input/policy regressions passed; первая MSVC-компиляция driver passed.
**Hook ещё не исполнен в настоящей session.** Native selector/parent harness/
archive policy/independent reader остаются следующей работой. Source readiness
не заменяет Windows proof; U2–U4/public installation по-прежнему не готовы.
