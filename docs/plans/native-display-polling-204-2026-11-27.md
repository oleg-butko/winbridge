# Native visibility для display polling, .204, 27 ноября 2026

Эксперимент perf/native-display-polling-204 продолжает a62de856.
Новый CPU pair10b17d43-ef29-43b4-8982-bfa0fc72be48 прошёл,19 frozen files verified.
В candidate при nativeVisible=false renderer дважды вернул documentHidden=false,
а displayPollCount вырос21→40 за10s. В visible: nativeVisible=true,
documentHidden=false, polls99→118. Hidden Desktop27.56%/visible20.31% ядра;
baseline24.79%/20.24%. Это подтверждает причину неработающего DOM-only gate,
но не доказывает выигрыш нового кода ниже.

Один cheap readonly native invoke/сек сообщает IsWindowVisible && !IsIconic
собственного main HWND. Display schedulers используют этот сигнал вместе с
document.hidden; unknown/error возвращает обычное renderer поведение, новый
показ требует fresh read. Init читает один раз даже в фоне для восстановления форм.
Control preparation/Save/Exit, heartbeat и сохранение форм остаются независимыми.
Нет worker/protocol/ownership изменений. Desktop CPU gain пока не измерен.

Локально passed: strict TS, UI build, visible/native polling tests (включая поздний
ответ после cleanup), desktop-preparation и save-queue tests; Rustfmt passed.
Windows Rust compile/full, native CPU с polls/visibility и GUI Save/Exit ЕЩЁ нужны.
НЕ сливать/не устанавливать без эффекта и этих проверок.

## Продолжение поверх исправленного main

Controller N+1 исправлен; Active worker state-pin fix принят в main92309455
после native/full и настоящего keeper→Active: CPU12–13%→2.2–2.3% ядра.
Для Desktop создана отдельная `perf/native-display-polling-main-204` поверх этого
main; перенесены только5f53a74d/a62de856/7d60a9b8. Runtime state-pin fix сохранён.
Новый worktree `.winbridge/worktrees/native-display-polling-main-204`.

После переноса снова прошли strict TS/UI build, visible/native scheduler,
desktop preparation и save queue tests. Ревью не нашло важной ошибки;
информация видимости влияет только на display cadence, Save/Exit и сохранение
форм независимы. Один native read/сек нужен потому, что настоящий WebView2
не сообщил document.hidden при скрытом Win32 HWND; renderer fallback сохранён.

Следующий gate — full Windows для нового чистого source, затем paired CPU
с baseline full0f879f80 (`.winbridge/updater-dev/20261127-151633-8d2961cf/accepted-run-info.json`).
У CPU fixture собственные IPC-only worker/GUI Jobs; не заменять живой retained
runtime-test-204 ради этого измерения. После подтверждения эффекта нужны GUI
Save/Exit и update/restore. В CPU comparison видимое TEST окно требуется для
сравнения; заранее сообщить о нём, не включать звук/не захватывать фокус.
Остаточные2% worker и дальнейшее сокращение тестов отложены до рабочей поставки.

## Важное исправление после ревью

Native show не обязан отправлять DOM visibilitychange. Старый markStale слушал
только document: кнопки могли остаться доступны с hidden snapshot во время
первого resumed read. Ещё один случай — ответ запроса, начатого до hide/show,
возвращался после показа и преждевременно подтверждал connection.

Workbench теперь использует тот же объединённый native/DOM visibility signal,
что и display schedulers. Hide/show снимает подтверждение; его возвращает только
ответ запроса, начатого в текущем visibility revision, пока окно видно.
Save/Exit, save queue и backend admission не изменены. Это важно сейчас для
достоверности действий UI; косметику connection label и остаточный CPU отложили.

В browser integration с настоящим Linux worker добавлена controlled native
видимость при document.hidden=false и два независимо задержанных Info ответа.
Проверяются недоступность submission после hide, отказ принять старый ответ
за свежий после show, последующее восстановление и сохранение DOM формы.
Новый case и весь browser suite с настоящим Linux worker прошли; strict TS,
UI build и scheduler tests passed. Generated screenshots восстановлены из Git,
временные dependency/target symlinks убраны без изменения их targets.
Full Windows taske4466381 проверяет frozen889 до этого UI исправления. Его можно
использовать для perf evidence, но он НЕ подтверждает исправленную UI версию.
Перед слиянием/поставкой нужен full/GUI gate нового снимка с этим исправлением.

После исправления отдельный CPU/GUI прогон промежуточного889 пропускаем: он
не нужен для поставки. Дождаться terminal текущего full, затем проверить новый
fixed source и выполнить один paired CPU0f→fixed, далее Save/Exit/restore.

Full889 taske4466381 завершён succeeded0:874 passed results/45 ignored,
81 files twice verified,961.833s command elapsed. Fixed236 full уже запущен:
taskdbfcab41-e69b-4096-8731-57a6524f6324, metadata
`.winbridge/updater-dev/20261127-162642-914951df/accepted-run-info.json` в основном
checkout. Наблюдать ту же попытку. После неё paired CPU0f→236; GUI889 не запускать.
