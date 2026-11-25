# Восстановление helper failure и возврат версии: Windows .204, 25 ноября

Статус: helper failure → abort → успешное GUI обновление подтверждены.
Возврат на предыдущий снимок прошёл, тестовая цепочка остановлена.
Простое исправление cold restart также прошло проверку: оба busy store locks
сохраняют guard; свободные locks и пустой Job позволяют сверку и архивирование.
Cold run8 подключился, сохранил eb4448b5 и выполнил708fafcd; final stop подтверждён.
Все действия выполнены в `runtime-test-204`; рабочая установка не обновлялась.

## Проверенные сценарии

| Шаг | Результат | Доказательство |
| --- | --- | --- |
| Headless4da→d5 | Прошёл: новый worker, история и новая задача; Desktop не запускался | update94c428cd-4710-4ede-af52-1597c7b79f23 |
| Намеренная ошибка компиляции → abort | Прошёл: compiler exit101, Job пуст, readers joined; worker/PID/generation/config/history/output сохранены | key standard-b94b1cee-67e4-463e-b3f8-81f7a6763a31 |
| Обычное GUI d5→c21 после ошибки | Прошёл: Save/Exit, реальные формы и весь Desktop state, подключение и новая задача | updatece8a64be-abbe-4534-9df2-e041354573d1 |
| Headless c21→d5 | Прошёл: новая задача после GUI update сохранена, новая задача выполнена, final owned stop подтверждён | update82d85363-0c27-477d-9e14-700a3e7fb418 |

Launcher6084/run7 сохранил последовательную цепочку. Первый worker8944,
после первого обновления16048, после GUI20448. Исходная задачаf867508e сохранена;
новые задачи99b044b5 и52b22063 прошли после activation/abort, eb4448b5 создана
после GUI update. Именно eb4448b5 выбрана контрольной задачей возврата версии:
данные, появившиеся после обновления, должны пережить откат.

После live abort тот же helper-start.json перенесён в helper-start.aborted.json
с проверкой прежнего SHA. История request/error/abort сохранена. Новый запрос
в новом процессе c21 принят: архивный failure не блокирует следующие обновления.
Восстановление старых PID или прав из сохранённых записей не используется.

## Время

| Операция | Замер |
| --- | ---: |
| Первый headless cycle, update+keeper | 748,791s |
| GUI cycle, update+keeper | 1016,294s |
| Возврат прежней версии, update+keeper /stop | 940,189 /8,355s |
| GUI cycle: подготовка форм / восстановление / track | 3,801 /3,077 /4,880s |
| Намеренная компиляция helper / подготовка целиком | 77,293 /101,769s |
| GUI кандидат: Rust /Desktop | 85,124 /146,258s |
| Save/Exit, от admission до подтверждения выхода | 31,579s |
| Первичная авторизация /проверки до и после записи | 4,807 /4,594 /5,017s |
| Заморозка очереди /запись состояния | 0 /68ms |

В этом прогоне основное время Save ушло на проверки полномочий, а запись файла
заняла68ms. Причина прежнего отдельного тайм-аута60s не доказана этими замерами:
старый Desktop не имел внутренних checkpoint. Новые intents получают120s,
старые30/60s сроки не продлеваются. Native/Linux desktop_exit14 и Windows
management12 tests прошли; новая диагностика реально исполнена в GUI сценарии.

Оба GUI окна (16148 и4940) были свёрнуты, sound off и завершились с кодом0.
Headless режим не заявляет проверки GUI-форм. Новый fixture key привязан к ключу
конкретной попытки, чтобы повтор теста не получал старую успешную задачу.

## Артефакты и ограничения

Shared namespace `WinBridge/helper-recovery-204-20261125`:
`activation-run7-retry`, `failure-run7`, `valid-retry-run7`, `rollback-run7`;
`gui-save-timings-run7.json` содержит native checkpoints и desktop timing,
`cutover-run7.json` — временные этапы первого coordinator.
Local staging/reports под `.winbridge/updater/staging/helper-persistent-*`.

Это целевые Windows installed-сценарии с полным кандидатом, не новый Main33
и не повтор всего workspace. Возврат проверяется для совместимых форматов
данных d5/c21 обычным механизмом обновления из прежнего source archive.
Не заявляется универсальный downgrade через несовместимые схемы.
Общий native process observer и сложный cold recovery framework отложены.
В completed_restart удалены только повторные обращения к историческим PID:
свободные locks исключают авторитетных writers, а пустой activation Job покрывает
подтверждённого worker и его дерево. Проверки matching journals/runtime и recovery
markers сохранены. Worker-helper build49,956s, Windows Clippy прошёл.

Первый cold сценарий после успешного reconcile упал в PowerShell из-за `\\?\`
path в Get-FileHash без -LiteralPath. Guard уже был архивирован. Продолжение
проверило прежний SHA/ID, выполнило cold run8 и stop без повторного reconcile;
исходный failed report не изменялся. `post-run8.json` подтвердил отсутствие test
процессов, свободные locks и прежние production EXE/config/generation.

Локальный обязательный updater-dev повторён после исправления старого теста
60s:740 test executions/17 commands, passed=true,248,224s.
Report: `.winbridge/review-204-2026-11-23/updater-dev-helper-recovery-fixed-20261125`.
Первый failed report сохранён. Лимит runtime уже был120s; исправлено ожидание
теста, которое ошибочно считало60001ms превышением максимума.
