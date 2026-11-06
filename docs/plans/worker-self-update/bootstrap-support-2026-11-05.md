# Bootstrap support query перед admission

2026-11-05/.205. Первый implementation block
[future-SDK bridge](future-sdk-bridge-2026-11-05.md). Source подготовлен поверх
1534cd4; текущий Main33 taska5561570 остаётся frozen на прежних A/B/C и НЕ
проверяет этот новый query. Windows execution этого блока ещё не выполнялся.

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

Далее нужно выполнить native BootstrapFiles/image query и actual
CLI checks из нового clean source под обычным cache lease, когда завершится
принятый Main33. Идущий a5561570 не перезапускать и его lease не переиспользовать.
Новый same-schema workflow с этим inspector, затем migration/epoch negotiation,
stable control authority/abort proof и mixed-version native gate остаются открытыми.
Public install выключен.

Implementation commit: `e1a8e541c5e038c954b4003b0a57081f14b78823`.
Чистый source archive с built UI опубликован:
`WinBridge/sources/bootstrap-support-205-2026-11-05/winbridge-20261106T011414Z-e1a8e54-1b2cb04f.zip`,
SHA `261a957f7f6ffec8a79fe6d962c211f9056bd978afdee36e0ea9ca1334abb4a5`.
Точная export metadata: `.winbridge/bootstrap-support-205/source-export.json`.
Новых Windows tasks этого query пока нет: текущий a5561570 удерживает общий
compiler lease; он уже подтвердил first Active/keeper и готовит helper C.


Подготовлен отдельный native профиль `run-update-bootstrap-support-native.py`:
ровно build updater +4 model/marker tests +2 actual CLI/inspector tests.
Test-only trace содержит созданный query PID, strict report и independent
image-bound inspection; reader сверяет Windows/standard/source descriptor,
различные process stamps, cleanup/no journal/no state effects. Schema берётся
из pinned source archive, не из report.23 deliberate mutations, missing/repeated
trace, duplicate JSON fields и подмена test selection отвергаются.3 reader tests,
3 profile tests и3 discovery-reader tests passed; CLI2 local/MSVC Clippy passed.
Этот профиль не открывает сеть/окна и не утверждает admission/future-schema bridge.
Запуск ждёт terminal результата и release lease текущего a5561570.


Подготовленный3-command native source: `cbbd762d737aacec61a4bb0aeb904a08592ae8bc`,
`WinBridge/sources/bootstrap-support-native-205-2026-11-05/winbridge-20261106T012841Z-cbbd762-8c27597e.zip`,
SHA `bc39a50a1e5a40a8ba63657f0cbb97ca59af328e69656baca3b7bab4d99f5d2e`.
150 tests/31 independent reader suites passed. Расширенный запуск обнаружил
устаревшую synthetic Main33 fixture: `intent.updaterBuild` оставался baseline,
хотя requested source уже C. Fixture исправлена, добавлены отрицательные случаи
для source commit/manifest helper; production reader/authority не изменены.


Ежедневный updater-dev и Windows full profiles теперь включают actual
`bootstrap_support_cli` (2 tests). Local full уже покрывает его через workspace.
Selector tests5 passed, exact daily CLI2 passed с согласованным feature set;
production components и end-to-end readiness от этого не меняются.


Main33a5561570 завершился succeeded0/independent audit passed (code1534cd4;
нового query в нём нет), Job/cache released и fixture controller exited0.
После этого единожды принят actual query task03d6bd54-71f6-4e05-9bb2-a46699eff6af,
run20261106-013427-c39a6c23 из cbbd762. Result пока pending; наблюдать original
context `.winbridge/update-preparation/bootstrap-support-20261106-013427-c39a6c23`.
Обычный worker/controller.205:1143, desktop/windows/network не нужны.
