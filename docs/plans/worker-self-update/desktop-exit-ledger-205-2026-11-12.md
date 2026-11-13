# Desktop exit: durable outbox и исходное владение

2026-11-12/.205. Ветка feat/updater-desktop-exit-205, checkout
/home/user1/winbridge-desktop-exit-205, исходная модель4385608, cleanup fix17c4e79
перенесён какa4a4cff. Это незавершённая экспериментальная функция вне main.
PrepareExitContract=null, public install off. Рабочие binaries/config/state
не заменялись. Успех broker native17c4e79 ниже не подтверждает этот новый SDK27.

## Реализованная часть

Source journal schema27: additive desktop_exit_intents/records/history с FK,
immutable intent/history, CAS текущей ревизии и запретом удаления. Root остаётся
на exact CandidateVerified revision; отдельная outbox revision не инвалидирует
original broker binding. Строгий reader сверяет original root transition,
request/verified RuntimeBaseline hashes, exact GUI session/descriptor/runtime,
worker/supervisor/config/owner/epoch и replay всех последовательных переходов.

Prepared →SaveIssued →[SaveUncertain] →Saved →ExitIssued →[ExitUncertain] →Exited.
Отмена только Prepared. После checked Saved, но до ExitIssued допустим Abandoned.
Issued/uncertain не переименовываются в cancelled; lost ACK/duplicate возвращают
observation, не новый dispatch permit. Fresh permits создаются только после
COMMIT/readback. У исходного admission есть собственный Instant deadline, который
нельзя восстановить из JSON/SQLite или продлить новым обращением. Оба issue
проверяют wall+monotonic deadline до/после записи. SaveUncertain сохраняет время
исходного SaveIssued: receipt не может объявить сохранение до этой команды.

Missing/virtual state file не saved proof: receipt требует materialized file
identity/bytes/hash по exact state path. Пока это проверка данных; actual disk
flush/file pin/store freeze ещё обязан обеспечить будущий driver. Saved не
означает exit. Public SQL writer физического Exited отсутствует: его нельзя
подтвердить caller-supplied bool/PID/history. Data evidence нужна только для
строгого replay; будущий writer должен принимать opaque original OS guards.

Pending outbox блокирует все новые root transitions. Cancelled/Abandoned
допускают только abort/fail/defer, не drain/install. Для legacy roots без outbox
сохранено прежнее поведение: обязательный live-GUI/no-GUI disposition перед
BeginDrain ещё НЕ подключён. Нельзя считать этот fallback готовой GUI-защитой.

Миграция26→27 использует существующий consistent VACUUM backup/quick_check и
OS owner lock до любых DDL/epoch writes. Original-opening History поддерживает
exact25→26→27,26→27,27→27 projections через actual DDL на isolated memory DB;
маскирует только installation.owner/epoch, остальные rows/DDL/sequence сохраняет.
Current-schema fixtures переведены на27; synthetic25/26 fixtures удаляют ровно
новые таблицы/триггеры перед объявлением старой schema. Это не genuine SDK proof.

Validation bridge fixture этой ветки требует EXACT SDK27, fixtureContract2.
Frozen SDK26/Main33 guard и profiles не расширялись: прежний Main33 не является
сценарием27. Normal updater discovery/public install по-прежнему off. Нужен
отдельный native integration для27 и actual genuine SDK25/26 compatibility.

## Проверки и известные границы

9 новых outbox/data tests и1 exact-history projection case прошли на Debian:
real SQLite atomicity/history, missing history INSERT rollback/no permit,
no duplicate dispatch, saved≠exit, stale receipt time, original deadline,
receipt mutation refusals, schema26 backup/epoch/root preservation и OwnerBusy
до backup/write. Fixtures явно используют synthetic process/GUI metadata;
никаких GUI/window/save/OS-exit утверждений эти тесты не делают.
Actual compiled --bootstrap-support уже показал updaterJournalSchema27.
Полный updater lib Debian:586 passed/5 ignored (591 selected). Workspace/full/native/Clippy ещё проверяются; первоначальный
широкий прогон выявил старые schema26 fixtures и partial prior-schema DDL.
Они исправляются с сохранением ownership/history guards; отказ не объявлен успехом.

## Следующий вертикальный сценарий

После полного component/migration gate: original supervisor route +retained GUI
process, durable intent BEFORE GUI command/broker action, actual save/freeze/
materialize+pin receipt, durable saved ACK, single exit issue и наблюдение SAME
original process до physical exit. Затем exclusive launch gate +old/new image
exclusions под непрерывным владением в replacement и launcher. Отдельно нужен
явный headless/no-running-GUI disposition, без запуска GUI ради закрытия.
Unknown outcomes сохраняют original attempt/handles/partial logs; cold history
не создаёт authority, неизвестный exit не повторяется и не называется отменой.

## Предыдущий broker gate (отдельная schema26 ветка)

b6bcdf47/source290f9bc failed только на cleanup двух fixtures без supervisor.
Fix17c4e79 full task56e04042-3545-4cfb-91e5-51ece580a48d,
run20261112-222600-2aeefe86 succeeded0,57 files twice/frozen profile passed.
ReportSHA790c78150c3fa006d561366a450685e5a575690cd658c182b6de43fc9e3b2f31.
Updater590/control36/origin7/book3/actual Tauri server2 и прежние groups passed.
Windows23,522,115,584→23,248,748,544 bytes; Debian before7,431,528,448.
No GUI/network/install. Ordinary worker48/gen24c… active0/errors=null connected
к controller.205. Тестовых окон нет; worker/controller оставить работать.
Archive/source pins и independent audit в control checkout docs и .winbridge/
desktop-control-205-20261112/broker-fixed-native-audit.json. Старые задачи не replay.


## 00c73e1: local full остановлен на prior-schema integration fixtures

Official full .winbridge/desktop-exit-205-20261112/local-full-00c73e1:
workspace build0/27,927ms; workspace tests101/209,619ms. Schema query27,
но BuildIdentity сохранил cached a4a4cff/dirty=true после нового commit: build
script не следил за Git refs/index. Это отдельная build-provenance ошибка,
исправление изолировано в fix/build-identity-git-watch-205. Новый full нужен
после фикса; этот отчёт не является успехом или provenance proof для00c73e1.
Debian7,168,843,776→7,146,303,488 bytes.
6 failures находятся в source_transaction: fixtures schema1/2/3/4/5/6 оставляли
новые desktop_exit_* tables. Добавлены только exact new-table drops в старые
synthetic DDL fixtures; backup/history/owner assertions не удалены.
Отдельный реальный integration retry после исправления:47 passed/3 ignored,
5.91s, log .winbridge/desktop-exit-205-20261112/source-transactions-fixed.log.
Текущий исправленный code ещё должен пройти новый full/native.


## 7d3368f: protocol cache исправлен, full local/native приняты

Second local full d3ce932 завершён build101/1,132ms: после main26 Cargo взял old
protocol artifact без DesktopSessionHello/Reply. Exact workspace env был задан;
новый protocol build script следит за workspace env и src. Common fixes отдельно
в main8bb16cb/db26a09, prototype d3ce932/7d3368f; code27/outbox в main не переносился.
Actual SAME target switch проверен: main db26a09/schema26/dirty=false →prototype
7d3368f7489bf1f7c2cdee37bf183b8b74ab60b4/schema27/dirty=false. Workspace build0
55.95s; local full .winbridge/desktop-exit-205-20261112/local-full-7d3368f
ещё выполняет tests/npm. Proof shared-target-switch-proof.json рядом.

Clean built-UI archive:
WinBridge/sources/desktop-exit-ledger-205-2026-11-12/
winbridge-20261112T231828Z-7d3368f-2177854d.zip,
SHA06fa7fb8befb70ea6e8fd4c802faf09bf7586ad83a0482926f7dc3c74a75f9fb,
manifest4631e7f428d5e001c1dc0c1c53d74c918c49f29840743bf58f822d69a69a8742.
1,155 files/3,557,572 bytes. Official FULL Windows task
2cb6c637-2abe-4c91-8f39-671b75bafe42/run20261112-231911-49ad582e,
observer64035, accepted context .winbridge/updater-dev/
20261112-231911-49ad582e/accepted-run-info.json в этом checkout. RUNNING;
наблюдать SAME task, не replay/ещё один Windows Cargo. Report в shared
WinBridge/updater-dev/20261112-231911-49ad582e/result, expected57 data files.
No GUI/network/install, ordinary worker/controller нужны, desktop не требуется,
рабочие окна можно использовать. PrepareExitContract остаётся null.
Debian before Windows submit7,554,359,296 bytes, Windows fresh6GiB guard/measurement
в native runner; предыдущий report23,248,748,544 bytes. Перед local full разрешённо
удалены6 unused старых ELF test caches при отсутствии Rust build,1,113,021,192bytes.
Main .winbridge/git-identity-205-20261112/unused-debian-cache-6*.json сохраняет
manifest/completion. Никакие runtime/config/journal/reports/Windows dirs не удалялись.
Node26.7.0 через explicit PATH; ignored node_modules directory с links на общий
identical-lock dependency cache. Git-clean source и exporter dirty=false проверены.


## Debian full: linker disk exhaustion, безопасная очистка и retry

Local full-7d3368f workspace build0/55.95s, actual schema27/source7d/dirty=false;
workspace tests остановлены при link lib-test worker/update: ld signal7/Bus error,
Debian Available0. Code assertion failure не зарегистрирован: исчерпано место
при создании параллельных test executables. Новые builds остановлены до cleanup.
Без active cargo/rustc проверены original inodes running processes, single-link
и ELF headers. Удалены только67 unused hashed test executables сmtime до12 Nov,
9,752,426,392bytes; free9,735,372,800. Никакие runtime/config/journal/reports или
Windows dirs не удалялись; running controller rescue image сохранён.
Manifest/completion main .winbridge/git-identity-205-20261112/
debian-linker-cache-20261112T232222Z.json*. Начальный create-only manifest записан
в /dev/shm/winbridge-debian-linker-cache-20261112T232222Z.json до unlink, затем
сохранён на persistent disk. Backups не затрагивались.

Same code retry official full:
.winbridge/desktop-exit-205-20261112/local-full-7d3368f-after-cache,
observer76334, CARGO_BUILD_JOBS=2/RUST_TEST_THREADS=2/CARGO_INCREMENTAL=0,
один common target и exact workspace env. Меняется parallelism, состав/profile/
ownership guards не меняются. RUNNING. Windows SAME task2cb6c637 продолжает
independent full: initial/warm workspace build0, session-contract0; original
worker48/gen24c… connected to.205, maintenance/recovery=null, active1 expected.
Повторного Windows запуска нет.


## 2026-11-13: local full passed; native timeout/reconciliation закрыты

Official local full-7d3368f-reserve PASSED:1374 tests/19 ignored/141 groups,
compiled schema27/source7d/dirty=false; contracts/typecheck/UI build0.
Build10.101s, workspace512.818s, contracts63.626s, typecheck7.355s, UI1.660s.
Debian11,348,332,544→11,209,248,768bytes. Последний cache retry до этого получил
14 штатных reserve refusals при6,077,xxx,xxx bytes, не code failures. После его
terminal удалены60 оставшихся old unused ELF tests:5,272,315,672bytes,
free11,348,373,504. Manifest main .winbridge/git-identity-205-20261112/
debian-unused-old-tests-20261112T232910Z.json*. Guards6GiB не ослаблены.

Native2cb6c637 failed ровно на20-minute outer task timeout, exitCode=null:
Command timeout; managed process tree terminated.600 updater/35ignored,
control36/7ignored,origin7,book3 и предыдущие groups passed, финальные CLI/desktop
не закончены. Partial46 files verified twice, audit здесь
.winbridge/desktop-exit-205-20261112/native-timeout-partial-audit.json.
Readonly task9c414250 succeeded0, cache leases acquired/processes=[]/owner marker
valid, Windows32,243,892,224bytes. Source48 task cleanup подтверждает parent
reaped+Job empty до durable terminal; это не просто отсутствие PID.
[Исправленный внешний budget и закрытие](../../analysis/updater-full-budget-205-2026-11-13.md).

Budget fix e15e738 (main6479cab): full30min/daily20min, startup/RPC/GUI deadlines
не менялись. Linux all-target updater+worker Clippy-Dwarnings passed после
семантически эквивалентного schema pattern25|26|27→25..=27. Fmt и24 Python
profile checks passed. MSVC Clippy и новый full Windows всё ещё необходимы.
Parent route/actual GUI save+freeze/physical exit/gates/launcher/SDK compatibility
не подключены и не считаются готовыми по этим component checks.


## 2026-11-13: full native1e9b7c4 PASSED и независимый аудит

Task616d5d30-aa23-42c9-9f08-ea4b1f750cb4/run20261113-090838-e19e5043
succeeded0; resolved task timeout1,800,000ms подтверждён через actual task.
Source1e9b7c442003fca70cc38a9c5bbba514a70453cf, clean built-UI archive
WinBridge/sources/desktop-exit-ledger-205-2026-11-13/
winbridge-20261113T090745Z-1e9b7c4-4015fc1c.zip,
SHA167bb2229535642ffd267a17f28d76a81a18326a9abdaea3e4d43bc64ad3ebf8,
manifest58070ecf075f891a3e753e9c821704410ba28e181f64d56fd3a13a28497e798a.
57 files verified twice, exact frozen profile/provenance/read-only query/effects
passed; reportSHA8d72af92fc185decf2ed95b1a685abd8d65a3e7b796ef9a6b3385d058b75dd6e.
Audit .winbridge/desktop-exit-205-20261112/schema27-full-native-audit.json.
Updater600/35ignored,publication20,control36/7ignored,origin7,book3,actual Tauri
server2, session/broker contract+wire по1,lease5,image4,state11,startup3,
peer2/1ignored,image-name1,abort8,opening3,runtimeStartup4,bootstrapCLI6,
fixtureCLI3,desktopSupportCLI2 passed. Desktop final/warm build0.
QueryPID10924/birth134390355383729723/session1, imageSHA
88f0654f55a0e5e45bc822ec7b748d79cda1c06afd413e24c4f507f8cff53e38.
PrepareExitContract=null;7 effect traps unchanged. Windows32,150,151,168→
32,153,075,712bytes; Debian before11,158,175,744. No GUI/network/install;
ordinary worker48/gen24c… active0/errors=null connected to.205.
Worker/controller оставить; тестовых окон нет, ничего закрывать не требуется.

Linux+MSVC all-target updater/worker Clippy-Dwarnings и fmt passed. Local full
1374/19ignored/141 groups относится кpre-style7d, compiled27/source7d/dirty=false;
range lint change эквивалентен. Python24 passed послеouter budget fix.
Эти проверки подтверждают SDK27 component/migration foundation, не genuine
mixed-SDK bridge или GUI exit/cutover/launcher. Main33 guards26 не менялись.

Следующая feat/updater-desktop-prepare-205, checkout
/home/user1/winbridge-desktop-prepare-205 от1e9b7c4. В ней отдельный WIP recovery:
Root abort до ExitIssued атомарно отзывает live issue permit, не переименовывая
unknown Save вCancelled; после ExitIssued/ExitUncertain abort остаётся запрещён.
Core freeze сохраняет exact original read file handle, либоNone дляvirtual default.
Это изменение НЕ входило вnative1e9b7c4: новые prepare tests/native ещё впереди.
