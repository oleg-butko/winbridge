# Activation: normal IPC frame bound

25 ноября2026, .204, `fix/activation-normal-ipc-204`.

Production update e964 остановился на starting-local-service: ответ189083 bytes
был отклонён supervisor client с64KiB limit. После handoff новый writer уже
открыл текущий worker journal, поэтому восстановление старой worker DB могло
потерять данные. До контроллера/Active новый worker не дошёл.

Normal worker endpoint допускает1MiB; activation probes ошибочно использовали
supervisor client. Добавлен normal `call_pinned[_with_timeout]`: прежние
same-user/server PID проверки соединения, normal framing, прежние deadlines,
без повторной отправки запроса. Private supervisor admission остаётся64KiB.
Переведены только обращения к normal endpoint; DTO/schema не меняются.

Regression tests воспроизводят отказ старого клиента на saved output192KiB raw,
читают полный output новым клиентом, отклоняют чужой PID до отправки запроса и
ответ более1MiB без повторного соединения. Это local IPC, не network listener.

Локально:15 transport tests,740 Rust executions updater-dev (старый17-command
profile; новая группа из3 тестов проверена отдельно),38 profile runner tests,
Windows MSVC all-targets Clippy прошли. В новый profile включена группа
worker-normal-ipc:18 commands. Native Windows regression ещё не выполнен;
полный Main33 и новая production installation этим не подтверждаются.

Пользователь разрешил временный direct recovery runner и отдельный offline
rollback. Проверены прежние5 binaries/source archive, пустой activation Job,
текущие374 tasks/4576 output rows, контрольный output786 bytes. На Windows-копии
базы прошли4 проверки lease/data preservation. Первая попытка остановилась на
SQLite file sharing: Python context manager commit не закрывает connection.
Продолжение использует explicit closing, проверенный на disposable Windows DB.
Текущие worker data/authority8 сохранены, только lease e964 released с явной
причиной offline rollback. Возвращён только старый updater control snapshot;
неудачный e964, текущие файлы/source/journals, guard/management сохранены в
`K:\_proj-26\winbridge\.winbridge\updater\archives\rollback-e964-204-20261125T184049370732Z`.
Операция e964 не объявлена committed. CE worker автоматически запущен вне Job,
actual1143 connected и старый output SHA совпал. Тестовый direct policy после
нативных проверок вернуть к исходному false через сохранённый config backup.
