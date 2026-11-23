# Test launcher .204: приёмка 23 ноября 2026

Первая версия готова для тестов updater: один запуск launcher из Проводника,
затем управление из Debian без повторного ввода команд на Windows.
Проверенный исполняемый код — `1c24c155`; более поздние изменения этой сессии
относятся только к документации. Рабочий runtime не обновлялся.

## Что проверено на Windows

Один launcher PID18968 вне Windows Job обслужил три последовательных run
в `K:\_proj-26\winbridge\runtime-test-204`.

| Run | Результат | Время основных операций |
| --- | --- | --- |
| 1, worker16336 | Холодный start, повтор вернул тот же PID, actual connection .204:1144, fixture exit0, stop и физический выход | start+repeat0.218s; connection2.273s; fixture0.686s; stop0.341s |
| 2, исходный worker7052 | Start/repeat/connection/fixture; Standard ddc716b3→1c24c155; новый worker10444, прежняя история/incarnation и новая fixture; остановка keeper17732 и нового worker, пустой Job | Standard до наблюдения committed664.989s; stop после подтверждения keeper3.654s |
| 3, worker19464 | Повторное использование после Standard: холодный start уже новой версии, repeat, connection, fixture exit0, stop | start+repeat0.982s; connection6.521s; fixture0.409s; stop2.149s |

Standard отправлен ровно один раз:

- key `standard-eaa34108-d6f2-4fb8-91a2-1def9afdd1f3`;
- update `fbb2f02c-eb0c-48fd-a1e9-93d5a4d09c91`;
- installation `af0a43f5-19c6-446c-bd00-611a74f646c2`;
- fixture до обновления `1bb7322d-ef99-4e7a-80e3-ddce8e2582a0`;
- fixture после обновления `1dafb9f9-643e-41ca-a815-bccda33a5630`.

Итоговый независимый OS-аудит подтвердил отсутствие процессов test runtime,
доступность worker.lock, прежнюю installation, отсутствие активного update и
верификацию установленного набора 1c24c155 без открытия worker journal/scheduler.
Receipt run3 — stopped. Оставлены только рабочий worker2460 и launcher18968.
Рабочий worker52323c42 сохранил generation
`d0946682-a51a-4895-bafd-eb2973f48fe0`, соединение .204:1143 и пустую очередь.
Свободно13.66GiB на Windows, около18GiB на Debian.

## Ревью этапов

1. Slot выбирает вместе runtime, канал, receipt и точный instance/node/URL.
   В .204 больше не используется старый test203. Устранена зависимость первого
   холодного старта от уже существующих state/worker.lock. Новые state создаются
   только непосредственно в выбранном runtime после проверки updater scope.
2. Cold runner сохраняет request/receipt/commands, ждёт реальное подключение,
   проверяет вне-Job процессы и физический выход. Исправлены PowerShell parse
   error и обработка ещё не появившегося IPC. Run1 подтвердил реальный путь.
3. Наблюдатель Standard встретил временное отсутствие EXE при замене. Наблюдение
   продолжено по исходному key, без повторного Start. После committed первая
   остановка была отвергнута до accept_stop: supervisor ещё не стал keeper.
   Durable receipt оставался started: stop ещё не был принят. После readonly
   подтверждения keeper выполнена остановка того же run. Guards не ослаблялись.
   Этот порядок уточнён в руководстве. Run3 подтвердил дальнейшее использование.

Важных неисправленных ошибок в изменённом коде по итогам ревью не осталось.
Автозапуск launcher, tray и автоматическое присвоение процессов после crash
не входят в первый выпуск. После неизвестного исхода слот остаётся занят.

## Проверки и границы результата

Linux binding test —1passed; runner profiles —38passed; Windows launcher
policy tests —2passed; native binding test —1passed; MSVC Clippy и fmt прошли.
Launcher/binding включены в updater-dev и Windows full profiles.
Проверены реальные циклы .204, а не вся Windows workspace suite/Main33/GUI.
Слоты203/205 проверены общим binding-тестом; их runtime здесь не обновлялись.

Подробные отчёты, команды и partial failures сохранены, не коммитятся:
`/mnt/hgfs/shared/WinBridge/launcher-slots-204-20261123/`:
`cycle-1/report.json`, `cycle-2-standard/final-report.json`,
`cycle-3-after-standard/report.json`, `final-audit.json`.
Локальные команды и логи: `.winbridge/review-204-2026-11-23/`.
Первые report.json/resume-report.json второго цикла сохранены как неуспешные
наблюдения; итог относится к тому же единственному update, а не новому прогону.

Прежний остановленный runtime204 сохранён после проверки ownership/lease,
state lock и OS-процессов в
`K:\_proj-26\winbridge\.winbridge\updater\archives\runtime-test-204-before-launcher-20261123`.
Его внешний state не перемещался. Старый receipt203/run4 сохранён без
переобозначения ручного завершения как успешной автоматической остановки.

Команды запуска и ограничения — в [руководстве](../guides/updater-development.md#launcher-тестового-worker-на-1144).
Следующий номер для установленного .204 launcher —4.
