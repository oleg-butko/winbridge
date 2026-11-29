# WinBridge: текущая точка продолжения

29 ноября 2026, .204. Итог сверён около18:00 UTC после завершения последнего прогона.
[Подробно: сделано, измерения, оставшаяся работа и отложенное](validation/updater-progress-204-2026-11-29.md).
Инструкции агента, архитектура и действующие руководства сверены с кодом:
[аудит документации](validation/documentation-audit-204-2026-11-29.md).
Runtime readiness от этого не меняется.
[Прежние промежуточные записи](history/updater/checkpoint-204-before-reconciliation-2026-11-29.md)
сохранены отдельно; их пометки «выполняется» исторические.

## Последний TEST завершён успешно

Normal/full headless переход **5a→26**, root
**377ba214-4c31-428a-832e-8c75a409187b**, key
**reservation-install-4a09cf08-2acf-4bda-b474-272e26751ace**:
historical/committed, error=null, root rev17, activeUpdateId=null.
Все5 прежних полных task records/events/output совпали. Новая fixture после этого
перехода ещё не запускалась. **Save/Exit и ACK-loss этот прогон не исполнял.**

| Текущий TEST runtime | Подтверждённое значение |
| --- | --- |
| Каталог / связь | K:\_proj-26\winbridge\runtime-test-204; .204:1144 connected |
| Source | 26db774da2692155bed741265c8af7375d5390a9, clean |
| Generation | 5af48036-1a58-4e87-bc81-7937662eb9a6 |
| Process | PID5576, birth134404322326439729 |
| Set ID | e0b08a05-16a3-4059-b077-9ca5793a19ae |
| Instance / journal | installed-update-test-204 /d9460640-3af1-428d-88c7-818fb62d221a |
| Manifest | b7f34f11a8bc3f8f8c25ded9cfbe886738050c0a893625072daf06e0fb731eef |
| Build ID | bbd449f2e360264140e2e9c6d18cece9a0afb30a0b080cc32f970306a828b526 |
| Config SHA | c00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0 |
| Очередь / lease / ошибки | running /null /maintenanceError и recovery=null |

TEST Desktop отсутствует. Worker и внешний launcher оставлены запущенными.
Launcher11748/control4396, session e137319c-20c1-4de9-bad9-1f5a9850892f.
Run23 пока tracks root22; **track successor377 ещё не выполнен**.
Его phase indeterminate/PID20872 — исходный child, не текущий worker.
Не делать stop/cold start по одному историческому PID; сначала согласовать
tracking и проверить актуальные Job/ownership/generation.

Доказательства: `.winbridge/review-204-2026-11-23/reservation-install-*`;
последний readonly native audit42ea3767-2b25-4793-96a6-c62e31516932 exited0.
От accepted root до commit16:44.684, кандидат180.071s, замена132.023s;
полная таблица22 этапов и scope измерений — в подробном отчёте.

## Рабочая установка остаётся прежней

Runtime `K:\_proj-26\winbridge\runtime`, source62c27d273a4e8165861b7bccb340d5b26f631950,
worker18452/birth134404276947767598, gen c5f3aa86-5e22-4385-a20b-1f278d62fae0.
Context local-development/48f843d5-a748-457f-bd7b-a4cb9da56a94.
Installation ba610a3a-a384-42cb-913e-e5aac3a7f16c; scope
2e9ea5f8c20b6a988f76968fb850bf323e390d7fd2800b10a7a2526177bf61f2.
Последние pinned configSHA df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4
и manifestf1731707a21f25f69d16149928bce69f8f806dccbd11e052cd258d77900727ac
не заменяют fresh preflight перед следующим Start.
При итоговой проверке .204:1143 connected, queue running, lease=null, errors=null.
Desktop12936 прежний. Debian controller34085 прежний.

Production35 /key standard-c105e3e6-77e2-4eba-8a87-5af18640ce09 остановился
на Reserve Desktop:45s timeout, outbox Prepared/rev0, Save не выдан, cutover не было.
Root35e2885f-1594-459d-a08d-c4836711328d штатно отменён: failed_before_cutover,
supervisor stopped, lease released. Все1084 прежние задачи/10747 output rows/
18567144 bytes совпали; текущих задач1123. Start этой попытки не повторять.
Её operator checkpoint46816b17 может хранить needs-inspection; это старое
наблюдение до подтверждения abort, не текущая активная транзакция.

Root95 уже retired offline; runtime не откатывался и task DB не подменялась.
Consistent backup обоих журналов/guard/плана:
`...\.winbridge\updater\archives\history-20261129T120754121596Z`.
Текущую task DB/вывод сохранять; старую task DB поверх них не восстанавливать.

## Ветки и проверки

- Main содержит typed agent/MCP update entry, Store admission fix,
  узкий retire-unstarted и on-demand Store timing. Рабочий runtime62 их ещё не получил.
- fix/desktop-reservation-recovery-204, **26db774d**: Observe исходной reservation
  после unknown Reserve, затем первый Save, без replay и продления окна.
  23 portable Desktop tests/MSVC Clippy passed; normal binaries установлены в TEST.
  В main код ещё не слит, native Save/Exit не проверен.
- test/desktop-reservation-ack-204, **6f1d31aa**: validation-only потеря ACK,
  проверка одного Reserve→Observe и согласованной квитанции.10 verifier tests,
  fmt/MSVC Clippy с update-validation passed. Full component/native GUI gate
  для этой ветки ещё не выполнялись; в main не слита.
- experiment/quiet-desktop-exit-204,2aaa2203: UIA save-and-quit эксперимент;
  не запускался, не принят в main.

## Ближайший порядок работы

1. Согласовать track-successor377 с launcher run23; проверить новую fixture.
2. Выполнить обязательный full component и native GUI ACK-loss gate, проверить
   original outbox/публикацию; затем обычный TEST save_and_exit из26 на normal
   binaries с сохранением форм/истории и новой задачей. После этапов делать ревью.
3. Установить причину медленного Reserve, если она воспроизведётся. Не считать
   один успешный headless прогон или компиляцию доказательством исправления Save.
4. Принять проверенные изменения, подготовить первую production поставку с
   graceful Save/Exit через launcher: новый target не меняет исходный driver62
   до cutover. Сохранять актуальные данные и возможность проверенного отката.
5. После успешной production поставки обновить Debian controller и проверить
   production MCP. Frozen source1166277e уже проверен в TEST; старый activation
   script привязан к failed operator35 и target5a, его сейчас не запускать.
6. Закрыть оставшиеся release/Main33/fault gates отдельно в full режиме.

Отложены дальнейшая оптимизация scans/кэшей, удобная выдача Store timing,
универсальное recovery/downgrade и A0–A9. Они не должны задерживать рабочий
Save/Exit; обязательные ownership/data/release gates сохраняются.
