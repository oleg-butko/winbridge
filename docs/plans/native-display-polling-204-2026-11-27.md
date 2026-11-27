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
НЕ сливать/не устанавливать без эффекта и этих проверок. Ближайший приоритет сейчас —
controller projection N+1 Info: его отключение уменьшило worker CPU до0.1% ядра.
