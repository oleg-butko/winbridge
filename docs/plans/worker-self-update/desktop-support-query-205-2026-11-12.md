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


## Новый frozen query source принят в full Windows

Source551b6481828cff3c515e41559dbcc567c5746261, clean archive
`WinBridge/sources/desktop-support-query-205-2026-11-12/winbridge-20261112T175105Z-551b648-492fc1d3.zip`,
SHA5508f3d49a5ed96e47098e16a9c60052a73065178012a0ed2a6d1f719c1ad8b6,
manifest3e12bfb66ad701b8959a77433035997e48ea877486cb683dc5dcb7c49f1ed263,
1140 files. Built UI/typecheck обновлены после generated Rust→TS bindings.
Official full taske04471ca-3d73-4184-ab55-b1e6f0c9f529,
run20261112-175258-b5912126, observer69408. Original accepted context
`.winbridge/updater-dev/20261112-175258-b5912126/accepted-run-info.json` в этом
worktree. Наблюдать SAME task, не повторять Start/не запускать другой Windows
Cargo до terminal. Debian before submit7,258,583,040 bytes; Windows последний
actual measurement26,907,402,240 bytes, новые prebuild/storage checks сохраняются.
User предупреждён: ordinary worker/controller only, no expected windows/network.

При terminal нужен независимый reader/frozen profile,39 expected data files
(17 прежних compiler commands +новый CLI group, report +support +effects),589
updater tests (586 baseline+3 query),2 new CLI tests,3 startup/11 state/4 image/
5 lease, exact image/descriptor/probe binding. Windows lifecycle launch lease1,
prepareExitContract=null; каждый missing/changed effect/trap — отказ.
Actual C3 native UI уже пройден на SAME base body GUI; query source собственную
Windows stateless execution ещё не подтвердил. Authenticated prepare/exit и
replacement интеграция всё ещё не реализованы, цель не завершена.


## Query551b648 full/legacy gates закрыты

Full e04471ca/run20261112-175258-b5912126 succeeded0, observer69408 closed0.
39 files twice/frozen profile +actual support/effects records проверены:
589 updater/20 journal/5 lease/4 image/11 state/3 startup/34 control/8 abort/
3 opening/4 runtime startup/6 bootstrap/3 fixture/2 query CLI passed,35+7 ignored.
ReportSHA4b3aedd5c69a2d75713741c253f3c15f1b97221268e3f0136fe83ed9f170c04f.
Actual Windows query PID10516/birth134389806338799737/session1 совпал с original
probe; source image SHA26092e3961a5d63d3a6fbc3ff99df027da75897da66f6460cbfcb6e428ded4ec.
Launch lease1, prepareExitContract=null.7 exact images/traps до/после query
совпали, config/state/lease/log writes не было. Windows26,813,018,112→26,293,956,608.
No network/UI/install. Audit `.winbridge/desktop-support-205-20261112/full-native-audit.json`.

Отдельный legacy actual PE probe bf7af7e3-1afa-4efe-b5cb-2a6ede4b1d21 succeeded0,
retained frozen551 updater copy SHA
f28384aba65f3c83098107f2aa1c5bad8de0625678b9c850e83a80a9591e7b49;
retained c3b desktop SHAcb650e83eff0aee3b9a67f4cb6e3fc97445718c2514ec78f40f9851b030deb43.
Marker absent/result null, process trace enabled только в owned PS/helper;
stderr empty, old query directory byte-for-byte unchanged. Original context
`.winbridge/desktop-support-205-20261112/legacy-3ece574e-9bfb-47a9-9351-87a01cd4d930/`.
Windows free26,297,638,912. Working runtime не изменён, новых окон нет.

Продолжение в feat/updater-desktop-control-205/worktree
`/home/user1/winbridge-desktop-control-205`. Sourcecf877d8 добавляет OS peer для
client pipe и original held-process image NAME observation (не mapped bytes /
permission), cross-process native fixture; Clippy MSVC compiled, два Linux
adapters/21 Python passed. Full b5df7c0b/run20261112-183613-15b46a93 выполняется,
observer73987. PrepareExitContract всё ещё null; worker broker/ledger/UI external
request/pipeline ещё не реализованы, SDK26 schema не расширялась.
