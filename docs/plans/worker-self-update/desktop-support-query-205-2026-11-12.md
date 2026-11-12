# Desktop readonly lifecycle support — work in progress .205

2026-11-12. Отдельная ветка `feat/updater-desktop-support-205`, исходник от
0738659 `feat/updater-desktop-gate-205`. Не переносить в main как готовый control.

Добавлены отдельные DesktopLifecycleSupport1/marker и stateless
`--desktop-support` до config/state/lifetime registration/UI. ArtifactQuery1 и
старые запросы не меняются. Windows launch lease объявляется Some(1), внешний
prepare_exit_contract пока None. Query не выдаёт разрешение на выход/запуск;
process stamp принадлежит только original stateless probe, не открытому desktop.
Updater inspector проверяет marker до нового флага, exact descriptor/image и
actual owned probe process, bounded stdout/stderr и cleanup; не открывает journal.

3 новых updater lib tests passed на Debian: absent marker => no execution,
wrong/rebound image отказ, descriptor/process/version binding и strict DTO
unknown/duplicate/bool/float/string rejection. Это НЕ actual Desktop CLI execution.
Нужны desktop compile, stateless CLI/marker positive test на copied EXE без
config/state, MSVC Clippy/native Windows и интеграция с authenticated control.

Работа отложена в этой ветке ради отдельного исправления Windows image test:
frozen89 full02889d73/run20261112-170211-74739bff failed до guard acquisition,
после baseline original process/Job retirement: code32. Нельзя автоматически
перезапускать baseline process. Проверить retained0CrKCJ и bounded wait того же
image (без выдачи authority, без процессного replay). Затем новый clean source
на основной prototype ветке, полный Windows gate и native UI. Query WIP не
включать молча в этот повтор. Все original reports/context сохранить.
