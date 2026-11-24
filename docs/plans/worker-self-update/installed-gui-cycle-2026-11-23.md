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

## Подтверждено 24 ноября

Run8 ea87→3417 остановился после замены из-за composite readonly budget.
Его journals и runtime архивированы с подтверждением exit/Job empty/locks;
сам run8 остаётся unconfirmed. Guard автоматического coordinator не обходился.
Readonly composite budget исправлен на30s, отдельный IPC остаётся10s.
Launcher13427e43 установлен и запущен один раз; последующие два цикла из Debian
не потребовали ручных Windows-команд.

3de→5044 подтвердил ordinary updater/committed/Keeper/history, но GUI-result
failed на hide в tray. Исправлен no-op Tao hide после Win32 minimized reveal.
**Полный5044→9475fc0b прошёл:** real DOM и whole-state equality, Save/Exit,
tray/normal quit, original Keeper и launcher successor stop/actual Job empty.
[Квитанции и времена](../../validation/installed-gui-update-204-2026-11-24.md).

## Далее

1. Подготовлен `scripts/test-windows-installed-update-refusal.ps1` (только `-Mode full`),
   native запуск ещё впереди. Полный timely отказ из-за settings без записи конфига: неизменённый runtime,
   generation/config, abort, release/quit GUI и physical stop. После abort source
   остаётся target: baseline восстанавливать verified publish с архивом target.
2. Отдельная сквозная приёмка новой команды launcher recover для незавершённой
   попытки; native unit/capability tests уже прошли. Не создавать аварийный
   случай в рабочем runtime.
3. Ревью результата и готовый production update; рабочий worker в Terminal Job,
   его установку автоматически не менять и не обходить Job boundary.

Run5 и7 остановились до cutover по30s caps; оба штатно aborted/stopped.
[Квитанции](../../analysis/updater-quiet-desktop-204-2026-11-23.md).
Актуальные process/update IDs и журналы — в [handoff](../../handoff.md).

Не вводятся внешний JS/debug endpoint, force-kill для updater или cold adoption.
Автозапуск launcher/tray и ускорение общего набора отложены. После неизвестного
исхода сохраняется исходный run/key/процесс; слот не переиспользуется.

Ревью отрицательного runner24 ноября: update/update-abort возвращают текст,
поэтому intent и ответ сохраняются без JSON parsing. Своевременность отказа
проверяется по времени получения Failed от исходного worker относительно
исходного deadline из журнала, а не по времени окончания последующих запросов.
Outbox хранит Save issue, но не отдельный Failed observation. PowerShell output
явно UTF-8: OEM decoding исказил русский текст и сорвал первый run3.
Run3 штатно aborted/stopped; его GUI-результат остаётся failed. Проверяются hashes четырёх EXE, обоих updater
metadata/config, worker config и generation; после abort — повторная реальная
DOM restoration/whole-state equality, tray/quit и launcher cold stop.

Run4 подтвердил своевременный отказ (наблюдение за29,855с до deadline),
runtime/config hashes и abort. Общий GUI-case failed на 15s outer quit wait.
Исходные30s DOM probe и10s application close требуют более длинного наблюдения;
runner теперь ждёт90s и читает GUI error report. Это не изменение deadline
приложения. Run4 остановлен; source2b сохранён, baseline9475 восстановлен.

Run5 с90s observer показал настоящий сбой fixture: `installed-settings-reverted`.
Config содержит38 CRLF, DOM textarea нормализует их в LF (подтверждено Chromium).
Воспроизведение DOM value не возвращает точные savedJson bytes. Исправлен только
автоматизатор: реальная кнопка discard с data-testid восстанавливает savedJson;
строгое определение dirty и запись конфига не менялись. Linux Desktop Clippy,
UI typecheck/build прошли. Нужен новый Desktop baseline: проверку recover
проводим перед повторным отрицательным GUI-case, чтобы установить её штатным
initializer после архивирования намеренно незавершённого test update.
