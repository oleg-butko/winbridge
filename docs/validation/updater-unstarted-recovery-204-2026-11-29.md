# Завершение незапущенной попытки updater, .204, 29 ноября

Production root95dbfe53-01d8-4b36-9e22-da550c82da58 остановился на
`Original bootstrap admission: Bootstrap Store busy`, до резервирования,
Start supervisor, Save/Exit и замены файлов. Старый worker62c27d27 продолжает
работать. Исходную попытку не повторять и SQL вручную не редактировать.

## Решение

`journal retire-unstarted UPDATE_ID IDEMPOTENCY_KEY` — отдельная узкая offline
операция. Она требует schema4/installation opt-in, исходный config hash и scope,
current journal schema, остановленный worker (его существующий instance lock)
и эксклюзивную updater authority. Допускается только active Requested/rev0 без
supervisor/bootstrap reservation. Штатный Fail записывается одной транзакцией,
старая история сохраняется. Повтор уже выполненной операции возвращает прежнюю
запись без нового owner epoch/перехода. Worker SQLite не открывается как база;
runtime/config/source/output не меняются. Не добавлены SQL-delete/инициализация,
повтор Start, обновление срока или общий takeover поздних фаз.

Проверка отсутствия supervisor/reservation повторяется внутри записывающей
транзакции. При неверном ключе staged Fail и transition откатываются целиком.
Поздние состояния и чужая живая authority остаются на штатном пути восстановления.
Доступность всех project workspace не является условием: они здесь не исполняются.

Это выбранный простой путь для конкретного класса отказов до запуска. Полный
rollback файлов здесь не нужен. Для фаз с реальными эффектами сохраняются
существующие rollback/ownership ограничения. До применения через внешний launcher
сохраняются consistent SQLite snapshots обоих журналов; пользовательская task DB
никогда не заменяется старой копией. Launcher останавливает точный owned worker,
после операции автоматически запускает одну копию и проверяет соединение/историю.
Сам CLI процессы не останавливает и не запускает.

## Проверки и границы

6 Linux unit regressions passed: успешное завершение/повтор, worker/updater lock,
неверный key/config/поздняя фаза, malformed supervisor presence, rollback staged
transition и отсутствие project workspace. 2 настоящих CLI cases passed: success/
duplicate и отказ при живом worker lock. В обоих случаях используются реальные
updater SQLite и instance locks; worker-файл намеренно непрозрачен адаптеру.
Набор updater-dev/full включает новый CLI test target, чтобы он не пропускался.
Clippy Linux и Windows MSVC --lib --tests с -D warnings прошёл.
Runner profiles40 tests passed; native execution и применение к root95 пока ожидаются.
Ни Main33, ни общий crash recovery этим узким gate не объявляются завершёнными.
