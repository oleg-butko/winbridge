# Original session: V1 admission owner7 → SAME V2 claim8, .203

Рабочая ветка `feat/original-session-admitted-203` отdca6455, worktree
`/home/user1/winbridge-admitted-203`. SDK25 fixture, не сливать SQL25 foundation
в main26. Первый обязательный no-SQL V1 → V2 migration25→26/claim5→7 ещё проходит
native gate taskb4a66d6f/run20261110-140038-f38cae0a в другом SDK25 worktree.
Этот следующий сценарий его не заменяет. Primary controller13783 и installed
worker48/gen47 остаются; desktop не нужен, окон нет.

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
