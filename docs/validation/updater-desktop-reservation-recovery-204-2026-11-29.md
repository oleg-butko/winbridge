# Восстановление ответа Desktop reservation, .204, 29 ноября

Production35 завершён до cutover: worker62 принял update, source/build/artifact/
health/support прошли, Save reservation завершилась transport timeout через45s.
Outbox остался Prepared/rev0; Save/Exit не выдавались. Причина длительности
обработчика Reserve ещё не доказана. Invalid-frame EOF118ms доказывает лишь
доступность listener после сбоя. Firewall не участвует в этом local IPC.
Штатный abort записал failed_before_cutover; отдельный native362a1dbe подтвердил
supervisor stopped, lease=null, queue running/connected, неизменённый worker62,
точное сохранение1084 tasks/10747 output rows/18567144 bytes.

Черновик этой ветки использует уже существующий Observe reservation. После
неизвестного Reserve он выполняется один раз; только matching Bound позволяет
первый Save. Reserve не повторяется. После любого Save issue (включая unknown
SQL COMMIT) recovery reservation недоступен. Original driver/process/config/file
handles остаются прежними; абсолютное и монотонное120s окно не продлевается.
Exchange дополнительно ограничен оставшимся временем этого окна. Логирует mode,
remote duration и remainingMs через fallible stderr, без idle polling.

Ревью: неизвестный Reserve не означает разрешения на Save; требуется исходная
Bound reservation. Последующий request_save повторяет scope/deadline checks и
единственный SQL issue. При отказе/истечении окна новые команды не выдаются.
Windows MSVC Clippy lib/tests с -Dwarnings passed. 23 portable Desktop tests passed;
реальный Windows Save/Exit с этим кодом ещё не запускался. Поэтому в main и
установленный runtime изменение пока не принято. Следующий gate: native сценарий
с потерянным ACK Reserve, затем реальный TEST save_and_exit с новой fixture и
сравнением сохранённых task/output; завершённую production35 не переиспользовать.
