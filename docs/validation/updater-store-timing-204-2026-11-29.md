# Store admission timing, .204, 29 ноября

Отдельная on-demand запись `WinBridge bootstrap Store timing` сообщает key,
generation, waitMs и heldMs для синхронного bootstrap admission. Store освобождается
до записи stderr; ошибка диагностического вывода игнорируется и не превращает
известный SQL COMMIT в ошибку updater. Никаких idle timers, новых grants, ожидания
под SQL или дополнительных authority проверок не добавлено.

12 portable bootstrap tests passed; Windows MSVC Clippy --lib --tests с -D warnings
passed, включая финальный вариант с fallible stderr write. Native full workflow
с baseline79 (где Store guard уже есть) ещё впереди. Переход e102→79 запускает
старый worker и не доказывает исполнение исправленного admission. Следующий
79→эта версия проверит guard в79; новая telemetry начнёт срабатывать на последующих
попытках из установленной версии с этим логом. Сам log не считается подтверждением
приёма, SQL reservation или успеха установки; это показывает общий coordinator.
UI не менялся, повторная сборка frontend не требуется: используется verified
web-dist того же неизменённого frontend из e102 archive.
