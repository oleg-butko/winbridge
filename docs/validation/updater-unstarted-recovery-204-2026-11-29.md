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


## Windows и настоящее восстановление

Frozen79bfd54b: package58126710-01c1-40a6-9c44-21a3c2d8f432 exited0;
6 unit+2 CLI passed.112483ms unit command,13271ms CLI,52240ms normal helper
build. Report `WinBridge/unstarted-recovery-native-204-20261129/report.json`,
SHAf6d0da3b0498fbfc16a7ec024ef3b0668ca3a8253074447b359eafa7d8035bdd,
files size/hash twice verified. Normal helper SHA21fef6bb20dfd6cb9d4aa7b3eba59c7ca299ad9492b2dd78137522a42b5fd810.
Настоящий live-worker вызов отказал, **epoch19/sequence126/Requested rev0
не изменились**. Windows free20609626112→19955384320bytes.

Read-only preparation исправлена после двух излишних условий: известный completed
guard53 не является unresolved barrier, а Job содержит worker и его conhost.
Kernel member list дал ровно22004+5332; Desktop12936 вне этого Job. Ненужный UIA
experiment сохранён отдельно и не исполнялся. Final plan79f4c349 passed.

Apply130ad6cb-1214-4932-9cd8-6bb6d19afafa exited0. Frozen result
`WinBridge/unstarted-retire-apply-v2-204-20261129/result.json`, SHA
 da6af0f90306cc5d9f89fd3af17999e500a18599b9d8c178a275187eeaf7ab74,
прочитан дважды. Prior df8 отказал ДО backups/pause/stop: Python-I не импортирует
sibling; explicit verified loader прошёл отдельную изолированную проверку.

Перед эффектами сохранён managed history archive
`K:\_proj-26\winbridge\.winbridge\updater\archives\history-20261129T120754121596Z`
(оба SQLite через backup API/closed handles, прежний guard/план, markerSHA
 e6b2aaffd109262177a655f163bb77d3266a401bd298138972450ad9f23e63dc).
Own queue admission paused; exact owned Job остановлен и подтверждён empty,
keeper9384 exited; retire записал failed_before_cutover для95. Existing completed
restart reconciliation архивировал53 guard; один cold worker18452/source62c
подключился с прежними config/context. Own queue resumed. Runtime manifest
побайтно прежний; Desktop12936 оставлен работающим. Updater idle.
**1083 прежних tasks/10737 output rows/18514380bytes** сравнены полностью.
Ни task DB, ни updater journal не восстанавливались из старого snapshot.
Ревью после этапа новых важных ошибок не выявило. Это metadata recovery
незапущенной попытки, не успешная установка новой версии или Main33 gate.
