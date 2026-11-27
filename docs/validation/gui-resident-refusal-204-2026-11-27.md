# GUI update chain .204: отказ resident connection, 27 ноября 2026

Первый обычный GUI переход `0f879f80 → 23669e09` остановился до commit/release.
Обратный переход и cold restart не запускались. Рабочая установка de57 не менялась.

## Доказательства

- Launcher11748/run19, package `9b6a30ad-636c-462f-a3e4-684080a80239` exited1.
- Root `d5488daa-10a4-4d5f-a0cd-c9af9ad4aee0`, key
  `standard-13f4f15c-b621-40f7-a0e3-df5e2c585d6c`: awaiting_controller16.
- Original supervisor15284 и новый TEST worker20272 были живы после отказа;
  newest retained launcher link81c9 относится к предыдущей версии, не к20272.
  Нельзя запускать Start/stop81c9/новую chain поверх этого исхода.
- Frozen partial reports: Shared `WinBridge/gui-update-chain-204-20261127T211513Z/result`,
  ready/length/SHA и повторное чтение всех3 файлов проверены.
- Отдельная readonly SQL transaction, task `a560026e-14e9-4f74-8ca7-bed38c6b7af3`,
  подтвердила полное равенство всех7 исходных task records и21 output chunks/580 bytes.
  Journal incarnation7d5b46d9, state `runtime-test-204/state`; записи не изменялись.
- Старый GUI20748 сохранился и физически завершился с кодом0. Save/Exit около111s
  по переходам coordinator; это не измерение нового GUI236.

## Время

Подтверждённые duration coordinator из его stderr, readonly task
`30e9946c-e13d-4873-8a1f-b1394c98af14`. Это последовательные внутренние шаги;
таблица не включает сборку свежего supervisor до начала coordinator,
Save/Exit между подготовкой и продолжением и внешние CLI/observer расходы.

| Шаг | Секунды | Результат |
| --- | ---: | --- |
| runtime-baseline | 10.014 | confirmed |
| runtime-preimages | 22.607 | confirmed |
| preparing-source | 48.071 | confirmed |
| building-candidate | 134.532 | confirmed |
| verifying-artifacts | 20.360 | confirmed |
| checking-candidate-health | 66.032 | confirmed |
| checking-production-support | 66.446 | confirmed |
| production-drain | 125.853 | confirmed |
| stopping-old-worker | 45.994 | confirmed |
| final-state-backup | 22.769 | confirmed |
| preparing-runtime-files | 30.957 | confirmed |
| replacing-runtime-files | 137.290 | confirmed |
| preparing-activation | 11.603 | confirmed |
| binding-activation-files | 24.665 | confirmed |
| starting-worker | 21.692 | confirmed |
| handing-off-state | 17.956 | confirmed |
| activating-journal-writer | 25.163 | confirmed |
| starting-local-service | 67.119 | confirmed |
| connecting-controller | 50.030 | confirmed |
| entering-resident-lifetime | 73.887 | confirmed |
| confirming-resident-connection | 18.462 | unconfirmed |

Сумма показанных шагов1041.502s (17m21.502s), не полное elapsed обновления.
Большие затраты есть вне Cargo: runtime replacement137s, drain126s,
переход в resident74s. Преждевременно считать все задержки временем компилятора.

## Ревью и следующее действие

Coordinator правильно сохранил неопределённый исход, не сделал commit и не
повторил команду. Важная диагностическая ошибка: он выбрасывал `resident.reason`
и оставлял generic `original result unconfirmed`. Исправление передаёт исходную
причину через существующее redaction/logging; тест подтверждает отказ без replay
даже при processAlive/originalCustodyHeld=true. Readonly probe пишет checkpoint/IPC
времена и оставшийся budget существующим bounded logger, без команд/nonce/payload.
Deadlines, freshness, authority и completion predicates не меняются.

Конкретная причина native отказа пока неизвестна. Следующий native переход должен
дать её и показать распределение времени; гипотезу о коротком IPC budget нельзя
записывать как установленный факт. До повторного прогона закрыть failed TEST через
original launcher exact d548 с подтверждением worker/keeper/Job exit и сохранить
оба закрытых журнала/историю в архив. Рабочий runtime не использовать для этой
диагностики. Старый prepared production keya70d8586 не запускать.
