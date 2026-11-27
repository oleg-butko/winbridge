# Ротация updater archives на Windows, .204, 27 ноября 2026

Пользователь разрешил хранить минимум актуальных данных и удалять устаревшие
архивы после проверки замены. Политика: recovery1/history3/diagnostic3;
[правило и команды](../guides/updater-archive-retention.md).

Рабочая установка de57aa4e/buildbb714336/manifest889c2db2 проверена через
`verify-runtime` и actual worker info. Updater activeUpdates=0, owner lock доступен.
Current worker14292/gen626fe11f и launcher11748/service-main15 не перезапускались;
настройки ОС, firewall и services не менялись. Desktop/новые GUI окна не запускались.
Current production/TEST configs и actual process image/commandline не ссылались
на архивные entries. Закреплений `.keep` не было.

## Результат

| Состояние | Логический размер |
| --- | ---: |
| До ротации, 36 старых entries | 13 289 620 766 bytes / 12.377 GiB |
| После первой ротации | 214 257 283 bytes / 204.3 MiB |
| После повторного обслуживания | 245 617 111 bytes / 234.2 MiB |

Остались один recovery kit, два history snapshots (лимит3) и три diagnostic kits.
Все36 старых полных архивов удалены после публикации/проверки замен; не перенесены
в другой бесконечный каталог. В diagnostics сохранены последние TEST15,
desktop-restart-first-delivery и restart-gui-binding верхнеуровневые журналы/отчёты.
История старых TEST вне этих трёх попыток намеренно истекла по политике пользователя.

Recovery комплект:
`K:\_proj-26\winbridge\.winbridge\updater\archives\recovery-20261127T094522974992Z`.
В нём четыре EXE, installed manifest,3configs, verified source.zip и consistent
worker/updater snapshots. Повторное обслуживание переиспользовало тот же комплект.
SQLite integrity_check и hashes проверены; actual restore из этого комплекта
не выполнялся. При откате текущая task DB сохраняется, архивная её не заменяет.

Первая операция заняла230.858s вместе с исходным обходом88390 файлов и контрольным
сравнением. Повторная —35.435s, включая13.375s расходуемых native tests и preview.
Свободное место Windows выросло с32 056 418 304 до39 008 681 984 bytes между исходным
и последним замерами; это≈6.47GiB, а не логическая сумма удалённых файлов.

## Проверка данных и поведение при отказах

Перед первой операцией SHA256 сохранённых TaskRecord/output rows, после неё
все839 завершённых задач/7645 output rows совпали. Перед повторной —840 завершённых
задач/7648 output rows; все совпали после. Дополнительные tasks — сами проверки.
Worker journal не заменялся, output не чистился. В конце actual connection .204:1143
оставалась connected с той же generation; maintenance/recovery ошибок нет.

Linux и Windows disposable tests проверили лимиты1/3/3, замену старого recovery
только после проверки нового, WAL snapshot + явное close/move, ошибки записи,
изменённые исходники, damaged kit, active update, `.keep`, опасные пути и
symlink/Windows junction. При ревью добавлены live recovery-error refusal,
проверка source manifest внутри ZIP и отдельный completed flag в отчёте ротации.

## Доказательства

- Preview86e7a536-8255-468c-b3ac-22a76e7e73a1 succeeded0, native9 tests passed.
- Первая ротация0e6b7a18-77c8-4ccb-ab69-a65cf63675a3 succeeded0.
  Shared `WinBridge/archive-retention-20261127T094210Z/result/report.json` +ready:
  bytes/SHA/повторное чтение проверены; ранний marker использует filename field `name`.
- Повторнаяc9d0aeec-3338-4eb5-ba8c-4e6d717267e3 succeeded0, native10 passed,
  `completed:true`, повторного recovery нет. Shared
  `WinBridge/archive-retention-20261127T094657Z/result/report.json` +ready дважды
  проверены штатным verified_files reader (`path`, bytes, SHA256).
- Финальное ревью812fc0d3-9ba1-40dd-ac1e-4b08f3bbed09 succeeded0: точная версия
  scripts после проверки ZIP manifest прошла10 native tests/13.736s и readonly
  preview действующей установки. Локальная проверенная копия для следующего
  обслуживания: `.winbridge/updater/staging/archive-retention-20261127T094923Z`.
