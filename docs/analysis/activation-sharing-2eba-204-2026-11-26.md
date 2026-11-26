# Ошибка sharing при первой проверке нового startup budget

26 ноября2026, .204. Self-hosted Standard root2eba67a5-57aa-47bb-86f2-abb06a27d502,
9f8d→a89b, не завершён. Bootstrap прошёл без прежней ExecutionDomain ошибки;
новый worker ещё не создавался,480s window не выдавалось.

После exact five runtime moves prepare_activation попытался открыть worker через
artifact::pin. Он исключает delete-sharing; original RuntimeReplacementGuard
ещё удерживает READ+DELETE handle. Windows корректно вернула sharing violation32.
Прежний native budget test использовал только обычный artifact pin и не покрывал
эту существенную форму владения. MSVC compilation сама по себе её не обнаруживает.

Исправление читает bounded verified bytes через существующий OwnedRuntimeFile.
Original path/id/hash validation и writer/deleter exclusion остаются; байты также
сопоставляются с worker artifact SHA из replacement manifest. Выбор480/300s до SQL,
исходный frozen deadline/nonce/guard/owner checks не меняются. Native regression
перемещает реальный файл, удерживая DELETE custody, воспроизводит прежний отказ
artifact::pin, затем читает budget и подтверждает, что writer/delete ещё запрещены.
Это необходимо сейчас для работающего updater. Более широкий refactoring file
APIs и оптимизация повторного hashing отложены до успешного ordinary цикла.

Подготовленный rollback выполнен launcher без ручной команды/нового вопроса.
643 tasks/5930 output rows сверены целиком. Worker DB сохранена текущей, только
exact update lease освобождён с fingerprint остальных таблиц до/после. При cold
start authority16→17 штатно. Оба consistent current DB backups, a89 files/source,
failed control DB и более новые root/management directories в локальном архиве,
указанном в handoff. Control восстановлен к прежнему settled epoch4; root2eba не
объявлялся committed или штатно aborted. Новый worker9f8d/27172 connected/running.

Измеренные этапы неудачной попытки: baseline6,03s; preimages14,64s;
source33,26s; build165,97s; artifacts11,65s; health39,72s; support37,86s;
drain76,99s; stop27,87s; state backup16,41s; runtime preparation29,14s;
runtime moves136,56s; activation preparation отказ3,63s.
Полная native приёмка исправления ещё требуется.

Проверки кода:233 Linux activation tests passed/0 failed/0 ignored (17,21s),
MSVC Clippy lib/tests `-D warnings` passed (50,59s). Native task10b0c1d5:3 passed/0 ignored.
Тест с retained moved DELETE handle прошёл0,10s; frozen-window и writer checks
0,26/0,24s, сборка110s. Working runtime не менялся; free15,86→15,77GB.
Полная следующая установка ещё не подтверждена.


First delivery164d в рабочий runtime завершена через уже запущенный launcher:
operationce3a99a5/task7b18efde succeeded. Worker27424 actual connected/running,
вне Job; все643 tasks/5930 output rows и все updater rows сохранены. После этого
новая task7442484f succeeded/138 bytes. Архив/receipt указаны в handoff.
Новый ordinary update после исправления ещё не запускался; для следующего canary
нужны две generation с исправленным reader, не возврат к9f8d/a89 sharing bug.
