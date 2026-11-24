# Два обычных обновления без cold restart — .204, 24 ноября 2026

**Проверка прошла:** `4da773c9 → ce59138b → 3c3144cc` в одном launcher run5,
через обычный Standard/Save and Exit. Между переходами worker не перезапускался
вручную и cold start не выполнялся. После второго перехода тот же launcher
подтвердил завершение worker/keeper/Job и освободил слот.

Task `9a4fe84f-2a13-4448-aca4-5480c58848c6`, exit0. Driver source `bec141eb`,
launcher source `3c3144cc`, launcher PID16676. Driver содержит общий
`scripts/test-windows-installed-update-chain.ps1`; target archive3c создан до
добавления этого сценария. Rust-код launcher проверен на target3c; это не новый
Main33 и не повтор всех workspace/full unit tests.

## Подтверждённая цепочка

| Этап | Worker PID / birth | Keeper PID / birth | Update ID |
|---|---|---|---|
| Cold4da | 19520 / 134400337020630783 | — | — |
| Первый successor ce | 19764 / 134400342172701460 | 11232 / 134400337282360279 | d3b66937-10db-4937-8f5b-e38787668029 |
| Второй successor3c | 17808 / 134400351180335802 | 5696 / 134400345069950304 | 40420536-3e9d-483d-9b87-fcfbadc6f85c |

Management binding второго перехода совпал с первым successor по **всей** native
identity, включая birth/host/session. Process из `verify-runtime` — краткоживущий
CLI verifier, а не сервер; для таблицы использован `status.worker.process`.
Оба перехода сохранили journal incarnation
`ecf46380-c4ae-4b65-8e12-307696febdfa` и config SHA
`79737a8a672e4896ef7e21edbf0edd2f09abbe11f2af216684447f3c4913902c`.

Первый successor закреплён в памяти launcher через `track-successor` с живыми
native handles. Для второго launcher проверил происхождение от этого worker,
выход промежуточных worker/keeper и пустоту предыдущего Job. Финальный stop
проверил выход последнего keeper/worker/Job. Receipt run5=`stopped`, trackedUpdates=[];
новая authority из сохранённого PID не создавалась.

После каждого перехода проверены исходная fixture
`876b0183-71eb-45eb-bf24-6d2be3cbf1c2`, новая успешная fixture, всё сохранённое
состояние реальной формы, restore/tray/quit. Desktop запускался свёрнутым, звук
выключен; все четыре owned GUI процесса завершились exit0. Повторившийся PID
17904 у restore-процессов не использовался как authority: проверялись отдельные
StartTime/birth и process handles.

## Времена

| Этап | 4da → ce | ce → 3c |
|---|---:|---:|
| Весь цикл, включая подготовку request и проверки | 637,816s | 947,005s |
| Ordinary update и подтверждение keeper | 619,181s | 919,998s |
| Seed настоящей формы | 3,850s | 3,431s |
| Restore/tray/quit | 2,862s | 2,891s |
| Закрепление successor / финальная остановка | 2,482s | 5,288s |

Сумма двух полных циклов — **1584,821s (26m24,821s)**. Начальный cold start и
duplicate start249ms, подключение4327ms, fixture648ms измерены отдельно.
Свободное место Windows перед цепочкой20,11GiB, после18,25GiB.

По опросу стадий с шагом около10s: сборка candidate ~141/152s,
замена runtime ~163/162s, local verification ~82/97s. Во втором переходе до
появления durable update ID дополнительно прошла подготовка fresh updater
(~132s); завершение старого managed worker также заняло больше времени.
Это интервалы между наблюдениями, а не точные CPU/build профили. Они не доказывают,
что причиной задержки является хеширование, диск или firewall.

Лимиты не менялись: inner observer1920s на переход, внешний native task3600s;
startup deadline updater не продлевался. Цепочка уложилась в эти бюджеты.

## Ревью и независимая проверка

- Linux6 launcher tests, Windows MSVC check/Clippy прошли.
- Native9 launcher tests +3 store tests прошли, source3c; native build task
  `365c4c14-d145-4aa5-a069-c07a0d9768b5`.
- Старый launcher отказался принимать новую операцию до эффекта по capability.
- Native parser и два отказа chain driver до эффектов прошли: один target,
  одинаковая source identity соседних target; task45d61f55-c5ee-488c-a2ce-4b1355ee2a9e.
- Post-run task8b21d51d-55c3-49b6-b118-e2ec38c71248 проверила отсутствие процессов
  test runtime, свободные worker/owner locks, оба committed journal record,
  конечный installed set `e0e3cf70-4481-4e93-a9db-287d7c15d97e`/source3c и config hash.
- Рабочая установка не менялась: worker9052/birth134400294219000378 внутри Job,
  keeper2624/birth134400287150920178 вне Job; sourcece/generation75b5f12e,
  исходные config и worker image hashes сохранены, actual connection .204:1143.

При ревью исправлены повторное использование fixture key между переходами и
возможность принять изменённую identity повторно наблюдаемого звена. Устаревшие
звенья/потерянные original handles отвергаются. Предел64 звена ограничивает число
открытых handles и не фиксирует сценарий на двух обновлениях или двух controller.
Важных неисправленных ошибок в изменённом пути не обнаружено. Production recovery
после потери original owner и общий production operator остаются отдельными этапами.

## Артефакты и состояние

Shared: `K:\VMs\shared\WinBridge\launcher-successive-204-20261124`:
`run5/report.json`, `run5/chain/chain-result.json`, cycle-01/02 отчёты,
`post-run-proof.json`, `native/report.json`, `chain-driver/validation.json`.
Windows local reports: `.winbridge/updater/staging/successive-run5-204`.
Полные requests/acceptance/terminal на Debian сохранены в
`.winbridge/review-204-2026-11-23/successive-chain-run5-204-1`.

Старый остановленный test runtime сохранён целиком в
`.winbridge/updater/archives/runtime-test-204-before-successive-3c3144cc`.
Directory.Move сначала получил Access denied до переноса; отдельная проверенная
операция перенесла содержимое, сохранив сам каталог. Исходные journals не очищались.

Тестовые GUI/worker/keeper завершены автоматически. Launcher16676 оставить для
следующих тестов; рабочие9052/2624 оставить работать. Дополнительных ручных действий
для этой проверки не требуется.
