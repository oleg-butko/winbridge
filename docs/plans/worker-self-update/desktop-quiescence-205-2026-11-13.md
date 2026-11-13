# Desktop Exit → drain: исходная физическая custody

2026-11-13, .205, `feat/updater-desktop-quiescence-205`.

## Проблема и граница сценария

SDK27 DesktopDriver привязан к точной CandidateVerified revision. До этого
DrainCandidate мог изменить root до подтверждения GUI Exit, отозвав исходный
Save/Exit driver. Просто хранить Exited row недостаточно для перехода root.

Исходный driver теперь потребляется в DesktopQuiescence только после своего
подтверждённого Exit, проверки исходного kernel process, сохранённого файла и
exclusive launch gate. Новый объект сохраняет все исходные handles, immutable
root request, supervisor/owner binding; Save/Exit dispatch окончательно закрыт.
В одном owned callback выполняются physical preflight, fresh SQL admission и
три исходные drain delivery. Перед каждым RPC повторяется physical check.
Root может пройти CandidateVerified → Draining → Quiesced без нового driver.
Ошибки сохраняют исходный driver либо quiescence; uncertain delivery не повторяется.

Ранний DrainCandidate отвергается до SQL/worker mutation. Отдельный compatible
drain для Desktop-bound попытки пока закрыт: его transfer ещё не реализован.
Пути без Desktop attempt сохраняют существующее поведение; это не подтверждение
обязательного headless disposition. ReplaceRuntime и keeper по-прежнему закрыты
для Desktop attempt до передачи read pins, old/new image exclusions и launcher.
SDK27 остаётся отдельной веткой; main ad093c3 содержит проверенный SDK26 hotfix.
В эту ветку перенесены реальные directory-sharing исправления обоих C# helpers.

## Проверки

MSVC platform/updater/worker all-target strict Clippy passed. Независимый Python
reader: 2 теста, 31 negative mutations passed. Они проверяют данные, не Windows.
Native GUI fixture расширен: преждевременные оба drain отвергаются без изменения
root/SQL/lease; после реального Save/Exit выполняются 3 drain commands, duplicate
ничего не меняет, gate продолжает блокировать foreground/background GUI. Затем
исходный abort из Quiesced подтверждает Released/Stopped; реальный reopen
восстанавливает Unicode формы. Полные component и actual GUI проверки pending.
Не заявляются runtime installation, SDK25/26 compatibility или весь GUI cutover.
