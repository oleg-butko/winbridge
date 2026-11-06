# Fresh updater: migration и atomic admission

2026-11-06/.205. Source worker19/updater26; это первый незавершённый блок
future-SDK bridge после original session. Public install выключен,
`futureSchemaBridgeContract=None`. Новый CLI/Start, flat Ready/Handoff и live
control interlock ещё не подключены; mixed-SDK workflow не исполнен.

## Реализованная граница

`UpdateJournal::open_existing_for_admission` не инициализирует отсутствующую или
пустую DB. Проверяет исходные installation/scope/schema и отсутствие незавершённого
root/supervisor до и после получения настоящего owner.lock. Тот же File остаётся
под OS-lock на всём пути: consistent backup через SQLite VACUUM INTO, migration,
повторная проверка installation и acquisition. Для25→26 epoch увеличивается на2:
migration invalidation, затем acquisition. Same-schema acquisition увеличивает на1.
DB handle сохраняет file identity; Windows разрешает чтение/запись SQLite, запрещая
delete/rebind до successful owned close. Неизвестный исход сохраняет original
lease/journal/возможный backup в `MigratingOwnerFailure`; это не retry token.

Schema26 создаёт immutable `bridge_admissions`. `accept_bridge` проверяет исходный
keeper selection/confirmed Active, worker/keeper binding, request/source и original
20s deadline, записывает Requested root и session одной SQL transaction. Только
известный COMMIT возвращает consuming `BridgeAdmissionCommit`; Existing/cold read
возвращает данные без нового разрешения. Callback получает actual fresh process.
Пока original Handoff отсутствует, legacy lifecycle driver отвергает effects для
этого root. Эта таблица не создаёт live session из JSON или сохранённого PID.

Schema26 пока development-only: bridge control ещё не сформирован и SDK26 runtime
не устанавливался. Legacy current-schema readers/owner claims не расширены;
SDK25 обязан отказать при чтении26. Old migration fixtures удаляют таблицу26
перед понижением fixture user_version; production DDL остаётся строгим.

## Проверки и ограничения

Full local report `.winbridge/updater-dev/local-20261106-045359-123fc0ec/report.json`:
1160 passed/18 ignored/138 groups, contracts/typecheck/UI; Linux и MSVC all-target
Clippy/-D warnings passed. Debian23,362,203,648→23,361,474,560 bytes free.
Migration tests проверяют непрерывный OS-lock, consistent25 backup/history,
installation rechecks, uncertain migration/owner COMMIT, scope/schema/blank/live
owner refusals и DB replacement. Atomic admission SQL tests проверяют rollback
root+session при ignored INSERT/deferred FK COMMIT failure, immutable rows,
duplicate Existing, wrong bindings/deadline и legacy effect refusal.

Эти SQL fixtures используют synthetic worker metadata; часть admission fixtures
намеренно содержит historical prefix. Test-only adapter читает installation header;
production admission читает полную coherent history. Fixtures не доказывают actual
worker session, keeper-created child, startup deadline или live control authority.

Отдельный explicit ignored test запускает сохранённый actual SDK25 updater,
проверяет его bootstrap-support и отказ читать26 без изменения DB/history.
Debian retained image — development build source283a661/sourceDirty=true, без
source manifest; это честный old-reader refusal, не clean native candidate proof.
Windows проверка нового DB pin/lease и clean SDK25 image готовится отдельно.

Подготовлен `scripts/run-update-fresh-admission-native.py`:7 Windows migration/
lease/DB-pin tests (old-reader test отдельно ignored),3 atomic admission tests,
затем exact explicit actual SDK25 refusal test. `--sdk25-reference` задаёт JSON
с retained EXE path/SHA/sourceCommit/sourceManifestSha256; native script удерживает
readonly image pin и сверяет SHA до исполнения. Old executable сначала обязан
успешно прочитать25 с теми же configuration paths, затем отказать26. Trace связывает
actual query PID/image/build и migration/epoch/history/cleanup. Independent reader
проверяет exact argv/test names/counts/ignored selection и26 negative mutations;
three reader regressions и frozen profile selections прошли. Ни test network,
ни desktop/windows, ни замена установленного worker этому gate не нужны.

Следующий сценарий: Windows migration/admission SQL и actual SDK25 refusal;
затем frozen keeper Start и fresh CLI, flat Ready/Handoff и live control interlock.
Для настоящего mixed-SDK gate старый worker/keeper должен быть собран с SDK25,
а fresh coordinator — с SDK26. Замена номера schema в SDK26 worker этим не является.

## Native Windows result

Task `a5f1dc69-323c-4e86-a1ad-e3cf6405ebc8`, run `20261106-102448-0a640eb1`,
succeeded0. Clean source8ba93ba, archive SHA
`ade764d135d76226c6629fcd6ec7bf49f22f0ad7f456d75180013da70064c6da`, manifest
`ef709fa5e7e3a6f4b04ae84dab1525e7a42b2afea2c478c81d726335b90d9c92`.
All7 migration/lease/Windows DB-pin tests,3 atomic admission SQL tests and1 actual
SDK25 refusal passed. Clean actual old SDK25 C ddc4c3c/manifest5fba3934, image SHA
`897b08804a6edf043dd89fa096e44655eb6c57ee092c1cf5307e4a538d218016`.
It successfully read25 before migration; its actual PID14932/build/image were
queried, then26 refused with exit1/empty stdout and no DB/history/image changes.
Epoch1→3 and same installation/scope/history, owned close/release verified.

Independent audit:4 files twice/26 negatives, report SHA
`24165f8707a186dba307bdbed73ec8e62b9074d0c2f05881bf0cb1528cb4deb4`, trace SHA
`5e255234b55770d97d631bdd76e8965af66b81a0fef16e85be48b3b35ff43faa`.
Initial reader incorrectly expected Linux-only null launch/bootstrap capabilities
from the Windows validation image. Corrected to exact Windows2/1 and future=None,
added three mutations,3 regressions passed and reread original artifacts; no
Windows replay. All166 reader/profile/daily tests36 suites had passed before this
reader correction; its3 updated tests then passed.

Windows62,823,501,824→62,824,370,176 free; Debian23,456,923,648 before export.
Context `.winbridge/update-preparation/fresh-admission-20261106-102448-0a640eb1`,
log `.winbridge/bridge-admission-205/native-observer.log`, final readonly audit
`.winbridge/bridge-admission-205/native-independent-audit-fixed.json`.
Installed source48/gen47d2d8e3 unchanged/idle0/errors=null. No windows/network
listeners created; normal worker/controller8403/.205:1143 remain.

This proves SQL/OS lease boundaries with synthetic worker metadata, not live
keeper-created bootstrap/Ready/control or a mixed-SDK update. Next implementation
uses `/home/user1/winbridge-sdk25-205`, branch `feat/bridge-client-sdk25-205`, base15fef76
with real SDK25, for a stable forward client/keeper. Merge that client into source26
for the new coordinator; do not fake an old SDK by changing a number in source26.

SDK25 keeper launch checkpoint32340b2 (separate branch, not merged):
`/home/user1/winbridge-sdk25-205/docs/plans/worker-self-update/keeper-bridge-launch-2026-11-06.md`.
New namespace/ticket and actual keeper dispatch/create code share the original
legacy1/2 launch slot/child; fixed args/files, original20s, actual image support
required. Source25 retained. Launch12 passed including both legacy versions,
all outcomes, strict extra/duplicate-field refusal; updater-dev430/32/4/2 passed
(7 ignored), Linux/MSVC updater all-target Clippy and strict generated TS/check.
Native new keeper Start has not run. Next: trusted original-session file
preparation/consuming client in SDK25, merge client into SDK26, implement actual
fresh CLI/admission and flat Ready/Handoff/control interlock. No full bridge claim.
