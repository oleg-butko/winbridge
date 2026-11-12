# Ревью U3 и продолжение .205

2026-11-12. Main получен через fast-forward до a304b7b; текущий handoff
обновлён в main0f39fdd. Экспериментальные U3 commits72ad147…ccf1141 рассматриваются
в review/updater-desktop-205-20261112, `/home/user1/winbridge-u3-review-205`.
Ветка включает текущий main, в том числе исправление SQLite FK fixtures и
проверки retained worker в явном full mode. Код U3 пока не слит в main.

## Результат ревью

1. **P2: сохранённый успех переживает пустой восстановленный журнал.**
   `publish_desktop_status` возвращал None, оставляя старый desktop-status.json.
   Desktop продолжал читать и показывать прежний WorkerConfirmed. Регрессия
   воспроизведена тестом: до исправления ожидаемый None оставался Some старого
   результата. Теперь отсутствие записей очищает только generated проекцию под
   publisher lock. Удерживаются directory pins; отказ при hardlink/директории
   сохраняет посторонний объект, busy lock не допускает очистку. Ошибка удаления
   возвращается вызывающему коду. Счётчики, journal и update authority неизменны.
2. **P2: подтверждённая отмена показывалась как ошибка.**
   FailedBeforeCutover включает нормальный Completed abort. Панель и tray больше
   не называют каждую такую запись ошибкой: «остановлено до переключения runtime»/
   «не выполнено». ManualIntervention отдельно требует восстановления.
   Формат данных и значения enum не меняются; native DOM validation обновлена.
3. Проверка future/foreign schema выполняется внутри installation_info.
   Исходная гипотеза о её отсутствии не подтвердилась; новый regression test
   проверяет отказ без создания publication lock/file. Код guard не ослаблен.
4. Full Windows profile раньше не исполнял integration journal tests. Добавлен
   явный updater-publication-journal (`--test journal`) только в full. Проверка
   профиля запрещает подмену на ignored/no-run; updater-dev остаётся прежним.
5. All-target Clippy выявил err().expect() в тесте исходного retirement. Он
   заменён эквивалентным expect_err без изменения поведения/ownership checks.

Проверены порядок original connection snapshot → publication → SQLite close →
release authority, сохранение того же retirement при file/lock error, отсутствие
дополнительного owner claim/worker command и статeless file-only чтение desktop.
Проекция остаётся историческим представлением, не доказательством текущего
соединения worker или новым execution permit. Public install выключен.

## Проверки

Full local: **1332 passed / 18 ignored / 140 groups**, actual compiled schema26,
Rust/TypeScript contracts, typecheck и UI build. Все три новых journal regressions
исполнены. Отчёт `.winbridge/updater-dev/local-20261112-052109-d21e162c/report.json`.
Debian available bytes11,893,026,816→10,663,645,184; after Clippy10,669,645,824.
Workspace/all-target Linux bundled/validation и MSVC external-SQLite/validation
Clippy-D warnings, fmt прошли. 50 Python reader/profile/cache checks прошли;
scaffold пройден. Node dependencies использовались из идентичного package-lock
основного worktree; временная ссылка удалена после UI build.

Эти проверки не заменяют native Windows выполнение, actual publication/closing,
UI lifecycle или полный U2–U4. Чистый candidate ещё должен пройти полный Windows
профиль с новыми journal regressions и отдельный Main33 worker19/updater26.

## Восстановленное внешнее состояние

Controller.205 PID3896 слушает192.168.44.205:1143 из сохранённого immutable image,
SHA2562e45d77175b12d04ed192bb6ba73cd876a476aa0c5903094fa62a5c1325543b4.
Config не изменялась. Worker PID3600/source48c834c/generation24c3972c-a544-488d-
96a0-f5c52e94f1d0 connected/idle0/errors=null.

Прежний Main33 task96b97604/run20261111-055951-6705aab3 **interrupted** при
остановке worker. Last output: второе replacement MovingFiles4/5; полноценного
final proof/report.ready нет. Нельзя считать automatic publication проверенной,
повторять тот же Start или восстанавливать live custody по оставшейся SQLite.
Readonly inspection29436c80 succeeded0: только обычный worker,46GB свободно,
старый slot lease доступен, но runtime-test-204 содержит partial runtime,
update/update-state/config/activation marker. Он не очищен/не перемещён и не
переиспользуется. Полная verified retirement/archive прежнего run не подтверждена.

Следующий Main33 — отдельный сценарий с новым source/state/instance/report и
отдельным постоянным network EXE slot. Перед ним проверить отсутствие нового
владельца и фактическую связь; разрешение EXE/порта не предполагается по старому
пути. Не менять firewall автоматически. Рабочий worker остаётся прежним.

Далее: actual original-owner publication, запуск нового desktop в фоне,
уведомление открытого desktop и подтверждённое сохранение/выход до замены EXE.
Genuine SDK25/pre-SQL experiments остаются отдельными; их foundation не переносится
в main26. Общая цель updater/U2–U4 не завершена.


## Зафиксированный кандидат и Windows context

Code7ffa1bfbdeaf8198ed981ad613ae62798f8cc9cd, clean archive с built UI:
`WinBridge/sources/updater-u3-review-205-2026-11-12/winbridge-20261112T103621Z-7ffa1bf-a0f06d34.zip`,
SHA256f33d3c59d5921e98f781effbe6e8850ca83f74ecfade2b1d7541fccdd19b2da9.
Full Windows task9e48b15c-88e3-4e9b-bc8d-bb25a93a84c8,
run20261112-103653-0b382405; original context
`.winbridge/updater-dev/20261112-103653-0b382405/accepted-run-info.json`.
Observer24246. Наблюдать SAME task; не пересоздавать после timeout observer.
Этот прогон не открывает UI/network listeners и не использует runtime-test-204.
Новый updater-publication-journal должен исполнить все20 integration cases,
включая stale projection, foreign/future schema и unsafe destination guards.
Полный успех проверяется по pinned bytes отчёта и точным selectors, не по build.

Frozen A11fb2cd/Bd01b6d6 и retained worker17 reference доступны в shared;
SHA worker17 подтверждён536d86378b5c5adfc98b135c404e322d1dc9cc7dd19fb20941ca9b3f6686a712.
C для следующего независимого Main33 — этот кандидат7ffa1bf. Новый сетевой слот
нужно отдельно проверить перед запуском; старый204 partial state сохраняется.
Native UI/cache reuse и Main33 не запускать параллельно с активным Windows Cargo.


## 7ffa1bf: полный Windows gate закрыт

Task9e48b15c-88e3-4e9b-bc8d-bb25a93a84c8/run20261112-103653-0b382405
terminal succeeded0:586 updater/35 ignored,20 journal/CLI,34 control/7 ignored,
8 own-worker abort,3 opening cleanup,4 startup,6 bootstrap CLI,3 fixture CLI.
Desktop/four executable identities проверены.27 report files сверены дважды,
точные selectors из pinned archive подтверждены; все три новых regressions ok.
Report SHA256e16c314ae22f823d25a4911225aae7324bbd8e028fb4c93d1c83c08f35987134;
Windows available45,717,528,576→42,668,920,832 bytes. Observer24246 closed0;
не повторять. Это component gate, не полный Main33/automatic-publication proof.

Path probea007cc1d подтвердил одинаковые current_exe parents для normal/verbatim
Windows paths. Desktop уже canonicalize-ит directory, исправление не нужно.
Пробаbd5bec47 не дала валидных observations из-за stdout/GUI ожидания; её пустой
ответ не используется как доказательство. В новом runtime-test-205 файлов нет;
старые runtime-test/runtime-test-204 не изменялись.

Native UI source7ffa1bf теперь taskf4bc4874-3614-44f1-9979-77ab42f9c13b,
run20261112-060016-fad41693; observer56431, log
`.winbridge/review-205-20261112/native-ui-fixed.log`. Наблюдать SAME task.
Первый host invocation отказал до Windows submit: .205 не имела локальной metadata
старого cache run. Она восстановлена только для cache provenance по immutable
submission успешного taskb0c8915b из readonly worker history; source archive SHA
сверен с командой и checksummed report. Не восстанавливается runtime custody,
исходное исполнение не повторено. Cache chain верифицирован до исходногоd01b6d6;
новые source/state/tests/report независимы. Пользователю объявлены test windows,
не трогать их до terminal cleanup. Обычный worker/controller оставить работать.

Для следующего независимого Main33 подготовлен (НЕ отправлен) точный argv:
`.winbridge/review-205-20261112/main33-next-command.json`. A11fb2cd/Bd01b6d6/
C7ffa1bf, explicit full worker19/updater26, immutable controller, cache-v1 и
отдельный fixed network slot runtime-test-205. Worker17 referenceSHA536d8637…
проверен. Не запускать до terminal UI/cleanup и fresh preflight. Actual connection
нового EXE/порта обязателен; firewall не менять автоматически. Old204 сохраняется.
