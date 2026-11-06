# Future-SDK bridge: оставшиеся зависимости и порядок реализации

2026-11-05/.205. Это продолжение [keeper discovery](keeper-discovery-2026-11-05.md),
а не заявление о поддержке будущей schema. Native discovery прошёл; Main33 нового
пути taska5561570/run20261106-004736-11a0583b завершился succeeded0/independent
audit102+10 negatives/143 files twice. Шаг1 bootstrap-support discovery также
подтверждён отдельными actual query/BootstrapFiles native gates; future contract
остаётся null. Их frozen source не меняется.

## Почему discovery и Ready недостаточно

Проверен фактический production code после1534cd4:

| Путь | Зависимость от SDK updater внутри старого worker |
| --- | --- |
| `Worker::original_updater_session` (new source) | no updater SQLite in capture/checkpoint; legacy adapter still SQL-bound; native pending |
| `update_control.rs::register` и launch | `UpdateJournal::inspect/open`, accept, installation/owner/expected pin |
| `update_control/bootstrap.rs::historical` и preparation | find_request, inspect_supervisor, open/acquire_owner, Requested root |
| `bootstrap/files.rs::prepare` и admission | typed UpdateRecord, keeper selection, atomic reservation/supervisor Intent |
| `bootstrap/launch/native.rs::begin_launch` | inspect_bootstrap для predecessor |
| `BootstrapSession::wait_ready_and_confirm/handoff` | полный SupervisorRecord/spec и known owner transition |
| `update_control.rs::control_authority` | coherent SQLite snapshot supervisor/root/current owner/epoch перед каждым control |
| ObserveCompatibility | повторная updater inspection для actual journal schema |
| abort release | matching durable cleanup receipt из updater journal |

После миграции25→26 старый SDK должен продолжать отказывать при открытии будущей
schema. Замена одного Ready DTO не устранит эти пути. Нельзя заменить coherent
authority check на JSON ownerEpoch, один живой PID, наличие pipe или только SHA
исполняемого файла. Существующие source/config/context/phase/abort guards нужны
и после смены интерфейса. Legacy control versions1–6 сохраняют прежний контракт.

## Выбранная последовательность

1. **Image-bound bootstrap discovery.** Отдельный frozen query/marker нового
   updater сообщает поддерживаемые bootstrap/worker bridge contracts и schema
   своего SDK. FreshUpdater связывает ответ с actual pinned image/process/build
   и requested clean source до новой admission. Отсутствующий marker запрещает
   пробовать новый CLI flag у старого executable. До реализации bridge будущая
   schema не принимается и не объявляется поддержанной. Query не даёт разрешений.
2. **Original worker session.** Новый отдельный путь получает регистрацию из
   sealed Active/loaded runtime и actual child, созданного исходным keeper.
   Он удерживает исходные process/image/config pins, generation/incarnation,
   installation/scope, request/source pins и private correlation. Конструкторов
   из сохранённого SupervisorRecord/JSON/PID нет. Legacy registration продолжает
   свой SQL-bound режим; новый режим не вызывает его future-schema readers.
3. **Admission и migration принадлежат fresh updater.** Worker готовит fixed
   helper/input/output files в пределах installation, затем исходный keeper
   выполняет единственный Start. Новый updater собственной библиотекой получает
   настоящий OS owner lock, выполняет разрешённую consistent migration и durable
   admission/root до ACK. Frozen bootstrap envelope не содержит будущий Root,
   SQLite layout или произвольные argv/paths. При неизвестном create/COMMIT
   исходный live attempt сохраняется; новый Start не строится из saved receipts.
4. **Versioned Ready/Handoff.** Ответ связывает original launch/ticket, actual
   child и pinned image, request/source/installation/config, исходный deadline,
   применённый migration path и acquired owner. Client старого worker проверяет
   frozen contract, не десериализует будущие rows. Migration invalidation может
   увеличить epoch дополнительно к acquisition: parentEpoch+1 не универсальное
   правило. Source effects начинаются лишь после известного original Handoff.
   Lost ACK разрешает наблюдать прежний attempt; expiry не продлевается.
5. **Control authority через живой bridge.** Новый updater должен сохранять
   все гарантии `control_authority`, включая current owner, root/action phase,
   exact source/config/context и abort cleanup, без чтения его schema worker-ом.
   Рекомендуется один original control attempt с request hash и current revision:
   fresh updater проверяет свою полную историю/owner, резервирует конкретное
   действие и удерживает owner/phase до worker decision/ACK. Worker сверяет
   actual pinned peer/session и применяет собственные durable leases/receipts.
   Не держать worker Store mutex во время IPC callback или чужой SQL transaction.
   Допустимость этой схемы требует отдельного доказательства interlock: пока
   control outcome неизвестен, actor не меняет authority/phase и не выдаёт
   конфликтующий permit. Простой readonly ответ с owner/phase таким interlock
   не является. Cold pending metadata не восстанавливает live permit.
6. **Native mixed-version proof.** Настоящая migration retained25→26 и old-reader
   refusal; затем old worker/keeper SDK25 запускают fresh SDK26 через bridge и
   проходят actual source/build/health/drain/shutdown/backup/replacement/Active.
   Проверить следующий переход и max2 keeper custody, immutable history/output/
   dedup, actual connections и explicit original cleanup. Номер schema/marker
   без реальной migration и исполненного workflow не считается таким proof.

Эти шаги — реализация нового versioned пути. Они не разрешают объявить отсутствующие
drivers в `UpdaterDriverContracts`, ослабить SameSchemaInstallV1, подменить native
drain production-v19 решением или перенести updater journal в HGFS.

## Обязательные отказы и восстановление

- Wrong/old descriptor, validation flavor в production, foreign child/worker,
  stale generation/incarnation/config/source, changed request hash и future
  contract отказывают до effects. Неподдерживаемый bridge не выбирает fallback.
- Crash между migration backup/COMMIT/root admission/Ready/Handoff, interrupted
  control reply и lost worker decision ACK проверяются раздельно. Unknown outcome
  сохраняет barrier и исходные task/PID/birth/hash/logs; blind replay запрещён.
- Owner сменился или process/Job query неизвестен — новый control permit не
  выдаётся. Приём повторного key читает предыдущий durable результат; не создаёт
  второй compiler, новый worker или ещё один keeper.
- Abort release требует проверенного source/compiler/process cleanup. Новому
  bridge нужен эквивалент нынешнего durable abort proof, а не флаг cleanup=true.
- До public install остаются полная U2 fault/rollback matrix, U3 desktop/migrations
  и U4 manual bootstrap/actual installed update. Main33 same-SDK остаётся отдельным
  proof, включая новый discovery-path run; текущий success не предсказывается.

Следующая реализация после завершённого Main33 и проверенного шага1: шаги2–5
как связанный vertical scenario. Actual full workflow с новым image query
пока отдельно не выполнен. Их промежуточные
DTO/tests не дают права заявлять готовность future-SDK update или установки.


2026-11-06: [Original worker session source](original-worker-session-2026-11-05.md)
подключён к existing bootstrap и verified locally. Новый native probe физически
исключает SQLite reader во время original session capture/checkpoint; результат
Windows pending. Existing registration выполняется до будущей migration; legacy
admission/Ready/control readers остаются и должны быть заменены шагами3–5.

2026-11-06: original session Main33 passed (both actual SDK25 workflows,15 session
mutations/143 files twice). [Fresh-owned migration/admission source26](fresh-admission-2026-11-06.md)
has full local/Clippy proofs. Genuine25→26 migration keeps one OS-lock; atomic
Requested/session is still gated before effects. Native SQL verification next,
then actual keeper-created child/flat Ready/Handoff/live control interlock.
No mixed-SDK workflow or public install claim; future bridge contract remainsNone.
