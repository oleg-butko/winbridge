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
opener. Нативный результат SQL-участка подтверждён ниже; native worker confirmation и
closing ACK этим тестом не подтверждаются.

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


## Подтверждённый bb4 результат и текущий полный прогон

Код bb4b8b7eb812a53271a58391ac549f294b2647cf. Полный локальный набор:
1312 passed/18 ignored/138 groups; build26.704s, tests300.766s, contracts0.987s,
typecheck6.051s, UI1.495s. Linux workspace/all-target Clippy36.03s и MSVC49.61s
прошли; fmt и scaffold407 Markdown/links прошли. MSVC cross-check без bundled
SQLite — это компиляция; фактическая Windows проверка ниже использует bundled.

Actual Windows taskc8261725-61fb-47d0-aa80-02dc72679ee8,
run20261108-221954-67621766 завершился0. Три выбранных теста прошли за133.13s,
Cargo вместе со сборкой196.406s. Проверены actual SQLITE_BUSY/тот же writer и
lease для successful7→8 и failed opener unchanged7→7, migrated5→6, claimed5→7;
после finalize тот же объект закрыл соединение и освободил OS lock. Три отказа
при изменённом report/history/живой транзакции сохранили writer/lease.
Parent5 и полная настоящая SDK25 история не переписывались. Прямой worker/keeper
ACK и native creator pins здесь не симулируются как положительное доказательство:
соответствующие proof flags false. Это SQL component proof.

Пять ready-marker файлов дважды проверены независимым reader, включая actual
Cargo argv/selected3 names/exit0/build pins и все три typed proof:

- report14056d43a93e7cb46456658f02bbca6fe62947f4873b9eb6609d1f05f0274c23;
- outside-and-busy440af5ee0597fa2ba81b4a616b6dc54a8e8b39bf0bc756222fca96e5f0ee0b68;
- failed-openingf7fd2e8aa7a66e80c96555ba516f96a5c862bcb3520832377e23c42f5df32292;
- refusals67d59b65a2cee9daacae3956c2ebc35050bfd97d529e2b372bb89043c9ba3c1f.

Native free47,373,238,272→47,282,196,480 bytes. Installed source48/gen47d2d8e3
неизменён/connected/idle0/errors null после SQL proof, окон/сети нет.
Оставить обычный worker/controller. Предыдущая попытка66fd52d4 завершилась1:
сами3 теста прошли, но проверка runner ошибочно ожидала1. Она сохранена как
неуспешная задача, не объявляется зелёным gate. После исправления count guard
повтор выполнен только после подтверждённого terminal/idle; production Rust
не ослаблялся.

Оба следующих gate используют **один** clean frozen bb4 archive с built UI:
`/mnt/hgfs/shared/WinBridge/sources/opening-retirement-full-204-2026-11-08/winbridge-20261108T221601Z-bb4b8b7-c08bb0f4.zip`,
SHA3c79ddecd580a86d35c6dd8b58c1bdafc8eb7bad59271fdf8b3ec6a02b4c72cb,
manifest0d91a2452812c6adca0ddd9a55383121141a9c569057c7fb0a835a53ee0184b5.

Native accepted context/audit:
`.winbridge/opening-retirement-204-2026-11-08/genuine-prefix-20261108-221954-67621766/`.
Actual task finished0, all owned test resources confirmed closed; no native attempt
from it remains live. Independent observation-only auditor is
`.winbridge/opening-retirement-204-2026-11-08/audit-native.py --run-info .../run-info.json`;
its final fresh-idle health check should run when the current full task has ended.
It never submits or repeats an operation.

Full Windows task82d7a8a3-32f8-48b8-9466-ba3530994357,
run20261108-222416-74eacadb accepted; final result is **pending**. No Main33/mixed
scenario, desktop build only, no windows/network/runtime installation. Original
observer session76422/log `.winbridge/opening-retirement-204-2026-11-08/windows-full.log`.
If interrupted, observe only:

```sh
python3 scripts/check-updater.py --observe .winbridge/updater-dev/20261108-222416-74eacadb/accepted-run-info.json
```

After actual terminal0, verify all8 opening/7 Ready/5 V2 closing cases and that the
3 explicit native cases remain ignored in the ordinary unit group (their actual
proof is above). Exact source/argv/ready-marker files are checked twice, with
16 negative selector mutations:

```sh
python3 .winbridge/opening-retirement-204-2026-11-08/audit-windows.py --meta .winbridge/updater-dev/20261108-222416-74eacadb/accepted-run-info.json --archive /mnt/hgfs/shared/WinBridge/sources/opening-retirement-full-204-2026-11-08/winbridge-20261108T221601Z-bb4b8b7-c08bb0f4.zip --output .winbridge/opening-retirement-204-2026-11-08/windows-independent-audit.json
```

Then save actual counts/timings/fresh installed health. Continue actual SAME-session
worker confirmation/no-admission challenge and one direct report/ACK before using
this SQL-retirement in the native actor; next current-owner V2 succession, entry,
all providers and mixed U2–U4 remain required. No external blocker is known.


## Завершение полного bb4 gate

Task82d7a8a3/run20261108-222416-74eacadb finished0;629 passed,
21 files twice/16 negative selectors. Report SHA
 a7aac86f6b2ed7ebadec07c4491c611494fbd26c76e853ac3357c99f776bcd82.
Build51.265s/warm3.771s, updater469.080s/control213.111s/abort3.618s,
startup19.689s/CLI16.338s, desktop21.337s/warm2.238s. Installed source48/gen47
unchanged/connected/idle0/errors null; no task from this gate remains pending.
Frozen profile also reverified after current profile expansion.
[Next connected cleanup handlers and remaining native work](bridge-opening-confirmation-2026-11-08.md).
