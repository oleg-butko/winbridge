# Tauri shell

`src-tauri` — отдельный Cargo package/lockfile, не член основного workspace. Shell читает `winbridge-desktop.local.json` рядом со своим exe, вычисляет локальный worker endpoint и предоставляет command `worker_rpc`. Конфиг содержит `schemaVersion: 1` и `workerConfigPath`; относительный путь отсчитывается от папки конфигурации. [Образец](../../examples/desktop.config.json), [подготовка Windows](../../docs/validation/windows-validation.md). Ошибка конфигурации видна в UI. Desktop не владеет tasks/process handles и не запускает worker автоматически; закрытие окна оставляет принятые задачи работающими.

`load_command_drafts`/`save_command_draft` сохраняют форму в `winbridge-desktop-state.local.json` рядом с exe через core store. Scope: worker instance ID/project ID/workspace root; не более 128 последних draft scopes и 1 MiB всего. DTO экспортируются из protocol в TS. Закрытие main window ждёт save ACK; `core:window:allow-destroy` разрешает завершить только окно companion после записи. Восстановление формы не вызывает submit. При ошибке сохранения окно остаётся открытым с объяснением и кнопкой «Закрыть без сохранения».

UI находится в `../../ui`, production build — `../../web-dist`. Из root: `npm run build:desktop`; для dev сначала `npm run dev:ui`, затем `npm run dev:desktop`. Tray, popup, attention, quiet hours и настройки уведомлений реализованы; звук по умолчанию выключен. --background сохраняет главное окно скрытым. [Поведение companion](../../docs/guides/companion.md). [Windows native shell gate пройден](../../docs/done/stage0-7/stage1/windows-gate-2026-10-05.md) на host пользователя. Desktop требует соответствующий GUI/Windows SDK toolchain. Cross-target check не
заменяет настоящий Windows GUI gate. Для текущих source builds и pending Save/Exit
проверок использовать [handoff](../../docs/handoff.md), а не старый этап1.

Updater использует отдельные original-session Save/Exit/launch gates и сохраняет
состояние всех форм перед заменой. Обычные hide/quit и updater Exit имеют разные
условия; ACK или исчезнувшее окно не доказывают успешную установку.
[Текущий путь обновления](../../docs/guides/installed-updates.md).
