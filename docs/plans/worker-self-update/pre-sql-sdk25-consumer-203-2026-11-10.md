# SDK25: consumer отдельного pre-SQL closing

Дата: 2026-11-10, .203. Ветка `feat/original-session-pre-sql-203`, основание
`8e02810`. Это эксперимент для genuine keeper5 / SAME original session;
**не сливать SDK25 SQL foundation в main26**. Public install выключен.

## Изменение и ревью

По allowlist перенесены из main26 `7a1f2ee..f137467` protocol DTO, data validators,
retained client, native consumer, opaque own-worker grant, readonly worker
confirmation и observer original keeper после child exit. Producer на Windows
остаётся в main26; здесь его data FSM собирается только для unit tests.

Отдельный stateless query3 читает поддержку с pinned image/process. Actual
SDK25 normal updater честно возвращает `None/schema25`; положительная synthetic
unit fixture моделирует удалённый helper26 и не меняет SDK25 schema constant.
Старые query1/query2/fixture proof exports сохранены.

Сверены SHA256 всех 81 существующих файлов journal/store/старого native entry:
они не изменились относительно `8e02810`. Новые main26 native producer/admission
файлы отсутствуют. `UPDATE_SCHEMA_VERSION=25`, worker journal19. Перенос не
добавляет SQL26 writer, migration, cold custody adoption или archive hydration.
Новый integration/unit test запрещает перезапись уже выбранного FirstMode и
сохраняет точный legacy wire shape. Он также используется в Windows lib test,
где shared helper прежде не имел потребителя и не проходил `-D warnings`.

## Проверки

- updater `pre_sql` models:12 passed;
- worker `update::bridge_`:15 passed (8 abort +3 opening +4 pre-SQL);
- actual Linux bootstrap CLI:6 passed, включая неизвестные/лишние/misordered args;
- fixture input/lineage:12 passed;
- MSVC updater+worker lib/tests с `update-validation`, Clippy `-D warnings`:passed;
- fmt, diff check и контроль защищённых файлов:passed.

Логи в основном checkout: `.winbridge/review-2026-11-09/pre-sql-sdk25-consumer-*.log`.
Это source/cross-check, **не Windows pre-SQL execution proof**. Ранее пройденные
5→7 и admitted7→8 доказательства относятся к старому helper f81 и остаются историей.

## Продолжение

Добавить отдельный `ReentryMode::PreSqlAbort`, default `OpeningConflict` без
нового legacy wire поля; FirstMode остаётся независимым выбором V1. В новом
сценарии V2 worker authorization не выдавать. Перед abort дождаться actual
child/guardian pins и early receiver diagnostic; затем SAME abort→challenge→
own-worker confirmation→direct keeper ClosingV2→actual normal0. Diagnostic
barrier сам по себе не даёт cleanup permission.

Два точных parent/CLI/PS selectors и независимые readers должны ожидать:
V1 no-SQL → final DB25/owner5; V1 admitted → final DB26/owner7. Не объявлять
future-reader refusal для DB25. Проверить сохранность старых roots, worker rows,
четырёх actual Jobs и installed runtime. Для new native gates нужны новый
main26 helper (query3) и три новых clean SDK25 источника A/B/C с полным driver;
прежние замороженные inputs этого пути не поддерживают. Пока driver/parent/
selectors/readers не связаны, полный Windows gate не запускать.

## Resident driver и native test parent

Коммит consumer `f2c78dd`. В тестовой ветке SDK25 добавлен независимый
`ReentryMode`. При отсутствии поля остаётся прежний сценарий открытия SQLite.
Явный `pre_sql_abort` работает и после V1 без SQL, и после V1 с одним root
owner7. Режим выбирается точным тестом до проверки кандидата и выделения
runtime. Кандидат для нового режима обязан подтвердить query3 contract2.

Родитель удерживает actual child и проверяет его принадлежность guardian.
Резидент ждёт подтверждения обоих ранних IPC receivers. Это устраняет гонку,
при которой единственная команда abort могла уйти до привязки канала.
Резидент не принимает запрос авторизации V2. После abort он наблюдает тот же
challenge, получает подтверждение исходного worker и ждёт отчёт того же keeper
об actual normal exit. После Confirm ошибки доставки разрешено наблюдать
через keeper без повторной команды child. Native тест сверяет typed report,
worker nonce и digest. После завершения owned процессов он сверяет SQLite:

| V1 | Итоговые схема / владелец | Roots |
| --- | --- | --- |
| Без SQL | 25 / 5 | Старые записи совпадают |
| Admission до Source | 26 / 7 | Старые записи и один завершённый V1 abort |

Оба пути сверяют ID владельца с первым closing и V2 challenge, а также прежние
строки worker. SDK25 отказ чтения проверяется только при схеме 26.

Прошли MSVC Clippy worker lib/tests и Linux проверки input/dispatch/phase/signal.
Они проверяют строгий выбор режима, запрет подмены первой стадии и барьер,
который требует успешной привязки обоих receivers. Логи имеют префикс
`pre-sql-sdk25-driver-` в основном checkout.

Для прогона через controller ещё нужны PS/Python selectors и независимый reader.
Новые exact cargo tests называются
`actual_parent5_original_session_closes_v2_before_sql_from_owner5` и
`actual_parent5_original_session_closes_v2_before_sql_from_owner7`.
Новый helper готов, сведения о нём в основном `docs/handoff.md`. После связки
runner/reader подготовить A/B/C, выполнить оба native теста в `runtime-test-204`
на 1144 и проверить прежний сценарий открытия SQLite с тем же новым helper.

## Запуск и независимая проверка

Коммит driver `68827a8`. Обе проверки доступны через
`scripts/run-update-original-pre-sql-session-native.py --mode full`.
Передать `--admitted-predecessor` для V1 admission. Во входе кандидата нужно
явное `"reentryMode":"pre_sql_abort"`, а для admitted также
`"firstMode":"admitted_before_source"`. Старые runner/reader принимают только
открытие SQLite. Новый PS сценарий проверяет точный selector и выполняет
pinned query3 preflight до runtime reservation. Отчёт сохраняет ответ запроса.

Reader связывает хэши триггера и барьеров, фактического child и keeper,
подтверждения worker и завершения без SQL. Из журнала дочернего процесса
он требует тот же challenge и ACK исходного keeper до normal exit. Сверка
прежних задач, корней и четырёх Jobs выполняется существующим аудитом prefix.
Отдельные проверки подмены покрывают оба режима и фактические записи V1 admission.

На Debian пройдены MSVC Clippy для точного native test, синтаксис Python и 20
проверок выбора входа. Linux driver policy прошёл 25 тестов. Повторно проверены
193 файла прежнего 5→7 и 194 файла прежнего admitted 7→8, по два чтения.
Оба сохранённых результата прошли только свои прежние selectors и отклонены
новым pre-SQL reader. Новый Windows execution proof предстоит получить.

## Публикация маркеров после ревью

У parent и resident был промежуток между `create_new` и записью файла. Worker
мог увидеть пустой `.ready` и отклонить корректный триггер. Parent мог увидеть
неполный `result.ready.json`. В original-session fixture запись теперь сначала
синхронизируется во временном файле в том же каталоге, затем публикуется через
существующий `move_new` с запретом перезаписи. Код удерживает каталог на время
публикации. При конфликте прежний маркер сохраняется.

Проверка параллельного чтения и запрета перезаписи прошла на Linux. MSVC Clippy
прошёл для worker и тестов. Новый PowerShell сценарий включает эту проверку в
Windows prerequisites. Прогон `20261110-234845-05e91198` использует прежние
зафиксированные A и C. Сохранить его результат. Для прогона исправления нужны
свежие A и C с этим кодом и новый run ID после освобождения тестового слота.

## Наблюдение после ACK

После ACK runner мог завершиться при обрыве ответа на чтение состояния или
вывода. Windows-задача при этом продолжала исполняться. Runner теперь до трёх
раз читает тот же запрос с тем же ID задачи и курсором, если произошёл timeout,
обрыв сокета или неполный IPC ответ. Он сверяет, что исходный тестовый controller
ещё жив. Ошибки контракта, истечение срока наблюдения и завершение controller
останавливают повтор. Отправка задачи остаётся отдельной операцией.

Три Linux-теста проверяют неизменность запроса, отказ повторять ошибки контракта
и остановку при выходе controller. Использовать этот commit как новый A для
admitted-прогона, C закрепить на d4342c6 для фактической проверки публикации
маркеров. Текущий owner5 сохраняет свои архивы и runner.
