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

Run8 headless ea87→3417 остановился ПОСЛЕ замены, root awaiting_controller.
Worker подключён, но отдельное readonly lifetime observation13.5s превысило10s
budget. Позднее readonly observation подтвердило lifetime через прежнего owner;
external FinalizeActivation отклонён guard автоматического coordinator.
Normal success/commit/cleanup НЕ заявлены. Слот занят исходными процессами.

1. Исправить composite readonly budget на30s при сохранении10s на отдельный IPC.
   Linux88 activation tests и cross Windows MSVC Clippy прошли; собрать Standard
   candidate отдельно от runtime. Предыдущий3417 native full39 прошёл, но
   этот нестабильный10s observation budget сохранялся.
2. Подготовить scoped восстановление test204 с архивом обоих журналов. Не обходить
   coordinator ownership. Перед очисткой подтвердить физическое завершение
   принадлежащих test run процессов и actual Job. Если нужен cold launcher,
   подготовить всё до единственного пользовательского запуска вне Job.
3. Обычный полный GUI update с исправленной базовой версии, real DOM и whole-state
   equality; Save/Exit исходного GUI, tray/normal quit нового, keeper/stop.
4. Полный timely отказ из-за settings без записи конфига: неизменённый runtime,
   generation/config, abort, release/quit GUI и physical stop. После abort source
   остаётся target: baseline восстанавливать verified publish с архивом target.
5. Ревью результата и готовый production update; рабочий worker в Terminal Job,
   его установку автоматически не менять и не обходить Job boundary.

Run5 и7 остановились до cutover по30s caps; оба штатно aborted/stopped.
[Квитанции](../../analysis/updater-quiet-desktop-204-2026-11-23.md).
Актуальные process/update IDs и журналы — в [handoff](../../handoff.md).

Не вводятся внешний JS/debug endpoint, force-kill для updater или cold adoption.
Автозапуск launcher/tray и ускорение общего набора отложены. После неизвестного
исхода сохраняется исходный run/key/процесс; слот не переиспользуется.
