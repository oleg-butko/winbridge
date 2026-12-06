# Readonly activation recovery .204 — 6 декабря 2026

Принят отдельный offline rollback незавершённой activation с сохранением
CURRENT DB. Здесь зафиксирована нативная приёмка до рабочего применения.
[Результат рабочего восстановления](../handoff.md). [Контракт CLI](../guides/updater-unfinalized-recovery.md).

## Выполненная проверка

- Component full024ffbeb: run `20261206-090423-884d399e`,42 команды passed,
  Windows free before/after92722642944/92181286912 bytes. Report SHA256
  `f5a52b8b65a11decbc355eebf8294156eafe8e824190cc7df7fef4b4e92556b8`.
- Native d190db41:48 команд passed,58 файлов проверены по ready manifest.
  После component full изменялся только ignored integration test и docs;
  production/runtime код, протокол, frontend и check profile не менялись.
- Native source ZIP:
  `WinBridge/unfinalized-recovery-204-20261206/native-final-sources/winbridge-20261206T091735Z-d190db4-49fe8d91.zip`.
  Archive SHA256 `ab0fd07fc133e3e78234753f6acb2e8c61cac19236b23e3806466c1a3142ad5d`,
  manifest SHA256 `b2892a49ee1e79f17523d393e4a8c7b05eb3de3bc9bb8ca2c6810d2d5bd1bb75`.
- Report: `WinBridge/unfinalized-recovery-204-20261206/native-result-d190db4`.
  Report SHA256 `039d76278fbf26ef4fd9f64fbb771ca2220e2fbc98e91ed1c7c70e27508878eb`;
  ready SHA256 `63e32be099fbcff35607ace7a0b450d3f8611d843c2d0355a6d2ed8f8bbfc497`.
  Windows free before/after92082577408/87001980928 bytes.

Launcher operation `ff70db2e-b80f-418c-844b-6fdf564af523` exited/exit0.
Сценарий явно выбрал schema27 `UnfinalizedRollbackGate`, stable
`runtime-test-204/winbridge-worker.exe` и отдельный controller1144.
Первый fixture controller имел неверный instanceId. Его штатно заменили точной
парой с instanceunfinalized-recovery-204-d190db4 и workerNodeIdshutdown-main-test;
тот же Main продолжил работу после фактического соединения без повторного Start.
Фильтр идентичности, firewall и startup permit не изменялись.

Actual Main сохранил final worker backup, заменил5/5 файлов, подтвердил writer,
controller и lifetime того же receiver13556. После исходного deadline
1796551157233 подтвердил ту же lifetime, затем завершил owned процессы/Jobs.
Root `bd00e885-8382-4d9d-a918-5ae35ce0d475` оставался AwaitingController,
finalization decisions отсутствовали.

Отдельный Standard `oldImages/winbridge-worker.exe` выполнил настоящий CLI
`rollback-unfinalized-standard`. Проверено:

- Прежний `rollback-interrupted-standard` отказал после activation.
- Все user data совпали с final backup; current authority epoch3 и writer
  history сохранены. После release все таблицы кроме двух lease/command tables
  остались побайтно теми же по SQL значениям.
- Исходный lease освобождён, guard архивирован, active updater root снят
  восстановлением подготовленного idle checkpoint с текущим fencing/cursor.
- Обычный cold `Worker::open_file` принят. Автоматический запуск от старого
  permit или восстановление task DB из backup не выполнялись.
- Native exit и Job-empty подтверждены. Штатный archive завершён:10 entries,
  plan SHA256 `979cdc8602ff0faa39d1d6ab9f11cad7bc90ce9c2e153ed7bf61c23f9e6d38b0`.

## Возврат обычного TEST

До native gate обе TEST DB сохранены SQLite backup API с integrity/close;
исходный launcher run1 остановлен с подтверждением выхода18224. После native
снова проверены Job-empty и завершённый archive. Operation
`e9fc0000-b670-415a-9d01-ba6f74b39253` вернула сохранённый Standard1cb и exited0.
TEST controller обновлён на pinned1cb SHA99577c91d7bb4dc0d29c08c3a08aa992a0957472c2a76ea5fffa1a6ed0a6a90c
с исходным config v2; рабочий controller1143 не менялся.

Launcher13204 удерживает run2/worker11240 вне Job. Actual connection подтверждена
за4387ms. Fixture `a56eed99-a9a1-47cf-967a-137a30fa0461` succeeded/exit0,
stdout со строкой «Привет ✓» и stderr diagnostic получены.
Task `1279bc1a-da15-43be-b4e0-5ab25654996f` сверила24 прежних полных task
records/events и513 output rows/69250bytes. Инкарнация1d98c409 сохранена,
current epoch2 после baseline1. Старые задачи/вывод не заменялись архивной DB.
Это cold восстановление TEST, не новая нормальная update/Save приёмка.

## Ревью

Новый путь отделён от прежнего pre-activation rollback. Historical inspect не
создаёт authority; execution повторно сверяет writer под обоими owner locks.
Finalization ledger должен быть пуст, все три исходных процесса завершены,
state lock эксклюзивен и execution domains пусты. Три metadata исключения
объяснены точной writer receipt; остальные данные сравниваются полностью.
Worker release использует current authority, не source authority из backup.
Source/runtime восстанавливаются прежним verified mover, новые журналы и guard
сохраняются в локальном архиве. Важных ошибок после этой приёмки не найдено.

На момент приёмки production root85cfc886 оставался readonly. Позже выполнены
рабочий откат и cold проверка задачи. Законченный рабочий цикл с увеличенным
таймаутом остаётся следующим этапом. [Текущий статус](../handoff.md).
