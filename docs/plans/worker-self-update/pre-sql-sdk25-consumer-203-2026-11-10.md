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
