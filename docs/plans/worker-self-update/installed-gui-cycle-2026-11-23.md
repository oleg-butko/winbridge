# Сквозной Save/Exit updater после launcher

Приоритет пользователя: рабочий updater без повторного ввода Windows-команд,
ревью после каждого этапа, надёжность прежде скорости. Звук по умолчанию
выключен; автоматические GUI-окна скрыты или свёрнуты без активации.

## Выполнено

- cff3f8b9: soundEnabled=false по умолчанию, minimized Save/Exit modes и
  installed runner. Сохранённые явные настройки пользователя не переписываются.
- Linux: четыре notification policy tests,38 profile tests, Rust/TS contracts.
- Actual Windows full cff3f8b9:38 команд, status passed; exact binaries сохранены.
  Metadata `.winbridge/updater-dev/20261123-192426-e837e661/accepted-run-info.json`.
- Изолированный реальный GUI Save/Exit/restoration passed:42 файла дважды;
  обе GUI подтвердили minimized=true; Saved/Restored state — soundEnabled=false.
  Metadata `.winbridge/desktop-native/20261123-224224-01e13348/accepted-run-info.json`.
- Native late-Exit отрицательный сценарий того же source passed:42 файла дважды.
  Metadata `.winbridge/desktop-native/20261123-225306-761aa89e/accepted-run-info.json`.
- fde6d64b: forms-only ветка существующих GUI validation modes для разрешённых
  test runtime. Настоящий DOM меняет незаконченный Unicode workflow и volume37;
  restore проверяет DOM, hide в tray и обычный quit. Scope отказывает production,
  чужому report и cross-slot binding; native policy test включён в Windows full.
- Installed observer сохраняет неизменяемый CLI вне runtime и ждёт keeper
  retirement после committed. SQL-наблюдение не предоставляет stop authority.

## Выполняется / далее

1. Завершить Windows full fde6d64b, сверить native scope test и compilation.
2. Через оставленный launcher запустить test204/run4, обновить headless
   1c24c155→fde6d64b и подтвердить stop/physical cleanup. Старый Desktop до этого
   не запускать: ему ещё соответствует прежний включённый default звука.
3. `scripts/test-windows-installed-update-cycle.ps1 -Mode full` принимает уже
   launcher-owned live run, сохраняет request/key, запускает реальный GUI seed,
   один ordinary save_and_exit update, сверяет историю и новую fixture,
   GUI restore→tray→quit, затем stop successor тем же launcher. Этот новый
   сценарий пока не принят на Windows; синтаксис проверен.
4. На разрешённом test runtime проверить отказ из-за несохранённой формы settings:
   только form-only whitespace, worker config не записывается. Тот же update key
   наблюдается/abort; runtime/generation должны сохраниться. Release marker после
   abort отменяет тестовую правку и закрывает GUI через обычный save/quit.
5. Ревью результата и готовый план обновления рабочей установки. Её текущий worker
   в Windows Terminal находится во внешнем Job; готовность тестов не разрешает
   обход этого ограничения или автоматическую замену рабочего runtime.

Не вводятся внешний JS/debug endpoint, force-kill для updater или cold adoption.
Автозапуск launcher/tray и ускорение общего набора отложены. После неизвестного
исхода сохраняется исходный run/key/процесс; слот не переиспользуется.
