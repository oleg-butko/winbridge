# Desktop после перезапуска worker: проверка на .204

26 ноября 2026. Исправление Desktop: fc962759, интеграция в main f3c460db.
Проверочный82741191 отличается только комментарием в fixture bin; его не надо
сливать в main. Это полные пакеты с Desktop и UI, не updater-dev.

Подтверждено:

- Первая доставкаfc сохранила719 задач/6522 строки вывода и обе текущие DB.
- Desktop20356 запущен через launcher с --background, подготовил control endpoint.
  Worker перезапущен отдельно; тот же GUI остался жив, скрыт в tray, sound off.
- Обычный Standardfc→827 выполнил автоматический Save/Exit этого же GUI.
  Сохранение файла заняло50ms, весь этап до подтверждения выхода79,976s/120s.
- Roota4a060d4-9d99-41ce-a39d-b9ecf186dd8a committed17; новый worker connected,
  resident lifetime и keeper подтверждены, maintenance освобождён.
- Все720 исходных TaskRecords/6524 output rows идентичны. Новая задачаaff15bba
  выполнена новым worker;155 bytes/SHA0aa9702a0f3892fe347807ae1b8cb28451e2a6abc3823a8e0489c387e573a580.

Сохранение непустых GUI-форм этим сценарием не доказано: у текущего пользователя
все три списка форм пустые. Native Save/Exit receipt и сохранность preferences
проверены; имеющиеся изолированные GUI-сценарии остаются отдельным гейтом.

## Время обычного перехода

От accepted до maintenance release: **1040,839s (17m20,839s)**.
Из них activation admission→release295,606s при исходном окне480s.
Вложенные checkpoint durations не надо складывать друг с другом.

| Этап | Секунды |
| --- | ---: |
| Проверка исходного runtime / архив EXE / подготовка источника | 7,121 / 17,759 / 33,278 |
| Сборка кандидата целиком | 146,724 |
| Внутри сборки: Rust / Desktop | 27,474 / 79,216 |
| Проверка EXE / изолированный health / production support | 15,985 / 49,435 / 47,776 |
| GUI admission→подтверждённый exit | 79,976 |
| Drain / остановка прежнего worker | 93,640 / 35,162 |
| Итоговая копия worker DB | 20,791 |
| Подготовка / перемещение runtime-файлов | 29,951 / 138,455 |
| Подготовка activation / binding / старт worker | 10,710 / 25,699 / 20,030 |
| State handoff / journal writer / local service | 17,248 / 22,688 / 57,525 |
| Controller / resident lifetime / подтверждение связи / finalization | 44,357 / 63,202 / 22,649 / 22,461 |

Сами формы записались быстро. Десятки секунд в GUI занимают проверки полномочий
до/после сохранения; отдельный service-ready exchange занял43,658s. Причина этих
задержек пока не установлена. Хэш-счётчики процесса могут включать параллельную
работу; они не доказывают, что всё время ушло на диск или SHA.

## Отказ следующего keeper-перехода

Key standard-23c90f01-e2cc-4e83-bf10-b5dba5db6a71 остановился через2343ms:
Bootstrap Store busy. В management directory есть только request/origin/result;
ни helper build, ни updater root, ни bootstrap successor ещё не созданы.
Проверено SQL readonly и штатной отменой исходной management attempt.
Worker7508, keeper22432 и Desktop18244 сохранены; нового active root нет.

Исправление: existing outside-SQL staging wait2→15s и точные префиксы checkpoint.
Тест удерживает настоящий Store mutex2200ms, дольше прежнего окна;11 Linux
Active-bootstrap tests passed. MSVC Clippy passed. SQL callbacks не ждут mutex,
keeper capture/activation deadlines не обновляются. Native Windows12 passed/
0 ignored: tests9,58s, build53,46s; рабочая установка этим тестом не изменялась.
Новый keeper переход наde57aa4e начат через TEST runner, пока не подтверждён.

Для следующего перехода использовать уже поддержанный независимый TEST runner:
controller-test-204-v2.json/project fixture, target runtime прежний production.
Runner context и target identity проверяются отдельно. Это исключает запись
stdout самого запускающего задания в Store обновляемого worker и позволяет
наблюдать целевой процесс даже при закрытии его dispatch.

Откладывается до рабочего sealed-keeper цикла: сокращение повторных проверок,
общий recovery framework, профилирование каждого filesystem scan. Не ослаблять
ownership/SQL guards ради ускорения.

Артефакты: shared `WinBridge/desktop-restart-binding-204-20261126/`:
`gui-fixed-forward-proof.json`, `gui-fixed-forward-timing.json`,
`restart-with-gui-completed.json`, `keeper-store-preflight-aborted.json`.
Текущее продолжение и exact operator states — в [handoff](../handoff.md).
