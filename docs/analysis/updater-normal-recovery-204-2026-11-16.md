# Normal updater: второй цикл и восстановление тестовой установки

2026-11-16/.204. Feature `feat/updater-production-coordinator-204`, executable
source `706575add249dc70f7e8c7c9bf3cd8d02a429d81`; main06dc802 не менялся.

Первый genuine Standard97→7ea update committed за670001ms, с сохранением
task/output и новым dispatch. Второй normal7ea→83 не дошёл до root: managed
Cargo Job успешно завершился0 за85641ms, processExited/jobEmpty/readersJoined
подтверждены. Затем guard отказал на compiler export: hard link count2.
Итог attempt Indeterminate116640ms, root/coordinator=null. Повтор Start не делался.

## Исправление и проверка

Cargo export — только compiler input. Под original cache lease новый copier
создаёт независимый файл, удерживая ancestor pins. На Windows input handle
запрещает запись/удаление через любые hard-link aliases. Destination create-only,
с sync и single-link проверкой; FreshUpdater затем проверяет actual image,
descriptor и requested clean source. Общий executable guard не ослаблен.

Linux updater-dev687/8ignored passed; Linux/MSVC Clippy passed. Actual Windows
updater-dev source706575a:708 passed/42 ignored,29 report files verified twice,
включая реальные hard links, независимую копию, сохранение существующего
destination и отказ при открытом writer через alias. Это component proof,
не второй normal keeper update.

Windows command timings включают Cargo/компиляцию и исполнение:

| Этап | Команда, с | Сами тесты, с |
| --- | ---: | ---: |
| Component build | 87.417 | — |
| Protocol broker | 0.733 | <0.01 |
| Transport broker | 63.964 | <0.01 |
| Updater628 tests | 483.476 | 421.380 |
| Worker control37 tests | 222.633 | 187.090 |
| Installed management4 tests | 2.610 | 0.640 |
| Остальные восемь групп | 50.765 | 26.270 |

Разность — compilation/Cargo/harness overhead, её нельзя целиком называть
временем компилятора. Raw timings: root review helper-copy-windows-stage-timings.json.
Live diagnostic показал исполняющийся updater test process, не зависшую сборку.

Отдельно5.051s CPU sample: test worker3736 использовал6.125 CPU seconds,
keeper18052 —0, working worker17980 —1.922. Test worker исполнял лёгкую команду
измерения; working worker обслуживал основной прогон. Это наблюдение повышенной
загрузки, не доказательство её источника и не чистый idle benchmark. Следующий
performance experiment должен отделить scheduler/instance-path revalidation/
network/activation watchdog; снижать checks без такого измерения нельзя.

Standard706575a собран как четыре согласованных EXE,19 reports verified twice;
три readonly CLI queries на SAME populated committed SDK27 journal прошли с
одинаковым DB SHA до/после. Stack fix83 поэтому native подтверждён для updater
CLI. Worker verify-runtime после actual committed update ещё обязателен.

## Явное восстановление тестового слота

Старый7ea manager не умеет abort helper-only failure до acknowledged supervisor.
Это не исправлялось подменой ledger или выдачей saved cleanup за live authority.
После подготовки нового Standard по прежнему разрешению пользователя выполнен
отдельный manual test reset:

1. Native handles сверили PID/birth/image worker3736 и keeper18052; их exit
   подтверждён. Actual helper Job empty; runtime process scan пуст.
2. Первый retirement task3d57f5a2 (exact scope в root review
   helper-copy-retire-archive/task.json) завершил
   процессы, затем отказал до transfer из-за missing build-cache helper.
3. Отдельный archive-only task599e2ee3 сохранил11 entries/2466 files/363752360bytes,
   с FileID/hash проверками, без удаления и изменения serialized paths.
4. Taskc2f2d613 создал свежую test installation706575a: новый baseline/state,
   coherent four-EXE set, actual readonly verify-runtime и bootstrap support.
   Семь report files verified twice. Worker serve не запускался.

Архив внутри retained-installed-management-204-20261116-706575a:
`archived-first-normal-and-failed-helper`. Старый внешний worker-state97 сохранён.
Это ручное сохранение тестовых данных, **не** реализованный normal crash recovery.
Working runtime/worker17980 и controller4117 не менялись.

## Продолжение

Test controller158981 остаётся `.204:1144`, original config/owner-v2.json в root
review installed-management-controller. Он ожидает новый cold worker. Пользователю
передана команда для **Win+R**, вне Terminal/Far:

```text
conhost.exe K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.exe --config K:\_proj-26\winbridge\runtime-test-204\winbridge-worker.local.json serve
```

Подтвердить actual connection/source/generation/Job membership. Новый cold start
не наследует старую authority или journal incarnation. Затем нужны genuine normal
update и следующий update через retained keeper, actual runtime verify-runtime,
task/output/dispatch. Будущие SDK migration и GUI normal path отдельны.
До этого feature не сливать в main и не объявлять updater завершённым.

Source ZIP `sources/installed-management-204-2026-11-15/winbridge-20261116T080100Z-706575a-c769f669.zip`:
SHA74d27220a0c1d163fc6ba0c5bc456ad4c299d009ec32cbbcb7e97c7db858e218,
manifesta4d46633f9afc62531dafd61a313d655aab22d60ec9b75668e755499451bfc72.
Native evidence shared installed-management-204/20261116-706575a{,-runtime,-manual-recovery};
component evidence WinBridge/updater-dev/20261116-080137-8da13dc4/result.
Local scripts/requests/terminal records/proofs: root `.winbridge/review-204-2026-11-14/`.
