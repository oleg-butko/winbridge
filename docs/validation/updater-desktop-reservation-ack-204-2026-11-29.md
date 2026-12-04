# Native-сценарий потери ACK reservation: подготовлен, не выполнен

29 ноября 2026, .204. Ветка `test/desktop-reservation-ack-204` основана на
`fix/desktop-reservation-recovery-204` /26db774d. Производственная логика
восстановления находится в родительской ветке; здесь добавлен validation-сценарий.

В существующий IPC-only GUI gate добавлен `-LoseReservationAck`. Настоящий broker
принимает Reserve и возвращает Bound, после чего validation updater намеренно
отбрасывает ACK до сохранения reservation в исходном driver. Одноразовый marker
создаётся только объявленным GUI fixture в desktop-case и потребляется этим hook.
В обычном бинарнике hook отсутствует: он ограничен feature update-validation.
Private Fault::DesktopReservationLostAck разрешён только GUI fixture kind.

После сохранения GUI проверяется, что marker потреблён, а trace этого update ID
содержит ровно один Reserve и один Observe. Квитанция публикуется отдельно и в
итоговом GUI proof. Verifier сверяет исходный выбранный режим, обе квитанции,
revision сохранённого outbox, update ID, порядок обменов и непродлённое окно.
Существующие требования full component gate, custody, cleanup и scope сохранены.
Обычный IPC, публичные DTO, версия журнала и production config не изменены.

Проверки: Windows MSVC Clippy --lib --tests с feature update-validation и
-Dwarnings прошёл, включая финальный GUI-kind guard. cargo fmt --check прошёл.
10 data-only verifier tests прошли; три новых проверяют положительную квитанцию,
повтор Reserve/другой root/продление окна/ошибку обмена и несовпадение квитанций.
Это проверки verifier и компиляции, а не доказательство поведения GUI на Windows.

Native GUI gate НЕ запускался. Новый full component report для этой ветки НЕ
создан в сессии .204. Для запуска из Debian получите full с
`--keep-query-copies` и передайте тот же архив и accepted metadata в runner.

```bash
python3 scripts/validate-desktop-prepare-native.py --lose-reservation-ack \
  --source-archive "$archive" --component-metadata "$accepted_full" \
  --controller-config "$controller_config"
```

Runner передаёт `-LoseReservationAck` Windows harness, закрепляет
`lostReservationAck=true` в квитанции и дважды проверяет результаты. При
разрыве связи используйте `--observe` с исходной accepted metadata. После
этого проверить обычный Standard
save_and_exit в стабильном TEST слоте на normal binaries. Слияние в main и
обновление production этой тестовой веткой пока не выполнялись.
