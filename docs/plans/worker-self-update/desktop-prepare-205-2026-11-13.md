# GUI save/freeze: исходный файл и очередь сохранения

2026-11-13/.205, эксперимент feat/updater-desktop-prepare-205. Основа1e9b7c4:
SDK27 outbox, full local1374/19ignored/141groups и full Windows
616d5d30-aa23-42c9-9f08-ea4b1f750cb4/run20261113-090838-e19e5043 завершены.
Последний native report8d72af92fc185decf2ed95b1a685abd8d65a3e7b796ef9a6b3385d058b75dd6e,
57 файлов дважды, updater600/control36, query prepareExitContract=null.
Это component proof исходной основы; GUI не запускался. Новая ветка не в main.

## Изменения

Root abort/Fail/Defer разрешены для Prepared/SaveIssued/SaveUncertain/Saved до
ExitIssued. Admission abort и выдача Exit используют тот же SQLite writer lock:
выигравший abort делает старый live permit непригодным; выигравший ExitIssued
блокирует abort. Неизвестное сохранение остаётся неизвестным. Две новые проверки
используют настоящий admit_abort, исходные root/owner/receipt guards сохранены.
Drain/install по-прежнему требуют соответствующего завершения desktop outbox.

Core freeze удерживает точный read File, из которого получен snapshot, либо None
для виртуального default. Platform materialize проверяет этот file identity,
формы и фиксированное имя. Существующий файл не переписывается; default создаётся
через create-only staging с исходным UUID сохранения и no-replace move. Остатки
не удаляются и не усыновляются при повторе. Выполняется flush итогового файла;
на Windows сохранённый read handle запрещает последующие write/delete. Reopen gap
проверяется по исходной identity и точным байтам. На Unix проверка обнаруживает
изменения, но не обещает Windows sharing exclusion. Runtime ancestor pins живы.

GUI SavedDesktopState владеет file pin перед freeze (порядок Drop важен).
Ошибка освобождает оба объекта, позволяя редактировать тот же store. Обычный quit
с сохранением использует этот объект; явное «без сохранения» не создаёт Saved claim.
Этот локальный объект не подтверждает renderer drainage/updater authority/OS exit.

Renderer DesktopSaveQueue синхронно закрывает admission до await очередей:
новый callback не добавляет запись между snapshot очередей и перерисовкой disabled.
Все command/delivery/workflow/preferences используют одну очередь и свои scopes.
Неуспех scope сохраняется до явной новой записи той же scope; другой успешный
scope его не стирает. Timeout не отменяет и не переигрывает уже принятую запись.
Старая freeze-ссылка не может снять новую блокировку.

## Проверки и текущая граница

Linux platform7/core12, queue race/failure/unknown tests, TypeScript/build UI
успешны. Platform/core Windows-target Clippy успешен; это не Windows execution.
Текущие логи: .winbridge/desktop-prepare-205-20261113/. Full Windows profile
добавляет реальные desktop-state-file и desktop-saved-state groups, существующие
selectors/ownership guards не ослаблены. Coupled custody3 tests прошли. Desktop MSVC Clippy остановился до rustc
приложения: в Debian отсутствует llvm-rc, build-script tauri-winres resource
compiler завершился NotAttempted. System tools не менялись; actual Windows
full использует установленный native resource compiler. Это не ошибка теста и
не доказательство компиляции нового Tauri-кода. Full native ещё не запускался. Debian перед ними10,275,684,352 bytes.

prepareExitContract остаётся null. Нет нового внешнего receiver/авторизации,
parent forwarding, frontend updater handshake, физического Exited writer,
обязательного headless disposition, cutover custody или launcher. Следующий шаг:
отдельный intent-aware broker inspection и GUI channel с actual OS peer,
configured worker, исходным supervisor/session/deadline и committed SaveIssued.
Чужой endpoint/PID/hash или строка истории не дают права запускать сохранение.
Нужны actual GUI Unicode save/exit, native full и genuine SDK25/26 compatibility;
SDK26 Main33 не распространяется на эту новую схему.

Ordinary worker source48c834c00c658f11feec066c9ae4650a4e6cff7a/generation24c3972c
и controller.205 остаются прежними; runtime/config не устанавливались.
