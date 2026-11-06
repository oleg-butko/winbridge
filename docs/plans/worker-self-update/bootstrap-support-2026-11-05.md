# Bootstrap support query перед admission

2026-11-05/.205. Первый implementation block
[future-SDK bridge](future-sdk-bridge-2026-11-05.md). Source подготовлен поверх
1534cd4; текущий Main33 taska5561570 остаётся frozen на прежних A/B/C и НЕ
проверяет этот новый query. Отдельные Windows query и BootstrapFiles gates
прошли из clean cbbd762; подробности ниже.

`winbridge-update --bootstrap-support` возвращает отдельный strict contract1
с actual artifact descriptor/process, build flavor, своей updater journal schema
и bootstrap contracts. Команда выполняется до config loading; лишние аргументы
отвергаются, journal и installation state не открываются и не создаются.
Marker: `WinBridge.UpdaterBootstrapSupport.contract-1` с NUL delimiters.
Существующий `--runtime-support` и его production policy не изменены.

На Windows report объявляет keeper launch2 и same-schema bootstrap1:
существующую пару old-SDK admission/Supervisor1 Ready/Handoff. Это не обещание
принимать будущие Root/SQLite layouts. На других платформах эти поля null.
`futureSchemaBridgeContract` всегда null до реализации и native доказательства
нового admission/Ready/control bridge. Validation flavor сообщается отдельно;
это не даёт production admission и не меняет SameSchemaInstallV1.

`FreshUpdater::from_managed_build` теперь, после проверки requested clean
source/descriptor, выполняет image-bound discovery до bootstrap admission:

1. Проверяет exact SHA/size/file identity pinned image.
2. При отсутствии marker возвращает unsupported, не пробует новый CLI flag
   у старого EXE и не выбирает legacy fallback.
3. Сверяет actual descriptor через прежний artifact query, затем запускает
   фиксированный `--bootstrap-support` в bounded owned probe Job.
4. Сверяет report descriptor/process с actual executable/created process,
   protocol fields и nonzero contract versions. stderr и изменённый image
   дают отказ. Cleanup должен быть подтверждён существующим probe driver.
5. Требует exact local updater schema, keeper launch2 и same-schema bootstrap1.
   Даже future bridge claim не снимает schema equality. Не создаёт supervisor,
   не останавливает worker, не пишет SQL/root и не получает OS custody.

Повторная проверка image нужна и для standalone inspector. Успешный readonly
report не является serializable permit; последующие file/Active/owner/capture
checks существующего bootstrap остаются обязательными. Query выполняется до
нового keeper capture и не продлевает6s/20s/240s budgets.

Полный local `--mode full` прошёл:1146 tests/17 ignored/138 groups,
workspace build, contracts/typecheck/UI build.4 model/marker-negative tests и
2 actual CLI tests прошли; дополнительные assertions полного image-bound
inspector проверены отдельным повтором этих2 CLI tests. Первый inspector fixture
попытался pin Cargo hard link и корректно получил отказ; исправлен на независимую
owned copy, production single-link guard сохранён. Лог исходного отказа сохранён.
Linux/MSVC all-target Clippy/-D warnings passed; финальная CLI fixture также
проверена MSVC Clippy. Contracts regenerated, fmt/diff passed.

Полный report: `.winbridge/updater-dev/local-20261105-200049-d14f8f77`;
Debian free24,046,362,624 →23,962,255,360 bytes.
Логи `.winbridge/bootstrap-support-205`, unit log
`.winbridge/keeper-discovery-205/bootstrap-support-tests.log`.

## Нативные проверки

Clean `cbbd762d737aacec61a4bb0aeb904a08592ae8bc` с built UI:
`WinBridge/sources/bootstrap-support-native-205-2026-11-05/winbridge-20261106T012841Z-cbbd762-8c27597e.zip`,
SHA `bc39a50a1e5a40a8ba63657f0cbb97ca59af328e69656baca3b7bab4d99f5d2e`.
Implementation commit e1a8e54. Source-export metadata:
`.winbridge/bootstrap-support-205/native-source-export.json`.

Main33a5561570 сначала завершился succeeded0/independent audit passed на
code1534cd4. Original Job/cache released, fixture controller exited0. Нового
query в этом Main33 нет. Последующие gates приняты по одному без replay.

| Gate | Task/run | Result |
| --- | --- | --- |
| Actual query/inspector |03d6bd54-71f6-4e05-9bb2-a46699eff6af /20261106-013427-c39a6c23 |build+4 model+2 CLI tests,23 negative audits,4 files twice|
| FreshUpdater/BootstrapFiles |fedc2096-d446-483d-bf7a-e68876be5611 /20261106-013730-6e66d5ba |build+1 actual file-sharing test,24 negative audits,4 files twice|

Первый профиль связывает query descriptor с созданным PID4812, actual Windows
image и отдельным inspector PID17596. Schema25 берётся из pinned source.
Standard flavor/launch2/same-schema1/future=null подтверждены; JSON duplicate/
unknown fields, missing/repeated trace и exact Cargo selectors контролируются.
Query/inspector readonly, cleanup proved, cwd пуст, journalBound=false.

Второй профиль прошёл реальный `FreshUpdater::from_managed_build` с новым query
до prepare и проверил image/config/worker-config/output sharing, unchanged
Requested root, отсутствие supervisor intent/reservation и прежний installed
image. Worker metadata synthetic; coordinator creation/live admission здесь
**не утверждаются**. Нового полного workflow с этим inspector пока нет.

Query report SHA `d3ce222d06a4fd72edeb6528fb32d6836b81d2d10d3fa7fdca2ca0c63422eac9`;
trace SHA `59c3a0c662fe15950576b03b517ebf3e7eb8bf7a8dced461d3b074fd00ba2009`.
Files report SHA `b693cdeedf26be8bef827fe759fb666e1c5f97432502eee226f3aee5a5d08946`;
proof SHA `05a66228d8f4d5df926a993e4a4ad48013001d16a83e9f1dcf2c5b5beb73706e`.
Windows query free65,496,109,056→65,185,779,712; files65,142,644,736→65,084,624,896.
Debian перед gates23,740,321,792 bytes free. Contexts:
`.winbridge/update-preparation/bootstrap-support-20261106-013427-c39a6c23`,
`.winbridge/update-preparation/bootstrap-files-20261106-013730-6e66d5ba`.
Logs `.winbridge/bootstrap-support-205/native-{query,files}-observer.log`.
Installed source48/gen47d2d8e3 unchanged, idle0/errors=null. No windows/network
listeners. Оставить normal worker/controller.205:1143; desktop не требуется.

## Продолжение

150 tests/31 independent reader suites passed. Исправлена устаревшая synthetic
Main33 fixture: fresh `intent.updaterBuild` теперь requested C, loaded W1 остаётся
baseline B; добавлены отрицательные проверки helper commit/manifest без изменения
строгого production reader. Daily updater-dev и Windows full включают actual
CLI2; selector tests6 и exact local CLI2 passed. Windows daily reader также
требует exact argv/unique invocation/integer exit0 каждого test selector;
missing/duplicate/ignored/foreign filter/failure/bool-exit отвергаются.

Шаг1 image discovery future-SDK плана проверен. Шаги2–5 остаются связанным
vertical scenario: original worker session без будущих SQL reads, fresh-updater
admission/migration, stable Ready/Handoff и live control authority/abort proof.
Затем native mixed-version migration/refusal и следующий transition. Нельзя
расширять schema checks или подменять owner/phase authority одним JSON reply.
Same-schema workflow с query, remaining U2 faults/rollback/management, U3/U4 и
public install остаются открытыми. Future bridge пока null; public install off.
