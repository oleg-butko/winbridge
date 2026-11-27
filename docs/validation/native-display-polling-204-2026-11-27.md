# Native display polling, .204, 27 ноября 2026

Baseline0f879f80 и candidate23669e09. State-pin fix worker сохранён в обоих.
Production de57/gen626fe11f не обновлялся; TEST Active12520/gen c3c21d1b,
launcher11748/run19/root81c9 также не заменялись этим сравнением.

## Проверки исправленного снимка

Full Windows taskdbfcab41-e69b-4096-8731-57a6524f6324 succeeded0:
874 passed results/45 ignored,81 files ready/length/SHA twice verified.
Source23669e099f4b737568e371180ad1b43c061dce45, manifest
9a07a9b2de842e6dd1866e4cb4ba3ddd21ae49b46a375e4b7e764874bdca4ece.
Command elapsed958.969s, Cargo build263.46s, test bodies675.83s;
эти timing scopes пересекаются, их нельзя повторно суммировать.
Local strict TS/UI build/scheduler и полный browser suite с реальным Unix worker
прошли, включая native hide/show при document.hidden=false, два задержанных Info
ответа, запрет действий до свежего ответа и сохранение DOM формы.

Native Windows Clippy приложения `--bin winbridge-desktop -- -D warnings`
taskae7bf9fa-6eb0-4dae-877d-d450011b7cc4 succeeded0,6699ms,2 files verified twice.
Предыдущий `--all-targets` task9140d830 failed: только existing
`items_after_test_module` в неизменённом validation/installed_forms.rs.
Перестановку тестов отложили; all-target Clippy НЕ заявляется пройденным.
Cross Clippy остановился на missing llvm-rc; системные tools не менялись.

## CPU и фактическая видимость

Task342e78d3-e538-4843-85db-b933d8b3eb67 succeeded0;
Shared `WinBridge/desktop-idle/20261127-204845-3d4232d6/result`:
19 frozen files ready/length/SHA twice verified. Отдельные IPC-only worker и
два Desktop, каждый в собственном Job. Все3 Jobs подтверждённо пусты после
завершения. Звук выключен; видимые TEST окна показывались без запроса фокуса.
Каждый sample22s, Desktop7 processes; измеряется весь Job, включая WebView2.

| Вариант | Desktop hidden, % ядра | Desktop visible, % ядра | Worker hidden, % ядра |
| --- | ---: | ---: | ---: |
| Baseline0f | 27.91 | 21.02 | 1.56 |
| Candidate236 | 16.76 | 20.53 | 0.21 |

В candidate hidden renderer documentHidden=false, nativeVisible=false,
nativeMinimized=false, displayPollCount1→1. В visible nativeVisible=true,
poll count17→37→56. Gate сработал, повторный display polling в hidden остановлен;
Save/Exit и tray control не отключались. Это один paired run, не статистическая
оценка для любых Windows условий. Остаточные16.8% этим замером не объяснены;
дальнейшее профилирование отложено ради рабочей поставки.

## Ревью и оставшееся

Важная ошибка stale actions при native show исправлена до этих проверок:
Workbench и scheduler используют один visibility signal; old in-flight read
не подтверждает новый visibility revision. Backend admission не менялся.
Display cadence hint не является разрешением выполнять команды.

GUI Save/Exit/restore taskc180d238-9a22-4e40-a774-47a29fa22c78 succeeded0;
metadata в worktree `.winbridge/desktop-native/20261127-205259-98bf3cd1`.
42 files twice verified; reportSHAe3115abe911884508e33af008ebf67130437b25c054a3183023a56d78c5edcc2.
Saved через5.425s после admission, physical Exit через9.433s; исходное окно120s.
Непустые Unicode формы сохранены и восстановлены, original binding/receipt/OS exit,
отказ раннего drain, single lost-ACK observation, abort/release и owned Job cleanup
подтверждены. Runtime не заменялся, сеть не запускалась.

Первое чтение reader отказало: в нём оставался максимум30s, тогда как protocol
DESKTOP_PREPARATION_WINDOW_MS=120000. Исправлен только reader (b26a94a1 в main,
72f33e89 в perf),7 data-only tests passed: parity с Rust, legacy30/60, current120s,
отказ0/120001. Chronology/identity/ownership checks сохранены. Повторное чтение
ТОГО ЖЕ terminal отчёта прошло; Windows действие не повторяли.

Повторное ревью важных ошибок не выявило. UI fix готов к main по full/CPU/GUI.
Настоящая последовательная установка через keeper — отдельный следующий этап;
production ещё не обновлялся. Рабочий worker и launcher оставить запущенными.
