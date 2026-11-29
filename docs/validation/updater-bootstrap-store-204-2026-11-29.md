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
