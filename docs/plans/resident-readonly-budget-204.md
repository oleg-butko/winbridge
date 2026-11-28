# Кандидат исправления readonly resident budget

Статус: эксперимент, не main и не поставка. Windows timings ещё ожидаются.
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
