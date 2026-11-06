# Обнаружение живого keeper без чтения updater SQLite

2026-11-05/.205. После Main33 следующий обязательный блок — future-SDK bridge.
Active worker ранее вызывал `UpdateJournal::inspect_keeper_selection` собственной
версии SDK перед keeper probe. После миграции журнала новым updater это вынуждало
бы старый worker разбирать будущую SQLite schema. Удалять exact-schema guards
или читать только часть непроверенной истории нельзя.

## Реализованная граница

Добавлен отдельный strict local contract `keeperDiscoveryVersion=1`, marker
`WINBRIDGE_KEEPER_DISCOVERY_V1`. Frozen probe1/launch1–2/control1 не изменены.
Request содержит correlation UUID и KeeperBinding из sealed Active receipt,
с selectionSha256=null. Caller не задаёт выбранную SQL selection.

Original keeper сравнивает все остальные поля с retained in-memory binding,
проверяет фактический IPC peer PID и повторно вызывает существующий
`require_bootstrap_peer`: exact process birth/host/session, original Job,
keeper outside Job и live custody. Только затем он возвращает selection hash
из собственного original owner и timestamp. Retiring/coordinator без custody,
foreign/mixed/duplicate fields, неверная correlation и physical query error
дают отказ. SQL, file changes, retirement и spawn этот запрос не выполняет.

Client сохраняет exact worker/keeper handles и исходный6s deadline до первого
await. Response должен совпасть с sealed nomination по всем полям, иметь valid
selection hash, original version/correlation и observation clock в пределах
одного обмена. Capture не сериализуется, не создаётся из receipt и не продлевается.
Истечение запрещает новый admission/Start; прежний observe-only путь сохраняет
проверки исходных handles. Legacy probe не используется как silent fallback.

Active seal теперь удерживает installation ID/scope из исходной проверенной
finalization command. Перед discovery они сверяются с actual loaded-runtime pin;
эта проверка сохраняется без обращения к journal. Номинация из произвольных
JSON/SQL rows не создаёт Active owner.

## Проверки

Полный local runner `--mode full` прошёл:1140 tests/17 ignored/137 groups,
workspace build, contracts/typecheck/UI build. Portable keeper tests:7 passed,
из них4 новые discovery regressions. Linux и MSVC worker/updater all-target
Clippy/-D warnings, fmt/diff и9 Python reader/profile tests прошли.
Полный local report: `.winbridge/updater-dev/local-20261105-193509-29331c04`.
Debian free32,792,952,832 →24,404,525,056 bytes; перед native build Windows runner
отдельно измеряет actual K volume. Bundled SQLite cross-build на Debian требует
отсутствующий lib.exe; Rust MSVC check/Clippy выполнены без C-линковки,
настоящее bundled execution проверяется Windows runner. Глобальные tools не менялись.

Новый explicit native gate:

```bash
python3 scripts/run-update-keeper-discovery-native.py \
  --source-archive /mnt/hgfs/shared/WinBridge/sources/ARCHIVE.zip \
  --controller-config .winbridge/controller-snapshot.local.json
```

Он использует registered snapshot-fixture workspace, managed task и существующий
versioned compiler cache/lease. Никаких сетевых test listeners, desktop или новых
окон; нужен только установленный подключённый worker. Actual named-pipe server
удерживает original child/Job, отвергает чужой actual peer и изменённую binding,
принимает ровно один discovery и один frozen legacy probe. Child подтверждает,
что DB вообще не создана, capture переживает IPC timeout и затем истекает.
Separate server trace связывает PID/birth с отчётом, reader выполняет28 negative
audits и дважды сверяет ready files. Native role history здесь synthetic;
сам updater workflow этим gate не подтверждается.

## Что остаётся

Native discovery **passed**: task `b186dadd-8b98-4cd7-8520-56101ec4c978`,
run `20261106-004340-9213bc66`, clean1534cd4, succeeded0/161.456s including build.
Actual child/Job/peer/no-SQL discovery, legacy probe и6s capture expiry прошли;
28 negative audits,3 ready files twice. Installed worker unchanged; windows0.
Report SHA `2c18da80bd8e2ca3b982c3474e83322d915559b5d1422ab4fbadb4b39d1c5bda`;
proof SHA `0a55e62f0caa4e2ff4153c436409dce711687c604a7c60309632bb8204695ca1`.
Windows available73,823,174,656 →73,051,938,816 bytes.
Context `.winbridge/update-preparation/keeper-discovery-20261106-004340-9213bc66`.
Main33 с новым actual Active-worker path запущен после readonly preflight006ec982:
task `a5561570-b5e6-4ce6-bb2c-61227633d005`, run `20261106-004736-11a0583b`,
A67c1af0/B2399bf6/C5b8ae1e из1534cd4. Slot.204 свободен, controller.205:1144,
Windows73,051,332,608/Debian24,368,021,504 bytes free. Сохранять ту же попытку:
`.winbridge/main33-discovery-205-2026-11-05/run-observer.log`, context
`.winbridge/update-preparation/main33-204-20261106-004736-11a0583b`.
**Full result PASSED**: succeeded0,102 negatives+10 marker negatives/143 files twice;
both workflows/Active/keepers/history/queue/sentinel/original cleanup/archive10.
[Final proof, hashes and remaining scope](../../analysis/updater-main33-discovery-205-2026-11-05.md).
После них остаются fresh updater descriptor/worker bridge для
admission/Ready/Handoff, migration/epoch negotiation и native mixed-version gate.
Этот блок устраняет одну реальную зависимость от updater schema, но не объявляет
совместимость с будущей schema и не включает production admission/public install.
U2 management/fault/rollback, U3 и U4 остаются открытыми.

[Ревью остальных SQL-зависимостей и порядок future-SDK bridge](future-sdk-bridge-2026-11-05.md)
фиксирует следующий implementation block. Один Ready-query не заменяет существующую
coherent worker control authority и durable abort-release проверку.
