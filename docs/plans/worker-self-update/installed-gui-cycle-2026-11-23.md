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

1. Windows full3417cd88 passed39 команд, origin boundary tests8 passed. Linux14 outbox tests,
   8 origin tests,38 profile checks и Clippy прошли. Предыдущий native full ea87
   прошёл39 команд, но ещё содержал origin cap30s.
2. Launcher run8: headless ea87→3417; сохранить историю и подтвердить keeper,
   новую fixture и физический stop. Runtime/source после run7 — ea87.
3. Launcher run9: installed GUI3417→8d2fae05; real DOM, весь state до/после,
   Save/Exit исходного GUI, tray/normal quit нового, keeper/stop successor.
4. Полный отказ из-за несохранённого settings form без записи конфига. Явный
   отказ до исходного deadline, неизменённый runtime/generation/config, abort,
   release/quit GUI и physical stop. Номер следующего run брать из launcher;
   старые blocked-run6/run8 wrappers устарели. После abort target source остаётся:
   baseline восстанавливать verified source publish с сохранением target в архиве.
5. Ревью результата и готовый план обновления рабочей установки. Её текущий worker
   в Windows Terminal находится во внешнем Job; готовность тестов не разрешает
   обход этого ограничения или автоматическую замену рабочего runtime.

Run5 остановился до cutover по deadline30s; run7 — по отдельному30s origin cap.
Оба штатно aborted/stopped; source архивирован и восстановлен verified publish.
[Квитанции и source pins](../../analysis/updater-quiet-desktop-204-2026-11-23.md).

Не вводятся внешний JS/debug endpoint, force-kill для updater или cold adoption.
Автозапуск launcher/tray и ускорение общего набора отложены. После неизвестного
исхода сохраняется исходный run/key/процесс; слот не переиспользуется.
