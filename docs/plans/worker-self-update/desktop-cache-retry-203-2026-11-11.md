# Повтор native desktop после исправления build dependency

UI run `20261111-002419-e394eb6f`, task
`9b3116e0-586e-4f7a-9416-3a57e73cf67a`, завершился failed/exit1 до окон.
Первая policy группа выполнила core tests и дошла до platform tests.
Шесть atomic process тестов остановились из-за отсутствующего
`winbridge-fixture.exe`. Эти тесты требуют бинарник перед запуском.
Crash helper завершился101 при той же проверке вместо ожидаемого87.

В `-CompanionOnly` сборка worker/fixture перенесена перед policy группой.
Далее идут journal CLI, attention и desktop build. Проверки atomic процесса
сохраняются. Независимый reader проверяет новый порядок и обязательное
наличие всех групп.

## Повторное использование кэша

`validate-workflow-native.py --companion-only --companion-reuse-build-cache RUN`
проверяет ready manifest и SHA всех файлов предыдущего отчёта, source identity,
завершённый Cargo prefix и terminal задачу того же проекта. Допускается
завершённая неудача тестов. Никакие проверки не считаются унаследованными.

Новые source, temporary state и отчёт создаются в новом каталоге. Повторно
используется только `test-build-cache` исходного владельца.
Цепочка receipts разрешается до него с проверкой hashes и отсутствия циклов.
На Windows источник кэша выбирается по run ID и pinned report SHA.
Проверяются локальный путь и эксклюзивный cache lease.

Старый companion prefix с policy в первой группе поддерживается для
восстановления именно этой попытки. Неизвестный prefix, изменённый log,
незавершённая очистка test processes и неподтверждённая задача отклоняются.
Прежние CAS/readiness правила сохраняются.

Проверены 12 cache-receipt tests и три presentation-proof tests.
На настоящем отчёте ошибки подтверждены checksums и owner receipt
`c5b82dc664790f75893389403cbe66b221b007624d91b50e369ce8d36c29ac6b`,
source `d01b6d6dc23bd849676ff268b3c3537c441f2125`.

## Продолжение

Сделать clean export исправленного source с UI. Собрать новый argv с
`--companion-reuse-build-cache 20261111-002419-e394eb6f`. После проверки
PowerShell AST и свободного места запустить через установленный worker.
Проверить фактическое использование прежнего cache, три тестовых окна,
background фазу, offline result и завершение owned processes.
Рабочий desktop можно закрыть, worker оставить работающим.
До окон сообщить пользователю о прогоне. Windows validation каталоги
этой задачей не удалять. После UI gate продолжить подготовленный
[профиль schema26](desktop-publication-native-profile-203-2026-11-11.md).
