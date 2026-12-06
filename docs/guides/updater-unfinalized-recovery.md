# Восстановление незавершённой readonly activation

Отдельный Windows CLI принят после [native Standard проверки .204](../validation/unfinalized-recovery-204-2026-12-06.md).
Это offline восстановление исходной установки с сохранением CURRENT worker DB.
Обычный операторский `Rollback` и `rollback-interrupted-standard` по-прежнему
принимают только pre-activation prefix.

## Условия

Нужны schema4 Standard, исходный root в AwaitingController, confirmed
writer/controller/lifetime и отсутствие любых finalization intents, records
или history. Owner/epoch, исходный backup, config, physical identities и
установленные файлы должны соответствовать исходным квитанциям.

Readonly диагностика из проверенного helper EXE:

```powershell
& $updater --config $updaterConfig journal inspect-unfinalized-recovery $updateId
```

Её `readOnly: true`, `executionAuthorityCreated: false` и process-gone flags —
наблюдения, без права adoption или повторного исполнения исходной попытки.
Во время inspect owner и receiver могут оставаться живы. Перед действием
проверки повторяются заново; прежний permit не возобновляется.

## Подготовленная операция через launcher

1. Проверить Standard helper package, текущие файлы и точный исходный root.
   Закрепить prepared idle updater checkpoint и исходный source ZIP.
2. Сохранить CURRENT worker/updater DB через consistent SQLite backup, проверить
   integrity и закрыть connections. Сохранить текущие управляющие файлы и вывод.
3. Подтвердить ownership и завершение исходного worker, supervisor и receiver,
   а также всех execution domains/Jobs. Не подменять эти проверки одним PID.
4. В reviewed launcher package вызвать отдельный CLI:

```powershell
& $workerHelper --config $workerConfig rollback-unfinalized-standard `
  $runtime $updateId $idleSnapshot $snapshotSha256
```

Команда сама повторно берёт owner/instance locks, проверяет исходный typed graph,
пустые execution domains, файлы и весь journal. Допускаются только три
receipt-bound metadata изменения относительно final backup: authority header,
resource policy epoch и одна точная writer activation. Все другие данные,
схема и прежняя activation history должны совпасть.

Она сохраняет нынешние журналы, возвращает точные исходные runtime/source и
подготовленный idle updater checkpoint с текущими fencing/cursor значениями.
В CURRENT task DB меняются только исходный update lease и его release command.
Task DB из backup не устанавливается, authority назад не возвращается.

Успешный результат — `unfinalized_standard_rollback_finished`,
`workerLeaseReleased: true`, `workerStarted: false`. После него выполнить
отдельный cold start через независимого владельца и подтвердить actual
connection, сохранность records/events/output и новую задачу с выводом.
Новый cold owner получает обычный новый epoch.

При отказе или неизвестном исходе сохранить ту же попытку и её partial logs.
Наличие архивов или старых записей не даёт новой OS custody. Рабочее применение
и текущие identities сверять с [handoff](../handoff.md).
