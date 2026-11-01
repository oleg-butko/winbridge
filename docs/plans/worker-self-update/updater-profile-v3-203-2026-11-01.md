# Изолированное сравнение updater opt0/opt1 после Main32

Ветка`perf/updater-profile-v3-203`, исходный main`cbb2a39`. Rust source включает
сохранение known reservation/Spawned COMMIT и completed bootstrap diagnostics.
Это эксперимент, не passed Main32 и не включение install. Cargo.toml/defaults
пока **не меняются**. Рабочий worker0.2.0/source48 и controller.203:1143 прежние.

## Почему ещё одно измерение

[Main32](main32-bounded-runtime-203-2026-10-31.md) остановился перед Start после
successful reservation/admission. Bounded full hashes ускорили readonly runtime
504→262ms, но этого недостаточно для original3s capture. Successful phase traces
раньше терялись при следующей ошибке; source исправлен, native проверка впереди.
Opt1 может уменьшить расходы debug generic hashing и data validation; это гипотеза.

Старые [v1/v2 результаты](../run-speed/results-2026-10-26.md) сравнивали каждую
настройку с control, где все четыре packages opt0. Их нельзя использовать как
matched A/B текущего updater0 против updater1 при остальных packages opt1.
У v1 также была высокая цена codegen; новое измерение отдельно сохраняет build
costs и не называет inherited cache cold comparison.

## Новый frozen spec v3

`scripts/experiments/update-profile-v3.json` задаёт две настройки на одном source:

| Package | A: текущая настройка | B: эксперимент |
| --- | ---: | ---: |
| winbridge-update | 0 | 1 |
| winbridge-core | 1 | 1 |
| winbridge-protocol | 1 | 1 |
| serde_json | 1 | 1 |

Sha2/memchr остаются opt2. Dev/test debug2/assertions/overflow=true/incremental=false
сохраняются. Каждый frozen executable должен пройти реальный runtime safety probe.
Старый pilot runner принимает этот spec явно через `-SpecPath`, исходный manifest
и actual Cargo JSON profiles/features/source/build identities проверяются.
`run-update-profile-native.py --archive` пока выбирает v1, поэтому v3 отправляется
через обычный fenced installed-worker task с записанными request/key/ACK и явным
`-SpecPath`; неизвестный исход не даёт разрешения новой отправки.

Выбираются ровно keeper/bootstrap model+SQLite tests по namespace
`journal::activation_finalization::tests::keeper_tests::` — минимум16 и все16
required names для Windows текущего source. Нет ignored helper tests, local TCP,
actual keeper grant, обновления рабочего runtime или UI. Исходные два Unix-only
post-COMMIT inode regressions не выдаются за выполненные на Windows. Новые config
tests требуют правильного A-control и отвергают Cargo data со старым all-opt0.

Один warmup A/B, затем ABBA BAAB: четыре measured samples на вариант. Порог pilot
задан до прогона: median gain≥15%, не менее3 из4 пар быстрее и relative spread≤20%
на каждой стороне. Это критерий component evidence, не updater readiness.
Frozen binaries/logs/timings/ready сохраняются, ничего на Windows не удаляется.

## Следующая последовательность

1. Проверить spec/synthetic reader и scaffold, commit/export clean source с UI.
2. Перед Windows task сообщить: installed worker нужен, desktop не нужен, окон
   и новой сети нет. Проверить ≥6GiB, idle/health, cache lease; построить A/B,
   выполнить pilot, verify/reread; не использовать непроверенный новый exe для TCP.
3. Теми же frozen A/B binaries измерить exact readonly archived-runtime benchmark
   на одном прежнем archive. Новый input/result для каждого варианта, тот же
   archive plan/file IDs/bytes/SHA, producer profile подтверждать pilot hashes.
   Не сравнивать старые measurements другого часа как controlled profile pair.
4. Если измерения полезны, изменить только dev/test updater profile и сохранить
   debug/overflow flags. Library/MSVC checks, затем один новый Main32 с retained
   diagnostics, original3s/10s/240s budgets и fixed runtime-test-204/actual1144.
   Новые данные и cleanup обязательны; старые task не replay.
5. Only passed Main32 разрешает переход к actual второму workflow, keeper retirement,
   future SDK bridge/mixed-version/U2–U4. Performance pass их не заменяет.

Native pilot отправлен, результата пока нет. Основной Cargo target повторно
используется последовательно; отдельный worktree не создаёт incremental cache.


## Accepted native pilot

Run`20261101-100606-c30732e5`, task`9c0815a5-a478-437e-8e53-59d6e52bcea5`,
producer`3c4107a3cc3f5b3220796d5d706733f56c1ab4e2`.
ZIP`winbridge-20261101T100453Z-3c4107a-7d784634.zip`, SHA`00ae7f5ab1633042880901aa8f87c9bb3d12408ae1db764569b430b132c136cd`,
manifest`3163a6d9f9b0daeade9d50cc9f18367832b56f92e065123c3c43cf561e81872e`.
Main worktree metadata: `.winbridge/update-preparation/profile-v3-20261101-100606-c30732e5/run-info.json`;
helper task directory: `.winbridge/update-preparation/profile-v3-20261101-100606-c30732e5-20261101T050606-e13930`.
Shared report `WinBridge/run-speed/20261101-100606-c30732e5`.
Observer session68548/log `.winbridge/review-2026-10-31/profile-v3-native.log`.
Этот source frozen до последующих docs commits; не подменять его текущим HEAD.
Наблюдать тот же task, не replay. Installed worker нужен, desktop не нужен;
тестовые binaries не открывают сеть, окон нет, runtime/config не заменяются.

Перед экспортом Debian available15,455,092,736/shared40,281,878,528bytes;
Windows admission записывает сам pilot. Branch synthetic verifier6 tests и
scaffold347 passed. В обеих worktree исходники чистые перед запуском.

## Frozen A/B full-hash followup

`test-profile-runtime-hashes.ps1` использует готовые tests-A/B из прошедшего pilot:
SHA/bytes проверяются до/после, read pins удерживаются до завершения всех вызовов.
Нового Cargo, сети и UI нет. Source helper session-runtime.ps1 проверяется по
SHA из frozen source manifest и удерживается read pin. Новый PS driver доставляется
отдельно с собственным SHA; он не выдаётся за Rust producer commit3c4107a.
Исходники pilot и архив не изменяются. TEMP/input/results новые, lease старого
Cargo cache не используется. Parent task должен быть terminal succeeded/0.

Два warmup A/B и8 calls ABBA BAAB. Каждый call выполняет exact ignored readonly
archive test с3 serial/parallel парами; каждый sample обязан прочитать6 hashes
и прежнее число bytes. Решение по медиане3 parallel samples каждого measured
call; заранее выбран порог: median gain≥20%, минимум3/4 пар быстрее, spread≤20%
обеих сторон. Noisy результаты остаются inconclusive. Это не CPU profiler.

`verify-profile-runtime-hashes.py` сначала независимо проверяет весь parent pilot
по v3 spec/Cargo JSON/source/features/safety probes, затем связывает actual request,
same installed build/context, EXE path/bytes/SHA, log/argv, actual benchmark build ID,
original archive plan/manifest/image IDs и все60 native samples. Ready files
обоих reports читаются дважды. Общий `validate_proof` выделен из прежнего reader;
его Cargo wrapper по-прежнему требует прежний exact Cargo invocation и6 files.
Новый component helper сам не подтверждает invocation или ownership. Synthetic
reader tests проверяют6+4+4 cases, включая altered pins/selection/count/build/effects.
Native followup завершён; окончательные результаты ниже.

## Результаты: defaults не менять

Parent pilot task9c0815a5-a478-437e-8e53-59d6e52bcea5 succeeded0,
run20261101-100606-c30732e5.16 tests×10 suites +2 actual policy probes passed.
25 files verified twice; independent reread identical. Report SHA
`ebb952da2b42f0ffbdd41563a87022274e705ce47cb099fa6bd2a327f673c3ce`.
Median A22572ms/B20935ms, gain7.252%; spread2.22%/3.55%,4/4 faster pairs.
Это ниже заранее заданного15% threshold: decision=no_stable_gain.
Observed setup A109287ms/B178606ms; warm1139/1094ms. Это не cold A/B cost.
Windows final free39,471,353,856bytes. Rust producer остаётся frozen3c4107a.

Full-hash followup run20261101-102152-56cd7b21,
taskdaec1355-fce2-4db7-a444-5a5f15edb863 succeeded0. Driver sourcea3d9790,
а Rust exe остаются из3c4107a pilot.10 exact native tests passed,60 samples,
по6 hashes/69,338,962bytes каждый.25 files verified twice, independent reread
identical; original pilot25 files также перечитаны. Report SHA
`96c4bb97fa4aa36e243205f11c04d4b02a169f3e1484922164c25092c7795cef`.
Parallel median A256.42095ms/B260.5711ms, gain−1.618%; spread19.32%/19.77%,
2/4 faster pairs, decision=no_stable_gain. Оптимизация updater не улучшила этот
hash path. Startup/capture budgets, complete hashes и Cargo defaults не меняются.
Windows39,426,916,352→39,425,695,744bytes, installed worker unchanged/idle/errors=null.
Worker оставить, desktop можно закрыть; окон и новой сети не было.

Local metadata:
`.winbridge/update-preparation/profile-v3-20261101-100606-c30732e5/run-info.json`
и `.winbridge/update-preparation/profile-hashes-20261101-102152-56cd7b21/run-info.json`.
Logs/audits в main review directory: `profile-v3-native-{audit,reread}.json`,
`profile-hashes-native-{audit,reread}.json`, `profile-v3-native.log`,
`profile-hashes-native.log`. Не replay завершённые tasks.

Первый readonly hash-audit отказал на parser: parent pilot законно содержит
fractional libtestMs, тогда как hash-proof parser требует integers. Исправлен
только decoder independently verified pilot: finite fractions допустимы,
duplicate fields/NaN/Infinity запрещены. Собственный report/native counters
по-прежнему integer-only.4+4+6 synthetic reader tests passed; старые native
commands не повторялись, исправленный audit читает те же frozen25 files.

Следующее исправление относится к размещению guards: `begin_launch` готовит
endpoint/ticket и читает history, но тратит capture на два полных own-state/runtime
checkpoints; `send_start` затем обязательно повторяет все current guards перед
первой отправкой. Подготовка не вызывает Send/SQL write/process creation.
Убрать повтор из этой подготовки, сохранив actual Start full files/authority/
Active/physical/capture checks, single-attempt flags и3s/10s budgets. Readonly
observe/Spawned/release всё ещё требуют original process/known commits; opaque
metadata constructor не даёт разрешения эффекта. Нужны regression на consuming
Start и один actual Main32 с retained diagnostics. Не менять profiles ради этого.
