# Store contention перед Handoff после Ready

26 ноября2026, .204. Обычный forward164d→c2a8348 прошёл, включая Active/keeper,
644 tasks/5932 output rows и новую успешную task. Startup window480s, фактический
admission→release233,53s. Сборка143,91s (Rust26,99s/Desktop77,34s), runtime moves
138,10s; полный accepted→release817,47s. Полный отчёт — owned-forward-timing.json.

Return root38553719-ed71-4b4a-9405-45b6e6df8828 получил original-session bootstrap:
admission2,17s, Start1,76s, publish1,90s, release_owner0,44s прошли. Затем
BootstrapSession::handoff вызвал неблокирующий Worker Store checkpoint вне SQL.
Обычный scheduler/вывод команды может держать этот mutex, поэтому мгновенное
WouldBlock ошибочно прерывало Ready session. Новый supervisor26824 сам завершился
без Handoff/source/runtime effects; SQL failed_before_cutover1/stopped3, native
census подтвердил отсутствие процесса. Старые worker/keeper/Desktop остались.

Точечное исправление: только Handoff callback использует имеющееся bounded2s
staging check. BootstrapSession уже не содержит journal/owner, callback идёт до
IPC; SQL callbacks остаются неблокирующими. Проверки authority/config/runtime/keeper
повторяются после ожидания; исходные startup/capture дедлайны не продлеваются.
Добавлен конкретный префикс ошибки. Отдельный новый lock/probe/cache не нужен.

Проверки: существующие Linux2 staging contention/authority +1 nonblocking check
прошли, MSVC Clippy lib/tests passed15,40s. Actual Windows gate и полный повтор
после установки исправления ещё нужны. Не объявлять paired update завершённым.

У старого keeper уже использован одноразовый delegation slot, поэтому текущая
установка проходит cold restart через launcher, с consistent backups690 tasks/
6296 output rows и сохранением Desktop. Это не rollback: версии и обе DB остаются
текущими, failed root/history не удаляются. Фактический результат будет в handoff.


Cold restart467399ad завершён: новый worker26552/sourceC2 connected/outside Job,
все690 tasks/6296 output rows сверены, authority20. Completed guardabcb штатно
архивирован самим startup; ни одна DB не восстанавливалась. Старый Desktop17872
сохранён живым вне worker Job. Для следующего gate подготовлены main501 и fixture
f7d25e89 с исправленным callback на обеих сторонах. Native3 test taskedc192df running.


Native Windows taskedc192df passed3/0 ignored (staging2/nonblocking1), tests1,23/0,68s,
сборка79s; свободно14,12→14,05GB. Новый ordinary coldC2→f7/source501+canary начат,
root1855606b-7d75-4395-b311-dd213b981773, modeSaveAndExit. Результат пока pending;
после него нужен keeper→main501, чтобы проверить actual исправленную точку Handoff.
