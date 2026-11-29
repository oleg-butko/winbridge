# Store contention в bootstrap admission, .204, 29 ноября

Рабочий rollout source62c27d27 → e1022a6c остановился до замены файлов:
root95dbfe53-01d8-4b36-9e22-da550c82da58 Requested/rev0, management key
standard-8510fc4a-8eea-45f7-8365-45409470406c, error
`Original bootstrap admission: Bootstrap Store busy`. Worker22004 остаётся
подключён с прежним source62c; controller34085 не переключался, Desktop не закрыт.
Старт не повторять, исходный root/owner/resources сохранены.

## Доказательство причины

Readonly external package19f02e7d-4f2a-4587-b012-7af0845adf78 exited0.
`bootstrap-failure.json`: phase admission_unconfirmed, startAttempted=false;
files_checked/capture_checked236ms, затем отказ до own_state_checked;
knownOriginalCommit=false. Это первая live authority проверка до SQL reservation,
а не timeout сборки и не отказ Windows firewall. Какой конкретно concurrent
Store caller держал mutex, не установлено. Простой nonblocking checkpoint может
отказать при нормальном scheduler/status запросе. Исходный admission510ms;
captureRemainingMsAtEntry5684ms. Обновление не дошло до Save/Exit/cutover.

До Start сняты fingerprints1068 tasks,10617 output rows,17764203bytes,
`...\staging\agent-production-history-204-20261129\baseline.json`.
После будущего recovery сверить содержимое всех исходных строк. Данные не
восстанавливать из прежней task DB.

## Исправление в отдельной ветке

`fix/updater-bootstrap-store-204` получает Store вне updater SQL, затем удерживает
его только на синхронном admission. Checkpoint использует тот же Store и каждый
раз проверяет текущие sealed Active/authority/keeper/runtime/config. Нет ожидания
Store под SQL, guard не пересекает await. Keeper capture/deadlines не обновляются;
если ожидание съело capture, admission отказывает по исходной свежести.
Остальные worker locks остаются try_lock, их занятость не скрывается.

Ревью выявило и исправило потерю prepared files при раннем отказе ожидания Store:
Stage::Files теперь потребляется только внутри допущенного callback. При ошибке
сохраняется исходный контекст/owner/files; generic retry SQL/Start не добавлен.
Места send_start/observation не изменены этим patch: дополнительные изменения
только по отдельному доказательству, без расширения fresh capture.

12 portable bootstrap tests passed, включая guard-aware recheck с потерей keeper
и stop. Это реальные Store/lifetime checks с synthetic keeper metadata, не
Windows Job/native updater proof. Windows MSVC Clippy --lib --tests с -D warnings passed; native delta ожидается.
Успех production rollout и recovery не заявлен.

Следующее: native regressions, затем подготовленное восстановление текущей
production установки через внешний launcher с сохранением обоих журналов и
нынешней task DB/output; повторный рабочий update только после завершения
этой исходной попытки. Полная crash matrix/новый UI остаются отложенными.

## Native delta и сохранность после отказа

Frozen de537b10: external launcher package1bd51d26-cb1d-463c-9ef3-752def67646a
exited0, **13 tests passed/0 failed/0 ignored**. Source archiveSHA
5c8bbfb6476ff42e263e8542016c4d1906d21417ce4c2588c858d58e1d1e4969,
manifest7c48f7cc906fe590f315dd58a7ef60035fc08272caabb40dae182615b4d06265.
Report `WinBridge/bootstrap-store-native-204-20261129/report.json`, SHA256
5b45ad24be2742ec35243a52d3334ae315c4cc6e9a6c0865cd57bca2c8d7a39b.
Все published files size/SHA сверены дважды через ready. Elapsed64657ms,
libtest started58287ms; около6370ms выполнения/доставки после сборки.
Windows free20134903808→20627107840bytes. Native Job/полный workflow
этот набор не выполняет; его purpose — regressions плюс Windows compilation.

Отдельный readonly proof e1315609-e71d-45fe-b020-018516330583 exited0:
**все1068 прежних task rows,10617 output rows,17764203bytes** совпали с
контрольным снимком до Start. Current1083 tasks (15 новых наблюдений).
Original journal incarnation48f843d5… прежняя; actual worker22004/gen66d36f2d,
source62c, подключён, активных задач0, maintenance/recovery errors=null.
Receipt `.winbridge/review-204-2026-11-23/agent-production-refusal-proof-observe-204-20261129/response.json`.

Новых важных ошибок при последующем ревью patch не найдено. Подтверждение
исправления полным updater workflow и восстановление root95 — следующие этапы,
production пока остаётся прежним. Отметки pending выше — прежние checkpoints.
