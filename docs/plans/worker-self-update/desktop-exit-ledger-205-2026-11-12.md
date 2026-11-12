# Desktop exit: durable outbox и исходное владение

2026-11-12/.205. Ветка feat/updater-desktop-exit-205, checkout
/home/user1/winbridge-desktop-exit-205, исходная модель4385608, cleanup fix17c4e79
перенесён какa4a4cff. Это незавершённая экспериментальная функция вне main.
PrepareExitContract=null, public install off. Рабочие binaries/config/state
не заменялись. Успех broker native17c4e79 ниже не подтверждает этот новый SDK27.

## Реализованная часть

Source journal schema27: additive desktop_exit_intents/records/history с FK,
immutable intent/history, CAS текущей ревизии и запретом удаления. Root остаётся
на exact CandidateVerified revision; отдельная outbox revision не инвалидирует
original broker binding. Строгий reader сверяет original root transition,
request/verified RuntimeBaseline hashes, exact GUI session/descriptor/runtime,
worker/supervisor/config/owner/epoch и replay всех последовательных переходов.

Prepared →SaveIssued →[SaveUncertain] →Saved →ExitIssued →[ExitUncertain] →Exited.
Отмена только Prepared. После checked Saved, но до ExitIssued допустим Abandoned.
Issued/uncertain не переименовываются в cancelled; lost ACK/duplicate возвращают
observation, не новый dispatch permit. Fresh permits создаются только после
COMMIT/readback. У исходного admission есть собственный Instant deadline, который
нельзя восстановить из JSON/SQLite или продлить новым обращением. Оба issue
проверяют wall+monotonic deadline до/после записи. SaveUncertain сохраняет время
исходного SaveIssued: receipt не может объявить сохранение до этой команды.

Missing/virtual state file не saved proof: receipt требует materialized file
identity/bytes/hash по exact state path. Пока это проверка данных; actual disk
flush/file pin/store freeze ещё обязан обеспечить будущий driver. Saved не
означает exit. Public SQL writer физического Exited отсутствует: его нельзя
подтвердить caller-supplied bool/PID/history. Data evidence нужна только для
строгого replay; будущий writer должен принимать opaque original OS guards.

Pending outbox блокирует все новые root transitions. Cancelled/Abandoned
допускают только abort/fail/defer, не drain/install. Для legacy roots без outbox
сохранено прежнее поведение: обязательный live-GUI/no-GUI disposition перед
BeginDrain ещё НЕ подключён. Нельзя считать этот fallback готовой GUI-защитой.

Миграция26→27 использует существующий consistent VACUUM backup/quick_check и
OS owner lock до любых DDL/epoch writes. Original-opening History поддерживает
exact25→26→27,26→27,27→27 projections через actual DDL на isolated memory DB;
маскирует только installation.owner/epoch, остальные rows/DDL/sequence сохраняет.
Current-schema fixtures переведены на27; synthetic25/26 fixtures удаляют ровно
новые таблицы/триггеры перед объявлением старой schema. Это не genuine SDK proof.

Validation bridge fixture этой ветки требует EXACT SDK27, fixtureContract2.
Frozen SDK26/Main33 guard и profiles не расширялись: прежний Main33 не является
сценарием27. Normal updater discovery/public install по-прежнему off. Нужен
отдельный native integration для27 и actual genuine SDK25/26 compatibility.

## Проверки и известные границы

9 новых outbox/data tests и1 exact-history projection case прошли на Debian:
real SQLite atomicity/history, missing history INSERT rollback/no permit,
no duplicate dispatch, saved≠exit, stale receipt time, original deadline,
receipt mutation refusals, schema26 backup/epoch/root preservation и OwnerBusy
до backup/write. Fixtures явно используют synthetic process/GUI metadata;
никаких GUI/window/save/OS-exit утверждений эти тесты не делают.
Actual compiled --bootstrap-support уже показал updaterJournalSchema27.
Полный updater lib Debian:586 passed/5 ignored (591 selected). Workspace/full/native/Clippy ещё проверяются; первоначальный
широкий прогон выявил старые schema26 fixtures и partial prior-schema DDL.
Они исправляются с сохранением ownership/history guards; отказ не объявлен успехом.

## Следующий вертикальный сценарий

После полного component/migration gate: original supervisor route +retained GUI
process, durable intent BEFORE GUI command/broker action, actual save/freeze/
materialize+pin receipt, durable saved ACK, single exit issue и наблюдение SAME
original process до physical exit. Затем exclusive launch gate +old/new image
exclusions под непрерывным владением в replacement и launcher. Отдельно нужен
явный headless/no-running-GUI disposition, без запуска GUI ради закрытия.
Unknown outcomes сохраняют original attempt/handles/partial logs; cold history
не создаёт authority, неизвестный exit не повторяется и не называется отменой.

## Предыдущий broker gate (отдельная schema26 ветка)

b6bcdf47/source290f9bc failed только на cleanup двух fixtures без supervisor.
Fix17c4e79 full task56e04042-3545-4cfb-91e5-51ece580a48d,
run20261112-222600-2aeefe86 succeeded0,57 files twice/frozen profile passed.
ReportSHA790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Updater590/control36/origin7/book3/actual Tauri server2 и прежние groups passed.
Windows23,522,115,584→23,248,748,544 bytes; Debian before7,431,528,448.
No GUI/network/install. Ordinary worker48/gen24c… active0/errors=null connected
к controller.205. Тестовых окон нет; worker/controller оставить работать.
Archive/source pins и independent audit в control checkout docs и .winbridge/
desktop-control-205-20261112/broker-fixed-native-audit.json. Старые задачи не replay.


## 00c73e1: local full остановлен на prior-schema integration fixtures

Official full .winbridge/desktop-exit-205-20261112/local-full-00c73e1:
workspace build0/27,927ms; workspace tests101/209,619ms. Schema query27,
но BuildIdentity сохранил cached a4a4cff/dirty=true после нового commit: build
script не следил за Git refs/index. Это отдельная build-provenance ошибка,
исправление изолировано в fix/build-identity-git-watch-205. Новый full нужен
после фикса; этот отчёт не является успехом или provenance proof для00c73e1.
Debian7,168,843,776→7,146,303,488 bytes.
6 failures находятся в source_transaction: fixtures schema1/2/3/4/5/6 оставляли
новые desktop_exit_* tables. Добавлены только exact new-table drops в старые
synthetic DDL fixtures; backup/history/owner assertions не удалены.
Отдельный реальный integration retry после исправления:47 passed/3 ignored,
5.91s, log .winbridge/desktop-exit-205-20261112/source-transactions-fixed.log.
Текущий исправленный code ещё должен пройти новый full/native.
