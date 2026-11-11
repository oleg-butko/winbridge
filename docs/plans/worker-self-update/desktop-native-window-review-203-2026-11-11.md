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
