# Рабочий updater .204: 52323c42 → ce59138b, 24 ноября 2026

Рабочий WinBridge обновлён через обычный Standard-путь. Новый worker подключён,
конфигурация и история сохранены, реальная задача на новой версии прошла.

Первый запуск вне Terminal Job пользователь выполнил подготовленным ярлыком.
После этого отдельный наблюдатель выдал один update request; повторов upgrade,
ручных SQL изменений, очистки рабочего runtime или автоматического breakaway
не было. Operator-прототип и его исправления сохранены отдельно в
`feat/production-transition-204`, commitd9eee9fd; app source остаётсяce59138b.

## Фактические подтверждения

- Update `d6e48074-f995-422a-9ef0-b86e42d47de6`, key
  `standard-84401376-5e1a-4098-8ce4-a5ebae442cc7`.
- Root committed, projection worker_confirmed, activeUpdateId отсутствует,
  supervisor phase keeper. Установка ba610a3a-a384-42cb-913e-e5aac3a7f16c сохранена.
- Worker9052/birth134400294219000378, sourcece59138b, generation
  75b5f12e-8ee6-4b2d-846c-60659f3ca69c, actual connection .204:1143.
- Keeper2624/birth134400287150920178: точный живой process, вне Job.
  Worker внутри управляемого Job. Оба оставлены работать; test slot204 остановлен.
- Config SHA df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4
  и journal incarnation48f843d5-a748-457f-bd7b-a4cb9da56a94 совпали.
- Историческая task9855b6ad совпала по ID/status/exit/output bytes/timestamps,
  все9501 bytes вывода совпали побайтно. SHA256
  fd403824c134ebf3953c6253e643453fe6ae1b7e97a0c6e41770bb6c7103f917.
- Новая fenced fixture `e89790e1-c1c4-4681-837f-349c7deb6745` succeeded/exit0.
- Runtime и source verified: ce59138b91e03c6fadb53dc141be1d682a5827f1,
  source manifest e8cdc93301166f0d06c9fa414396a6c9465d5dd88a76ffe208e7c56aced7f1ed.
  Новый installed set7f833ac7-72c3-4861-866f-a66f117469fe,
  runtime manifest545ca00eb46d830d8dbe044cf3128ff69fcffb4d0a4f9dfcdffb4c320d41bdfd.

## Ошибка наблюдателя и её исправление

Исходный operatorc58 остановил наблюдение на промежуточном historical/committed
ответе с error «Runtime committed; waiting for confirmation of the new worker».
Это не остановило updater. Его старый failed report.json сохранён без правок;
успех подтверждён отдельной readonly задачей9c9deadf и lifetime proof8bbb8fde.

Исправление прототипа: такой committed response продолжает наблюдение;
indeterminate и остальные ошибки остаются отказом. Ready дополнительно требует
keeper, а connected сохраняется и при первом успешном probe. Native regression
04ffda7c прошла на настоящем сохранённом waiting response, проверила fail-closed,
keeper gate и реальный отказ inherited Job. Уже исполнявшийся Windows-пакет
не переписывался, update не повторялся. Два первых диагностических wrappers
не дали результата из-за лимита аргументов и ошибки генератора; они не выдавали
обновление. Исправленный validator прошёл отдельно.

## Времена координатора

По собственным elapsedMs стадий (не суммарный wall time всех проверок):

| Этап | Секунды |
| --- | ---: |
| Подготовка source | 53,526 |
| Сборка кандидата | 300,306 |
| Artifact / candidate health / production support | 8,174 / 26,166 / 23,695 |
| Drain / остановка исходного worker / backup состояния | 50,138 / 17,308 / 10,400 |
| Подготовка / замена runtime-файлов | 24,996 / 133,392 |
| Подготовка activation / привязка файлов | 7,482 / 22,178 |
| Старт worker / handoff / journal writer / local service | 15,331 / 11,933 / 12,904 / 32,731 |
| Подключение контроллера | 24,777 |
| Resident lifetime / resident connection / finalization | 37,557 / 11,418 / 15,176 |

Основные затраты этого перехода — сборка и проверяемая замена файлов.
Точная внутренняя причина времени замены ещё не установлена; её оптимизация,
общий production rollback/resume и расширение operator helper отложены.
Неизвестные исходы по-прежнему не повторяются автоматически.

Предварительная приёмка: Linux full1438 workspace tests/19 ignored и UI checks;
Windows full857 successful executions/44 ignored в пересекающихся наборах;
обычный GUI update, settings refusal/abort и аварийный test recover прошли.
Full Main33 отдельным сценарием не запускался; эта приёмка не объявляет
проверенными все миграции/платформы и все отказные сценарии.

Материалы: `K:\VMs\shared\WinBridge\production-ce59138-204-20261124`:
verification-after-observer-stop.json, process-lifetime-proof.json,
history-byte-proof.json, observer-fix-validation.json, supervisor-final.stderr.log.
Локальный operator report и все query outputs — в
`K:\_proj-26\winbridge\.winbridge\updater\staging\production-transition-ce59138-204\operation`.
Основной report.json оставлен failed как свидетельство ошибки наблюдателя.
