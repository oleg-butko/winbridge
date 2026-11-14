# .205: продолжение SDK27 после main directory-sharing review

Дата сессии America/New_York2026-11-13; часть native runs ужеUTC2026-11-14.
Main остаётся SDK26: completed directory-sharing hotfix/runtime87468cd,
real Main33 two-generation proof записан в ad093c3. SDK27 код ниже находится
только в отдельных ветках, public install и production admission не включены.

## Завершённая проверенная часть

`feat/updater-desktop-quiescence-205`, worktree
`/home/user1/winbridge-desktop-quiescence-205`, code963990d/proof docs9c653fd.
Original GUI driver после physical Exit потребляется в resident quiescence,
сохраняет original process/state/gate/image handles при root CandidateVerified
→Draining→Quiesced. До Exit DrainCandidate отвергается до SQL/worker mutation;
compatible drain для Desktop пока закрыт. Save/Exit dispatch не возобновляется.

Local full1391 passed/19 ignored/143groups+contracts/TS/UI; strict MSVC Clippy.
Native full task2162c96a-b2ed-47ba-a7c3-4720a1c77a34,
run20261113-214352-a35cd1a3 succeeded0,71 files twice,
report40ed3cd5e33ad3caf89997a168925120b43acee9d461b82b5e6735fddf27cb67.
Actual GUI task7ad7e605-eb4d-46df-8ace-254f07d89ee8,
run20261114-001829-ba69acf8 succeeded0,42 files twice,
report21c78fa0a60ba32208f9b9aa0e7bdbb4d49501925466413c7ee6b9fba7fd30c2.
Early root/empty SQL/SourceHeld lease не изменились; original GUI PID12356
Exited, gate/state custody пережила root10→12;3 original drain receipts,
duplicate no-op, foreground/background launch refusal после Quiesced проверены.
Original abort Released/Stopped, actual reopen восстановил Unicode формы.
All original GUI/worker Jobs retired; никаких тестовых окон не осталось.
Это не full GUI cutover, installation или genuine SDK25/26 compatibility proof.

## Найденный image-section дефект и исходная попытка исправления

`experiment/desktop-write-owner-205`, source0f0c9ca, worktree
`/home/user1/winbridge-desktop-write-owner-205`.
Taskb152dc6f-2839-43ec-bd49-a8316aae9d6c/run20261114-002812-63c63a76
succeeded0,10 files twice, report
 efe74c3c57bed9ec155c2e5aacd2432edefee44e674e078e7f41c2e98161926b.
Real SEC_IMAGE view после closure file/section handles не помешал старому
OwnedDesktopImage READ+DELETE/share0 открыться. FILE_WRITE_DATA получил native32;
после original Unmap write owner открылся, отказал loader, после release
suspended owned loader Job был подтверждён retired, never resumed.
Native views/PE/logs сохранены; это отдельный OS experiment, не full updater gate.

`fix/desktop-mapped-image-custody-205`, worktree
`/home/user1/winbridge-desktop-mapped-image-205`, code882def1.
Исправление добавляет WRITE_DATA только typed Desktop exclusion; no byte writes,
generic moves unchanged. Regression оставляет raw legacy control и проверяет
actual corrected typed owner до/после original Unmap. Strict MSVC all-target
platform/updater/worker Clippy passed. New full checks пока НЕ завершены:

- local process log `/tmp/winbridge-desktop-mapped-image-205-local-full.log`;
- native task03512fa6-d4e3-44be-994e-73998d2c2e26,
  run20261114-003845-dbaa97b1, accepted metadata
  `.winbridge/updater-dev/20261114-003845-dbaa97b1/accepted-run-info.json`
  внутри mapped-image worktree; наблюдать эту попытку, не submit заново;
- frozen archive `/mnt/hgfs/shared/WinBridge/sources/desktop-mapped-image-205-2026-11-13/winbridge-20261114T003422Z-882def1-819d15bd.zip`,
  SHA304e257d78cf8be9cdda1ac330afac33aa5ee96dada854a6fe2a9fbd592ad84a.

## Что делать далее

Завершить наблюдение обоих882def1 gates, проверить actual new Windows runtime
selector и original mappings/Job retirement, обновить этот pending статус.
Затем продолжить полную передачу read-pin cohort (Driver/ObservedSession/
Shutdown) под original GUI exit +launch gate, original worker exit и new typed
image ownership. ReplaceRuntime/keeper для Desktop пока закрыты: не снимать
проверки до реализации полной передачи и native proof. Mandatory headless,
lost-ACK/reload faults, keeper/launcher, genuine compatibility и installation
остаются незавершёнными. Гипотезы/промежуточный код держать в отдельных ветках.

Обычный controller3896/rescue source60f510c на .205:1143 остаётся запущен.
Обычный workerPID3600/source48c834c/generation24c3972c-a544-488d-96a0-f5c52e94f1d0
не обновлялся; после probe active0, maintenance/recovery null, connected205.
До новой heavy build проверять обе disks>=6GiB. Старые retained Windows contexts
не удалять. Main33 .205 fixed slot не занят; .204 не затрагивать. Push не выполнялся.
