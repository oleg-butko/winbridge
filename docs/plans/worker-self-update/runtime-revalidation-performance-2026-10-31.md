# Ограниченная параллельная проверка runtime

**Windows unit experiment passed:** run20261101-004345-a76f9ff5/task66997fd9-3c1b-42a0-b5b6-97fbbfc72634,
producer7ecdc86. Serial median504.155ms → parallel262.174ms, observed ratio1.923x
на одном retained archive.6 files twice/11 negative audits, reread identical.
Каждая sample выполнила6 full hashes/69,338,962bytes. Source19/25/budgets3s/10s
и physical guards прежние. Это НЕ live admission/следующий bootstrap/два workflows.

Ветка `perf/runtime-revalidation-203`, worktree `/home/user1/winbridge-runtime-perf`.
Основа — main`c200727`, включая ревью .204 и исправление известного COMMIT.
Production source worker19/updater25, public install по-прежнему off.

Причина эксперимента: Active bootstrap повторяет полное RuntimeGuard.revalidate
внутри original3s keeper capture. Синтетический Windows SQL experiment source5f6
занял28/22/33ms; helper pins source336 заняли178–182ms. Actual full runtime cost
ещё не был измерен. Увеличение budgets или metadata-only проверки не вводятся.

## Реализация и проверки

`PinnedInstalledSet::revalidate` проверяет прежние directory/manifest identities,
затем четыре полных image inspections через максимум четыре scoped threads.
У каждого image сохраняются path policy, byte length, SHA-256, file identity и
query marker проверки прежнего artifact::inspect_image. Все jobs join до любого
результата, включая errors/panics; ошибка spawn выполняет тот же inspection
последовательно на caller. Ошибка выбирается в manifest order. После join повторно
проверяются enclosing directory/manifest. Нет cached-hash shortcut, фонового pool,
idle timer, новых процессов или изменения admission/startup budgets3s/10s.

10 installed-set tests прошли, четыре новых: same-ID/same-size content mutation,
полнота join при error/частичном spawn failure, panic и malformed image count.
Windows MSVC updater all-target Clippy/update-validation/-D warnings passed.
Linux updater library целиком:393 passed/4 ignored, Linux all-target Clippy с
той же feature/-D warnings, fmt/diff и scaffold345 passed. На fresh worktree
Node не был в default PATH; проверка выполнена с task-local PATH к уже установленному
Node24.19.0. Startup/tool configuration не менялась.
Три synthetic Python reader tests также passed/11 negative audit mutations.
Это пока не Native performance результат. Общий Cargo target используется только
последовательно: `/home/user1/winbridge/target`. Logs в main worktree:
`.winbridge/review-2026-10-31/perf-revalidation-*`.

## Подготовленный Windows experiment

`scripts/test-runtime-revalidation.ps1` выполняет один exact ignored Windows test
`installed_set::native_revalidation::archived_runtime_serial_and_parallel_keep_identical_full_content_checks`.
Input — завершённый owned-test archive; read-only pinning не открывает SQLite,
не bind-ит running worker identity и не даёт Active/keeper/launch permission.
Три пары измерений, порядок serial/parallel чередуется. В обоих алгоритмах
те же четыре images и manifest до/после; в каждой sample ожидаются ровно6 hash
calls и одинаковое число байтов. Hash duration counters process-wide, их сумма
может превышать wall time при parallel и не является измерением CPU time.

Candidate reference — retained failed Main32`20261031-222612-a0989357`,
source report SHA`1f04da725e59191da1639a0c583967be83accf913c66decf9b5e18f62eb1d253`,
runtime archive`runtime-archive-1b310723-a019-4384-9522-071385028905`,
plan SHA`b38f8cc87d0b318ab2be8d50da1829df8b6cb570979ae7152ab096ac6cca4145`,
manifest SHA`362f78772520643a197b2ae3fd1b148f3161591291f838d6176ea8f58a361397`,
target build source`b21698dd90b343eeeb252783f3be89db3e5f1898`.
Не смешивать этот build с benchmark producer identity. Directory лежит в
`K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\tmp-main32-204-20261031-222612-a0989357\shutdown-main-cases`.

Readonly preflight task`480a76a2-f38e-4e7b-8440-0df0d45e6f03` succeeded0:
plan/complete/manifest metadata подтверждены, Windows free43,459,297,280bytes.
Reference сохранён в main worktree `.winbridge/review-2026-10-31/runtime-revalidation-reference.json`.
Никакой slot не переиспользован и runtime не изменён, окон/новой сети нет.
Нужен только установленный worker; desktop не нужен.

Verifier `scripts/verify-runtime-revalidation-native.py` читает ready files дважды,
связывает source archive, original failed Main32 report/archive plan, native
benchmarkBuild, реальные file IDs/bytes/SHA и exact test selection. Он не считает
performance pass доказательством live bootstrap. Reference и оба metadata файла
копируются в новый result create-new, исходный архив остаётся untouched.

## Продолжить

1. Закончить Linux Clippy/fmt/reader regressions, проверить PS script и сохранить
   чистый commit ветки. Экспортировать clean ZIP с built UI: generic source pin
   текущего runner требует includesBuiltUi даже для этого unit experiment.
2. Отправить один scoped task через installed worker, перед этим сообщить worker/
   desktop/window условия; cache reuse под существующим file lock. Сохранить
   request/key/accepted ID до наблюдения, после unknown outcome не resubmit.
3. Readonly audit/reread, comparison serial/parallel medians. Producer и archived
   target должны оставаться разными явно названными builds. Никакого native
   performance результата на момент подготовки этого документа ещё нет.
4. При полезном эффекте merge в main, согласованные fresh exports и только затем
   один Main32 с новыми diagnostics, original budgets и stable runtime-test-204/
   actual1144 checks, после cleanup/lease/ownership preflight. Если эффект не
   решает expiry, сначала читать measurements; guards и TTL не ослаблять.
5. Actual следующий updater workflow/U2–U4/UI notifications/install остаются
   следующими обязательными этапами. Рабочий установленный worker не обновлялся.

## Завершённый Windows unit experiment

Run`20261101-004345-a76f9ff5`, task`66997fd9-3c1b-42a0-b5b6-97fbbfc72634`.
Producer`7ecdc86ba25d0d9dce946752973d7aa98a059dc0`, архив
`winbridge-20261101T004118Z-7ecdc86-fab24730.zip`, SHA
`5736497ff109a735a1da5580b36da533ac999a85b31fabb99cfbc094c3093c9f`,
source manifest`f2051fe5f368c322c20c5bb3631c65a0cc23c858a4936258430337850790d82c`.
Run-info в main worktree:
`.winbridge/update-preparation/runtime-revalidation-20261101-004345-a76f9ff5/run-info.json`.
Accepted/terminal/output — отдельный helper directory
`.winbridge/update-preparation/runtime-revalidation-20261031T204345-a5ef9f`.
Observer log `.winbridge/review-2026-10-31/runtime-revalidation-native-run.log`.
После обрыва читать тот же task/ready, не resubmit и не повторять benchmark до
terminal и independent audit. Source doc checkpoint не меняет frozen producer.
Debian free15,500,181,504/shared43,287,773,184bytes перед отправкой; Windows измерение
записывает сам сценарий. Окон/сети теста нет, installed worker оставить работать.

Task terminal succeeded0/observer exited0. Exact ignored native test passed,
test body3.19s, Cargo+test command101.753s. Windows free43,175,636,992→43,161,063,424bytes.
SHA report`ec0a861ad427fb054897babcfab05ea3823b4e1c4ede95f5e318f088ab0f36af`,
proof`d90ad2170441a76262dd853c5f0975b48e7cada6dd4f88cf456fbda4a90187d6`.
Сохранённые independent audits в main review directory:
`runtime-revalidation-native-audit.json` и `runtime-revalidation-native-reread.json`;
они идентичны. Installed build/generation/context прежние/idle/errors=null.

| Round | Serial wall ms | Parallel wall ms | Hash calls | Bytes per sample |
| --- | ---: | ---: | ---: | ---: |
| 0 | 504.155 | 283.913 | 6 | 69,338,962 |
| 1 | 502.199 | 262.174 | 6 | 69,338,962 |
| 2 | 551.434 | 261.863 | 6 | 69,338,962 |

Все file IDs/bytes/SHA совпали с original archive plan и installed manifest.
Сумма hash-duration counters иногда выше wall time при parallel — это ожидаемо;
данные не являются CPU profiling или доказательством выигрыша на каждом компьютере.
Измеренный эффект оправдывает merge после review; затем один Main32 с diagnostics.
Оригинальный3s keeper capture не продлевается, и устранение его expiry пока
не доказано. Working worker оставить запущенным; desktop можно закрыть, окон нет.


## Merge и preflight Main32

Source merged в main`3080a21`; полный workspace после merge1088 passed/17 ignored/
130 groups, ошибок0. Logs `merged-perf-build.log` и `merged-perf-workspace-tests.log`
в main review directory. Дополнительный readonly slot preflight task
`c2cf01ee-782e-42dd-8fc2-198fbdb3dab4` succeeded0: exclusive slot/cache leases доступны,
только marker+lock, processes under slot0, directory identity`2765797879:1835008:72775`
совпала с old archive plan. Worker17 SHA536d8637… прежний. Windows free42,063,327,232bytes.
Ни slot, ни runtime не менялись; actual connection ещё не проверялось.
Первый readonly probe42ef7c28 failed: generated script искал archive locator
в простом ownership marker. Исправленный script проверяет archive/slot-control.json;
guards исходных helpers не менялись, old failed task не переименован в pass.
Следом clean distinct Main32 source/target exports и один actual gate, после
объявления Windows условий. Public install/новый workflow всё ещё не завершены.
