# Activation timeout99421: .204, 26 ноября2026

Ordinary B48→main57b, operatorc16328fe, key standard-a017d5ed-7fa0-444e-a102-976372ffd75a.
Не успех: root awaiting_controller, resident lifetime preparation indeterminate,
worker19636 exited. Скриншот пользователя подтвердил тот же root/key/error.

## Измерения

- Rust build30,41s; Desktop release94s; built frontend повторно не собирался.
- Root accepted10:15:48.990UTC; activation admitted10:29:27.520.
- Native startup budget240000ms; deadline10:33:27.520.
- Worker created10:30:06.090, local verified10:32:10.231.
- Controller connected10:32:39.988; durable confirmation10:32:57.253.
- Lifetime failure10:33:27.973:453ms после deadline. Это сильное подтверждение
  истечения общего окна, а не firewall: actual normal controller session сохранена.
- До создания worker уже потрачено38,57s окна; local check и controller оставили
  около30s на lifetime/commit/release. Повтор command/nonce не может обновить срок.
- Supervisor21456: снимок счётчиков31,61GB логического read transfer и позднее
  34,50GB. Это счётчик файлов/pipe/device I/O, не измерение физических чтений диска.
  Точную причину повторной работы ещё нужно профилировать; не объявлять её доказанной.

## Исправление

Default для свежего capable worker480s, maximum600s; Context и writer envelope
используют общую границу, Store не обрезает её до прежних300s. Original absolute
и monotonic deadlines, nonce, actor/Job/owner checks сохраняются.

Чтобы не сломать older target: новый supervisor читает capability marker в
закреплённом worker image и выбирает legacy300s при его отсутствии. Старый image
не запускается с неизвестным switch. Новый readonly --activation-startup-support
не открывает config/journal. Existing activation получает прежние данные до
capability selection. Проверка и hashing image вынесены до SQL transaction;
readiness/current-owner/guard повторно проверяются в исходной admission transaction.

Linux89 activation tests и8 worker activation-open tests passed; tests сохраняют
120/240s старые окна и отвергают >600s; fresh480s доходит до writer без старого
пятиминутного rejection. MSVC Clippy passed. Windows taskea6e6336:3 native gates passed/0 ignored;
новый worker readonly marker query прошёл. Сборка tests105s, tests0,05/0,23/0,23s;
два повторных Cargo calls0,96/0,97s без новой компиляции; build worker55,48s.
Windows free17,56→17,04GB, working runtime не менялся.
Изменение только target не меняет default старого supervisor: сначала нужна
поставка исправленных ролей. Новое полное обновление ещё не подтверждено.

## Откат

Подготовленный B48 package согласован пользователем, затем дано постоянное
разрешение на такие откаты. Native4 SQL rehearsal на копии нынешней DB прошли:
wrong lease, ignored write, exact release, duplicate release; authority14 и все
остальные данные сохраняются. Данные backup через SQLite API.

Первое apply558924f2 вернуло файлы/исходники, но with sqlite3.connect не закрыл
connection перед rename. Phase-only resumef2947b92 использовал closing и native
close/move rehearsal, затем восстановил updater control snapshot epoch4. Все
более новые control DB/history/directories сохранены в локальном архиве.
CLI verification path typo остановил только финальный report; отдельный readonly
task505ccf2b сверил611 TaskRecords/5680 output rows и same cold PID27948.
Worker connected, queue running, config/context сохранены; нет worker DB restore,
повторного spawn или fake commit. Native archive и receipt указаны в handoff.

Оригинальные frozen packages не менять/не повторять. Новый полный сценарий
по-прежнему требует actual install, compatible rollback и последующего update;
эти проверки не заменяет native unit gate.


Полный package9f8d10e6 с built UI закреплён в handoff; executable source bytes
сверены с native-tested snapshot. Кандидат собран на Windows: Rust50,96s, Desktop77s, после сборки16,97GB.
First delivery обеих исправленных ролей через launcher7095f4ef завершена:
worker12276 connected/running/outside Job, source9f8d10e6.
Все612 задач/5682 output rows совпали, все строки updater DB также сохранены.
Перед заменой прошли Windows3 preservation tests и SQLite close/move rehearsal.
Обе базы оставлены текущими, архив прежнего комплекта указан в handoff.
Следующий ordinary Standard ещё не подтверждён; успешный cold start не заменяет
проверку480s activation/lifetime/commit/release.

Следующий небольшой диагностический этап добавляет checkpoints
`budget_image_before` и `budget_selected_extended`/`budget_selected_legacy`.
Они выделяют время/hashing выбора480/300s до SQL и используют прежний bounded
ActivationTiming; никаких новых authority данных, запросов или продлений нет.
При ревью проверено, что оба checkpoints находятся вне SQL transaction и не
публикуют nonce/config. Не требуется расширять контракт или добавлять новый UI.
Linux activation-filter:233 passed/0 failed/0 ignored; сборка94s, tests17,60s.
MSVC runtime Clippy `-D warnings` passed,39,46s. Новые checkpoints ещё не
наблюдались в ordinary Windows цикле; его результат записывать отдельно.
