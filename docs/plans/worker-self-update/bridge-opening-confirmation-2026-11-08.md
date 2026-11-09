# Worker confirmation и закрытие V2 opener без admission

2026-11-08, .204. Соединены внутренние Rust-обработчики V2 reentry cleanup:
исходный worker, исходный fresh child, прямой keeper closing ACK и закрытие того
же SQL writer. Actual V2 CLI entry ещё отсутствует; факт native исполнения
всего соединённого сценария пока не подтверждён. Future=None/query2=null,
публичная установка остаётся выключенной.

## Связанный путь

1. `WorkerReentrySession.prepare_opening_cleanup` использует тот же launch,
   удерживаемый child и известный исходный abort. Новый IPC namespace
   `bridgeOpeningCleanupV2Version=2` имеет отдельный endpoint и hash domain
   `winbridge.bridge.opening-cleanup.v2`. Значение V1 NoSqlAttempt не меняется.
2. `OriginalReentryAdmission.accept_opening_cleanup` обслуживает и прежний abort
   listener, и отдельный cleanup listener. Потерянный abort ACK не должен
   блокировать встречное ожидание cleanup. Peer — действительный первоначальный
   worker; проверяются creator SHA, abort/token/session, полная исходная SQL
   история и отсутствие admission. Challenge/closing IDs создаются один раз.
3. Opaque `OriginalOpeningWorkerGrant` создаётся только из исходного
   `OriginalUpdaterSession` и view действительного удерживаемого child. DTO,
   PID или сохранённый SQL row этот объект не восстанавливают. Worker читает
   только собственный Store/authority и исходный Active guard. Любая активная
   update lease/смена guard блокирует подтверждение. Команд Release, SQL-записей,
   публикации guard и открытия будущей updater DB здесь нет.
4. Worker сохраняет первую confirmation с её nonce/time до IPC. Child сохраняет
   её до ACK. Повтор разрешает Observe того же challenge/confirmation; чужой
   или изменённый observation не принимается. Общий validator creator вынесен
   из прежней data-проверки без изменения её смысла; cleanup не обновляет startup.
5. `progress_original_opening_closing` повторно проверяет тот же no-row SQL,
   посылает прямой V2 Report keeper и удерживает отчёт до известного ACK.
   Неизвестный ответ оставляет тот же report/digest и последующее Observe.
   После foreign await повторяется полная SQL/physical проверка. Только затем
   исходный admission attempt отпускает borrowed owner reference и передаёт
   тот же успешный или failed opener в `OriginalOpeningRetirement`.
6. SQLITE_BUSY/незавершённая транзакция/внешняя authority оставляют тот же writer
   и lease. true возвращается лишь после их реального закрытия. Creator/input
   pins остаются до завершения самого native actor. Будущий CLI обязан вернуть
   нормальный0 только после этого результата и освобождения своих ресурсов.

`WorkerReentrySession.observe_opening_closing` работает и после потери cleanup
ACK/выхода child: сначала повторно проверяет собственную confirmation/guard,
затем наблюдает того же keeper. Отчёт сравнивается с ожидаемыми challenge,
opening receipt и worker confirmation SHA. Normal exit дополнительно сверяется
с исходным удерживаемым process handle. Это наблюдение не предоставляет next-owner
permit и не восстанавливает сессию из JSON. Исходные файлы/registration/предыдущий
closing witness остаются у того же worker session.

После попытки отправить ACK не отправляется второй ответ при late failure.
Первый challenge/confirmation/report сохраняется перед foreign await. Внешний
код получает ошибку/неопределённый результат и сохраняет исходный actor, вместо
повторного Start, SQL admission или нового nonce. Native diagnostics включают
challenge, worker observation, состояние direct ACK и фактическое SQL retirement.

## Проверки и предел доказательства

Две pure-корреляционные проверки покрывают lost prepare/confirmation/report ACK,
сохранение первой confirmation, 7→8 отдельно от исторического5, creator/историю/
версию/duplicate fields и запрет чужого confirmation. Три проверки реального
локального Worker/Store/guard подтверждают отсутствие SQL-записей/guard restore,
неизменность nonce/time, отказ чужому worker/изменённому guard/активной lease.
Их grant — test-only fixture, а не доказательство actual OriginalUpdaterSession.

Все три worker-проверки входят в `worker-opening-cleanup` обычного updater-dev
и Windows full. По умолчанию desktop/frontend/controller по-прежнему не
собираются. Здесь full выбран из-за изменения DTO/IPC, согласно guide.
MSVC workspace/all-target Clippy после соединения обработчиков прошёл49.23s.
Полный Linux набор прошёл1317/18 ignored/138 groups: build27.948s,
tests326.528s, contracts1.101s, typecheck6.444s, UI1.948s.
Rust/TS contracts обновлены; Python runner suite12 passed. Linux workspace/all-target
Clippy59.54s, protocol JSONschema check19.21s, scaffold408 Markdown/links и fmt
прошли. Frozen Windows gate этого соединения ещё требуется; результат будет
дописан после реального завершения.

Предыдущий bb4 full task82d7a8a3/run20261108-222416-74eacadb завершился0:
629 passed (updater578/35 ignored, control34/7 ignored, abort8/startup4/CLI5),
21 report files twice/16 selector mutations. Report SHA
 a7aac86f6b2ed7ebadec07c4491c611494fbd26c76e853ac3357c99f776bcd82.
Installed source48/gen47d2d8e3 неизменён/connected/idle0/errors null после прогона;
окон нет, обычный worker/controller оставить работать. Его отдельный genuine
SQL-retirement proof3 cases и d357 actual V2 receiver proof1 case не объявляются
actual proof соединённого выше native сценария.

## Прерывание прогона и профиль проверки

Раньше observer сравнивал принятый прогон с profile текущего checkout. Изменение
тестового набора после acceptance ошибочно делало старый корректный отчёт
неприемлемым. Новая metadata сохраняет `sourceArchivePath`; observer читает
profile из тех же закреплённых ZIP bytes, проверяя archive/manifest SHA. Точные
Cargo selectors/однократность/целые exit0/roles/ownership guards сохраняются.
Подмена архива и manifest отвергается. Старому context без пути можно явно
передать **его исходный** архив вместе с `--observe` и `--source-archive`.
Новый submit при этом не выполняется. Это проверено и на настоящем bb4 отчёте
после расширения текущего profile новой группой.

## Следующие обязательные шаги

После frozen Windows component gate проверить actual native соединение с теми
же original session/child/SQL/keeper. Соединённый путь пока относится к V2 reentry
после SQL attempt без admission. Initial V1-created child, NoOwnerWrite/ошибки
до появления writer и committed admission требуют собственных строгих путей.
Не переводить их в V1 NoSqlAttempt. Реальный V2 CLI/цикл обработки, bounded
current-owner V2 succession, следующие Start/Handoff, все forward provider
families и mixed native U2–U4 остаются в исходном объёме разработки.


## Исправление endpoint до Windows submission

После050fec9 финальный review обнаружил неверный endpoint ID: transport принимает
только36-символьный UUID, а новый helper возвращал строковый namespace prefix.
Архив050 был экспортирован, но Windows task для него не отправлялся. Helper
теперь использует существующее доменное UUID-преобразование; client/server
получают одинаковый адрес, отличный от abort/Ready. Новый actual local IPC
bind/call roundtrip проверяет PID обоих концов и typed challenge. Это transport
proof с синтетическим challenge, не native OriginalUpdaterSession proof.
Три opening-cleanup теста прошли0.06s, MSVC all-target Clippy после исправления
прошёл1m14s. Повторный full local/frozen Windows результаты ещё ожидаются.
