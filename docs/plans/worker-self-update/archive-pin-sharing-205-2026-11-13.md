# Native archive helper directory sharing

2026-11-13/.205, fix/windows-archive-pin-sharing-205, base5a5c6e4.
Review found the same metadata-only sharing defect in the Main33 fixture's
WinBridgeTestArchiveV1.PinDirectory. Request FILE_LIST_DIRECTORY together with
FILE_READ_ATTRIBUTES; keep READ|WRITE sharing, DELETE denial and reparse refusal.
The archive remains original-lease/original-retirement-only, never a new updater
or process grant. No archive entry/Job/ownership/profile guard is removed.

The existing native archive policy now first exercises an empty directory
without child handles: actual rename refused while pinned, succeeds after
release with the same File ID. The ancestor-chain case refuses rename but allows
child writes and proves bytes survive after release. All existing named-Job,
unknown entry, hardlink, junction, collision, lost-result and reuse checks remain.
Native execution is still pending. This is a test-harness fix, not runtime GUI
Save/Exit/cutover integration or a Main33 success claim.

Rust directory fix is independently under full validation as SDK26 main5a5c6e4;
SDK27b86d6a6 passed full local/native71-file proof16169a38. Main must receive
its own exact-source proof, this native policy proof, and related Main33 full
execution before this work is closed. Ordinary worker/controller stay unchanged.

Built UI may be copied from the checked main5a5c6e4 generated web-dist: tracked
UI/build inputs are identical and this branch changes only archive scripts/docs.
No generated frontend from the SDK27 GUI branch is used.

[MS-FSA sharing checks](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/8c0e3f4f-0729-49f4-a14d-7f7add593819).

Completed: original935c963 native policy taskab4aa178 passed15 checks with
confirmed actual child/Job exit; combined87468cd full Windows and Main33 passed.
[Final source/proof receipts](directory-sharing-review-proof-205-2026-11-13.md).
