# Bounded readonly resident reconciliation, .203, 2026-11-10

**Final outcome: taskb2d3b220 succeeded0; independent193-file/38-mutation audit passed.**
Reader array fix64e0d0a; no Windows replay. [Authoritative result and continuation](original-parent5-verified-203-2026-11-10.md).
The active-run text below is historical.

SDK25 branch `feat/original-session-parent5-203`, worktree
`/home/user1/winbridge-sdk25-203`. Foundation SQL25 не сливать в main26.

## Актуальная попытка после исправления

Source checkpoint bcd320c pushed, frozen clean A
`winbridge-20261110T151245Z-bcd320c-bb9702ef.zip`, SHA
9b0ca3a728d4ccbe024dd77be080202c9ec8a1af4265056e7ef869eb06a3c54a.
B20d6561/C46c88bc прежние immutable. Helper26 release f81/SHAacd45952… прежний.

Full task **b2d3b220-9a87-4845-880f-903ac17d9edd**, run
**20261110-151654-f05d5db7** ACTIVE на момент этого commit. Не запускать повтор.
Runner PID46409, aux controller46411:1144, exec session13154. Primary13783:1143
оставлен. SDK25 run-info `.winbridge/update-preparation/original-session-parent5-203-20261110-151654-f05d5db7/run-info.json`.
Main log `.winbridge/review-2026-11-09/parent5-resident-native.log`, точный argv
`parent5-resident-command.json` рядом. Shared
`WinBridge/workflow-validation/20261110-151654-f05d5db7`.

Свежее readonly task57027c0b подтвердило before run: installed15084/source48/gen47
connected/idle0/errors null, stable slot только base markers, free26387177472bytes.
Debian48GiB; CARGO_INCREMENTAL=0. Ничего не очищалось в Windows. Worker оставить,
desktop не нужен, окон нет. Последний опрос подтвердил running/живые runner+aux;
после observation timeout наблюдать ту же попытку, не создавать новую.

После terminal: actual4Jobs/архив под исходной lease/готовый report+SHA twice/
installed unchanged, затем independent original13+full-prefix25 mutation audits.
На чистом reader failure после native success читать сохранённые artifacts и
исправлять reader без Windows replay. На native failure сохранять partial phases
и исходные process/context; слот не использовать без подтверждённого retirement.
Даже успех5→7 не закрывает следующую обязательную admitted7→8 ветку и U2–U4.

Source-готовность следующей ветки: feat/original-session-admitted-203 /d63fc35
(39ad925 enum,6cbae90 harness/CLI/readers,d63fc35 тот же resident fix). Все source
checks повторены после единственного merge conflict в verifier: сохранены И
admitted selector, И обязательный resident retry evidence. MSVC worker/lib/parent/
policy/input/signal passed23.81s; новые/legacy Python readers и PS parser4 passed.
Native admitted пока не запускался. Для него нужны НОВЫЕ clean A/B/C с firstMode
в C и новый candidate input с admitted_before_source; старый C46 не подходит.
[Контракт/данные/точные последующие шаги](original-session-admitted-203-2026-11-10.md).


## Фактический отказ

Taskb4a66d6f-d799-4903-be2a-6426f9f4c2a2/run20261110-140038-f38cae0a terminal
failed101.342 prerequisite tests прошли; первое обновление/keeper успешно,
второй worker14236 Ready72.595s/StateOwned93.752s и lifetime прошёл. Затем Main29
resident readonly observation вернул Unconfirmed: actual processAlive=true,
originalCustodyHeld=true, same lifetime command6b8f1468-ee8e-44c5-b7a0-56bf7979a04a,
reason="Resident readonly observation timed out; no startup grant renewed".
Parent сразу assert Observed вместо использования своего существующего60s
observation window. Этот отказ НЕ относится к установленному worker и возник
ДО original V1/V2. Release helper26 ещё не проверен на SQL startup; нельзя
приписывать ему успех или объяснять этот отказ его скоростью.

Всe4 actual Jobs drained/archived под той же lease.99 ready files сверены
дважды; report SHA004c9acd137afce9b421f7a52631d9bf064021f6650d6bbe3620a359eb386de1.
Readonly taskd7d50943 подтвердил only base markers/test slot empty/единственный
installed15084/source48/gen47,26396827648bytes свободно. Primary controller13783
оставлен; desktop не нужен, окон нет. Не возобновлять старый failed attempt.

## Исправление и границы

Fixture parent разрешает максимум2 дополнительных READONLY наблюдения только
для ровно этого timeout/того же lifetime command/того же process stamp/живого
process и удерживаемого original custody, без готового observation. Другие
ошибки, changed config/scope/process, lost custody и исчерпанный limit падают.
Native actor уже возвращает SAME guard после failed read; новый Start/entry/
owner claim/lifecycle command не отправляется. Каждая следующая actual readonly
query имеет свежую correlation, без повторного эффекта. Исходные60s не продлены;
RPC получает min(original_remaining,CONTROL_TIMEOUT), query action жёстко
ObserveResidentConnection. Startup20s/240s и все receiver grants неизменны.

Каждый declined read сохраняется в readonlyRetries.first/second и выводится в
task log. Два конечных fresh Observed replies остаются обязательны; одинаковые
command/process, unchanged updater/worker bytes/lifetime history проверяются
как прежде. Independent reader принимает только bounded typed retries и не
позволяет заменить конечный результат failed observation. Текущий original-gate
verifier требует новое поле и новый prerequisite target. Legacy proof без поля
сохраняет прежний строгий контракт двух observed replies.

Secondary export bug: failed case до второго keeper законно имеет только один
pre-claim prefix. Default/success export по-прежнему требует2 полных snapshots
и все57 mappings. Только caller с report.passed=false передаёт AllowIncomplete:
копируются доступные bounded public files, пропуски записаны в diagnostic-only
main33-public-export-status.json; nativeWorkflowPassed=false/runtimeApplied=false.
Никакие отсутствующие snapshots не синтезируются.3+prefixes, links/overwrite/
traversal по-прежнему запрещены. Failed diagnostic export не становится proof.

## Проверки и продолжение

Portable Rust policy2 passed; Windows-target Clippy update_shutdown/policy
-D warnings passed; resident reader7 tests включая8 negative retry variants,
original prefix3 tests passed. Portable PowerShell existing complete57 mapping
и строгие отказы плюс новые partial/early-failure checks passed. Это source
checkpoint; новый full Windows gate ещё не запускался на момент commit.

Следующее: freeze НОВЫЙ clean A с этими исправлениями, прежние immutable
B20d6561/C46c88bc и release helper26 f81/SHAacd45952… остаются прежними. Использовать
новый run/idempotency key только после подтверждённого terminal/archive (выше),
свежий slot/disk/installed preflight, full old no-SQL original gate. Проверить
actual5→7/normal closing/4Jobs/ready SHA twice/installed unchanged; не повторять
неизвестный исход. Native b4a failed до V1/V2, не пытаться получить success из
частичных metadata. Если failed только reader после полного native success —
исправлять reader на сохранённых artifacts, а не повторять Windows.

Следующий admitted7→8 source уже подготовлен отдельно: ветка
feat/original-session-admitted-203 /6cbae90, worktree
/home/user1/winbridge-admitted-203. Enum/default compatibility, exact parent/CLI/PS,
readonly root/abort/history/admission audit и independent28+prefix25 mutations
прошли локально/MSVC; Native7→8 НЕ запускался. Перенести совместимый resident fix
в эту ветку, сохранив admitted selector/reader; после full5→7 freeze новые A/B/C
(старый C46 не поддерживает firstMode) и тестировать admitted отдельно.
Public install/U2–U4/NoOwnerWrite/Handoff/succession/providers ещё не готовы.
