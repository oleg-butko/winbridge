# Desktop read cohort, .204, 2026-11-14

WIP в feat/updater-desktop-cohort-204. Реализован потребляющий factory
RuntimeReplacementGuard::acquire_with_desktop: сравнивает original GUI driver,
исходный ShutdownExitGuard, request/owner/supervisor/worker/runtime и SQL outbox.
Только после revalidation закрываются вместе worker installed set, GUI driver
installed set и отдельный session image pin. Исходные kernel process handles,
state/config/launch gate остаются в guard; failure сохраняет всю оставшуюся custody.
Desktop prepared/old ownership использует настоящий write image exclusion.
Добавлены synthetic scope regression и две native Windows sharing regressions.

Проверки ещё не завершены, factory не подключён к mailbox. Общий v17 Desktop
запрет не снят. Generic read handoff по-прежнему отвергает Desktop exclusion.
Это не installation/activation/keeper/launcher proof и не работающий публичный
updater. Main готовит отдельный проверенный SDK27 snapshot; промежуточный код
остаётся на этой ветке. Далее — отдельный typed activation read handoff под
исходным launch gate с проверкой того же FileID/bytes/hash и retention при ошибке;
нельзя молча использовать generic conversion или реконструировать custody по PID.
