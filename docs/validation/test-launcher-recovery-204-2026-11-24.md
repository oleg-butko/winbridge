# Сквозное восстановление тестового runtime, .204, 24 ноября 2026

Protocol2 recovery прошёл на Windows после реального сбоя startup подключения.
Launcher17848/ce59138b был один раз запущен пользователем вне Job. После этого
fault, остановка владельца, архивирование, инициализация и следующий старт
выполнены из Debian без ручных команд на Windows. Это отказ от тестовой попытки
с сохранением её данных; транзакция updater не возобновлялась.

Исходный run2: worker11268/4da773c9, updatef86971ed-6672-445d-9b6d-d57c288c5165,
key `standard-5dd17955-45fe-453c-ab12-5f5b6f55be49`, target2b54178d.
Тестовый controller30608/.204:1144 остановлен через pinned pidfd после
подтверждённого replacing marker. Рабочий controller1143 не менялся.

- Fault taskd84af246 завершилась succeeded: установлен ожидаемый indeterminate
  `Private activation read expired; no replay`, connecting-controller.
- Readonly inspectionac776421: root awaiting_controller, supervisor16952/Active,
  successor8132/missing, named Job empty, quiescent=true. Состояние не означает
  успешного обновления и не разрешает повторную отправку update.
- Test controller восстановлен как34071. Recovery task7b6e98bd завершилась
  succeeded/exit0 за24241ms. Тот же живой launcher подтвердил recovered/run2,
  завершение точного владельца/Job и освобождение журналов. Целый runtime
  перемещён в `.winbridge/updater/archives/runtime-test-204-unconfirmed-f86971ed-6672-445d-9b6d-d57c288c5165`.
- Оба SQLite журнала и config сохранены; outcome остаётся unconfirmed.
  Fresh baseline4da получен из отдельного проверенного Standard candidate
  вне runtime, с независимо проверенным source; новое владение не восстанавливается
  из записанного PID. Никаких SQL исправлений или повторов update.
- Launcher запустил run3/worker18592. Health taskd6d8609e подтвердила подключение,
  verify-runtime, fixture taskd8512a09/succeeded и штатную остановку run3.
  Наблюдение уже подключённого worker80ms, fixture333ms, stop264ms.
- Final proofffdd409d: архив на месте, тестовых процессов нет. Оставлены
  production worker2460 и launcher17848. Рабочий runtime не заменялся.

Времена координатора сбойного прогона, по его собственным elapsedMs:

| Этап | Секунды |
| --- | ---: |
| Подготовка source | 28,9 |
| Сборка кандидата | 45,3 |
| Проверка artifacts / candidate health / production support | 5,0 / 17,2 / 14,5 |
| Drain / остановка исходного worker / backup состояния | 32,0 / 10,3 / 6,3 |
| Подготовка / замена runtime-файлов | 23,7 / 133,6 |
| Подготовка activation / привязка файлов | 7,2 / 20,9 |
| Старт worker / handoff / journal writer / local service | 12,8 / 9,5 / 9,2 / 21,1 |
| Ожидание намеренно отключённого контроллера | 166,7 |

Вся fault task заняла595520ms. Замена сопровождалась CPU нагрузкой
(~1703ms CPU за1s наблюдения), поэтому её задержку нельзя целиком объяснить
сетевым ожиданием. Точная причина вычислений ещё не установлена; оптимизация
и расширение внутреннего профиля отложены до подготовки текущей версии.

Материалы: `K:\VMs\shared\WinBridge\launcher-v2-204-20261124`:
`run2-fault/supervisor-final.stderr.log`, `run2-recover`, `run3-health`,
`final-proof.json`; Debian `.winbridge/review-204-2026-11-23/` с одноимёнными logs.
Linux updater-dev прошёл:739 passed,8 ignored в выбранных наборах.
Отдельно native launcher8/store3 прошли. Full Main33 в этой проверке не запускался.
Обычный полный installed GUI update и dirty-settings refusal подтверждены
отдельными отчётами; этот fault не выдаётся за успешный Standard commit.
