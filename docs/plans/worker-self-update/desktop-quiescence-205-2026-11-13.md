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

## Итоговая проверка963990d

Local full `.winbridge/updater-dev/local-20261113-164233-71af42b5`:1391 passed,
19 ignored,143 groups; contracts/TS/UI passed. Debian7229468672→6920622080 bytes.
Заново собранные3 UI assets побайтно совпали с ранее проверенным frontend,
включённым в frozen archive. MSVC all-target strict Clippy passed.

Archive `/mnt/hgfs/shared/WinBridge/sources/desktop-quiescence-205-2026-11-13/winbridge-20261113T214340Z-963990d-de488e73.zip`,
SHA75ef5595e2a269577b5e15235e2464ebf546bd2ed821035f8a8cda047a056818,
manifest6a2e6481ef353e426c782c4065e5b89741d23f56ea6276cbdb8fd8b4d7fef3b4.
Native full task2162c96a-b2ed-47ba-a7c3-4720a1c77a34/run20261113-214352-a35cd1a3:
succeeded0,71 files verified twice, report40ed3cd5e33ad3caf89997a168925120b43acee9d461b82b5e6735fddf27cb67.
Windows17249726464→17125826560 bytes. Все4 native artifact roles имеют original
963990d/manifest; source clean. Directory5/runtime13/updater604/control36 gates passed.

Actual GUI task7ad7e605-eb4d-46df-8ace-254f07d89ee8/run20261114-001829-ba69acf8:
succeeded0,42 files twice, report21c78fa0a60ba32208f9b9aa0e7bdbb4d49501925466413c7ee6b9fba7fd30c2.
Original request a2797094-7900-4789-8d92-4bf5dcfcb412, actual GUI PID12356,
birth134390894348316945; same kernel Exited observed1794615875286.
Original drain0de29613-12d5-4b26-85bc-fcbf6d5bd881, root10→12 Quiesced,
3 confirmed original command/receipts; duplicate drain no new root revision.
Independent reader проверил early root/empty SQL/SourceHeld lease без изменения,
original desktop outbox/state/handles custody, весь drain lineage и abort из
Quiesced. Foreground/background refused while original gate held; reopen actual
DOM restored Unicode forms/preferences. All original Jobs empty/retired confirmed.
Windows16979894272→16261308416 bytes. Все тестовые окна закрыты.

Full/GUI immutable requests, acceptances, terminal reports и independent audits
сохранены в этой worktree `.winbridge/updater-dev`, `.winbridge/desktop-native`,
`.winbridge/quiescence-component-audit.json`, `.winbridge/quiescence-gui-independent-audit.json`.
Отдельный read-only partial-log taske2311095-c8fc-444f-b014-ffa86fb4957b succeeded0;
он не переотправлял GUI/drain и не закрывал процессы. Ordinary source48/generation
24c3972c-a544-488d-96a0-f5c52e94f1d0 active0, connected, maintenance/recovery null;
controller3896 неизменен. Нет installation/network/genuine SDK25/26 claim.
UTC run date уже2026-11-14; дата сессии America/New_York остаётся2026-11-13.

Следующее: isolated SEC_IMAGE mapping/write-owner native experiment, затем
передача полного read-pin cohort в replacement без ослабления image exclusion,
headless disposition, keeper и background launcher. Ни один pending guard не снят.
