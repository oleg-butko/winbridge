# Завершение SQL-части original bridge abort

2026-11-07/.204. Продолжение незавершённого5141622 из ветки .205.
Публичная установка выключена, future capability=None. Подтверждение worker
и SQL-завершение отмены остаются разными фактами.

## Поведение

Отдельное opaque разрешение создаётся только обработчиком подтверждения того же
реального worker peer, с исходными process/input/config pins, challenge и
WorkerConfirmed. Оно связано с известным COMMIT original abort intent и тем же
физическим owner.lock. Старое разрешение BeginAbort не получает новых прав.
Обычные и ранее выданные baseline callbacks остаются заблокированными.

Три отдельных транзакции записывают Verified → Released → Completed. Последняя
атомарно переводит основную запись в FailedBeforeCutover и, если исходный Handoff
состоялся, его Active supervisor в Stopped. До Handoff допустимо только заранее
подтверждённое отсутствие supervisor; существующее legacy требование Active не
ослаблено. Поддержан только реализованный синхронный read-only baseline prefix,
без source/compiler/runtime-write действий.

Перед каждой выдачей сохраняется факт попытки, а до COMMIT — точный ожидаемый
снимок abort/root/supervisor. Потеря ответа разрешает лишь наблюдение этой же
попытки. Неудачный INSERT/UPDATE/COMMIT, открытая транзакция и чужая квитанция не
разрешают повторную выдачу или пересоздание owner. Сохраняются все физические
ресурсы. DTO WorkerConfirmed по-прежнему означает только подтверждение worker;
SQL-исход доступен в диагностике владельца отдельно.

## Исправления ревью

Проверка исходной root перед terminal COMMIT теперь сравнивает всю запись.
Проверки phase/revision/request недостаточно: согласованно изменённые root/history
с прежней revision не должны быть приняты исходной попыткой. Новый regression
оставляет эти записи внутренне согласованными и подтверждает отказ без завершения.

В Windows runner исправлено отдельное окно гонки: observe раньше проверял
хэши report files и затем заново читал report.json для анализа. Теперь он
использует возвращённый независимым reader снимок уже проверенных байтов.
Подмена пути после проверки не меняет анализируемый результат. Два новых Python
теста проверяют эту гонку, неверные hashes, отсутствие отчёта и traversal;
всего10 profile/reader tests passed.

Исправлены Linux cfg warnings в незавершённом коде. Семь новых SQLite/OS-lock
тестов выполняют реальные транзакции; causal original session/peer metadata в них
синтетические. Они проверяют потерю ответа на всех трёх COMMIT с Handoff и без
него, ignored-write/deferred-COMMIT failure каждого шага без повторной выдачи,
изменённую root, чужую confirmation/owner/supervisor, точную worker release
receipt, открытую транзакцию и удержание lock после Drop остальных владельцев.
Целевой Linux-прогон:7 passed. Полный Linux-набор:1244 passed/18 ignored/138
groups, compiled schema26, contracts/typecheck/UI build и Linux/MSVC Clippy прошли.
Windows component full тоже прошёл; его точные результаты ниже. Это не
доказательство native application abort.

В updater-dev добавлена существующая группа `update::bridge_abort::tests`:
шесть тестов собственного журнала worker и startup guard. Desktop/frontend и
Windows controller в повседневный режим не добавлены. Для нового ownership этапа
всё равно необходим explicit full.

## Интеграция и сохранённые результаты

Все три запрошенные ветки .205 входят в main. Основной код сохраняет schema26 и
серверную часть; настоящий SDK25 сохранён своей веткой и source archives, его
клиент уже является подмножеством общей реализации main. Конфликты при merge не
заменяют schema26 или полные server/client тесты урезанным SDK25-вариантом.

Повторный readonly Main33 audit сохранён в
`.winbridge/review-205-2026-11-07/main33-audit.json`: fullMain33=true,
102 negative audits, те же исходные Windows task/archives. Новый Main33 не запускался.
Последний SDK25 task28adffa0-864f-45af-baa7-2265bce4fd1c завершён succeeded/exit0.
Независимо проверены21 report files дважды, source83c4a92/schema25, compiler/test
selectors и provenance:466 updater/34 control/6 worker-abort/4 startup/2 CLI.
Audit `.winbridge/review-205-2026-11-07/sdk25-independent-audit.json`.
Это component proof; actual original Active/application abort/mixed SDK не заявлены.

## Следующий этап

Прямой closing-report от исходного fresh child к его исходному keeper, отдельный
ACK/Observe без повторной выдачи, затем упорядоченное освобождение ВСЕХ SQL/file
handles и известный нормальный exit. Только исходный keeper с retained created
process handle после подтверждённого exit может выдать live closing-owner witness.
SQL Completed, сохранённая квитанция, принудительное завершение fixture или новый
owner.lock сами по себе такого права не дают.

Следующая попытка должна раздельно проверить исторического parent5 и действительно
закрытого текущего owner7; cold owner6/parent5 остаётся отказом. NoSqlAttempt не
может заявлять текущего DB owner. Существующий V1 startup/Ready/Handoff контракт не
переосмыслять: новый путь продолжения требует явного versioned расширения.
Production provider/Start, mixed25→26 workflow, остальные action families,
phase custody и U2–U4 остаются открытыми.

## Проверки объединённого main

Полный локальный runner: `.winbridge/review-205-2026-11-07/full-local/report.json`,
все stages exit0. Debian free28,909,092,864 bytes в начале задачи; после полного
набора18,579,722,240 bytes. Cache cleanup не требовалась. Все15 изменённых Python
наборов passed; после исправления report reader его набор повторён:10 passed.
Реальная проверка переключений SDK25/26 обоих runtime в общем target:1 passed.
Scaffold393 Markdown files/local links/config examples passed.

## Windows gate27b5495 — завершён

Чистый source27b549533e92d398e6bc6200f41aa61c324f2a63, archive SHA-256
90be1e4e7073e6ff721e131473b392976927e894254c68cb860d3c3d1797a7ca.
Explicit full принят task `d4a94604-4210-4eac-8933-2bc05833c2e9`, run
`20261107-220520-2c11d7ea`. Наблюдать ТУ ЖЕ задачу:

```bash
python3 scripts/check-updater.py --observe .winbridge/updater-dev/20261107-220520-2c11d7ea/accepted-run-info.json
```

При разрыве observer не подавать новую задачу и не переиспользовать слот без
известного owned cleanup. Лог `.winbridge/review-205-2026-11-07/windows-full.log`.
Перед acceptance установленный worker48/gen47d2d8e3 подключён к .204, idle0,
errors=null; не обновлялся. Никаких desktop/test windows/network listeners.
После окончания оставить обычный worker/controller запущенными.

## Итог Windows и затраты времени

Task d4a94604-4210-4eac-8933-2bc05833c2e9 terminal succeeded/exit0 за781.301s
(13m1.3s).515 updater passed/26 ignored;34 control/7 ignored;6 own-worker abort,
4 startup и3 CLI passed. Все7 новых SQL-тестов присутствуют ровно один раз и
passed.21 ready files проверены дважды;16 coverage/selector мутаций отвергнуты.
Доказательства `.winbridge/review-205-2026-11-07/windows-independent-audit.json`
и воспроизводимый helper `audit-windows-full.py` рядом; исходные ready/report
не перезаписывались. Report SHA-256:
`d9e040200c8ef8b801730eda0c8ff0b387668691dec5da86f2c7e7367239d5b4`.

| Этап | Всего, s | Cargo build, s | Test body, s |
| --- | ---: | ---: | ---: |
| Initial workspace build | 48.864 | — | — |
| Warm workspace build, rebuilt=0 | 3.850 | — | — |
| Updater unit tests | 415.458 | 83.00 | 330.57 |
| Worker update control | 214.474 | 35.40 | 175.72 |
| Worker original abort | 3.699 | 0.88 | 1.67 |
| Worker runtime startup | 20.754 | 7.09 | 12.80 |
| Worker test link, no execution | 1.281 | — | — |
| Updater bootstrap CLI | 13.713 | 9.13 | 3.88 |
| Desktop build | 22.438 | — | — |
| Warm desktop build, rebuilt=0 | 2.409 | — | — |

Cargo/test durations вложены в «Всего», между колонками не складывать.
Главные затраты сейчас в test bodies updater/control, а не в initial/warm build.
Внешний budget диагностической задачи20min не менялся; updater startup budgets
не продлевались. Windows free60,254,371,840→59,997,351,936 bytes. Ни caches,
ни validation directories не удалялись.

После terminal readonly Info подтвердил прежний установленный source48,
gen47d2d8e3-11f2-44f5-99e6-90a6b6e44123, .204 connected, idle0,
maintenanceError/journalRecoveryRequired/controller error=null. Обычный worker и
controller оставлены работать; desktop и тестовых окон не было. Runtime не
обновлялся. SQL component gate закрыт; нормальный выход fresh child, keeper
closing report/live next-owner witness и genuine mixed-SDK workflow остаются
следующим этапом, не результатом этого прогона.
