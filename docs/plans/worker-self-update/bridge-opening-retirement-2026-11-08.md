# Закрытие исходного SQL-opener без admission

2026-11-08, .204. Следующий участок после V2 keeper closing receiver:
сохранить исходный writer и OS lease до подтверждения закрытия, затем освободить
их в проверяемом порядке. Это внутренний SQL-механизм; native worker confirmation,
прямой closing ACK, выход child и следующий владелец требуют отдельного соединения.

`migrating_owner/progress.rs` формирует `KeeperBridgeOpeningReceiptV2` непосредственно
из памяти первоначального opener и полного повторного чтения того же соединения.
JSON diagnostics обратно в доказательство не превращается. Phase определяется по
своим initial/migration/claim snapshots: unchanged, migrated или claimed. Отказ
перед claim после состоявшейся миграции сохраняет migrated; неизвестный возврат
claim проверяется по его собственному ожидаемому UUID/epoch. Указаны начальные и
текущие owner/schema, installation/scope и два нормализованных полных history SHA.
Существующий V2 admission actor сохраняет этот typed receipt вместо произвольного
JSON. Frozen V1 NoSqlAttempt и SQL schema26 не меняются.

`OriginalOpeningRetirement` принимает принадлежащий вызывающему original opener:
либо успешный journal/authority, либо весь `MigratingOwnerFailure`. Подготовка
ничего не освобождает. `try_retire` повторно проверяет тот же physical writer,
сохранённую первоначальную историю, исходный parent/session и отсутствие admission,
затем сравнивает receipt с тем, который будет подтверждён прямым keeper ACK.
Успешный owner должен быть единственным держателем lease/action/abort gates;
внешний admission/action handle оставляет барьер. Pending SQL transaction не
откатывается автоматически. Настоящий `sqlite3_close` выполняется до освобождения
DB pin и OS lease. При любой ошибке возвращается тот же объект со всеми ресурсами;
сохраняются первая ошибка и последняя причина отказа. Ни нового opener, ни claim,
ни восстановления authority из строки здесь нет.

Native caller обязан получить worker confirmation и прямой ACK **до** вызова
SQL-retirement. Публичность низкоуровневого Rust API не предоставляет transport/
CLI/MCP-команду, новый native permit или возможность реконструировать процесс.
Самостоятельный успех SQL-close не подтверждает освобождение creator pins,
нормальный exit исходного child, V2 current-owner succession или mixed update.
На этом checkpoint native caller ещё не подключён. Future=None/query2=null,
публичная установка остаётся выключенной.

## Проверки

Обычный Linux unit test использует настоящий первоначальный opener/SQLite/lease
и различает четыре исхода: unchanged26, migrated25→26, claimed25→26 и claimed26.
Он не требует Windows prefix и не подменяет native peer.

Три отдельные Windows SQL-проверки в `opening_retirement_tests.rs` требуют явного
`WINBRIDGE_OPENING_RETIREMENT_INPUT` и directory для proof. Исходный закрытый
SDK25 prefix проверяется по SHA, копируется на локальный диск, затем каждый тест
использует отдельную копию. История/owner не переписываются для получения прохода.

- Outside lease и настоящий SQLITE_BUSY сохраняют исходный successful writer;
  после finalize и исчезновения внешней ссылки тот же объект закрывается.
- Failed opener после отказа до claim, после migration и после claim сохраняет
  точные unchanged/migrated/claimed receipts и OS lock при SQLITE_BUSY; повтор
  касается только закрытия того же соединения.
- Изменённый report/history или незавершённая транзакция оставляют writer и lease.

Полноценный SDK25 журнал содержит Windows path contracts; его отрицательный
Linux-запуск не подтверждает native SQL-проверку. Production readers не ослаблены.
Синтетический неполный selection fixture также правильно отвергнут настоящим
opener. Нативный результат этого нового участка на этом checkpoint ещё ожидается.

Предыдущий d357 archive прошёл полный Windows task616f248f/run20261108-215138-b498fbda:
628 passed (577 updater/32 ignored, 34 control/7 ignored, 8 abort, 4 startup, 5 CLI).
21 файл проверен дважды, 16 negative selector audits; report SHA
b106942210ecb7551a385346881310d64a4f5ecc6d7ef9ac3efe7eb2a6617a7e.
Build54.101s, warm2.092s, updater466.159s, control210.879s, abort3.824s,
startup20.826s, CLI17.078s, desktop47.622s/warm2.336s. Это component gate
предыдущего receiver, не подтверждение нового SQL-retirement или mixed workflow.
Установленный source48/gen47d2d8e3 неизменён, connected/idle0/errors null.
Окон нет; обычный worker и controller оставить работающими.

Далее: actual Windows SQL retirement proof, затем SAME-session worker no-admission
confirmation, один direct V2 report/ACK и подключение этого SQL-retirement к
исходному native actor. После этого — bounded V2 current-owner succession,
действительный V2 entry, все forward provider families и mixed U2–U4.
