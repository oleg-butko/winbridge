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


## Продолжение query prototype: CLI и настоящая stateless execution

Добавлен readonly `winbridge-update desktop-support ABSOLUTE_IMAGE`:
marker сканируется до любого исполнения старого desktop. No marker => JSON null;
лишние/пропущенные arguments => отказ до config/state.2 actual updater CLI tests
passed. Inspector сохраняет отдельно actual original probeProcess и проверяет
support.process против него; ни один из этих PID не является открытым GUI.
Generated TypeScript обновлён из Rust DTO; typecheck/build UI passed. Регулярный
GUI flow не изменён, prepareExitContract по-прежнему null.

Desktop Linux/custom-protocol build passed. Debug binary277 MiB отказан прежним
image pin limit256 MiB ДО query execution. Не ослаблять limit; исходный failure/
intent/image сохранены. Для отдельной component пробы свежая owned copy очищена
только от debug symbols (`strip --strip-debug`), размер50,332,896 bytes, SHA
26da22b7aefaf63d02f316f9ad0ee5053602c1e08ea319f94f8c174d4dc678da.
Истинный stateless support + independent ArtifactQuery прошли без DISPLAY,
через original managed probes. Descriptor/process/image совпали; три invalid
config/state traps не изменены, entry set ровно4 (image +3 traps), lease/logs/
update-state не появились. Linux launchLeaseContract=null; Windows ещё нужен.
Это dirty developer binary, не clean candidate/Windows/UI/install proof.
Все inputs/output/audit в `.winbridge/desktop-support-205-20261112/`, owned
root `/tmp/winbridge-retained-desktop-support-query-stripped-205-lo2gi801` сохранён.

Updater lib Clippy-D warnings прошёл на Linux/bundled и MSVC без bundled SQLite.
MSVC bundled попытка отказала из-за отсутствующих MSVC C compiler/lib.exe в Debian;
system/toolchain не менялись. Bundled C проверяется на настоящей Windows.
20 Python tests passed: daily CLI coverage без desktop build, full-only positive
query, exact descriptor/image/process/contracts и типы/unknown fields, snapshots
с original images +invalid config traps. Созданный update-state, изменённый SHA,
лишние/пропавшие/duplicate rows, bool/float и подменённые traps отвергаются.

Full profile нового query source требует positive compiled desktop query и
проверки отсутствия writes. Report хранит actual inspection +before/after snapshots
семи файлов artifact-query directory. Native harness создаёт3 invalid config traps
create_new, сравнивает file sizes/hashes/entry set после query; extra state/lease/
logs дают отказ. Profile/reader старых frozen source не меняются задним числом.
Новый источник пока НЕ проходил full Windows: это следующий обязательный gate.

Windows parser/snapshot task6a7d5df4-7d30-4904-a60a-3c30f5585c71 succeeded0:
PS source SHA6b8339ae51af5223c7e3940cc77f9e103b4b080405c2e31d460b176f9480c669,
parserErrors0. Original helper AST выполнен только над7 inert fixture files;
unchanged snapshots совпали, добавленные update-state/lease дали9 entries и
были отклонены Debian verifier. Actual desktop/query не запускались. Retained
`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\retained-desktop-query-parser-c7d09386-760f-4b10-b61f-deb3d28150e9`,
Windows available26,907,402,240 bytes. No windows/network/install effects.

Base c3b0336 meanwhile прошёл full Windows3a5e31b7/35 files twice и native UI
2fab1a7b/run20261112-123756-e4c21968,24 files twice, cleanupErrors=[], ordinary
worker source48/gen24c… survives/idle0. Это подтверждает раннюю регистрацию и
обычный frontend save/quit, НЕ внешний authenticated updater request/receipt/
exact exit + image exclusions around replacement. Query source нужно проверять
собственным clean archive. Не выдавать None prepareExitContract за готовый U3.
