# Исправление native проверки скрытого desktop

Ветка `feat/updater-desktop-background-203`, 2026-11-11, .203.

Повтор companion gate, task `ec8916ed-44c5-4f71-ba79-ad371b9e7763`,
run `20261111-003818-9ebbc48e`, завершился exit1. Все пять Cargo групп,
17 journal/CLI checks, initial и restart UI phases прошли. Фоновая фаза
сообщила `native.background.tray/mainVisible=false`, но сценарий отверг
ненулевой `.NET Process.MainWindowHandle`. Offline фаза ещё не выполнялась.
Все owned процессы завершены, `cleanupErrors=[]`. Working worker неизменён.

Диагностика task `142bf4a7-65c6-4d1c-be08-04ad5e015e8d` показала:
`MainWindowHandle` принадлежит служебному single-instance окну `*-sic`.
Главное `Tauri Window` скрыто. Single-instance и `Tao Thread Event Target`
имеют WS_VISIBLE, внешнюю рамку14×14, но клиентскую область0×0. Поэтому
проверка внешнего размера также неверна. Эти служебные окна не являются
окнами интерфейса приложения.

Новый helper `scripts/lib/native-desktop-windows.ps1` перечисляет top-level
окна **только своего PID**, включая class, handle, Win32 visibility, внешний
и клиентский размеры. Два наблюдения сохраняются в отчёте даже при отказе.
Обязательно ровно одно скрытое Tauri окно. Видимые окна отклоняются; исключены
только два точных класса служебных окон с пустой клиентской областью.
Неизвестное видимое окно, видимое Tauri или непустая helper область — ошибка.
Процесс должен оставаться живым, tray/pending/ack и отсутствие popup/focus
проверяются независимо. Reader повторяет эти условия и связывает PID/build
с исходным ZIP, а не доверяет одному `mainHidden=true`.

Exact helper исполнен без пересборки на Windows в task
`ceb24bcd-b8bb-47d5-9c3a-525be5c38118`: три наблюдения через1/2/5 секунд,
реальный Tauri hidden, обе helper client0×0, два child PID retired, exit0.
Предварительные попытки с внешним размером сохранены как диагностика,
не названы успешными. Python proof4 tests с отрицательными подменами и
cache receipt12 tests прошли. Cargo код этой правкой не меняется.

После коммита нужен новый clean ZIP и повтор полного companion gate с новым
source/state/report и прежним проверенным compiler cache. Ссылаться на
завершённый run `20261111-003818-9ebbc48e`: recursive receipt разрешает
использовать исходный cache `20261111-002419-e394eb6f`. Проверки не наследуются,
все пять групп и UI выполняются заново. Нужен рабочий worker, desktop не нужен;
три явно тестовых окна и фаза tray без окна. Перед запуском проверить actual
idle/cleanup/free space; ничего не удалять на Windows.

После успешного UI gate следующий этап — отдельный Main33 schema26:
A с новым harness, B `d01b6d6`, C `10d1980`, реальная публикация исходным
journal owner после второго Active и сопоставление файла с root/finalization
и archive. Публичная установка/U2–U4/save-exit ещё не завершены.


## Полный native run завершён

Task `b0c8915b-de2e-490c-885e-8e1c24cb61d6`, run
`20261111-005205-9c4a4e64`, завершился succeeded0. Пять Cargo групп,
initial/restart, cold background и offline React DOM прошли. Удаление
старого результата при invalid schema и восстановление также подтверждены.
Все пять owned процессов retired, cleanupErrors пуст. Сценарий исполнялся
один раз; дальнейшие проверки читают сохранённые24 файла.

Первый reader завершился на разнице `startedAt/finishedAt` после повторного
PowerShell JSON decode/encode: `.1234500Z` превращается в `.12345Z`.
Исправлен только канонический вид завершающих нулей долей секунды у двух
полей process capture. Различие самого UTC instant, PID, exit, arguments
и source по-прежнему отклоняется. Невалидный timestamp и неизвестный exit
также ошибка. Пять Python tests с отрицательными подменами прошли.

Независимое чтение проверило raw size/SHA24 файлов и actual PID/build,
оба снимка Win32 windows, offline corruption/recovery, UI quit и cleanup.
Report SHA256 `718c538f5cfea7f5c25926b7927bbea0599a65a2fe5fe2a6c776698c9f7f2ef4`.
Offline process968, background10036, Update ID fixture
`7834be95-db80-4962-a7cf-b970a6ea619f`. Это **presentation fixture**,
не proof автоматической публикации или установки runtime.

Оставить установленный worker, desktop не нужен, тестовые окна можно закрыть.
После fresh idle/process/slot/disk inspection — Main33 schema26 из подготовленных
ABC ZIP. Полный native UI не повторять из-за исправления только reader.
