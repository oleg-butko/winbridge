# Обновление при закрытом Desktop

WIP в `feat/updater-headless-disposition-204`, отдельно от проверяемого GUI cutover.
Цель — один рабочий updater с двумя явными исходами: подтверждённый Save/Exit GUI
или удерживаемое доказательство headless. Отсутствие PID/pipe не даёт разрешения.

`HeadlessDesktop::admit` проверяет исходный Active supervisor, owner/epoch,
CandidateVerified, тот же worker/process/build, закреплённые config и installed set
против verified baseline. Readonly marker-gated query требует launchLeaseContract1;
неизвестный/старый desktop получает отказ. Exclusive gate берётся в настоящем
runtime/update-state и удерживается: живой зарегистрированный GUI либо выигрывает
race и блокирует headless admission, либо проигрывает и не читает GUI state.

One-snapshot SQL reader проверяет тот же supervisor и отсутствие ЛЮБОЙ предыдущей
Desktop outbox: даже отменённая попытка не превращается в headless fallback.
Это необходимое условие, отдельно от физического gate; reader не выдаёт permit.

`RuntimeReplacementGuard::acquire_headless` потребляет оригинальный guard вместе
с исходным ShutdownExitGuard и fresh replacement permit. Полный read cohort
закрывается одновременно; Desktop использует тот же WRITE_DATA/image exclusion
и проверяемый read-handoff под исходным gate, что GUI-путь. При ошибке оставшиеся
ресурсы сохраняет существующий RuntimeReplacementFailure. Headless не создаёт
Saved/Exited GUI receipts и не разрешает Save/Exit/reopen.

Проверено: MSVC all-target Clippy updater с update-validation, strict warnings;
Linux SQLite regression1/1: original snapshot, stale supervisor, чужой owner,
Prepared и Cancelled Desktop history, отсутствие изменения root/outbox при отказе.
Логи main worktree .winbridge/review-204-2026-11-14/headless-msvc-clippy-check.log
и headless-snapshot-linux.log. Это НЕ native headless/cutover proof.

Следующий обязательный шаг: сохранить этот guard в original supervisor actor
перед production drain и передать тот же экземпляр в replacement; запретить
GUI Start после выбора headless. Нужен отдельный настоящий Windows headless gate,
включая отказ при живой регистрации, запуске GUI во время gate и старом capability.
Сейчас actor НЕ подключён: legacy isolated paths сохранены, mandatory production
disposition ещё не завершён, public install off. SQL schema/DTO/capabilities,
production/startup deadlines и установленный runtime не менялись.

Автоматический GUI reopen, дополнительные fault permutations и общий рефакторинг
отложены до завершения рабочего production пути.


Follow-up: исходная GUI compatible-drain проводка3ace9d2 перенесена в эту ветку
какbd7ed68. Strict MSVC all-target Clippy и2 reader regressions прошли повторно
(headless-compatible-msvc-clippy.log). Это сохраняет original GUI custody через
production decision/ACK; headless actor routing всё ещё pending. Current native
GUI Main33 выполняется из969ca77 и НЕ подтверждает новый production v19 путь.
