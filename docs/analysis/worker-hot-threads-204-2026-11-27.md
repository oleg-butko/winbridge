# CPU и отказ preflight, .204, 27 ноября 2026

## Что подтверждено

Рабочий worker8300/source de57, generation1b61b23a остаётся прежним.
После неудачного full-прогона, без компиляторов и TEST процессов, выполнены
три snapshot. `.winbridge/idle-diagnostics/20261127-045554-379a3b6a/report.json`:
10 процессов/0 skipped/нет смены процессов; очереди idle на границах.

| Интервал | Worker, % ядра | Renderer19648 | Keeper18572 |
|---|---:|---:|---:|
| 1 | 97,27 | 43,27 | 0 |
| 2 | 103,08 | 38,86 | 0 |

CPU worker включает kernel10046.875/user3234.375ms и
kernel11187.5/user4250ms соответственно. Самый горячий отдельный поток —
TID3280 `activation-receiver`, birth2026-11-26T19:08:06.5029648Z,
2671.875ms в каждом интервале. Остальные горячие — `tokio-rt-worker`.
Это распределение работы, не трасса конкретных функций. Source pins остаются
гипотезой: Worker::store вызывает InstanceCustody::revalidate для Active origin,
а watchdog повторяет проверку каждые250ms. Эти guards пока не менять.

GetThreadDescription использует QUERY_LIMITED_INFORMATION, без suspend/debugger
или изменения системных настроек. Новые CPU counters привязаны к birth TID;
повторное использование числового TID не приписывает CPU новому потоку.
Два старых native-интервала перепроверены: агрегаты совпали с прежним reader.

Native census task1724ccf1 показал два Tauri окна у Desktop17736 с тем же birth:
видимый440×270 popup и скрытое1200×844 окно. Старый selector выдавал unknown,
так как ожидал одно Tauri окно. В main classifier различает фиксированные main
captions и сохраняет полный census; ambiguities остаются unknown. Четыре Python
проверки passed. Новый native selector ещё нужно проверить после full, без compiler.
Сам этот census не доказывает document.hidden renderer или источник CPU.

## Full sourcea62 и место

Taskf269c4f4-cd10-4230-9370-4b8387bb5c85 failed/exit1:
updater640 passed/36 ignored; worker-control36 passed/1 failed/7 ignored.
Упал `source_preparation_actor_stays_responsive_and_never_replays_dispatch`
на ожидании preflight gate15s, до проверяемого2s mailbox response. Старый тест
вывел только Elapsed. Итоговый free6369546240 bytes (<6GiB).
Failed fixture `.tmp43wiAv` сохранён; read-only task2725693b подтвердил тот же
instance control-85606710…, root30dd338c failed_before_cutover, supervisor stopped,
worker lease освобождена. Содержимое fixture не удалялось.

Недостаток места согласуется с guard6GiB в preparation.rs, однако конкретный
старый driverError не сохранён. Не объявлять эту причину окончательно доказанной.
Ветка fix/source-preflight-diagnostics-204/1065e502 добавляет вывод phase/driver
при таком отказе;15s и2s не изменены. Rustfmt passed, native compile этой ветки
ещё не выполнялся. Это промежуточная ветка, в main не слита.

После штатной очистки неиспользуемого compiler target `cache/validation-v1/targets/runtime`
(1762 файлов/7025328192 логических bytes) free вырос до9972682752 bytes.
Кэши tests и Desktop, source mirrors, locks и отчёты сохранены; конфиги, SQLite и
EXE рабочего runtime не менялись. Body task4db45387 applied=true, wrapper ошибочно
проверил LASTEXITCODE после PowerShell; НЕ повторять удаление. Read-only taskf3cba8f2
подтвердил target0 files/0 bytes, secondDeletionPerformed=false.
Старый slot203 не менялся: receipt run4 ещё started, его нельзя считать stopped
по одному отсутствию EXE. Архив26 TEST204 EXE описан в handoff.

Тот же test binary sourcea62, SHA1b17ab09dfa7ba1bb93b03b4035b5c2559e2bf3f38821d1e4875e0f90c7d53a4,
затем прошёл1/0/0 за8566ms без компиляции и без изменения тайм-аутов.
Task5baac260-6b04-4cee-a28f-04c5bf02a222, shared
`WinBridge/native-visibility-204-20261126/source-preflight-recheck-v3`, ready/SHA проверяются reader.
Первые recheck5ea66b38/ffbd2d72 не запускали тест: guard текущих Cargo outputs
остановился на смене updater SHA и hardlinks. V3 отдельно копирует/запрашивает
текущие images и проверяет clean source/manifest/role/cleanup. Cargo bin paths
могут меняться в ходе test builds; замороженные query copies не менялись.

## Следующий шаг

Fresh full на ТОМ ЖЕ sourcea62 принят после увеличения свободного места:
taskb7bd5516-5793-4cd8-85b4-8b45a1766be7, metadata
`.winbridge/updater-dev/20261127-050914-ccf3bc52/accepted-run-info.json`.
Не повторять submit; observer74105. Начальная11.386s/rebuilt2, warm1.757s/0.
После полного успеха — CPU pair с visibility/poll counter observations из
worktree native-visibility-probe-204. До этого не считать новый Desktop проверенным
и не менять рабочий runtime. Native idle с main-window classifier — после всех
TEST/compilers. Failed full не заменяется одним успешным exact test.
