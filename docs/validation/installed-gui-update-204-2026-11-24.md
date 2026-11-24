# Installed GUI update .204 — 24 ноября 2026

Полный обычный цикл **50440aba → 9475fc0b прошёл** на runtime-test-204.
Рабочий runtime1143/source52323c42 не менялся. Тестовые процессы завершены;
launcher11916/source13427e43 оставлен для следующих запусков из Debian.

## Подтверждения

- Update `4cb8afb4-2667-4853-98b0-1297959dae52`, key
  `standard-9dd5f272-1a0a-44f8-8860-9406ada49c20`.
- Runner task `c79e4c4d-31af-4d76-8d9e-ea02c124b52f`: succeeded, exit0.
- Исходный worker17052 создан launcher вне Job; повтор start сохранил PID.
- Обычный updater: committed, новый worker действительно подключился на1144,
  original supervisor3016 перешёл в Keeper. История задач сохранилась,
  fixture после обновления успешно выполнена.
- Реальная DOM-форма с незаконченным Unicode/JSON-черновиком и preferences
  восстановлена; сравнение **всего** сохранённого Desktop state прошло.
- Оба Desktop (8488 и12872) запускались свёрнутыми, звук выключен; оба exit0.
  Восстановленный Desktop скрылся в tray и штатно завершился.
- Launcher остановил successor run2 и подтвердил выход всего activation Job.
  Квитанция `phase=stopped`, исходный PID17052 сохранён в истории run.

Shared: `WinBridge/desktop-native-hide-204-20261124/run2/`:
`cycle-result.json`, `ordinary-update/result.json`, исходный/восстановленный
forms reports и `files.json`/`report.ready.json`.
Локально: `.winbridge/review-204-2026-11-23/native-hide-run2-cycle/` и
`native-hide-run2-cycle.log`; подробные измерения
`installed-update-stage-timings.json`/`collect-installed-update-timings.log`.

## Исправленная ошибка

Первый цикл3de3dc5b→50440aba уже подтвердил committed/Keeper, историю и новую
задачу, но restore Desktop1636 завершился с exit1 на ожидании скрытия в tray.
Его общий GUI-result остаётся failed; успешным задним числом он не объявляется.

Окно создаётся hidden и показывается свёрнутым через Win32 SW_SHOWMINNOACTIVE.
Tao сохранял внутренний VISIBLE=false, поэтому его обычный hide мог стать no-op.
Такой же случай ранее уже был исправлен для attention-popup.
`launch::hide` теперь вызывает обычный hide для синхронизации Tao, затем
SW_HIDE и проверяет фактический IsWindowVisible. Проверка наличия tray и
сохранения форм до скрытия остаётся прежней. Новый реальный цикл подтвердил
исправление; тайм-аут скрытия для прохождения теста не увеличивался.

## Время второго прогона

Вся runner task: **13 мин51 с**. Из них обычное обновление до Keeper:
**13 мин12 с**. Подготовка формы3,5с, restore/tray/quit3,0с, stop6,0с;
остальное — preflight и сбор отчёта.

| Измерение внутри updater | Время |
| --- | ---: |
| Подготовка исходников | 33,4с |
| Стадия сборки кандидата целиком | 172,9с |
| Вложенная Rust build command | 52,1с |
| Вложенная Desktop build command | 79,7с |
| Проверка артефактов, health и production support | 65,4с |
| Drain | 59,2с |
| Остановка старого worker | 19,3с |
| Финальный state backup | 9,1с |
| Подготовка runtime files | 25,2с |
| Замена runtime files | 130,9с |
| Подготовка activation и закрепление файлов | 27,5с |
| Запуск worker | 15,1с |
| Передача state и journal writer | 25,7с |
| Локальная служба | 33,3с |
| Подключение controller | 24,2с |
| Resident lifetime | 36,9с |
| Подтверждение resident connection | 12,3с |
| Finalize update | 14,1с |

Вложенные build commands не прибавлять к общей стадии сборки. Это stage timers,
а не исчерпывающий CPU/IO profile: между ними есть Save/Exit, journal transitions
и наблюдение. По этим данным задержки существенны и после сборки; только
замена файлов занимает более2мин. Нельзя заключать, что всё время тратит compiler,
и нет оснований считать второй прогон общим ускорением относительно первого.
По результату свободно Windows8,67GiB; перед сборками порог6GiB проверялся.

## Границы и следующий шаг

Linux Desktop check/Clippy и UI build прошли; Windows подтвердил реальное
исполнение исправленного Desktop и ordinary updater. Это не повтор всего
workspace/Main33 набора и не обновление рабочего runtime.

Новый launcher также прошёл6 native launcher tests +3 store tests и обычный
successor stop в двух реальных обновлениях. Команда recover для незавершённого
теста пока подтверждена unit/capability checks, без сквозного аварийного сценария.
Полный settings-rejection/abort и отдельная сквозная recovery-приёмка остаются
следующими проверками. Обобщение восстановления потерянного launcher, новые
архитектурные режимы и оптимизация файловых проверок отложены; ownership,
original-deadline и journal guards не ослаблялись.
