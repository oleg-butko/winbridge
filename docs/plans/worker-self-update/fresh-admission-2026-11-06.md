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
проверяет exact argv/test names/counts/ignored selection и23 negative mutations;
three reader regressions и frozen profile selections прошли. Ни test network,
ни desktop/windows, ни замена установленного worker этому gate не нужны.

Следующий сценарий: Windows migration/admission SQL и actual SDK25 refusal;
затем frozen keeper Start и fresh CLI, flat Ready/Handoff и live control interlock.
Для настоящего mixed-SDK gate старый worker/keeper должен быть собран с SDK25,
а fresh coordinator — с SDK26. Замена номера schema в SDK26 worker этим не является.
