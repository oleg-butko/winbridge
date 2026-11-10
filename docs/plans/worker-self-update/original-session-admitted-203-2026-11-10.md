# Original session: V1 admission owner7 → SAME V2 claim8, .203

**Prerequisite5→7 PASSED**, taskb2d3b220; [evidence](original-parent5-verified-203-2026-11-10.md).
Admitted branch529b9c6 includes strict Job-array reader fix; native7→8 pending.
Earlier active-task statements below are historical. Prepare fresh three generations
and explicit candidate input; same stable slot is verified empty, aux1144 stopped.

Рабочая ветка `feat/original-session-admitted-203` отdca6455, worktree
`/home/user1/winbridge-admitted-203`. SDK25 fixture, не сливать SQL25 foundation
в main26. Первый обязательный no-SQL V1 → V2 migration25→26/claim5→7 ещё проходит
native gate taskb4a66d6f/run20261110-140038-f38cae0a в другом SDK25 worktree.
Этот следующий сценарий его не заменяет. Primary controller13783 и installed
worker48/gen47 остаются; desktop не нужен, окон нет.

## Текущий source head и prerequisite

Head d63fc35 =6cbae90 плюс reviewed resident retry/partial export fix bcd320c
из parent5 (cherry-pick с сохранением admitted verifier). Post-merge MSVC parent/
policy/input/signal и new/legacy Python readers/PS parser прошли; native7→8 не
запускался. Сейчас prerequisite5→7 taskb2d3b220/run20261110-151654-f05d5db7 active;
не открывать второй controller1144 и не запускать admitted gate параллельно.
[Главная точка продолжения и текущий handle](resident-readonly-retry-203-2026-11-10.md).


## Source wiring checkpoint (после39ad925)

Подключены exact OriginalAdmitted selector, parent barrier после реального V1
serving/newCommitObserved/known admissionAttempt без Handoff/action/baseline,
строгая mode/JSON проверка CLI до отправки задачи, отдельный wrapper
`scripts/run-update-original-admitted-session-native.py` и PS switch
`OriginalSessionAdmittedGate`. Verifier получает явный `--admitted-predecessor`;
обычный old selector отвергает admitted mode, default no-SQL wire shape прежний.

Parent после owned exit читает SQL26 только через raw readonly SQLite: старые
root rows byte-exact плюс один V1 root, worker journal целиком неизменен. Root/
abort/intent history/admission связаны с настоящим V1 closing/worker confirmation
и V2 observed last-owner7; current owner8 совпадает с opening. Будущий SDK26
UpdateJournal/Root model или writable migration не импортируются в SDK25 parent.
Новый row/closing reader отдельно проверяет этот сценарий; общие физические
проверки сохранены, legacy readers по умолчанию строго no-SQL. Prefix допускается
только в двух явных известных original namespaces; cold custody не синтезируется.

Проверки: input11+signal5 passed; MSVC worker/lib/update_shutdown/input/signal
-D warnings и runtime/lib/tests прошли; PS parser4 passed; Python CLI4,
original-native3(+13 mutations), admitted-native4(+28 mutations), prefix4
(+25 mutations для каждого режима), прежние finalization/keeper/two-generation
readers прошли. Native admitted/7→8 НЕ запускался. Source review исправил
совместимость omitted firstMode и optional candidateDigest=None; явный старый
report без firstMode принимается только no-SQL режимом. Нельзя объявлять Windows
admitted proof или public install на основании этих source tests.

Текущий первый no-SQL taskb4a66d6f ЗАВЕРШЁН failed раньше V1/V2: second resident
readonly query истёк; actual child/custody retained. Release helper ещё НЕ проверен
на actual SQL startup. Нужно сначала исправить bounded readonly observation retry
в parent5 branch, проверить terminal/archive/installed health и новый full5→7.
Рабочий installed worker не требует обновления. Не повторять завершённый task.

После resident fix перенести только соответствующий совместимый fixture patch
в эту ветку. Для admitted gate требуются три новые clean source A/B/C с этим
mode/driver в C; старый immutable C46c88bc его НЕ понимает. Helper26 release f81
acd45952… остаётся отдельным immutable local IPC-only EXE. Candidate input для
нового gate получает firstMode=admitted_before_source в НОВОМ файле, старый input
не перезаписывать. Прежний источник/root25 не возвращать в live runtime из архива.


## Подключённый контракт/driver

`FirstMode` — строгий fixture-only enum: default NoSqlAttempt для прежних inputs,
явный AdmittedBeforeSource для следующего сценария. Null/неизвестные/duplicate
значения отвергаются. В NoSqlAttempt прежний24-state путь не изменён. Новый режим
после physical guardian barrier принимает настоящий original-worker authorization,
переходит в WaitAdmissionV1 до await и ждёт отдельный родительский observation
barrier. Повторного accept/grant на потерянный ответ нет. Затем тот же abort/
own-worker confirmation/direct keeper closing переносит исходную session в V2.

ClosingV1 по-прежнему требует historical keeper5. Новый режим дополнительно
требует BeforeSourceAborted/actual owner7/schema26; NoSqlAttempt его не принимает.
ClosingV2 по-прежнему принимает только реальный validated typed opening receipt:
NoSqlAttempt25/5→26/7; AdmittedBeforeSource26/7→26/8. Mode data не создаёт custody,
не читает SQL, не заменяет текущие process/input/worker/creator проверки.

Проверки source checkpoint:10 portable input/policy cases (включая3 новые),
MSVC Clippy worker/lib/input с update-validation и-D warnings прошёл41s. Native
Admitted вариант ещё НЕ доступен через exact gate/runner: это следующий шаг.
Public support и installation не расширены. Ревью: поля strict; старый selector
должен явно отвергать новый mode, а не молча выбирать более простой вариант.

## Продолжить

1. Отдельный exact NativeGenerationMode/CLI/PS admitted selector, current default
   no-SQL/legacy guards без ослаблений. Три frozen SDK25 поколения и отдельный
   release helper26, та же genuine keeper5 цепочка и четыре actual Jobs.
2. Parent пишет firstMode из explicit selector, наблюдает V1 helper stderr после
   serving/newCommitObserved/ownerRetained/actual admissionAttempt и без Handoff/
   action/baseline dispatch; только после этого выпускает v1-admitted.ready.
   Это barrier для abort, не authority. Все права по-прежнему от native objects.
3. V1 настоящий unique request/новый root, abort before Handoff/Source, direct
   closing owner7/schema26. SAME registration/context → V2 с другим request key,
   намеренный conflict со старым prefix key/новым payload: настоящий7→8.
4. Own-worker BeforeSource отсутствующий lease должен дать None без записи:
   Handoff/Source не выдавались. Сравнить весь worker journal как в первом случае.
   Updater SQL: прежние root rows остаются byte-exact, добавляется ровно один V1
   failed-before-cutover root. Readonly raw SQLite проверяет root/abort/admission
   hashes с оригинальным typed closing, не открывает SDK26 UpdateJournal в SDK25.
5. Independent reader: отдельный explicit admitted kind/default no-SQL reader
   отвергает его; все прежние source/process/closing/confirmation/digest/guard/
   lineage/4Jobs checks сохраняются. Дополнительно validate actual root7 abort,
   lineage previous closing7→opening8, old roots/tasks/output unchanged. Негативные
   tests меняют SQL-root digests/owner/phase/admission/predecessor и должны падать.
6. Source review/appropriate checks/commit, потом новый full Windows gate только
   после terminal/audit/cleanup текущего b4a. Новый stable network path/port не нужен.
   Не продлевать20s/240s и не менять main26 foundation. NoOwnerWrite/committedV2/
   Handoff/succession/providers/U2–U4/public installation остаются дальше.
