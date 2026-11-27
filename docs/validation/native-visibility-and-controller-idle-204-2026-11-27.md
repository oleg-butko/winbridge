# Native visibility и CPU controller/worker, .204, 27 ноября 2026

## Исправление, принятое в main

Рабочий worker не обновлялся и не перезапускался: PID14292,
birth2026-11-27T09:00:00.1659250Z, generation626fe11f-d26a-4e2d-bcee-efffcadc8083,
source de57aa4e/buildbb714336, journal incarnation48f843d5.
Desktop и компиляторы в измерениях рабочего worker не запускались.

Внешний test launcher выполняет CPU observer вне worker task queue. Принятая задача
лишь запускает package и завершается; через10s observer проверяет idle/healthy и
измеряет два15s интервала. Queue0 на обеих границах, PID/birth/build/generation
постоянны. CLI Info/census находятся вне timed interval. Подробности и утилита:
[измерение простоя](../guides/worker-idle-diagnostics.md).

| Controller | CPU worker, % одного ядра |
| --- | ---: |
| Прежний48c834c, connected | 29.73 / 36.31 |
| Отключение только controller .204 | 0.52 / 0.10 |
| Исправленный349fb7c, connected | 4.68 / 4.16 |

Первый интервал отключения начался **за572ms до SIGINT**, то есть частично включает
работу старого controller. Второй целиком после остановки. Это не два полностью
offline интервала. Оба интервала candidate подтверждают connected на границах.
Приём, выполнение и вывод последующих обычных задач через candidate прошли.

Причина: projection::publish раз в3s запрашивал Info, затем повторял его для каждой
сохранённой проверки совместимости. Сейчас10 views, до11 Info за цикл. Четыре
последовательных ручных read-only Info занимали118/104/102/102ms. У старого
**реально запущенного** binary48c834c соответствующий Git код проверен, совпадает
с main по этому поведению. Отключение контроллера и удаление повторных Info дают
согласующиеся независимые наблюдения; точное распределение стоимости внутри
Worker::Info ещё не профилировалось.

Теперь один свежий Info используется только внутри одной публикации. Между
циклами cache нет, период/TTL не продлены. Direct readiness API получает свой
новый Info. Смена сессии, чужая generation, offline, отсутствие receipt/evidence
не дают readiness. Existing проверки ready/session/peer/schema/policy сохранены;
перед публикацией ещё раз сверяется controller session. Все10 views остаются,
enabledViews0 и до, и после: новые builds не наследуют разрешение старых receipts.

Linux18 controller tests passed (включая реальные2/3/4-controller и новый
no-extra-RPC/direct-freshness/session/foreign/offline), Clippy all-targets passed.
Clean candidate349fb7c build8.29s, Clippy39.89s. Actual artifact:
`.winbridge/controller-runtime-updates/20261127T101627Z-projection-snapshot/winbridge-controller-0.2.0`,
SHA256 `1df446cb739b8cadb5306970d3c8884a8587182be780914a62d9f90f892051b1`.
Build9fa34675, sourceDirty=false. Старый binary48c сохранён по прежнему пути,
config не менялся. Новая sessiond9a24e71-76c0-47da-9ae7-a88ab9d73349.

Это короткие последовательные выборки. Они подтверждают выигрыш обычного cold
worker с нынешними данными, но не90% прежнего Active после self-update: отдельные
затраты state pins/watchdog этого режима ещё требуется измерить. Сам worker был
здоров и до оптимизации; снижение CPU не заменяет full updater/GUI проверки.

## Изолированный Desktop experiment

Full sourcea62 завершился succeeded0 ещё до reboot; metadata
`.winbridge/updater-dev/20261127-050914-ccf3bc52/accepted-run-info.json` и report
повторно проверены валидатором перед CPU pair. Не повторять этот full или старые
source-preflight/cache Apply tasks.

CPU pair10b17d43-ef29-43b4-8982-bfa0fc72be48 succeeded0,19 frozen files/ready twice
verified. Baseline05c hidden24.79%/visible20.24%, diagnostic candidatea62
hidden27.56%/visible20.31%. Worker Job1.21–2.06%. Все3 owned Jobs empty.
Окна были сначала background, затем TEST без захвата фокуса, звук выключен;
тестовые окна и процессы завершены, working runtime не менялся.

Candidate native hidden наблюдения: nativeVisible=false, nativeMinimized=false,
**documentHidden=false**, displayPollCount21→40 за10s. В visible true/false/false,
polls99→118. Следовательно, DOM-only пауза не срабатывает в этой WebView2.
Новый эксперимент `perf/native-display-polling-204`/7d60a9b8 использует cheap native
visibility probe1/s и останавливает только display polls. TypeScript, UI build,
visibility scheduler, preparation и save-queue checks passed. Windows compile/full,
CPU gain и реальный Save/Exit этого нового варианта **не проверены**;
НЕ сливать и НЕ устанавливать до этих gates. Control/saves не приостанавливать.

## Завершённая проверка compiler cleanup

Подготовленная до reboot защита теперь проверена на Windows: синтетические
journal.sqlite и config внутри одного target блокируют очистку **всех** выбранных
targets до первого удаления. После удаления только этих фиктивных state files
очищается лишь compiler fixture; source buffer и lease files сохраняются.
Taskf8fbc8cb-01f7-4f75-beee-802d9026fced succeeded0, proof passed/fixtureOnly/
realCachesChanged=false. Первый wrapper1337c3ca отказал до создания fixture из-за
недоставленного build-cache-source.ps1; V2 доставил dependency с SHA и выполнил
проверку. Реальные кэши/failed fixtures с журналами не чистились.

## Доказательства

- Desktop pair: Shared `WinBridge/desktop-idle/20261127-100017-0e06c608/result`.
- Original external package d493b659-87f1-4797-96af-1882c31d1ef6:
  `WinBridge/external-worker-idle-20261127T100433Z/result`.
- Disconnect package b7911d61-5ec1-4c2a-954f-11bc32f2e068:
  `WinBridge/external-worker-idle-offline-20261127T100654Z/result`.
- Candidate package c60b6943-dc42-46dd-a0fa-1d4c1b353fab:
  `WinBridge/external-worker-idle-candidate-20261127T101722Z/result`.
- Все ready/hashes дважды проверены штатным reader. Все3 package-status exited/0,
  подтверждены task1337c3ca. Worker/launcher оставить работающими;
  slot204 run18 остаётся stopped, trackedUpdates[]; никаких TEST окон не осталось.

После этапа выполнена штатная retention task37085161-8636-4e24-90fd-25a584b9485f,
succeeded0/completed:true: recovery1, history3, diagnostic3; исходный recovery kit
переиспользован, лишних полных runtime архивов не добавилось. Финальный Info:
queue0/connected, generation626fe11f прежняя, maintenance/recovery errors none.
