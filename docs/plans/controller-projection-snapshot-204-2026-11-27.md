# Один provider Info на публикацию readiness, .204

Эксперимент perf/controller-projection-snapshot-204, 27 ноября 2026.
Рабочий worker de57 после reboot не меняется. Внешний launcher измерил
29.73/36.31% ядра при activeTaskCount0; после отключения только controller .204
тот же worker показал0.52/0.10%. Controller48c уже возвращён, actual connected.
Desktop/компиляторов в этих замерах не было.

Старый controller48c и main выполняют один Info в projection::publish и ещё один
на каждый observe_contract. Сейчас десять projected views. Один сетевой Info
занимает102–118ms; это объясняет существенную постоянную работу, но итоговую
выгоду исправления ещё требуется измерить.

Решение: только в одном цикле публикации использовать его свежий Info для всех
views/receipts. Никакого cache между циклами и увеличения TTL. Direct readiness
API по-прежнему запрашивает новый Info. Original session сверяется до вычисления,
существующие ready/session/peer checks остаются после получения и чтения evidence,
а publisher проверяет свою сессию перед публикацией. Файл receipt сам по себе
не даёт ни enabled, ни разрешения исполнения.

Linux18 controller tests passed, включая новый no-extra-RPC/direct-freshness/
replacement-session/foreign-generation/offline test и реальные2/3/4-controller
TCP сценарии. Следующее: Clippy, clean Linux binary, временная подстановка только
controller, внешний idle замер; при отсутствии эффекта вернуть прежний controller.
Бинарник старого controller хранится отдельно и не перезаписывается сборкой.
