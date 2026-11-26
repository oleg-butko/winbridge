# Исторический rollback2eba, .204,2026-11-26

Не выполнять повторно, не merge эти one-off scripts в main.
Root2eba остановился verifying_local15 до activation admission (sharing violation32).
Original supervisor11568/birth134401695959411857 и его console host известны из
readonly census. Initial packageb217 отказал до stop, ожидая ноль любых children;
v2 допускает console host, остановил exact supervisor и выполнил восстановление.
Operationd8700988 exited0; TEST taskb26a1951 succeeded. Launcher уже был запущен,
ручных команд/нового вопроса об откате не требовалось.

643 tasks/5930 output rows сверены целиком. Worker DB не восстанавливалась;
exact update lease4→5 released, fingerprint всех остальных таблиц сохранён.
Consistent backup обеих current DB через SQLite API, source/runtime/current updater
control/history/dirs сохранены локально до замены. Для updater восстановлен прежний
settled epoch4; это offline recovery, не native commit/abort исходной попытки.
Cold9f8d worker27172 connected/outside Job; worker authority16→17 штатно.
Windows3 release/backup tests passed, closed backup move/reopen покрыт тестом.

Архив: K:/_proj-26/winbridge/.winbridge/updater/archives/rollback-2eba-204-20261126T124751949521Z.
Manifest/plan/DB/reports остаются только в Windows staging/shared; не коммитятся.
files.py использовался как module functions; его исторический main не вызывался.
Current checkpoint и исправление sharing находятся в main/docs/handoff.md.
