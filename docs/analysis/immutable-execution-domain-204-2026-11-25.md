# Неизменяемый execution domain worker

Ветка `fix/immutable-execution-domain-204`. Production пока b48, root9038 Requested0;
этот рефакторинг не восстанавливает его сам по себе и не является native acceptance.

Worker.initialize_startup назначает ExecutionDomain ровно один раз, до dispatch.
Других writers в production-коде нет. Mutex вокруг Option удерживался во время
ManagedChild.prepare_in_domain/prepare_atomic_executable: диагностические задачи
оператора могли занять его во время nonblocking bootstrap checkpoints. Это
конкуренция доступа к одному неизменяемому owner, а не смена domain или занятый Job.

Option перенесён в OnceLock: успешно initialized None для Unix отличается от
ещё не инициализированного состояния. Повтор startup отвергается до journal/filesystem
эффектов; второй set не заменяет owner. Ссылки живут не дольше Worker/его Arc,
поэтому Job handle остаётся тем же и закрывается в прежний момент.

Сверка DomainIdentity, original Active owner, loaded runtime, host/session,
original keeper и membership/outside-job остаются. Finalization/shutdown/drain
по-прежнему требуют закрытого dispatch, пустых task/check registries и actual
Empty domain. Store/mode/recovery locks не меняются; SQL callbacks не ждут.
Убрана только ненужная блокировка чтения immutable domain. Watchdog/CPU и другие
mutex не оптимизируются в этом изменении.

Regression проверяет невозможность второй инициализации, отсутствие повторных
startup effects, параллельные readers и отказ при потере authority. Старый тест
ожидания domain mutex заменён: такого mutex теперь нет. Generic Busy/budget/poison
тесты сохранены для остальных mutex.

Начальная проверка: Linux worker198 passed/3 ignored; Windows MSVC all-targets
Clippy прошёл. Focused rerun после pre-effect повторного startup guard:1 passed.
Actual bundled Windows12 tests прошли на source57b1c8d0, task5db248fd-4b61-405b-9aff-e1c41466bd4c.
Сборка53,03s, весь Cargo55,921s, tests1,62s; Windows free20,18GB→20,09GB.
Shared report `WinBridge/production-standard-204-20261125/immutable-domain-native-report.json`.
Рабочий runtime/launcher не менялись. Это portable/native unit gate, не
сквозное обновление, не recovery9038 и не полная Main33/GUI приёмка.
Ревью: прежний domain mutex не был границей admission. Task claim регистрируется
под Store до thread spawn; drain/shutdown закрывают dispatch и требуют пустых
registries перед physical Empty. Эти проверки сохранены, Job handle живёт столько
же, сколько Worker. Активные readers не заменяют/не освобождают owner.
