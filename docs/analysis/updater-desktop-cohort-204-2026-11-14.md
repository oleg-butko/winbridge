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

Продолжение: typed activation handoff реализован отдельно от generic conversion.
Под исходным DesktopLaunchGate удерживается metadata handle того же файла;
после close WRITE-owner открывается strict read pin и проверяются исходные
FileID/bytes/hash. Интервал не атомарен и не заявляет continuous write denial.
Чужой writer, одинаковые bytes в другом FileID, изменение bytes и утрата authority
обязаны дать failure с исходной metadata reference/уже полученным read handle,
не grant на запуск. Добавлены три native tests с этими реальными файловыми рисками.

В этой ветке factory подключён к original supervisor v17: original quiescence
потребляется только после fresh replacement admission; если shutdown custody
ещё имеет loans, GUI ресурсы возвращаются actor. Ошибка acquisition сохраняет
весь guard. Actor не допускает historical/headless fallback после Desktop Start.
Keeper retirement допускается только после подтверждённой finalization, когда
оригинальная GUI custody прошла через replacement; обычные ownership guards не сняты.
Для первого результата автоматическое GUI reopen отложено: original gate/state
освобождаются вместе с verification pins только после durable Committed и fresh
resident proof, затем Desktop открывается вручную. Public install ещё off.

MSVC all-target Clippy updater/platform с validation прошёл после wiring.
Native тесты этого нового пути и сквозной GUI→worker replacement ещё pending;
успешные main30f3657 component checks не подменяют их. Следующий короткий gate:
scripts/test-desktop-read-handoff-native.ps1,6 tests, no GUI/network/install.
Затем нужны actual GUI Main33 и явное безопасное headless disposition; отсутствие
GUI endpoint/PID само по себе не должно становиться разрешением на замену.
