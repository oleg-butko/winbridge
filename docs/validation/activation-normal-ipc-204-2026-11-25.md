# Activation: normal IPC frame bound

25 ноября2026, .204, `fix/activation-normal-ipc-204`.

Production update e964 остановился на starting-local-service: ответ189083 bytes
был отклонён supervisor client с64KiB limit. После handoff новый writer уже
открыл текущий worker journal, поэтому восстановление старой worker DB могло
потерять данные. До контроллера/Active новый worker не дошёл.

Normal worker endpoint допускает1MiB; activation probes ошибочно использовали
supervisor client. Добавлен normal `call_pinned[_with_timeout]`: прежние
same-user/server PID проверки соединения, normal framing, прежние deadlines,
без повторной отправки запроса. Private supervisor request/reply limits остаются32/64KiB.
Переведены только обращения к normal endpoint; DTO/schema не меняются.

Regression tests воспроизводят отказ старого клиента на saved output192KiB raw,
читают полный output новым клиентом, отклоняют чужой PID до отправки запроса и
ответ более1MiB без повторного соединения. Это local IPC, не network listener.

Локально:15 transport tests,740 Rust executions updater-dev (старый17-command
profile; новая группа из3 тестов проверена отдельно),38 profile runner tests,
Windows MSVC all-targets Clippy прошли. В новый profile включена группа
worker-normal-ipc:18 commands. Actual Windows regression3 tests passed
(source d1024cc4, task19b17650, build77,137s/tests0,14s),
`WinBridge/recovery-e964-204/normal-ipc-native-report.json`. Первая попытка
компиляции остановилась на rustup network check, успешная использовала
установленный direct rustc1.97.1 без глобальных изменений. После ревью также
исправлен V8 delivery client; Windows MSVC Clippy этого follow-up прошёл.
Полный Main33, native V8 delivery и новая production installation не подтверждены.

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
actual1143 connected и старый output SHA совпал. Test launcher6084 подтвердил stop run10; оба locks были свободны. Generated
fixture config возвращён байт в байт к SHA79737a8a.../allowDirectCommands=false;
успешная задача21741aba через production доказывает новое исполнение после rollback.

Позднее actual C21→d1024 с tiny latest task82bytes остановился не по размеру,
а по старому supervisor timeout3s (starting-local-service70,661s, original
coordinator indeterminate). Таким образом compact history не гарантирует
legacy migration. Normal pinned client использует штатный worker budget10s,
при прежнем startup grant. Добавлен четвёртый regression test: малая normal
reply после4s отвергается старым client и принимается новым; Linux passed.
Native Windows этого нового теста и fixed-baseline full update ещё впереди.
