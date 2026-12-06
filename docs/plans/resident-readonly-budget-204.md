# Кандидат исправления readonly resident budget

Историческая запись ноября. 5 декабря пользователь разрешил увеличивать
таймауты ради рабочего цикла. Последующая правка увеличивает capture финализации
до120s; упоминания10s ниже относятся к прежнему решению. Текущая приёмка — handoff.

Статус: кандидат, не main и не поставка. Windows причина подтверждена frozen отчётом.
Production root a1088011 отказал с Resident readonly observation timed out;
новый worker подключён, но финализация не подтверждена.

Текущий CompleteReadonly использует общий IPC_TIMEOUT10s на две полные graph
проверки и IPC между ними. Кандидат даёт этой общей операции20s. Сам call_pinned
по-прежнему получает min(remaining, IPC_TIMEOUT10s). Checkpoints и original physical
custody не удаляются. Бюджет монотонный и не продлевается в ходе вызова.

FinalizationTransaction сохраняет10s; MAX_OBSERVATION_AGE_MS10_000 неизменен.
Перед finalization всё равно обязателен отдельный свежий observe_resident_for_finalization.
Старая CompleteReadonly observation не становится разрешением записи/commit/release.
Startup deadline и grant не меняются. Не повторять неудавшийся production Start.

До принятия: прочитать timings из prepared read-only launcher diagnostic b60f0d21,
проверить реальную стоимость pre/post checkpoints; Linux targeted tests/Clippy,
Windows build и actual TEST ordinary cycle. Fmt check прошёл, остальное не заявлено.

Фактическая диагностика b60f0d21: pre-checkpoint4065ms, IPC4696ms,
post-checkpoint3796ms, всего12558ms при10000ms. IPC завершился успешно;
тайм-аут наступил после последнего полного graph check. Отчёт Shared
production-resident-diagnostic-204-20261128T152843Z/result проверен по SHA дважды.

Linux: resident_probe1 passed, finalization freshness/scope6 passed; all-targets
Clippy с validation/bundled-sqlite и fmt passed. Native Windows20s ещё не проверен.
Попытка a108 не повторяется. Текущий recovery42b0d6a возвращает проверенный b524,
сохраняя CURRENT worker DB/output и архивируя failed updater control.

Обычный update использует старый supervisor, поэтому исправления в target ZIP
недостаточно: потребуется whole-set bridge с исправленным updater, затем обычный
переход в отдельный main snapshot с тем же исправлением. Сначала actual TEST,
потом рабочая доставка. Общий20s не изменяет per-IPC10s/finalization freshness10s.

Дополнительно28 ноября: Clippy all-targets для x86_64-pc-windows-msvc прошёл
(51.80s, update-validation, без bundled-sqlite). Это проверка Windows Rust-веток
на Debian, не native запуск. Попытка с bundled-sqlite остановилась на отсутствии
lib.exe; глобальное окружение не менялось. Нативная сборка с SQLite выполняется
штатным Windows toolchain после recovery. Новых runtime проверок не добавлено.
