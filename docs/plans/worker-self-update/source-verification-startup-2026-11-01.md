# Полная проверка исходников в бюджете старта

Main32 run20261101-110018-6ba73003 прошёл consuming Start/Created/known Spawned/
writer close/owner release, но child PID1504 завершился до Ready. Pinned stderr
подтвердил expiry исходных10s до listener/owner. [Native evidence и cleanup](bootstrap-consuming-guard-2026-11-01.md#terminal-native-result-start-прошёл-child-startup-истёк).
Никакая сохранённая запись не используется для повторного Start/восстановления
custody. Рабочий worker0.2.0/source48 остаётся прежним, controller4326 на1143 жив.

## Измерение до изменения

Readonly task04e39797-6ac0-44fc-ab6b-42c13d0561d0 succeeded0. Exact archived helper
SHA b10c53558418c9eeec306ea04f203c94d3498605de8fcee05498b47310709b20,
config SHA37f6336f210fc473cfbe8cca8ccd513b9e7de54921ba74e4fc2879f198a8a2ad,
archive plan SHA7ade95f5969567fd7d1ff3ee0c84cf8aa57626cc315d1b5589ea2063cfd10ae3.
После readonly подтверждения cleanup/free leases три `verify-source` вызова
прочли те же1208 files/17,089,469bytes, manifest8e5e7030…/commitaf8ffea.
Время5058/5120/5080ms включает запуск CLI. Это измеренный существенный вклад,
но без child checkpoints ещё не полная разбивка десятисекундного старта.
Evidence `.winbridge/update-preparation/main32-source-timing-20261101T104108-e5c551`.
Ни archive/runtime/source, ни journal не менялись. Windows free37,676,122,112bytes.

## Изменение

`workspace-sync::source_tree::inventory` сохраняет прежнюю полную enumeration,
path/reparse/special-entry checks, лимит20,000 entries и policy unmanaged/missing/
type/content conflicts. Затем не более четырёх scoped readers читают все known
regular files целиком. SHA256 считается потоково64KiB buffers вместо выделения
до128MiB на файл. Лимит128MiB и ошибки сохранены. Ни cached SHA, ни проверки только
metadata нет. Spawn failure исполняет тот же reader синхронно. Все threads joined
до возврата, включая другой failure/panic; частичный inventory не возвращается.
Hashes назначаются исходным индексам после завершения всех readers.

Риски тестируются отдельно: каждый reader ровно один раз при failure/fallback,
max4/finished before return, panic fail closed, реальный многостраничный content,
равный размер с изменённым байтом после первого64KiB, missing/unmanaged/directory
replacement, Unix symlink. Windows не требует создания privileged symlink.

Supervisor выводит fixed bounded startup checkpoints: bootstrap inspection,
Spawned receipt, exact predecessor capture, config/scope, full source, image,
listener/journal и owner. Только elapsed/remaining/process ID; без nonce/config/
путей и без refresh deadline. Все прежние consuming checks и original10s сохранены.
Main32 diagnostic collection теперь охватывает sibling update ID следующего
coordinator; раньше stderr нового helper оставался только в local archive.

## Проверки и следующий шаг

4 focused Linux tests, Linux/MSVC updater+worker+workspace-sync all-target Clippy
с обоими validation features/-D warnings passed.3 reader tests, включая negative
audits, fmt/scaffold passed. Full workspace build/test --locked:1076 passed/17 ignored/130 groups, ошибок0.
Windows A/B и live Ready ещё не доказаны.

После завершения всех Cargo processes очищены79 старых (>24h) standalone ELF
Cargo test binaries из target/debug/deps, не используемых process maps/exe.
Перед unlink сверены inode/size/mtime, hardlinks/current artifacts сохранены.
Debian free7,844,904,960→12,888,002,560bytes. План и фактический список:
`.winbridge/review-2026-10-31/source-parallel-cache-cleanup-{plan,result}.json`.
Runtime/config/journal/reports/backup/Windows directories не менялись.

Повторяемый short native script `scripts/test-source-verification-timing.ps1`
собирает frozen clean snapshot из отдельной fresh source directory с прежним
owned build cache, выполняет3 Windows source guard tests и build updater. Затем
проверяет clean candidate build identity и сравнивает A(old archived exe)/B(new)
через CLI `verify-source` над тем же retained reference source/manifest.
WarmAB, measuredAB/BA/AB; все8 результатов обязаны совпасть целиком, input/image
hashes проверяются до/после. Никакого сервиса, SQLite, ownership, сети/UI или
обновления runtime. Worker нужен только как обычный исполнитель; desktop не нужен.
Ready marker закрывает report и оба Cargo logs; независимый
`scripts/verify-source-verification-timing.py` проверяет pins, команды,3 exact guard
names,6 measured samples, результаты и перечитывает ready/files второй раз.
Это измерение не доказывает Ready/новый workflow. Только после него — свежие
source/target и один Main32 с прежними3s/10s/240s и fixed runtime-test-204/1144.
Если снова expiry, читать child checkpoints, не повышать TTL ради passing gate.


## Actual Windows A/B: passed

Run20261101-155708-604f0f80/task7e24faba-3623-48fe-a7cf-74dfa0d3ce9f succeeded0.
Frozen producer`af92577621ff8ece4e6df4c7b2e39f1fe9530ad8`, archive
`winbridge-20261101T155631Z-af92577-fe23c0c0.zip`, SHA
`6f799f022b395576055b6a40c001c02d61968d06a92ba6c328824bfe61ee9a76`, manifest
`6217ade0935be655f5119aa2b76e425281e2d93a4268c1e5a5496924e31da1af`.
Candidate exact clean build1793548698304618600, exe SHA
`eb8a3aeae9e2bd262229dad73583046a71ec70ef437fc04a0dfe121255567d7e`.
3 Windows guard tests passed; build64s. Один expected reader panic обработан и
все остальные threads joined — stack trace в nocapture является частью этого
прошедшего теста, не runtime failure.

WarmAB5233/3427ms. MeasuredAB5141/3254, BA3123/5185, AB5155/3711ms;
median A5155/B3254ms, gain36.88%. Все8 полных результатов равны: retained baseline
commitaf8ffea/manifest8e5e7030…/1208files/17,089,469bytes. Native source guard tests
и CLI проверяют actual content; никаких сохранённых SHA вместо чтения нет.
3 ready files сверены дважды, independent audit и второй readonly reread идентичны;
report SHA`cab10e28c7c03fa2e98073d7f87645b57afa8cdeb03d87bb4db24067f08ad46d`.
Storage Windows30,820,569,088→30,624,858,112bytes; Debian before12,887,486,464bytes.

Metadata `.winbridge/review-2026-10-31/source-verification-ab-run-info.json`,
task/context/request/output `.winbridge/update-preparation/source-verification-ab-20261101T105708-34b47a`,
shared `WinBridge/workflow-validation/20261101-155708-604f0f80/source-verification`.
Installed source48/build1793126009319459400/genfa49/context прежние, active0/errors=null.
Worker оставить, desktop можно закрыть; окон/сети из test binaries не было.

После ревью native результата важных новых ошибок в implementation не найдено.
Оригинальный Root/owner/keeper/Start/10s startup ещё не проверен этим experiment.
Далее fresh distinct documentation target для этого frozen source и один Main32:
fixed runtime-test-204/actual.203:1144, full preliminary groups/child checkpoints,
original3s/10s/240s, positive cleanup/archive/independent audit. При failure сначала
сохранить trace той же попытки; никакого replay или расширения startup budget.
