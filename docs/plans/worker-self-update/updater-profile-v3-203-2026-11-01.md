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

Пока native pilot не отправлен, результата нет. Основной Cargo target повторно
используется последовательно; отдельный worktree не создаёт incremental cache.
