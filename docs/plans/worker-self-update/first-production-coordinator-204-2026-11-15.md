# Первый рабочий production updater: оставшаяся связка

2026-11-15/.204. План следующего вертикального сценария, НЕ статус готовности.
Headless Main33 task8d207c36 пока выполняется; его два цикла используют isolated
v13 и не заменяют положительную проверку production v19 на Standard executable.

## Что нужно пользователю в первой поставке

Один принятый запрос обновляет полный согласованный runtime, сохраняет config,
журналы и drafts, дожидается настоящего подключения нового worker и возвращает
понятный результат. После остановки старого worker процесс продолжает исходный
supervisor. Desktop после успешного обновления разрешается открыть вручную.
Сценарий должен одинаково явно поддерживать закрытый Desktop и Save/Exit живого.

## Обязательная работа сейчас

1. Передать исходному supervisor одну свежую операцию координации из оригинального
   worker. Отдельный versioned control, не изменение смысла прежних действий:
   старое `ShutdownCandidateForBackup` не становится неявной установкой.
   Проверить kernel peer исходного parent, nonce, update/launch/revision и idle
   состояние до записи/эффектов. Повтор наблюдает ту же попытку, смена параметров
   не перезапускает её. Принятый update и каждый дочерний intent остаются durable.
2. Координатор использует существующие drivers: baseline/preimages → source/build
   → artifacts/health/support → original GUI/headless custody → compatible drain.
   Настоящий Standard executor и candidate должны пройти обычную policy; Validation,
   stale support и неизвестные contracts по-прежнему дают Blocked до BeginDrain.
3. Исходный supervisor продолжает shutdown/whole-domain exit → final state backup
   → runtime preparation/replacement → activation/files/state/writer/service
   → actual controller session → lifetime/finalization → keeper. Нужны именно
   существующие original guards и owner. Внешний test driver после parent exit
   не считается реализацией этого перехода. Не копировать весь validation harness
   и не восстанавливать разрешения из JSON/history.
4. Каждый эффект отправляется один раз; неизвестный ответ переключает на readonly
   наблюдение той же попытки. Ошибка останавливает дальнейшие эффекты и сохраняет
   исходные ресурсы/диагностику; новый run, свежий deadline или rollback не являются
   автоматическим выходом из неизвестного исхода. Внешний coordinator status
   и journal показывают этап, причину остановки и фактический результат.
5. Подключить normal entry только к явной installation policy и проверенному
   installed manifest. Агент не выбирает произвольные runtime/source/EXE paths.
   Рекламировать activation/controller/desktop contracts вместе с действительным
   normal driver, затем подтвердить positive v19 на genuine Standard A/B.
6. Проверить в runtime-test-204 одну обычную операцию целиком и следующий update
   нового worker. Показать timings, сохранность истории/config/drafts, actual
   connection и отсутствие повторных процессов. После этого подготовить единый
   ручной bootstrap package и понятную recovery-инструкцию для установленного
   runtime. Его замена — отдельный явно сообщаемый шаг, не побочный эффект теста.

## Что отложено

Автоматическое открытие Desktop, расширение матрицы SDK, все перестановки fault
injection, широкое переустройство mailbox и косметика UI не блокируют первую
same-schema поставку. Существующие ownership/path/journal guards, отказ старых
бинарников и доказательство действительного нового подключения обязательны.
Не вводить сокращённую install-policy, скрывающую отсутствующий production driver.
