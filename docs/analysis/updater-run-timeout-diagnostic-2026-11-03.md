# Время полного Main33 и происхождение лимитов

Диагностика по запросу пользователя2026-11-03: сначала добиваться надёжного
успешного прогона с достаточным запасом, затем постепенно оптимизировать.
Увеличивать бюджет **новой** попытки можно. Запрет обновлять истёкший deadline
не является требованием всегда использовать числа3/10/240.

## Источники и границы измерения

Последний полный запуск: task `b7c9dd26-a641-4fa0-a55f-465b717cae93`,
run `20261103-034735-6304cc8d`, failed1. Report и99 files проверены дважды;
SHA report `3dca60b97e6d2b561145f9af161822592dbc33533c59e374ae35e396eabba88d`.
Actual worker task journal: started1793677657437, finished1793679998558ms.
Общее время **2341.121s =39min1.121s**. Очередь до старта86ms отдельно.

Внутренние команды:03:47:59.403449→04:26:36.918335 UTC,38min37.515s.
Сумма их неперекрывающихся elapsed2311.553s; промежутки между ними5.962s.
Подготовка до первой команды21.966s, завершение после последней1.640s.
Поэтому39min1s всей задачи и16min22s Main body — разные интервалы.

## Неперекрывающиеся части всей задачи

| Часть | Команд | Время |
| --- | ---: | ---: |
| Предварительные проверки | 65 | 13min57.927s |
| Сборка исходного Windows комплекта | 1 | 2min27.945s |
| Отдельный production-v19 отказ | 1 | 5min43.582s |
| Основной Main33: первый цикл, helper C и второй bootstrap | 1 | 16min22.099s |
| Начальная подготовка, промежутки и завершение | — | 29.568s |
| Вся worker task | 68 | **39min1.121s** |

В предварительных проверках Cargo явно сообщил558.820s (9min18.820s),
test bodies242.380s (4min2.380s), прочее36.727s. Это показывает существенные
повторные сборки/линковку и отдельные запуски Cargo, а не только медленные asserts.
Примеры: bootstrap-launch-guards76.519s, из них Cargo75s и test0.010s;
lifetime-model-and-actor88.056s, Cargo73s/test13.320s; resident-os-peer54.275s,
Cargo53.740s/test0.010s. Feature sets и lib/bin/integration targets различаются.

Самые долгие обычные test bodies: finalization-model-ledger47.890s,
controller-model-ledger20.880s, lifetime-model-and-actor13.320s,
worker17-to19-cold-migration13.120s, resident-model-and-actor12.210s,
finalization-reply-budget11.350s. Они проверяют SQL/history/процессы/ожидания,
не являются одним маленьким unit test.

Production refusal — самостоятельный интеграционный сценарий. Его test body
336.320s, наружный Cargo6.980s. Основной Main33 test body980.940s, наружная
сборка0.880s; ещё66s Cargo печатает **внутри** этого test body при сборке helper C.
По heartbeat candidate B build внутри первого цикла занимает примерно175s
(границы наблюдались с шагом5s). Эти сборки уже входят во время test bodies.

Нельзя складывать все строки Cargo со всеми test bodies: в этом запуске
reported Cargo750.660s включает66s nested build; другие вложенные сборки,
вывод которых сохранён отдельно, не полностью отражены в этом счётчике.
Это не точная доля компилятора во всём запуске. Общий wall clock берётся из
worker journal, а не из суммы пересекающихся внутренних метрик.

`scripts/summarize-update-timings.py` теперь отдельно показывает суммы Cargo
до/после первого `running N tests`, command window и предупреждение о пересечении.
Сохранённый результат: `.winbridge/review-204-2026-11-02/main33-diagnostic-breakdown.json`.

## Внутри основного Main33

Неперекрывающиеся native `main_fixture` steps:

| Шаг | Время |
| --- | ---: |
| Подготовка fixture | 10.629s |
| Baseline/preimages/source/build/health/drain до old worker exit | 325.540s |
| Финальный backup | 8.368s |
| Runtime preparation | 25.930s |
| Shutdown audits | 1.837s |
| Replacement | 123.381s |
| Activation/controller/lifetime/resident/finalization/keeper/helper C/next bootstrap | 469.753s |

Последний469.753s span в frozen source ещё недостаточно разбит по стадиям.
Часть RPC/timing traces есть, но их интервалы перекрываются и не дают честной
точной суммы по каждому действию. Новые begin/complete marks для этих стадий
уже добавлены вbc74f1a; они будут в следующем прогоне, не задним числом в старом.
Требуется показать эту неполноту, а не приписывать весь span одному тесту или hash.

## Откуда взялись лимиты

| Лимит | Место | Назначение и происхождение |
| --- | --- | --- |
| 3s | transport `supervisor::TIMEOUT`; `observe_original_keeper` | Общий короткий IPC timeout также использован как срок жизни fresh keeper capture. В эти3s затем попадают проверки перед новым Start. Это унаследованный инженерный default. |
| 10s | protocol `KEEPER_LAUNCH_STARTUP_MS` | Весь bootstrap нового координатора от immutable preparedAt, включая работу родителя до CreateProcess. Введён вff3307e; расчёт, обосновывающий именно10s на этой машине, не найден. |
| 240s | updater `activation::STARTUP_TIMEOUT_MS` | Другой этап: активация Windows worker. Был увеличен120→240 по явному запросу пользователя в2413653 от2026-10-25. Старые intents120s остались неизменны. |
| 900s | fresh helper compiler command | Предел отдельной сборки; реально около66s, он не исчерпан. |
| 7200s | parent worker task | Общий предел всего Main33:2h. Он не исчерпан. |

Именно10s остановили последний запуск. Внутри этого окна приблизительно3.7s
ушло на подготовку/создание/загрузку до раннего child checkpoint,2.005s на
Spawned receipt,3.159s на source,1.233s на journal/owner и около0.2s на прочее.
Получилось примерно10.3s до Ready. Это не timeout всего39-минутного теста.

## Можно ли увеличить вдвое

**Да.** Для новой попытки20s вместо10s убирают выявленный недостаток запаса.
Свежий capture6s вместо3s также разумен: запас в прежнем успешном admission
был слишком мал. При сохранении проверки actual process/birth/Job/nonce,
одноразового Start и одного immutable deadline удвоение чисел допустимо.
Успех следующих ещё не пройденных стадий этим не гарантируется.

Не следует глобально переопределить10→20 так, чтобы читатель старого intent
пересчитал ему новый expiry. Budget/absolute deadline новой попытки нужно
зафиксировать в её данных; legacy records сохраняют прежние10s. Client/keeper/
coordinator/verifier должны одинаково понимать новую форму. Это обычная работа
по совместимости, не запрет увеличить timeout. Истёкший старый Start не повторять.

240s в этом отказе не были исчерпаны. При необходимости240→480 также можно:
сейчас activation context имеет отдельный верхний предел300s, поэтому требуется
согласованно изменить validator/test bounds. Просто заменить одну константу
недостаточно. Приоритет — увеличить короткие capture/bootstrap budgets для
свежей попытки, получить полный результат и после этого заниматься остальными
оптимизациями. Общий task limit2h повышать для данного отказа не требуется.

Уже измеренные ускорения source3295→1996ms и journal1284→754ms относятся к
короткому bootstrap. Они не доказывают сопоставимого ускорения всех39 минут.
Сохранение3/10/240 при прошлых микробенчмарках было выбранной контрольной
методикой, **не** фиксированным требованием пользователя.

## Новые6s/20s реализованы

Fresh keeper capture теперь6s и не заимствует3s transport IPC timeout. Native
probe проверяет, что original capture ещё жив после3.05s и истёк после6.05s;
проверки actual process/birth/Job и запрет восстановления capture из JSON прежние.

Новый delegated bootstrap записывает absolute `startupDeadlineAtMs=preparedAt+20s`
в immutable SupervisorSpec и приватный ticket. V2 frame/fingerprint связывает
именно этот deadline; keeper помнит выбранную версию original slot. Несовпадение
версии/expiry и повторный Start не создают новый процесс. V1 поддерживается
новым keeper, отсутствующее поле всегда означает прежние10s. Legacy JSON поле
не добавляется при повторной сериализации, SQLite schema25 не мигрируется.
V2 запрос20s требует V2 peer; автоматического fallback/повторного Start нет.
В новом isolated A/B/C комплекте все участники будут собраны из актуального кода;
установленный рабочий worker, служащий bridge для запуска команд, не меняется.

Child startup, pre-Create/pre-Resume checks, parent Ready timestamp и verifier
используют одинаковый frozen deadline. Readonly `wait_ready` больше не ограничивает
V2 старым12s: ждёт остаток исходного окна плюс2s на наблюдение. Эти2s не разрешают
поздний Ready/новое создание. Отдельное12s ожидание handoff ПОСЛЕ Ready и240s
activation остаются прежними. Истёкшие старые попытки не переинтерпретируются.

Локально408 updater tests/4 ignored,5 worker retirement tests и targeted observer
test passed. Linux и Windows MSVC all-target Clippy passed. TypeScript contracts
перегенерированы/typecheck passed;7 bootstrap reader,10 two-generations reader,
3 wiring и3 keeper-probe reader tests passed. Known-exit cleanup теперь также
сверяет expiry со spec, поэтому согласованная подмена обеих status timestamps
не расширяет cleanup scope. Native6s probe прошёл, результат приведён ниже;
полный20s bootstrap/два workflow требуют нового Main33 и решения по retained70d.

## Windows6s probe подтверждён

Task `8727091c-f096-46e1-ac18-daa55d085c88` succeeded0,
run `keeper-probe-20261103-112546-8ff090b1`, source
`420a0ad514a48d8a01a13fbfb27dac6c6ba9d8b3`. Clean archive с built UI:
`winbridge-20261103T112541Z-420a0ad-f068f418.zip`, SHA
`a24ea2f8b8bc8504c7c61445fd6ebdae27e2fa760a42a41aed1c9151002cd121`.
Actual local IPC/peer/Job test passed6.67s: capture жив после3.05s и истёк после6.05s,
после expiry новые операции отказали; original process observation сохранилось.
Actual test Job empty/reader finish/native child exit подтверждены. Это отдельный
synthetic-role probe, не старый Main33 cleanup и не20s coordinator bootstrap.
3 files twice,26 negative audits; report SHA
`9ca39d86d41649b47790f6bc551f89b5ef4d389bb1f9c3d0ca622df126f91a70`.
Windows свободно17,747,058,688→17,746,903,040bytes. Installed worker unchanged;
desktop/окон/network не было. Оставить рабочий worker запущенным.

## Frozen inputs для нового Main33, до решения о переносе

Никакого нового Windows Main33 пока не принято. Подготовлены clean A/B/C
с одинаковым runtime кодом420a0ad и разными source identities; различаются docs.

A: `420a0ad514a48d8a01a13fbfb27dac6c6ba9d8b3`, archive `winbridge-20261103T112541Z-420a0ad-f068f418.zip`,
SHA `a24ea2f8b8bc8504c7c61445fd6ebdae27e2fa760a42a41aed1c9151002cd121`,
manifest `79d7c7012c3a5688c48e910a686a9159285d433e65e1434ef1e1475c67129932`.

B: `31cefb70985afe9aa86050383daede15acc8b7c9`, archive `winbridge-20261103T114354Z-31cefb7-1e3a62a6.zip`,
SHA `8a6238f47545c6581bcf666aa552dfc4df7daab71ec7eeaf38f0fb79f4baf297`,
manifest `f8fab2391156f165344b5f02ce34a9b1ad7ca7dd2137d6914ce4539ad5b695bf`.

C: `cc4163eccdc47ee22054e04ebdbd57efcbcc4691`, archive `winbridge-20261103T114358Z-cc4163e-aa9c395e.zip`,
SHA `047ad16918ff3935f048b0354217332043c425dd7d78985ba911b0a42d11cb39`,
manifest `c56f01aeeb5fac4bb37f3546f4c6700f32e694af1bc74ef3aecaf692f811b947`.

Все три архива проверены по SHA; `.rs/.toml/.ts/.tsx/.ps1/.cs/.js/.mjs` файлы
совпадают побайтно. Разные clean commits нужны для двух переходов A→B→C;
источники не подменяются одним архивом с переписанной identity. Built UI включён.
До нового исполнения нужен одобренный перенос retained70dcd425 и проверка
освобождённого слота. Original failed request/Start не повторять.
Source archives неизменяемы.
