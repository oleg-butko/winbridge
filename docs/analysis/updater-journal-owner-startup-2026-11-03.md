# Получение владения журналом при bootstrap

После Main33 `20261103-034735-6304cc8d` проверяется сокращение повторной
работы перед Ready. В нём открытие журнала заняло около588ms, последующее
получение владения645ms; исходный10s истёк до Ready.
[Разбор исходного отказа](updater-main33-startup-2026-11-03.md).

## Изменение

Для входящего Windows bootstrap добавлен private `open_existing_owned`.
Он требует уже существующий updater journal текущей версии25 и режим WAL.
Readonly preliminary check отклоняет чужой scope/schema, затем общая операция
получения OS lock выполняет `BEGIN IMMEDIATE`, заново проверяет schema/WAL/scope
и **полную** историю, увеличивает epoch и проверяет authority перед COMMIT.
Возвращаются действительные native lock и fenced authority.

Убрано повторное чтение полной истории в `open()` непосредственно перед тем
же чтением в `acquire_owner()`. Ранее прочитанный Spawned snapshot не является
разрешением на запись. Общий `open` с созданием, backup/migration и обычный
`acquire_owner` сохраняют прежний путь. Ошибка нового пути не вызывает fallback
или миграцию. Ready CAS, config/source/image/predecessor checks и исходные
3s/10s/240s не меняются.

8 SQL-регрессий проверяют native lock/epoch, занятый журнал, отсутствующую,
пустую, старую и чужую БД, другой scope, повреждённую finalization history,
проигнорированную запись epoch, смену scope/schema/WAL между preliminary check
и потребляющей транзакцией. При отказе epoch не меняется; lock освобождается.
Обязательная native group `startup-existing-owner` и независимый bootstrap
reader требуют все8 имён. Исторические Main32 отчёты проверять их сохранённым
source-bound reader: они не содержат новую группу.

## Отдельный эксперимент

`scripts/test-journal-startup-profile.ps1 -OwnerClaimComparison` использует
проверенный завершённый Main32 archive. Его SQLite-файлы закрепляются по
identity/size/SHA и копируются в новый `journal-read-copy`. Архивная SQLite
никогда не открывается как БД. Из диагностической копии SQLite создаёт6
согласованных disposable backups через `VACUUM INTO`.

На каждой новой копии измеряется старый `open + acquire_owner` или новый
`open_existing_owned`; порядок AB/BA/AB. WAL подготавливается до измерения.
Проверяются одинаковые installation/supervisor/update до опыта, сохранность
root/supervisor/истории после него, точный новый epoch, закрытие writer и
освобождение native lock. Каждый старый sample должен полностью проверить
retained confirmed prefix2 раза, новый1 раз.

Это writer/owner **только диагностических копий**. Ни current reservation
70dcd425, ни её журнал, ни установленный runtime не освобождаются и не меняются.
Нет Start/Ready/IPC/network/UI; startup success не заявляется.
`verify-journal-owner-profile.py` дважды проверяет report.ready, точный
source/compiled identity/архив/выбранный тест, paired order, counters, epoch
и scope. Замедление также выводится честно. Нужны6GiB и compiler cache lease.

Вход: завершённый Main32
`tmp-main32-204-20261101-212201-5d14c644/shutdown-main-cases/`
`runtime-archive-4ece003d-6d0b-4982-942f-bf85fba9f8b6`,
plan SHA `b220fb0b9768afac2c21c9d9fe129ba061f9edbb9a78c55c401a36c0174656d0`.
Update `1d3aacff-7e91-4814-991e-45c86f1debe1`,
launch `e23fcb72-922e-4aef-a5a4-19fde551fe47`.

## Проверки и пределы

Debian:405 updater tests passed/4 ignored; Linux и Windows MSVC all-target
Clippy с update-validation прошли. Python:6 bootstrap reader,10 two-generations
reader,5 старого journal profiler и4 нового reader passed. Debian перед сборкой
9,073,590,272 свободных bytes. Полный Main33 после изменения не запускался.
Текущий70dcd425 остаётся BLOCKED.

## Windows comparison пройден

Task `c8aa3c85-b47e-4f5e-9ced-cf0f0a500fdb` succeeded0,
run `owner-profile-204-20261103-053606-d76005`. Frozen source
`3cd19c301f7230462d1f0ad97fc867c94d05cd43`, clean archive
`winbridge-20261103T053500Z-3cd19c3-a7694231.zip`,
SHA `09ecc0b05414868b82a5a3000eea2ea30713dc9fd612b2c33d9387dc3a7c5f86`.
8 SQL guard tests passed1.73s; paired experiment passed17.21s. Первая компиляция
103s и Cargo check/cache1.02s учтены отдельно от измерения получения владения.

| Round / order | open + acquire | existing_owned |
| --- | ---: | ---: |
| 0 AB | 1637.883ms | 754.086ms |
| 1 BA | 1284.288ms | 733.043ms |
| 2 AB | 1272.297ms | 853.242ms |
| Median | 1284.288ms | 754.086ms |

Снижение медианы41.28% /530.202ms. Во всех samples старый путь загрузил полный
prefix2 раза, новый1 раз; остальные проверки сохранены. Это только open/claim
на disposable копиях, не ускорение всего прогона и не доказательство Ready.
После ошибки исходного Main33 запас остаётся потенциально малым: перед новым
полным запуском проверить оставшиеся source/admission задержки.

5 ready files проверены дважды; повторный reader вернул тот же результат.
Report SHA `7ef0fd23f63ba4544f1066814ad17aaf2143aff03f6ee73a7517e4e7875a7067`.
Run-info `.winbridge/update-preparation/owner-profile-204-20261103-053606-d76005/run-info.json`,
shared `WinBridge/workflow-validation/owner-profile-204-20261103-053606-d76005`.
Windows свободно18,647,650,304→18,630,107,136bytes. Installed source48/genfa49,
controller session59668b84 и build не изменились; connected/idle0/error=null.
Окон не было, desktop не нужен, установленный worker оставить работать.
Никакие файлы текущей reservation70dcd425 не переносились и не удалялись.
