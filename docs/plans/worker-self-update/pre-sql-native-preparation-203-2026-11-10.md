# Windows проверка закрытия V2 до SQL

На 2026-11-10 установлены рабочий worker 0.2.0 `48c834c` и controller на `.203:1143`.
Новый путь проверяется в отдельном runtime. Разработка находится в двух ветках.
`feat/update-pre-sql-cleanup-203` содержит producer SDK26, а
`feat/original-session-pre-sql-203` содержит SDK25 fixture. Последняя включает
`f2c78dd` (consumer), `68827a8` (resident и native parent) и `8b07ddc` (запуск и аудит).
Старые сценарии 5→7 и 7→8 повторно проверены по сохранённым 193 и 194 файлам.
Новый reader отклонил прежние отчёты при выборе pre-SQL.

## Подготовленный helper SDK26

Task `89a552af-1048-4507-b694-770e6be295e7` завершился с кодом 0. На Windows
собран release `winbridge-bridge-fixture.exe`, проверены образ, build identity,
validation scope, query1/2 и отдельный query3 с `preSqlCleanupContract=2`.
Сборка заняла около 151 с. Windows free до/после 18766286848/18669334528 bytes.
Рабочий worker подтвердил тот же build/generation и idle после задачи.

- Source `f13746776dc4789ed550a5c1a130ec8dec1cacb2`.
- ZIP `/mnt/hgfs/shared/WinBridge/updater-dev/pre-sql-helper-203/winbridge-20261110T202634Z-f137467-14e00918.zip`.
- ZIP SHA256 `593697c3194a9906063f01f8e52951465ba2f6866ed7e494cca9289ca616fd18`.
- Manifest SHA256 `f533948966d1ffc9995f3fb0b4070fd9b9fc718da141f21857480b8086b43a5f`.
- EXE `K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\pre-sql-helper-203-20261110-f137467\winbridge-bridge-fixture.exe`.
- Image SHA256 `4f0bb02dd6e74a13c02f50bf697c31884850c13cf478a0f1bbce83cfc9828e87`.
- Local `.winbridge/update-preparation/pre-sql-helper-build-203-20261110T152800-a388a2`, log `.winbridge/review-2026-11-09/pre-sql-helper-native.log`.

## Три проверенных архива SDK25

Каталог `/mnt/hgfs/shared/WinBridge/sources/original-session-pre-sql-203`.
A содержит runner и native parent. B — отдельная ревизия consumer, промежуточный
worker. C — отдельная ревизия resident driver, которая получает настоящий keeper5.
Все три источника clean, worker schema19/updater25 и содержат UI, собранный
из одинаковых frontend inputs. Проверены SHA архива и каждого файла manifest.

| Роль | ZIP | SHA256 ZIP | SHA256 manifest |
| --- | --- | --- | --- |
| A | `winbridge-20261110T234645Z-8b07ddc-3216278c.zip` | `4889e0b402f426550d19eedabdfed12518d0d4ff96c206df320aeb61277c003a` | `3c08d357dc9e4159b5e9bc866884b4d46cbb36d9422a328846dfa3243de247f7` |
| B | `winbridge-20261110T234649Z-f2c78dd-32edb1e7.zip` | `4c1ebb1490601a818985fc2e06fabf854a81b4b2506dbf726b273d640847eb96` | `6fbeeb67991df0144575437ae643e39363930e383ef77548395018cd53a37119` |
| C | `winbridge-20261110T234653Z-68827a8-1a220031.zip` | `7d7da7935141e17d1f7a331c32317cf1786c19e0679120d64e8b5714418d724c` | `c6d6cd627bda2f2d48acaa74d45aeb02cdc1bd96ba01c44ba6d8203c8433f580` |

PowerShell parser прочитал `test-update-health-actor.ps1` из pinned A на Windows.
Task `f46c4ba4-0008-4a2d-b563-93ead6ca2c4e` завершился 0 и подтвердил оба exact
selectors, свободный `runtime-test-204` и 18531115008 free bytes. Debian 45 GiB.

## Запуск owner5 и следующий шаг

Начата проверка `20261110-234845-05e91198`, task
`d1f2c778-b7d0-4dc5-87d7-5aa23c2d5d19`. Это явный сценарий
`actual_parent5_original_session_closes_v2_before_sql_from_owner5`.
На момент записи принят ACK и запущен отдельный controller `.203:1144`
PID 61206, runner PID 61205. Порт 1143 обслуживает рабочий worker.

- Exact argv `.winbridge/review-2026-11-09/pre-sql-owner5-command.json` в main.
- Log `.winbridge/review-2026-11-09/pre-sql-owner5-native.log`.
- Run-info в SDK25 worktree `.winbridge/update-preparation/original-session-pre-sql-parent5-203-20261110-234845-05e91198/run-info.json`.
- Shared report `K:\VMs\shared\WinBridge\workflow-validation\20261110-234845-05e91198`.
- Пины двух следующих сценариев `pre-sql-candidate-owner7-203.json` и `pre-sql-candidate-opening-203.json` в том же main review каталоге.

Наблюдать тот же Task ID до результата, проверить `independent-audit.stdout` и
фактическое завершение owned Jobs. Если reader отклонит завершённый прогон,
сначала проверить и перечитать сохранённые файлы. Запускать owner7 с
`--admitted-predecessor` после освобождения слота. Для native проверки
исправленной публикации маркеров собрать fresh A и C из ревизий, содержащих
`d4342c6`. Подготовить отдельный helper из `7d5df66` для проверки потерянного
Attest и истечения startup deadline. Активный run сохраняет пины из таблицы. Затем прогнать прежний
сценарий открытия SQLite с тем же новым helper. Дальше проверить faults из
[handoff](../../handoff.md) и продолжить U2–U4.

## Подготовленный запуск owner7 с атомарной публикацией

SDK25 `ef64661` сохраняет Task ID и курсор при кратковременной потере ответа
на чтение IPC после ACK. Три теста прошли. Запросы отправки, завершившийся
controller и ошибки контракта исключены из повторов. Это отдельный коммит
после `d4342c6`.

Три чистых архива проверены по manifest. B остаётся `f2c78dd` из первой
таблицы. Для owner7 тестовый parent и PowerShell взяты из нового A, а
действующий worker с атомарной публикацией из нового C.

| Роль | ZIP | SHA256 ZIP | SHA256 manifest |
| --- | --- | --- | --- |
| A | `winbridge-20261111T000732Z-ef64661-d8b0fdec.zip` | `aa9469c12a7bbbcbee87186e01c9c898b77517bf231f5021af1edb81ac649b0a` | `dbdb3d035178b78a23c36360623737e0fb5944d7f33d7b11e28c0ab215d51786` |
| C | `winbridge-20261111T000735Z-d4342c6-1da81ecc.zip` | `b25393906404aa3a22d6ac26ff74aa93cc211335b0b70e885b9604c3143d4448` | `a6c5409ff142f2d338d9b214e65028556911c0229c32519c4808d26edd34ca39` |

В main `.winbridge/review-2026-11-09` сохранены
`pre-sql-owner7-inputs-203.json`, `pre-sql-owner7-command.json` и
`pre-sql-owner7-native-preflight-203.ps1`. Запускать из SDK25 checkout
после подтверждённого завершения owner5 и проверки свободного слота.
Кандидат owner7 по-прежнему f137467. Пакет для отдельных lost Attest/expiry
проверок относится к следующему этапу и требует нового helper.
