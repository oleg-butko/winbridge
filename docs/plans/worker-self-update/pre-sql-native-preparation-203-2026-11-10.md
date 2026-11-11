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

## Owner5 завершён, owner7 запущен

Owner5 `d1f2c778-b7d0-4dc5-87d7-5aa23c2d5d19` завершён с кодом 0. Native
прошёл все 23 фазы. В V1 закрытие подтверждено тем же keeper после выхода
дочернего процесса. Затем V2 получил запрос отмены через ранний receiver с
удержанной авторизацией. Тот же keeper подтвердил закрытие V2 до открытия
SQL. Независимый аудит проверил 196 файлов дважды и 20+25 отрицательных
случаев. Остались SQL25/owner5, два прежних root, четыре задачи и их
сохранённые результаты. Четыре Jobs закрыты, архив содержит 11 записей.

- Shared run `WinBridge/workflow-validation/20261110-234845-05e91198`.
- Report SHA256 `eb84067d5595fa69bed3e3f846f800d19e6d899e4ca3a2fe6d9ce3cb529b853e`.
- Proof SHA256 `605e1e56611a1a78b9888a51fe5bafc578ce1a5e084a5b13b6e101126ebe7c99`.
- Локальный `independent-audit.stdout` рядом с owner5 `run-info.json`.
- Windows free до/после `18446061568`/`14244114432` bytes.
- Aux61206 вышел 0, runner61205 завершён. Отчёт подтверждает тот же installed
  worker. В новом readonly preflight `e56c629e-1d39-47ae-b278-d981c03eff2e`
  подтверждены PID15084, свободный слот и 14028054528 bytes free.

Owner7 принят под `554c600d-e5e4-4287-bc1b-8dba8057fc33`, run
`20261111-004257-b61505b2`. Runner PID72703, aux .203:1144 PID72705,
рабочий controller PID13783 .203:1143. Два точных PS selector подтверждены
Windows parser из pinned A. Запущен первый Cargo selector. Рабочий worker
оставить запущенным, desktop не требуется. Тестовых окон нет.

- Run-info SDK25
  `.winbridge/update-preparation/original-session-admitted-pre-sql-203-20261111-004257-b61505b2/run-info.json`.
- Shared run `WinBridge/workflow-validation/20261111-004257-b61505b2`.
- Native log main `.winbridge/review-2026-11-09/pre-sql-owner7-native.log`.

При продолжении наблюдать этот Task ID, проверить terminal, independent audit
и archive/retirement. Не запускать следующую задачу при неизвестном статусе
текущей. Только после actual retirement можно запускать прежний opening
regression на новом helper f137467. Дальше отдельный helper7d5df66 для lost
Attest и expiry. Новые U3 desktop проверки также ждут освобождения worker.

## Owner7 подтверждён

Task `554c600d-e5e4-4287-bc1b-8dba8057fc33` завершился succeeded/exit0.
Независимый аудит подтвердил V1 admission и закрытие before Source, затем
V2 abort до SQL в той же session. Остались SQL26/owner7, два прежних root
и один V1 failed root. Сохранены четыре прежние задачи и output. Проверены
197 файлов дважды, 35+25 отрицательных случаев и четыре завершённых Jobs.
Архив содержит 11 записей. Автоматическое публичное обновление остаётся
отключённым, discovery fixture выбран явно.

Report SHA256 `74064927bc94594d9c9e3cd2180baad311d6ffcc37551993c287930fa744c285`.
Proof SHA256 `2886eab1b6558ab9dcefdd14dce89f65729d8066690c73c56cede77718162e90`.
Локальный `independent-audit.stdout` рядом с owner7 `run-info.json`.
Windows free до/после `13928144896`/`12248211456` bytes.
Aux72705 вышел 0, runner72703 завершён. Readonly info установленного worker
подтверждает исходный build/generation, idle0 и отсутствие maintenance/journal
ошибок. После fresh slot inspection перейти к opening regression f137467.

## Opening regression выполняется

Readonly preflight task `7a3dee47-c383-4013-a5a7-f6aa8a506940` завершён 0.
В слоте остаются только base lock/marker, из наблюдаемых процессов работает
installed PID15084. Доступно 14546771968 bytes на Windows и 43 GiB на Debian.

Запущен прежний opening scenario с новым helper f137467, теми же A/B/C
из таблицы owner7. Task `d225d884-4377-44a5-867f-09d70a47f2b2`, run
`20261111-043951-446115f4`. Runner PID74560, aux .203:1144 PID74562.

- Main argv `.winbridge/review-2026-11-09/pre-sql-opening-command-203.json`.
- Main log `.winbridge/review-2026-11-09/pre-sql-opening-native-203.log`.
- SDK25 run-info
  `.winbridge/update-preparation/original-session-parent5-203-20261111-043951-446115f4/run-info.json`.
- Shared `WinBridge/workflow-validation/20261111-043951-446115f4`.

Ожидаются V1 no-SQL closing и V2 opening/claim через ту же session,
SQL26/owner7, два прежних root и сохранная история. Это отдельная проверка
совместимости старого пути. Не подменять её успешными pre-SQL отчётами.
До terminal/audit/Jobs retirement слот занят. Desktop не требуется, окон нет.
После завершения рабочий worker оставить запущенным.

Дополнительное локальное ревью нашло ошибку test fixture: после VACUUM
соединение пересоздавалось без включения foreign_keys. Системная SQLite
Debian оставляла их выключенными, из-за чего внедрённый deferred FK сбой
COMMIT не возникал. Fixture задаёт foreign_keys=ON и synchronous=FULL,
проверяет FK и проходит весь связанный набор из 34 Handoff/abort tests.
Production writer уже устанавливает оба параметра. Frozen Windows
A/B/C этим исправлением не заменялись.


## Opening regression подтверждён, 2026-11-11

Task `d225d884-4377-44a5-867f-09d70a47f2b2`, run
`20261111-043951-446115f4`, завершился succeeded0. Независимый reader:
193 файла дважды,13+25 отрицательных случаев. V1 no-SQL закрылась,
SAME V2 мигрировала25→26/claim5→7 и завершила opening conflict cleanup.
SQL26/owner7, два прежних root, четыре задачи/output сохранены. Четыре
actual Jobs освобождены, archive11. Все24 фазы complete.

Report SHA256 `bc8b17d9e6a80e409ec9e00ac55beee2678d38d7533208a0e1338263feaab50a`.
Proof SHA256 `0f31d7eeb50e3afc6b9cfeedde4c711d8b779608e7c2ba3c843aad99b393e3bd`.
Archive plan SHA256 `35f92494ffc840d28b46525c74325525139a3bbb3a26a3cc5885978d536c249d`.
Windows free до/после14445654016/11681566720bytes. Runner74560/aux74562
завершены; readonly preflight e7fd4c60 подтвердил свободный слот/installed15084.
Прогон не повторять. Отдельные UI проверки и Main33 schema26 имеют
собственные task/пакеты и не изменяют эти frozen доказательства.
